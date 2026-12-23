import tempfile, pathlib, unittest, secrets, sqlite3
from poc import storage, sync, benchmark, report
from cryptography.exceptions import InvalidTag
from sqlcipher3 import DatabaseError
class TestM0(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory();self.root=pathlib.Path(self.tmp.name);self.key=secrets.token_bytes(32)
    def tearDown(self): self.tmp.cleanup()
    def test_sqlcipher_wrong_key_and_restore(self):
        f=self.root/"m.db";db=storage.init(f,self.key);storage.new_mission(db,"firm","m","SYNTHETIC SECRET MISSION")
        storage.backup(db,self.root/"backup.db",self.key);db.close()
        self.assertNotIn(b"SYNTHETIC SECRET MISSION",f.read_bytes())
        with self.assertRaises(DatabaseError): storage.connect(f,secrets.token_bytes(32))
        with self.assertRaises(sqlite3.DatabaseError):
            with sqlite3.connect(f) as plain: plain.execute("SELECT * FROM mission").fetchall()
        restored=storage.connect(self.root/"backup.db",self.key)
        self.assertEqual(restored.execute("SELECT title FROM mission").fetchone()[0],"SYNTHETIC SECRET MISSION");restored.close()
    def test_evidence_authentication_and_hash(self):
        db=storage.init(self.root/"m.db",self.key);k=secrets.token_bytes(32);raw=b"fictitious confidential source"
        oid=storage.put_object(db,self.root/"objects",k,raw)
        self.assertEqual(storage.read_object(db,self.root/"objects",k,oid),raw)
        f=self.root/"objects"/oid;self.assertNotIn(raw,f.read_bytes())
        altered=bytearray(f.read_bytes());altered[-1]^=1;f.write_bytes(altered)
        with self.assertRaises(InvalidTag):storage.read_object(db,self.root/"objects",k,oid)
        db.close()
    def test_two_poste_ack_loss_conflict_and_isolation(self):
        a=storage.init(self.root/"a.db",self.key);b=storage.init(self.root/"b.db",secrets.token_bytes(32))
        for db in (a,b):storage.new_mission(db,"firm","mission","initial")
        s=sync.Server(self.root/"server.db");s.seed("mission","firm","initial");ta=s.grant("A","firm",["mission"]);tb=s.grant("B","firm",["mission"]);tx=s.grant("X","other",["mission"]);tr=s.grant("R","firm",["mission"],False)
        url=s.serve()
        try:
            ea=storage.edit(a,"mission","A version");eb=storage.edit(b,"mission","B version")
            event=storage.pending(a,ea);first=sync.send(url,ta,event) # ACK intentionally ignored
            self.assertEqual(first,{"status":"acked","rev":1})
            self.assertEqual(a.execute("SELECT state FROM outbox").fetchone()[0],"pending")
            retry=sync.send(url,ta,event);self.assertEqual(retry,first);storage.settle(a,ea,retry)
            self.assertEqual(sync.send(url,tx,event)["status"],"denied")
            self.assertEqual(sync.send(url,tr,event)["status"],"denied")
            altered=dict(event,title="collision");self.assertEqual(sync.send(url,ta,altered)["status"],"collision")
            conflict=sync.send(url,tb,storage.pending(b,eb));self.assertEqual(conflict["status"],"conflict");storage.settle(b,eb,conflict)
            self.assertEqual(b.execute("SELECT title FROM mission").fetchone()[0],"B version")
            self.assertEqual(conflict["remote_title"],"A version")
            with sqlite3.connect(s.path) as remote:self.assertEqual(remote.execute("SELECT count(*) FROM changes").fetchone()[0],1)
        finally:s.stop();a.close();b.close()
    def test_pull_convergence_and_scope(self):
        a=storage.init(self.root/"a.db",self.key);b=storage.init(self.root/"b.db",secrets.token_bytes(32))
        for db in (a,b):storage.new_mission(db,"firm","m","initial")
        s=sync.Server(self.root/"server.db");s.seed("m","firm","initial")
        ta=s.grant("A","firm",["m"]);tb=s.grant("B","firm",["m"]);tx=s.grant("X","other",["m"])
        url=s.serve()
        try:
            eid=storage.edit(a,"m","revision A");storage.settle(a,eid,sync.send(url,ta,storage.pending(a,eid)))
            page=sync.receive(url,tb,0);self.assertEqual(len(page["changes"]),1)
            self.assertTrue(storage.apply_remote(b,page["changes"][0]))
            self.assertEqual(b.execute("SELECT title,rev FROM mission").fetchone(),("revision A",1))
            self.assertEqual(sync.receive(url,tb,page["cursor"])["changes"],[])
            self.assertEqual(sync.receive(url,tx,0)["changes"],[])
            eid=storage.edit(b,"m","revision B");storage.settle(b,eid,sync.send(url,tb,storage.pending(b,eid)))
            page2=sync.receive(url,ta,page["cursor"]);self.assertTrue(storage.apply_remote(a,page2["changes"][0]))
            self.assertEqual(a.execute("SELECT title,rev FROM mission").fetchone(),("revision B",2))
        finally:s.stop();a.close();b.close()
    def test_rollback_and_pending(self):
        db=storage.init(self.root/"m.db",self.key);storage.new_mission(db,"firm","m","initial");storage.edit(db,"m","first")
        with self.assertRaises(ValueError): storage.edit(db,"m","second")
        self.assertEqual(db.execute("SELECT title,rev FROM mission").fetchone(),("first",1));self.assertEqual(db.execute("SELECT count(*) FROM outbox").fetchone()[0],1);db.close()
    def test_polars_golden(self):
        r=benchmark.one(20000,self.root);self.assertEqual(r["expected_debit_credit_xaf"],50005000)
    def test_document(self):
        p=self.root/"sample.pdf";report.generate(p,100000,250025000);self.assertGreater(p.stat().st_size,1000)
if __name__=="__main__":unittest.main()
