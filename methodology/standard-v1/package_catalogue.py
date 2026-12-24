"""Rebuild the immutable candidate runtime bundle from the original data generator."""
from pathlib import Path
import hashlib, json, zipfile
from build import build, validate, VERSION
HERE=Path(__file__).resolve().parent
data=build(); validation=validate(data)
manifest={"pack_id":"STD","pack_version":VERSION,"schema_version":1,"review_status":"candidate_unreviewed","locale":"fr","counts":validation["counts"],"sources":json.loads((HERE/"sources.json").read_text())}
raw=json.dumps({"manifest":manifest,"catalogues":data},ensure_ascii=False,separators=(",",":"),sort_keys=True).encode()
dest=HERE.parent.parent/"packs"/"standard"/"std-1.0.0-rc.1.zip"
dest.parent.mkdir(parents=True,exist_ok=True)
with zipfile.ZipFile(dest,"w") as z:
    item=zipfile.ZipInfo("catalogue.json",date_time=(2026,12,23,0,0,0)); item.compress_type=zipfile.ZIP_DEFLATED
    z.writestr(item,raw,compresslevel=9)
print(f"{dest.name} catalogue SHA256 {hashlib.sha256(raw).hexdigest()} ; {len(raw)} bytes")
