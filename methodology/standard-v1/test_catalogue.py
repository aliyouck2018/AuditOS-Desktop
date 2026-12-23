import copy, unittest
from build import build,validate
class CatalogueTests(unittest.TestCase):
    def setUp(self): self.data=build()
    def test_valid(self):
        self.assertEqual(validate(self.data)["status"],"PASS")
    def test_orphan(self):
        self.data["controls"][0]["risk_ids"]=["STD-R-NOTFOUND-001"]
        with self.assertRaises(AssertionError): validate(self.data)
    def test_duplicate(self):
        self.data["risks"][0]["id"]=self.data["risks"][1]["id"]
        with self.assertRaises(AssertionError): validate(self.data)
    def test_invalid_assertion(self):
        self.data["risks"][0]["assertion_ids"]=["B_EXI"]
        with self.assertRaises(AssertionError): validate(self.data)
    def test_false_claim_engine(self):
        next(v for v in self.data["tests"] if v["status"]=="design_only")["engine_rule"]="fake"
        with self.assertRaises(AssertionError): validate(self.data)
    def test_missing_control(self):
        self.data["controls"][0]["risk_ids"]=[]
        with self.assertRaises(AssertionError): validate(self.data)
if __name__=="__main__": unittest.main(verbosity=2)
