"""M3 / A01-A02-A04: read-only CSV analysis core, not an IPC or persistence API.

Original bytes copied into a private temporary file and hashed once. No source
modification, no implicit acceptance, no amounts represented by binary floats.
The caller must supply a trusted stream, never a renderer-provided path.
"""
from __future__ import annotations

import csv
import hashlib
import io
import re
import tempfile
from collections import Counter
from dataclasses import dataclass
from datetime import datetime, date
from typing import BinaryIO

MAX_BYTES = 1024 * 1024 * 1024
MAX_ROWS = 5_000_000
MAX_COLUMNS = 256
MAX_FIELD = 131_072
MAX_RECORD_CHARS = 1_048_576
PREVIEW_LIMIT = 25
ISSUE_LIMIT = 100
MAX_MINOR = 10**18 - 1
RULE_VERSION = "csv-gl-v1"


class ImportFailure(ValueError):
    pass


@dataclass(frozen=True)
class CsvFormat:
    header_row: int = 1  # logical CSV record, not physical line
    delimiter: str = ";"
    encoding: str = "utf-8-sig"

    def check(self):
        if not 1 <= self.header_row <= 50 or self.delimiter not in (";", ",", "\t", "|") or self.encoding not in ("utf-8-sig", "cp1252"):
            raise ImportFailure("FORMAT_INVALID")


@dataclass(frozen=True)
class Mapping:
    account: int
    date: int
    debit: int
    credit: int
    label: int | None = None
    decimal_separator: str = ","
    scale: int = 0
    date_format: str = "%d/%m/%Y"

    def check(self, width: int):
        indices = [self.account, self.date, self.debit, self.credit] + ([] if self.label is None else [self.label])
        if any(type(i) is not int or not 0 <= i < width for i in indices) or len(set(indices)) != len(indices):
            raise ImportFailure("MAPPING_INVALID")
        if self.decimal_separator not in (",", ".") or self.scale not in (0, 2, 3) or self.date_format not in ("%d/%m/%Y", "%Y-%m-%d"):
            raise ImportFailure("TRANSFORM_INVALID")


def minor(value: str, sep: str, scale: int) -> int:
    """Non-negative debit/credit; explicit decimal convention; no rounding."""
    v = value.strip()
    if not v:
        return 0
    if len(v) > 40 or not re.fullmatch(r"[0-9]+(?:"+re.escape(sep)+r"[0-9]+)?", v):
        raise ImportFailure("AMOUNT_INVALID")
    whole, _, fraction = v.partition(sep)
    if len(fraction) > scale:
        raise ImportFailure("AMOUNT_PRECISION")
    total = int(whole) * 10**scale + int((fraction + "0" * scale)[:scale] or "0")
    if total > MAX_MINOR:
        raise ImportFailure("AMOUNT_OVERFLOW")
    return total


def parse_date(value: str, fmt: str) -> str:
    v = value.strip()
    pattern = r"\d{2}/\d{2}/\d{4}" if fmt == "%d/%m/%Y" else r"\d{4}-\d{2}-\d{2}"
    if not re.fullmatch(pattern, v):
        raise ImportFailure("DATE_INVALID")
    try:
        parsed = datetime.strptime(v, fmt).date()
    except ValueError as exc:
        raise ImportFailure("DATE_INVALID") from exc
    if parsed.year < 1900:
        raise ImportFailure("DATE_INVALID")
    return parsed.isoformat()


