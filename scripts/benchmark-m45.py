"""Synthetic aggregate-only benchmark, same data and exact results for both engines.
Run on authorized machine with rustc, Polars, psutil. No customer files accepted.
"""
import argparse
from collections import defaultdict
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import time


def worker(path):
    import polars as pl
    result = (pl.scan_csv(path, schema={"account":pl.String,"debit":pl.Int64,"credit":pl.Int64})
              .group_by("account").agg(pl.len().alias("rows"),
                  pl.col("debit").cast(pl.Int128).sum(), pl.col("credit").cast(pl.Int128).sum())
              .sort("account").collect())
    for a,n,d,c in result.iter_rows():
        print(f"{a},{n},{d},{c}")


def measured(command, cwd):
    import psutil
    start = time.perf_counter()
    with tempfile.TemporaryFile() as output:
        proc = subprocess.Popen(command, cwd=cwd, stdout=output)
        rss = 0
        try:
            process = psutil.Process(proc.pid)
            while proc.poll() is None:
                try:
                    rss = max(rss,process.memory_info().rss)
                except psutil.NoSuchProcess:
                    pass
                time.sleep(.02)
        finally:
            if proc.poll() is None:
                proc.kill()
            proc.wait()
        elapsed = time.perf_counter()-start
        if proc.returncode:
            raise RuntimeError(f"benchmark failed: {proc.returncode}")
        output.seek(0)
        # Windows output newline handling differs, normalize only line endings.
        data = output.read().replace(b"\r\n",b"\n")
        return data, {"seconds":round(elapsed,3),"peak_rss_sampled_bytes":rss}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--rows", type=int, choices=[100000,1000000,5000000], nargs="+",
                        default=[100000,1000000,5000000])
    args=parser.parse_args()
    import polars
    import psutil
    source=Path(__file__).with_name("benchmark-m45-rust.rs").resolve()
    with tempfile.TemporaryDirectory(prefix="auditos-m45-synthetic-") as tmp:
        root=Path(tmp); exe=root/("reference.exe" if sys.platform=="win32" else "reference")
        subprocess.run(["rustc","-O",str(source),"-o",str(exe)],check=True)
        for size in args.rows:
            fixture=root/"canonical.csv"
            independent=defaultdict(lambda:[0,0,0])
            digest=hashlib.sha256()
            with fixture.open("wb") as out:
                header=b"account,debit,credit\n";out.write(header);digest.update(header)
                for i in range(size):
                    a=f"{i%1731:06d}";d=(i*137)%100000000;c=(i*313)%100000000
                    row=f"{a},{d},{c}\n".encode("ascii");out.write(row);digest.update(row)
                    v=independent[a];v[0]+=1;v[1]+=d;v[2]+=c
            expected="".join(f"{a},{n},{d},{c}\n" for a,(n,d,c) in sorted(independent.items())).encode()
            rust,rstat=measured([str(exe),str(fixture)],root)
            python,pstat=measured([sys.executable,str(Path(__file__).resolve()),"--worker",str(fixture)],root)
            if rust!=expected or python!=expected:
                raise RuntimeError("exact parity failed")
            print(json.dumps({"rows":size,"fixtureSha256":digest.hexdigest(),"exactParity":True,
                "rust":rstat,"polars":pstat,"polarsVersion":polars.__version__,
                "rustVersion":subprocess.check_output(["rustc","--version"],text=True).strip(),
                "scope":"synthetic CSV aggregation only, subprocess startup included; RSS sampled at 20ms"}),flush=True)


if __name__=="__main__":
    if len(sys.argv)==3 and sys.argv[1]=="--worker":
        worker(sys.argv[2])
    else:
        main()
