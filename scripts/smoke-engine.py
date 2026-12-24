"""Exercise the actual packaged executable on synthetic inputs. Fail closed."""
import base64
import hashlib
import json
import subprocess
import sys

def call(exe, op, **payload):
    proc = subprocess.run([exe], input=json.dumps({"protocol":1,"operation":op,**payload}).encode(),
                          capture_output=True, timeout=60)
    if proc.returncode != 0:
        raise RuntimeError("packaged engine failure: "+op)
    value=json.loads(proc.stdout)
    if value.get("protocol")!=1 or value.get("ok") is not True:
        raise RuntimeError("invalid packaged response: "+op)
    return value

exe=sys.argv[1]
status=call(exe,"ping")
assert status["operations"]==["ping","render_letter","aggregate"]
doc=call(exe,"render_letter",paragraphs=["PROJET NON SIGNÉ","Lettre fictive","Élodie Nŋa",
    "Conditions à revoir"],cabinet={"name":"Cabinet fictif","address":"Douala","registration":"TEST"})["result"]
pdf=base64.b64decode(doc["pdf"],validate=True)
assert pdf.startswith(b"%PDF-") and hashlib.sha256(pdf).hexdigest()==doc["pdfSha256"]
assert base64.b64decode(doc["docx"],validate=True).startswith(b"PK\x03\x04")
assert len(doc["pages"]) and all(base64.b64decode(p,validate=True).startswith(b"\x89PNG\r\n\x1a\n") for p in doc["pages"])
result=call(exe,"aggregate",rows=[["001","9223372036854775807","0"],["001","9223372036854775807","1"]])["result"]
assert result=={"rows":2,"accounts":[["001",2,"18446744073709551614","1"]]}
print("Packaged sidecar smoke: ping, PDF, DOCX, exact Polars passed.")
