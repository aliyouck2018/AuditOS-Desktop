import base64
import hashlib
import importlib.util
import io
import json
import subprocess
import sys
import unittest
from pathlib import Path

from python.engine.main import dispatch, MAX_REQUEST

ENGINE = Path(__file__).resolve().parents[1] / "python" / "engine" / "main.py"
PING = b'{"protocol":1,"operation":"ping"}'


class EngineTests(unittest.TestCase):
    def test_ping(self):
        self.assertTrue(dispatch(PING)["ok"])
        self.assertEqual(dispatch(PING)["operations"], ["ping", "render_letter", "aggregate"])

    def test_reject_invalid_requests(self):
        for raw in (b'', b'[]', b'null', b'\xff', b'{"protocol":true,"operation":"ping"}',
                    b'{"protocol":2,"operation":"ping"}',
                    b'{"protocol":1,"operation":"exec"}',
                    b'{"protocol":1,"operation":"ping","path":"C:/secret"}',
                    b'{"protocol":1,"protocol":1,"operation":"ping"}',
                    b' ' * (MAX_REQUEST+1), b'[' * 2000 + b']' * 2000):
            with self.subTest(raw=raw[:90]):
                self.assertEqual(dispatch(raw), {"protocol":1,"ok":False,"error":"ENGINE_REQUEST_INVALID"})

    def test_process_protocol(self):
        result = subprocess.run([sys.executable, str(ENGINE)], input=PING, capture_output=True, timeout=5)
        self.assertEqual(result.returncode, 0)
        self.assertEqual(result.stderr, b"")
        self.assertTrue(json.loads(result.stdout)["ok"])

    def test_process_rejection(self):
        result = subprocess.run([sys.executable, str(ENGINE)], input=b'{}', capture_output=True, timeout=5)
        self.assertEqual(result.returncode, 2)
        self.assertFalse(json.loads(result.stdout)["ok"])
        self.assertEqual(result.stderr, b"")

    def test_render_actual_pdf_docx_and_pages(self):
        from docx import Document
        import pypdfium2 as pdfium
        from PIL import Image
        fixture = ["PROJET NON SIGNÉ", "Lettre de mission", "Élodie Nŋa & fils <test>",
                   ("Conditions et modalités de la mission. " * 110), "Signature à compléter."]
        request = {"protocol":1,"operation":"render_letter","paragraphs":fixture,
                   "cabinet":{"name":"Cabinet fictif","address":"Douala","registration":"TEST"}}
        result = subprocess.run([sys.executable,str(ENGINE)],input=json.dumps(request).encode(),
                                capture_output=True, timeout=30)
        self.assertEqual(result.returncode,0,result.stderr)
        data = json.loads(result.stdout)["result"]
        pdf = base64.b64decode(data["pdf"])
        self.assertEqual(hashlib.sha256(pdf).hexdigest(),data["pdfSha256"])
        doc = pdfium.PdfDocument(pdf)
        try:
            self.assertGreater(len(doc),1)
            self.assertEqual(len(doc),len(data["pages"]))
            for i,encoded in enumerate(data["pages"]):
                page = doc[i]
                bitmap = page.render(scale=1.5)
                with Image.open(io.BytesIO(base64.b64decode(encoded))) as png:
                    self.assertEqual(png.tobytes(),bitmap.to_pil().tobytes())
                bitmap.close()
                page.close()
            page=doc[0]; text=page.get_textpage()
            self.assertIn("Élodie Nŋa & fils <test>",text.get_text_range())
            text.close();page.close()
        finally:
            doc.close()
        word = Document(io.BytesIO(base64.b64decode(data["docx"])))
        self.assertIn(fixture[2],[p.text for p in word.paragraphs])
        self.assertIn(fixture[3],[p.text for p in word.paragraphs])
        self.assertAlmostEqual(word.sections[0].page_width.mm,210,places=1)
        request["paragraphs"][2] = "Forbidden\u202e"
        self.assertFalse(dispatch(json.dumps(request).encode())["ok"])
        request["paragraphs"][2] = "x"*33000
        self.assertFalse(dispatch(json.dumps(request).encode())["ok"])

    @unittest.skipUnless(importlib.util.find_spec("polars"), "Polars not installed locally")
    def test_polars_exact_int128_and_scope(self):
        request={"protocol":1,"operation":"aggregate","rows":[
            ["001","9223372036854775807","0"],["001","9223372036854775807","1"],
            ["2","0","3"]]}
        data=dispatch(json.dumps(request).encode())
        self.assertTrue(data["ok"],data)
        self.assertEqual(data["result"],{"rows":3,"accounts":[
            ["001",2,"18446744073709551614","1"],["2",1,"0","3"]]})
        for bad in ([], [["01","1.1","0"]], [["01","-1","0"]], [["01","9223372036854775808","0"]]):
            request["rows"]=bad
            self.assertFalse(dispatch(json.dumps(request).encode())["ok"])

    def test_arguments_refused(self):
        result = subprocess.run([sys.executable, str(ENGINE), "unexpected"], input=PING, capture_output=True, timeout=5)
        self.assertEqual(result.returncode, 2)
        self.assertEqual(result.stdout, b"")


if __name__ == "__main__":
    unittest.main()
