"""Synthetic coverage records with independent hit and comparison outcomes."""
from io import StringIO
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gcov_report import combine, counted, parse, replayed, show_regions
from test_support import workspace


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

    def test_a_case_counts_by_its_own_comparison(self):
        matched, different = dict(case=1), dict(case=2, error='Line 3 field 1')
        self.assertTrue(counted(dict(passed=True, failed=[]), matched))
        self.assertTrue(counted(dict(passed=False, failed=[2]), matched))
        self.assertFalse(counted(dict(passed=False, failed=[2]), different))
        # No case failed here, so a check of the whole batch did.
        self.assertFalse(counted(dict(passed=False, failed=[]), matched))

    def test_only_compared_cases_are_replayed_and_the_others_are_listed(self):
        matched, different = dict(case=1), dict(case=2, error='Line 3 field 1')
        whole = ('first', 'a', dict(passed=True, failed=[]), [matched])
        partial = ('second', 'b', dict(passed=False, failed=[2]), [matched, different])
        rejected = ('third', 'c', dict(passed=False, failed=[]), [matched])
        requests, skipped = replayed([whole, partial, rejected])
        self.assertEqual(requests, [('1-1', ('first', 'a', matched)), ('2-1', ('second', 'b', matched))])
        self.assertEqual(skipped, ['2-2', '3-1'])
        with self.assertRaisesRegex(ValueError, 'No compared case'):
            replayed([rejected])

    def test_gcov_also_reports_the_functions_of_openmp_regions(self):
        # A function record holds the padded name, the mark of artificial functions and the source file.
        def notes(marks, end):
            names = b'add._omp_fn.0', b'main', b'add._omp_fn.12'
            return b''.join(name + end + bytes((mark, 0, 0, 0)) + b'\4\0\0\0a.c\0' for name, mark in zip(names, marks))

        note = workspace(self) / 'a.gcno'
        for end in (b'\0' * n for n in range(1, 5)):
            for marks in ((1, 1, 1), (0, 1, 0)):
                note.write_bytes(notes(marks, end))
                show_regions(note)
                self.assertEqual(note.read_bytes(), notes((0, 1, 0), end))
        note.write_bytes(notes((2, 0, 1), b'\0'))
        with self.assertRaisesRegex(ValueError, 'Unexpected record of an OpenMP region in a.gcno'):
            show_regions(note)


if __name__ == '__main__':
    unittest.main()
