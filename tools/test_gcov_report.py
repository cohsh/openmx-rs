"""Synthetic coverage records with independent hit and comparison outcomes."""
from io import StringIO
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gcov_report import combine, parse


TRACE = """function select_grid called 2 returned 100% blocks executed 75%
        2:    1:int select_grid(int n) {
       2*:    2:    if (n) return n;
branch  0 taken 2 (fallthrough)
branch  1 taken 0
    #####:    3:    return 1;
        -:    4:}
"""


class Coverage(unittest.TestCase):
    def test_line_counts_do_not_imply_all_branch_outcomes(self):
        required, reached = parse(StringIO(TRACE))
        self.assertEqual(required - reached, {('branch', 2, 1), ('line', 3)})
        self.assertEqual(reached, {('function', 'select_grid'), ('line', 1), ('line', 2), ('branch', 2, 0)})
        for bad in ('', TRACE + TRACE, TRACE.replace('taken 2', 'taken 100%'), 'branch 1 never executed\n'):
            with self.assertRaises(ValueError):
                parse(StringIO(bad))

    def test_failed_runs_cannot_complete_the_static_inventory(self):
        required, hits = parse(StringIO(TRACE))
        static = {'a.c': (required, set())}
        passed = ('a', True, {'a.c': (required, hits)})
        second = {'a.c': (required, required - hits)}
        row = combine(static, [passed, ('b', False, second)])['a.c']
        self.assertFalse(row['complete'])
        self.assertEqual(row['failed_only'], sorted(required - hits))
        self.assertEqual(row['function'], dict(total=1, hit=1))
        self.assertTrue(combine(static, [passed, ('b', True, second)])['a.c']['complete'])
        self.assertFalse(combine(static, [('a', False, None)])['a.c']['complete'])
        for bad in (None, {}, {'a.c': (hits, hits)}):
            with self.assertRaises(ValueError):
                combine(static, [('mismatch', True, bad)])


if __name__ == '__main__':
    unittest.main()
