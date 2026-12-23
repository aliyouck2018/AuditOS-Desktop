"""Generate exact balanced synthetic pairs and test Polars (integer XAF)."""
import argparse, json, os, platform, time, tempfile, threading
from pathlib import Path
import polars as pl
import psutil

def one(n, directory):
    if n<2 or n%2 or n>5_000_000: raise ValueError("Even 2..5M rows only")
    root=Path(directory); root.mkdir(parents=True,exist_ok=True)
    csv=root/"synthetic.csv"; parquet=root/"synthetic.parquet"
    times={}; proc=psutil.Process(); peak=[proc.memory_info().rss]; stop=threading.Event()
    def poll():
        while not stop.wait(.02): peak[0]=max(peak[0],proc.memory_info().rss)
    watcher=threading.Thread(target=poll,daemon=True);watcher.start()
    try:
        t=time.perf_counter()
        # independent closed form expected sum: pair i has amount 1+(i%10000)
        df=pl.DataFrame({"row_id":pl.int_range(0,n,eager=True,dtype=pl.Int64)})
        df=df.with_columns((pl.col("row_id")//2).alias("pair"),(pl.col("row_id")%2==0).alias("is_debit"))
        df=df.with_columns(((pl.col("pair")%10000)+1).alias("amount"))
        df=df.select("row_id",pl.when("is_debit").then(pl.lit("411100")).otherwise(pl.lit("701100")).alias("account"),
                     (pl.lit("2024-01-15")).alias("date"),
                     pl.when("is_debit").then("amount").otherwise(pl.lit(0)).alias("debit"),
                     pl.when("is_debit").then(pl.lit(0)).otherwise("amount").alias("credit"))
        df.write_csv(csv); del df
        times["generate_csv_s"]=round(time.perf_counter()-t,4)
        t=time.perf_counter()
        # Explicit types preserve account codes and exact amounts.
        pl.scan_csv(csv,schema_overrides={"account":pl.String,"debit":pl.Int64,"credit":pl.Int64}).sink_parquet(parquet)
        times["csv_to_parquet_s"]=round(time.perf_counter()-t,4)
        t=time.perf_counter()
        q=pl.scan_parquet(parquet)
        totals=q.select(pl.len().alias("rows"),pl.col("debit").sum(),pl.col("credit").sum(),pl.col("row_id").n_unique().alias("unique_ids")).collect().row(0,named=True)
        times["totals_uniqueness_s"]=round(time.perf_counter()-t,4)
        t=time.perf_counter(); group=q.group_by("account").agg(pl.col("debit").sum(),pl.col("credit").sum()).sort("account").collect().to_dicts()
        times["group_by_account_s"]=round(time.perf_counter()-t,4)
        t=time.perf_counter(); filtered=q.filter((pl.col("account")=="411100") & (pl.col("debit")>9000)).select(pl.len()).collect().item()
        times["filtered_count_s"]=round(time.perf_counter()-t,4)
        m=n//2; blocks,tail=divmod(m,10000); expected=blocks*10000*10001//2+tail*(tail+1)//2
        assert totals=={"rows":n,"debit":expected,"credit":expected,"unique_ids":n},totals
        assert group==[{"account":"411100","debit":expected,"credit":0},{"account":"701100","debit":0,"credit":expected}],group
        assert filtered==blocks*1000+max(tail-9000,0)
        return {"rows":n,"expected_debit_credit_xaf":expected,"actual":totals,"by_account":group,"filter_count":filtered,
                "times":times,"peak_process_rss_mib":round(peak[0]/1048576,1),"csv_bytes":csv.stat().st_size,"parquet_bytes":parquet.stat().st_size,"status":"PASS"}
    finally:
        stop.set();watcher.join()
        csv.unlink(missing_ok=True);parquet.unlink(missing_ok=True)

def main():
    p=argparse.ArgumentParser();p.add_argument("--rows",type=int,nargs="+",default=[100000,1000000,5000000]);p.add_argument("--output",required=True);a=p.parse_args()
    results=[]
    for n in a.rows:
        with tempfile.TemporaryDirectory() as d: r=one(n,d)
        print(json.dumps(r),flush=True);results.append(r)
    report={"platform":platform.platform(),"python":platform.python_version(),"polars":pl.__version__,"memory_bytes":psutil.virtual_memory().total,"note":"Linux synthetic, CSV unencrypted temporary, test-only. RSS sampled in same process; not Windows UI benchmark.","results":results}
    Path(a.output).write_text(json.dumps(report,indent=2),encoding="utf-8")
if __name__=="__main__":main()
