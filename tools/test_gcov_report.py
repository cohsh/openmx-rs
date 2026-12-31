"""Synthetic coverage records with independent hit and comparison outcomes."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import redirect_stdout
from io import StringIO
import json
from pathlib import Path
import sys
from types import SimpleNamespace
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gcov_report
from gcov_report import combine, counted, parse, remaining, replayed, show_regions
from test_support import joined_counters, workspace


TRACE = """function select_grid called 2 returned 100% blocks executed 75%
        2:    1:int select_grid(int n) {
       2*:    2:    if (n) return n;
branch  0 taken 2 (fallthrough)
branch  1 taken 0
    #####:    3:    return 1;
        -:    4:}
"""


# Two units include one template. The end of its file is a function of its own.
TEMPLATE = """        3:    1:subroutine copy_&
        3:    2:    b = a
        -:    3:end subroutine
------------------
__single_MOD_copy_single:
function __single_MOD_copy_single called 0 returned 0% blocks executed 0%
    #####:    1:subroutine copy_&
    #####:    2:    b = a
branch  0 never executed
------------------
__double_MOD_copy_double:
function __double_MOD_copy_double called 3 returned 100% blocks executed 100%
        3:    1:subroutine copy_&
        3:    2:    b = a
branch  0 taken 3
------------------
function __double_MOD_last called 3 returned 100% blocks executed 100%
        3:    4:subroutine last
"""


class Coverage(unittest.TestCase):
    def test_line_counts_do_not_imply_all_branch_outcomes(self):
        required, reached = parse(StringIO(TRACE))
        self.assertEqual(required - reached, {('branch', 2, 1), ('line', 3)})
        self.assertEqual(reached, {('function', 'select_grid'), ('line', 1), ('line', 2), ('branch', 2, 0)})
        for bad in ('', TRACE + TRACE, TRACE.replace('taken 2', 'taken 100%'), 'branch 1 never executed\n'):
            with self.assertRaises(ValueError):
                parse(StringIO(bad))

    def test_every_function_that_includes_a_template_counts(self):
        required, reached = parse(StringIO(TEMPLATE))
        single, double = '__single_MOD_copy_single', '__double_MOD_copy_double'
        self.assertEqual(required - reached, {
            ('function', single), ('line', 1, single), ('line', 2, single), ('branch', 2, 0, single)})
        self.assertEqual(reached, {('function', double), ('line', 1, double), ('line', 2, double), ('branch', 2, 0, double),
                                   ('function', '__double_MOD_last'), ('line', 4)})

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

    def test_the_counters_of_all_runs_are_added_before_gcov_reads_them(self):
        root = workspace(self)
        joined_counters(self, gcov_report)
        counters = gcov_report.Counters(root / 'sums')

        def run(name, files=1):
            folder = root / name / 'home/tree'
            folder.mkdir(parents=True)
            for n in range(files):
                (folder / f'{n}.gcda').write_text(f'{name}\n')
            return root / name

        with ThreadPoolExecutor(4) as pool:
            list(pool.map(counters.add, [run(f'run{n}') for n in range(9)]))
        counters.add(run('refused'), matched=False)
        counters.add(run('killed', 0), matched=False)
        with self.assertRaisesRegex(ValueError, 'No counters'):
            counters.add(run('silent', 0))
        self.assertEqual(counters.total(False), root / 'refused')
        total = counters.total()
        self.assertEqual(sorted((total / '0.gcda').read_text().split()), [f'run{n}' for n in range(9)])
        self.assertEqual([path for path in (root / 'sums').iterdir()], [total])
        self.assertFalse(any((root / f'run{n}').exists() for n in range(9)))
        self.assertIsNone(counters.total())

    def test_only_the_first_failed_case_carries_the_lines_of_all_failed_runs(self):
        root = workspace(self)
        required, hits = parse(StringIO(TRACE))
        static = {'a.c': (required, set())}
        found = dict(matched=hits, failed=required)
        counters = SimpleNamespace(folder=root, total=lambda matched=True: found.get('matched' if matched else 'failed'))
        with patch.object(gcov_report, 'reports', side_effect=lambda source, folder, total, objects: {
                'a.c': (required, total)}):
            gcov_report.write_units(root, 'source', static, counters, [3, 5], 'units')
            unit = json.loads((root / 'coverage.json').read_text())['a.c']
            self.assertEqual((unit['failed'], unit['line']), ([3, 5], dict(total=3, hit=2)))
            self.assertEqual(sorted(map(tuple, unit['failed_only'])), sorted(required - hits))
            del found['matched']
            gcov_report.write_units(root, 'source', static, counters, [3], 'units')
        self.assertEqual(json.loads((root / 'coverage.json').read_text())['a.c']['line'], dict(total=3, hit=0))

    def test_units_are_ranked_by_the_lines_that_no_record_reached(self):
        root = workspace(self)
        lines = {('line', n) for n in range(1, 8)} | {('line', 7, 'copy')}
        reached = dict(first={'a.c': {('line', 1)}, 'b.c': lines, 'c.c': set(), 'd.c': set()},
                       second={'a.c': {('line', 2), ('line', 6)}, 'b.c': set(), 'c.c': lines - {('line', 3)}})
        paths = []
        for name, hits in reached.items():
            static = {unit: (lines, set()) for unit in hits}
            paths.append(root / f'{name}.json')
            paths[-1].write_text(json.dumps(combine(static, [('case', True, {unit: (lines, hits[unit]) for unit in hits})])))
        rows = ['upstream_file\tupstream_lines\tupstream_sha256\tport_status']
        for name, size, status in (('a.c', 30, 'ported_unverified'), ('b.c', 20, 'partially_ported'),
                                   ('c.c', 10, 'ported_unverified'), ('d.c', 5, 'differential_verified')):
            rows.append(f'{name}\t{size}\t{"0" * 64}\t{status}')
        (root / 'SOURCES.tsv').write_text('\n'.join(rows) + '\n')
        with patch.object(gcov_report.reg, 'PACKAGE', root), redirect_stdout(StringIO()) as shown:
            remaining(paths)
        self.assertEqual([line.split(maxsplit=4) for line in shown.getvalue().splitlines()], [
            ['0', '20', '20', 'b.c'], ['1', '10', '30', 'c.c', '3'], ['4', '30', '60', 'a.c', '3-5, 7']])
        text = b'\n'.join(b'text %d' % n for n in range(1, 8))
        with patch.object(gcov_report.reg, 'upstream_bytes', return_value=text), \
                patch.object(gcov_report.reg, 'reference'), redirect_stdout(StringIO()) as shown:
            remaining(paths, ['a.c'])
        self.assertEqual(shown.getvalue(), 'a.c: 4 lines\n     3 text 3\n     4 text 4\n     5 text 5\n     7 text 7\n')
        other = {'a.c': (lines | {('line', 9)}, set())}
        paths[1].write_text(json.dumps(combine(other, [('case', True, other)])))
        with self.assertRaisesRegex(ValueError, 'different items of a.c'):
            remaining(paths)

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
