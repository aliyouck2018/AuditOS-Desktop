"""Repeatable synthetic CSV benchmark; no real data or secrets."""
import argparse
import json
import tempfile
import time
from .import_engine import CsvFormat,Mapping,analyze_csv

def run(n):
    if n < 2 or n > 5_000_000 or n % 2:
        raise ValueError("even number between 2 and 5,000,000")
    with tempfile.TemporaryFile() as f:
        f.write(b'Compte;Date;Debit;Credit\n')
        pair=b'00101;01/01/2026;12345;\n701;01/01/2026;;12345\n'
        groups,remainder=divmod(n//2,1000)
        for _ in range(groups):
            f.write(pair*1000)
        f.write(pair*remainder);f.seek(0)
        started=time.perf_counter()
        r=analyze_csv(f,CsvFormat(),Mapping(0,1,2,3))
        elapsed=time.perf_counter()-started
        assert r["records"]==n and r["debit_minor"]==r["credit_minor"]==n//2*12345 and r["invalid_records"]==0
        result={"rows":n,"bytes":r["source_bytes"],"seconds":round(elapsed,3),"status":r["status"],"debit_minor":r["debit_minor"],"credit_minor":r["credit_minor"]}
        try:
            import resource
            result["peak_rss_native_units"]=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
        except ImportError: pass
        return result

if __name__=="__main__":
    p=argparse.ArgumentParser();p.add_argument("--rows",nargs="+",type=int,default=[100_000,1_000_000]);a=p.parse_args()
    for n in a.rows: print(json.dumps(run(n)),flush=True)
