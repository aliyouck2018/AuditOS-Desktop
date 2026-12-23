"""Dev-only IPC probe. One whitelisted command, no path or data parameters."""
import sys,json,platform
if __name__=="__main__":
    if sys.argv[1:]!=["probe"]: sys.exit(2)
    import polars, reportlab, sqlcipher3
    db=sqlcipher3.connect(":memory:")
    print(json.dumps({"schema_version":1,"python":platform.python_version(),"polars":polars.__version__,
       "sqlcipher":db.execute("pragma cipher_version").fetchone()[0],"reportlab":reportlab.Version}))
    db.close()
