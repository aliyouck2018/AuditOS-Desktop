"""Independent synthetic analytical oracle; never reads an AuditOS database."""
import argparse
import json
import tempfile
import time
from pathlib import Path
import polars as pl

def analyze(path):
    frame = pl.scan_csv(path, separator=";", schema={"account":pl.String,"date":pl.String,"label":pl.String,"debit":pl.Int64,"credit":pl.Int64})
    totals = frame.group_by("account").agg(pl.len().alias("rows"),pl.col("debit").cast(pl.Int128).sum(),pl.col("credit").cast(pl.Int128).sum()).sort("account").collect(engine="streaming")
    duplicates = frame.group_by("account","date","label","debit","credit").len().filter(pl.col("len")>1).collect(engine="streaming")
    return {"rows":sum(totals["rows"]), "debit":str(sum(totals["debit"])), "credit":str(sum(totals["credit"])), "duplicate_groups":len(duplicates), "accounts":totals.to_dicts()}

def benchmark(n):
    if n<2 or n>5_000_000 or n%2: raise ValueError("even row count 2–5M")
    with tempfile.TemporaryDirectory() as d:
        p=Path(d)/"synthetic.csv"
        pair=b"001;2026-01-01;SYNTHETIC;9007199254740993;0\n701;2026-01-01;SYNTHETIC;0;9007199254740993\n"
        with p.open("wb") as f:
            f.write(b"account;date;label;debit;credit\n")
            blocks,rest=divmod(n//2,1000)
            for _ in range(blocks): f.write(pair*1000)
            f.write(pair*rest)
        t=time.perf_counter()
        result=analyze(p)
        seconds=time.perf_counter()-t
        assert result["rows"]==n and result["debit"]==result["credit"]==str(n//2*9007199254740993)
        assert result["duplicate_groups"]==(2 if n>2 else 0)
        import resource
        return {"rows":n,"bytes":p.stat().st_size,"seconds":round(seconds,3),"peak_rss_kib":resource.getrusage(resource.RUSAGE_SELF).ru_maxrss,"polars":pl.__version__,"debit":result["debit"],"credit":result["credit"],"duplicate_groups":result["duplicate_groups"]}

if __name__=="__main__":
    parser=argparse.ArgumentParser();parser.add_argument("--rows",type=int,required=True)
    print(json.dumps(benchmark(parser.parse_args().rows)))
