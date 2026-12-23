import hashlib
import io
import unittest
from python.analytics.import_engine import analyze_csv,CsvFormat,Mapping,ImportFailure

DATA = '\ufeffCabinet fictif\r\nExercice 2026\r\nCompte;Date;Libellé;Débit;Crédit\r\n00101;01/01/2026;"Vente; local";1234,50;\r\n701;01/01/2026;"Vente\nclient";;1234,50\r\n'.encode()
FMT=CsvFormat(header_row=3)
MAP=Mapping(0,1,3,4,2,scale=2)

class TestImport(unittest.TestCase):
    def test_header_preview_and_original_hash(self):
        source=io.BytesIO(DATA)
        p=analyze_csv(source,FMT)
        self.assertEqual(p["headers"],["Compte","Date","Libellé","Débit","Crédit"])
        self.assertEqual(p["source_sha256"],hashlib.sha256(DATA).hexdigest())
        self.assertEqual(p["preview"][1]["physical_end_line"],6)
        self.assertEqual(source.getvalue(),DATA)
    def test_exact_mapping_and_no_balance_claim(self):
        p=analyze_csv(io.BytesIO(DATA),FMT,MAP,period=("2026-01-01","2026-12-31"))
        self.assertEqual((p["debit_minor"],p["credit_minor"],p["difference_minor"]),(123450,123450,0))
        self.assertEqual(p["preview"][0]["account"],"00101")
        self.assertEqual(p["status"],"validated_unreconciled")
    def test_invalid_no_silent_drop(self):
        bad=DATA+b'601;31/02/2026;date;1;\n601;01/02/2026;double;1;1\n601;01/02/2026;precision;1,001;\n601;01/01/2025;periode;1;\n601;01/02/2026;montant;-1;\n601;01/02/2026;largeur\n'
        p=analyze_csv(io.BytesIO(bad),FMT,MAP,period=("2026-01-01","2026-12-31"))
        self.assertEqual(p["status"],"blocked")
        self.assertEqual((p["records"],p["valid_records"],p["invalid_records"]),(8,2,6))
        self.assertEqual(set(p["issue_counts"]),{"DATE_INVALID","DOUBLE_SENSE","AMOUNT_PRECISION","OUTSIDE_PERIOD","AMOUNT_INVALID","ROW_WIDTH"})
    def test_unbalanced_blocked(self):
        p=analyze_csv(io.BytesIO(b'Compte;Date;D;C\n001;01/01/2026;1;\n'),CsvFormat(),Mapping(0,1,2,3))
        self.assertEqual(p["status"],"blocked")
    def test_duplicate_mapping_and_invalid_source(self):
        with self.assertRaisesRegex(ImportFailure,"MAPPING_INVALID"):
            analyze_csv(io.BytesIO(DATA),FMT,Mapping(0,0,3,4))
        with self.assertRaisesRegex(ImportFailure,"CSV_INVALID"):
            analyze_csv(io.BytesIO(b'A;B\n"bad'),CsvFormat())
        with self.assertRaisesRegex(ImportFailure,"CSV_INVALID"):
            analyze_csv(io.BytesIO(b'A;B\n\xff;2'),CsvFormat())
    def test_cp1252_and_currency_precision(self):
        data="Compte;Date;Débit;Crédit\n001;01/01/2026;10;\n701;01/01/2026;;10".encode("cp1252")
        p=analyze_csv(io.BytesIO(data),CsvFormat(encoding="cp1252"),Mapping(0,1,2,3))
        self.assertEqual(p["debit_minor"],10)
        self.assertEqual(p["status"],"validated_unreconciled")
    def test_cancel(self):
        with self.assertRaisesRegex(ImportFailure,"CANCELLED"):
            analyze_csv(io.BytesIO(DATA),FMT,MAP,cancelled=lambda:True)
    def test_bounded_preview_and_issues(self):
        row=b'001;01/01/2026;0;0\n'
        p=analyze_csv(io.BytesIO(b'A;B;C;D\n'+row*101),CsvFormat(),Mapping(0,1,2,3))
        self.assertEqual((p["invalid_records"],len(p["issues"]),p["issues_truncated"]),(101,100,True))

if __name__=="__main__":
    unittest.main()
