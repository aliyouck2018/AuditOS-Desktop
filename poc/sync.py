"""Loopback-only mock server for protocol test, NOT a production Cloud API."""
import sqlite3, json, hashlib, secrets
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.request import Request, urlopen
from threading import Thread

class Server:
    def __init__(self, path):
        self.path=str(path)
        self.users={}
        with sqlite3.connect(self.path) as db:
            db.executescript("""CREATE TABLE IF NOT EXISTS mission(id TEXT PRIMARY KEY,firm TEXT,title TEXT,rev INTEGER);
            CREATE TABLE IF NOT EXISTS receipt(id TEXT PRIMARY KEY,actor TEXT,digest TEXT,response TEXT);
            CREATE TABLE IF NOT EXISTS changes(seq INTEGER PRIMARY KEY AUTOINCREMENT,mission TEXT,rev INTEGER,title TEXT);
            """)
    def seed(self,mid,firm,title):
        with sqlite3.connect(self.path) as db: db.execute("INSERT INTO mission VALUES (?,?,?,0)",(mid,firm,title))
    def grant(self, actor, firm, missions, write=True):
        token=secrets.token_urlsafe(32); self.users[token]=(actor,firm,set(missions),write); return token
    def push(self, token, event):
        actor=self.users.get(token)
        if not actor or event.get("mission") not in actor[2] or not actor[3]: return {"status":"denied"}
        # Actor supplied by server, no actor/firm assertions accepted from payload.
        if set(event)!={"id","mission","base_rev","title"} or not isinstance(event["base_rev"],int) or not isinstance(event["title"],str) or len(event["title"])>500: return {"status":"invalid"}
        digest=hashlib.sha256(json.dumps(event,sort_keys=True,separators=(",",":")).encode()).hexdigest()
        with sqlite3.connect(self.path, isolation_level="IMMEDIATE") as db:
            db.execute("BEGIN IMMEDIATE")
            row=db.execute("SELECT firm,title,rev FROM mission WHERE id=?",(event["mission"],)).fetchone()
            if not row or row[0]!=actor[1]: return {"status":"denied"}
            old=db.execute("SELECT actor,digest,response FROM receipt WHERE id=?",(event["id"],)).fetchone()
            if old: return json.loads(old[2]) if old[:2]==(actor[0],digest) else {"status":"collision"}
            if row[2]!=event["base_rev"]:
                reply={"status":"conflict","remote_rev":row[2],"remote_title":row[1]}
            else:
                rev=row[2]+1
                db.execute("UPDATE mission SET title=?,rev=? WHERE id=?",(event["title"],rev,event["mission"]))
                db.execute("INSERT INTO changes(mission,rev,title) VALUES (?,?,?)",(event["mission"],rev,event["title"]))
                reply={"status":"acked","rev":rev}
            db.execute("INSERT INTO receipt VALUES (?,?,?,?)",(event["id"],actor[0],digest,json.dumps(reply)))
            return reply

    def pull(self, token, cursor):
        actor=self.users.get(token)
        if not actor or not isinstance(cursor,int) or cursor<0:return {"status":"denied"}
        with sqlite3.connect(self.path) as db:
            rows=db.execute("SELECT c.seq,c.mission,c.rev,c.title FROM changes c JOIN mission m ON m.id=c.mission WHERE m.firm=? AND c.seq>? ORDER BY c.seq",(actor[1],cursor)).fetchall()
        visible=[dict(zip(("seq","mission","rev","title"),r)) for r in rows if r[1] in actor[2]]
        return {"status":"ok","changes":visible,"cursor":max([cursor]+[r["seq"] for r in visible])}
    def serve(self):
        core=self
        class Handler(BaseHTTPRequestHandler):
            def log_message(self,*args): pass
            def do_POST(self):
                try:
                    if self.path not in ("/push","/pull"): self.send_error(404);return
                    size=int(self.headers.get("Content-Length","0"))
                    if not 0<size<=8192: self.send_error(400);return
                    payload=json.loads(self.rfile.read(size)); token=self.headers.get("Authorization","")
                    result=core.push(token,payload) if self.path=="/push" else core.pull(token,payload.get("cursor"))
                    data=json.dumps(result).encode()
                    self.send_response(200); self.send_header("Content-Type","application/json"); self.send_header("Content-Length",str(len(data)));self.end_headers();self.wfile.write(data)
                except (ValueError,TypeError,KeyError): self.send_error(400)
        self.http=ThreadingHTTPServer(("127.0.0.1",0),Handler)
        self.thread=Thread(target=self.http.serve_forever,daemon=True);self.thread.start()
        return "http://127.0.0.1:"+str(self.http.server_port)+"/push"
    def stop(self):
        self.http.shutdown();self.http.server_close();self.thread.join()

def send(url,token,event):
    with urlopen(Request(url,json.dumps(event).encode(),{"Authorization":token,"Content-Type":"application/json"}),timeout=5) as response: return json.load(response)


def receive(url,token,cursor):
    return send(url.rsplit("/",1)[0]+"/pull",token,{"cursor":cursor})