def analyze_csv(source: BinaryIO, fmt: CsvFormat, mapping: Mapping | None = None,
                *, period: tuple[str,str] | None = None, cancelled=lambda: False) -> dict:
    """Analysis or header preview. Rejects invalid source; partial results never valid."""
    fmt.check()
    if period:
        try:
            p0,p1 = map(date.fromisoformat, period)
            if p0 > p1 or tuple(str(p) for p in (p0,p1)) != period:
                raise ValueError()
        except ValueError as exc:
            raise ImportFailure("PERIOD_INVALID") from exc
    digest = hashlib.sha256()
    size = 0
    with tempfile.TemporaryFile(mode="w+b") as snapshot:
        while True:
            if cancelled():
                raise ImportFailure("CANCELLED")
            chunk = source.read(1024 * 1024)
            if not chunk:
                break
            size += len(chunk)
            if size > MAX_BYTES:
                raise ImportFailure("SOURCE_TOO_LARGE")
            digest.update(chunk)
            snapshot.write(chunk)
        snapshot.seek(0)
        # csv parser enforces max field before allocating unexpected giant cells.
        # Python default CSV limit is 128 KiB; do not change its process-global setting.
        wrapper = io.TextIOWrapper(snapshot, encoding=fmt.encoding, newline="", errors="strict")
        class BoundedLines:
            def __init__(self): self.used=0
            def __iter__(self): return self
            def __next__(self):
                line=wrapper.readline(MAX_RECORD_CHARS+1)
                if not line: raise StopIteration
                self.used+=len(line)
                if self.used>MAX_RECORD_CHARS: raise ImportFailure("RECORD_LIMIT")
                return line
        lines=BoundedLines()
        reader = csv.reader(lines, delimiter=fmt.delimiter, strict=True)
        def records():
            while True:
                lines.used=0
                try: row=next(reader)
                except StopIteration: return
                yield row
        metadata = {"source_sha256": digest.hexdigest(), "source_bytes":size, "rule_version":RULE_VERSION, "header_record":fmt.header_row}
        try:
            rows=records()
            for _ in range(fmt.header_row):
                header = next(rows)
                if len(header) > MAX_COLUMNS or any(len(v)>MAX_FIELD for v in header):
                    raise ImportFailure("COLUMN_LIMIT")
            if not header or not any(x.strip() for x in header):
                raise ImportFailure("HEADER_INVALID")
            if mapping:
                mapping.check(len(header))
            preview, issues, counts = [], [], Counter()
            debit = credit = valid = total = 0
            for record,row in enumerate(rows, fmt.header_row+1):
                if cancelled():
                    raise ImportFailure("CANCELLED")
                total += 1
                if total > MAX_ROWS:
                    raise ImportFailure("ROW_LIMIT")
                if len(row)>MAX_COLUMNS:
                    raise ImportFailure("COLUMN_LIMIT")
                if mapping is None:
                    preview.append({"record":record,"physical_end_line":reader.line_num,"cells":row})
                    if len(preview)>=PREVIEW_LIMIT:
                        break
                    continue
                try:
                    if len(row)!=len(header):
                        raise ImportFailure("ROW_WIDTH")
                    account = row[mapping.account].strip()
                    if not account or len(account)>80 or any(ord(c)<32 for c in account):
                        raise ImportFailure("ACCOUNT_INVALID")
                    day = parse_date(row[mapping.date],mapping.date_format)
                    if period and not (period[0]<=day<=period[1]):
                        raise ImportFailure("OUTSIDE_PERIOD")
                    d,c = minor(row[mapping.debit],mapping.decimal_separator,mapping.scale),minor(row[mapping.credit],mapping.decimal_separator,mapping.scale)
                    if d and c:
                        raise ImportFailure("DOUBLE_SENSE")
                    if not d and not c:
                        raise ImportFailure("ZERO_MOVEMENT")
                    item = {"record":record,"physical_end_line":reader.line_num,"account":account,"date":day,"debit_minor":d,"credit_minor":c,"label":row[mapping.label] if mapping.label is not None else ""}
                    if len(preview)<PREVIEW_LIMIT:
                        preview.append(item)
                    debit+=d;credit+=c;valid+=1
                except ImportFailure as exc:
                    code=str(exc);counts[code]+=1
                    if len(issues)<ISSUE_LIMIT:
                        issues.append({"record":record,"physical_end_line":reader.line_num,"code":code})
            if mapping is None:
                return {**metadata,"headers":header,"preview":preview,"status":"preview_only"}
            return {**metadata,"headers":header,"preview":preview,"records":total,"valid_records":valid,"invalid_records":total-valid,"issues":issues,"issue_counts":dict(counts),"issues_truncated":total-valid>len(issues),"debit_minor":debit,"credit_minor":credit,"difference_minor":debit-credit,"scale":mapping.scale,"status":"blocked" if total==0 or counts or debit!=credit else "validated_unreconciled"}
        except StopIteration as exc:
            raise ImportFailure("HEADER_MISSING") from exc
        except (UnicodeError,csv.Error) as exc:
            raise ImportFailure("CSV_INVALID") from exc
        finally:
            wrapper.detach()
