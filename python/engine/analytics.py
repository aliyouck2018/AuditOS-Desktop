"""Exact, bounded Polars aggregation of canonical amounts supplied by trusted Rust."""
import re
MAX_ROWS = 20000
AMOUNT = re.compile(r"0|[1-9][0-9]{0,18}")


def aggregate(rows):
    import polars as pl
    if not isinstance(rows, list) or not 1 <= len(rows) <= MAX_ROWS:
        raise ValueError("row count")
    accounts, debit, credit = [], [], []
    for row in rows:
        if not isinstance(row, list) or len(row) != 3:
            raise ValueError("row shape")
        a, d, c = row
        if not isinstance(a, str) or not 1 <= len(a) <= 80:
            raise ValueError("account")
        if any(not isinstance(v, str) or not AMOUNT.fullmatch(v) or int(v) > 2**63-1 for v in (d,c)):
            raise ValueError("amount")
        accounts.append(a); debit.append(int(d)); credit.append(int(c))
    df = pl.DataFrame({"account":accounts,"debit":debit,"credit":credit},
                      schema={"account":pl.String,"debit":pl.Int64,"credit":pl.Int64})
    totals = df.group_by("account").agg(pl.len().alias("rows"),
            pl.col("debit").cast(pl.Int128).sum(),pl.col("credit").cast(pl.Int128).sum()).sort("account")
    return {"rows":len(rows),"accounts":[[a,n,str(d),str(c)] for a,n,d,c in totals.iter_rows()]}
