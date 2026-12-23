"""Experimental Linux SQLCipher adapter. No production key management."""
from pathlib import Path
import hashlib, json, os, sqlite3, uuid
from cryptography.hazmat.primitives.ciphers.aead import AESGCM
import sqlcipher3 as sql

def connect(path, key):
    if not isinstance(key, bytes) or len(key) != 32:
        raise ValueError("32-byte key required")
    db=sql.connect(str(path))
    db.execute("PRAGMA key = \"x'%s'\"" % key.hex())
    db.execute("PRAGMA foreign_keys=ON")
    if not db.execute("PRAGMA cipher_version").fetchone():
        db.close(); raise RuntimeError("SQLCipher unavailable")
    db.execute("SELECT count(*) FROM sqlite_master")
    return db

def init(path,key):
    db=connect(path,key)
    db.executescript("""
    CREATE TABLE IF NOT EXISTS mission(id TEXT PRIMARY KEY, firm TEXT NOT NULL, title TEXT NOT NULL, rev INTEGER NOT NULL CHECK(rev>=0));
    CREATE TABLE IF NOT EXISTS outbox(id TEXT PRIMARY KEY, mission_id TEXT NOT NULL REFERENCES mission(id), base_rev INTEGER NOT NULL, title TEXT NOT NULL, state TEXT NOT NULL CHECK(state IN ('pending','acked','conflict')), remote TEXT);
    CREATE TABLE IF NOT EXISTS object_ref(id TEXT PRIMARY KEY, sha TEXT NOT NULL, size INTEGER NOT NULL);
    """)
    return db

def new_mission(db, firm, mission, title):
    with db: db.execute("INSERT INTO mission VALUES (?,?,?,0)",(mission,firm,title))

def edit(db, mission, title):
    event=str(uuid.uuid4())
    db.execute("BEGIN IMMEDIATE")
    try:
        row=db.execute("SELECT rev FROM mission WHERE id=?",(mission,)).fetchone()
        if row is None: raise KeyError(mission)
        rev=row[0]
        if db.execute("SELECT 1 FROM outbox WHERE mission_id=? AND state!='acked'",(mission,)).fetchone():
            raise ValueError("Resolve pending/conflicting revision first in M0")
        db.execute("UPDATE mission SET title=?,rev=? WHERE id=?",(title,rev+1,mission))
        db.execute("INSERT INTO outbox VALUES (?,?,?,?,'pending',NULL)",(event,mission,rev,title))
        db.commit()
    except BaseException:
        db.rollback(); raise
    return event

def pending(db, event):
    row=db.execute("SELECT id,mission_id,base_rev,title FROM outbox WHERE id=?",(event,)).fetchone()
    return dict(zip(("id","mission","base_rev","title"),row))

def settle(db, event, reply):
    if reply["status"] not in ("acked","conflict"): raise ValueError("Unacknowledged")
    with db: db.execute("UPDATE outbox SET state=?,remote=? WHERE id=?",(reply["status"],json.dumps(reply),event))

def put_object(db, root, key, raw):
    """Synthetic evidence only; separately generated key; opaque random ID."""
    oid=str(uuid.uuid4()); sha=hashlib.sha256(raw).hexdigest(); nonce=os.urandom(12)
    data=nonce+AESGCM(key).encrypt(nonce,raw,oid.encode())
    root=Path(root); root.mkdir(parents=True,exist_ok=True)
    tmp=root/(oid+".tmp"); target=root/oid
    with tmp.open("xb") as f:
        f.write(data); f.flush(); os.fsync(f.fileno())
    tmp.replace(target)
    try:
        with db: db.execute("INSERT INTO object_ref VALUES (?,?,?)",(oid,sha,len(raw)))
    except BaseException:
        target.unlink(missing_ok=True); raise
    return oid

def read_object(db, root, key, oid):
    if str(uuid.UUID(oid))!=oid: raise ValueError("Invalid ID")
    row=db.execute("SELECT sha,size FROM object_ref WHERE id=?",(oid,)).fetchone()
    if not row: raise KeyError(oid)
    data=(Path(root)/oid).read_bytes()
    raw=AESGCM(key).decrypt(data[:12],data[12:],oid.encode())
    if hashlib.sha256(raw).hexdigest()!=row[0] or len(raw)!=row[1]: raise ValueError("Integrity mismatch")
    return raw

def backup(db, target, key):
    """SQLCipher logical backup into separately keyed DB; no plaintext copy."""
    target=Path(target)
    if target.exists(): raise FileExistsError(target)
    # SQLCipher ATTACH + export, absolute path bound; key is validated hex.
    db.execute("ATTACH DATABASE ? AS backup KEY \"x'%s'\"" % key.hex(),(str(target),))
    try: db.execute("SELECT sqlcipher_export('backup')").fetchone(); db.commit()
    finally: db.execute("DETACH DATABASE backup")

def apply_remote(db, change):
    """Do not overwrite an unacknowledged or conflicting local version."""
    with db:
        match=db.execute("SELECT rev FROM mission WHERE id=?",(change["mission"],)).fetchone()
        if match is None:raise KeyError(change["mission"])
        if db.execute("SELECT 1 FROM outbox WHERE mission_id=? AND state!='acked'",(change["mission"],)).fetchone():return False
        if change["rev"]==match[0]:
            return db.execute("SELECT title FROM mission WHERE id=?",(change["mission"],)).fetchone()[0]==change["title"]
        if change["rev"]!=match[0]+1:return False
        db.execute("UPDATE mission SET title=?,rev=? WHERE id=?",(change["title"],change["rev"],change["mission"]))
        return True
