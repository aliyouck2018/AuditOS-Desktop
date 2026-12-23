import unittest
from python.analytics.polars_checks import benchmark

class TestPolarsChecks(unittest.TestCase):
    def test_exact_totals_and_duplicate_groups(self):
        self.assertEqual(benchmark(10)["debit"],str(5*9007199254740993))
        self.assertEqual(benchmark(2)["duplicate_groups"],0)
