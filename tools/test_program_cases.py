"""Exercise the comparison of stand-alone programs with scripts in place of the compiled programs."""
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_support import counted_runs, joined_counters, reference_tree, workspace
from test_unit_cases import driver
import program_cases as cases
from program_cases import Case, Program
import regression

ENTRY = 'cat table.dat -; echo "$@"; echo sum >table.out; echo "Elapsed 1.$$ s"\n'
PROGRAMS = {
    'first': Program('source-a', ('first', 'reader'), 'first_cases', 'Port_first', rb'Elapsed ([0-9.]+) s'),
    'second': Program('source-a', ('second', 'reader')),
}
CASES = [
    Case('first', 'equal', {'table.dat': b'1 2\n'}, ('table.dat',), b'2\n', products=('table.out',)),
    Case('first', 'entry', {'table.dat': b'1 2\n'}, products=('table.out',), entry=True),
    Case('first', 'unexpected-file', {'table.dat': b'1 2\n'}),
    Case('first', 'different', {'table.dat': b'rust\n'}, products=('table.out',)),
    Case('first', 'refused', {}, status=1),
]


class ProgramCases(unittest.TestCase):
    def setUp(self):
        self.root = workspace(self)

    def test_a_program_without_input_has_one_case_and_one_per_private_function(self):
        self.assertEqual(list(cases.cases(['find_Emin', 'chi_symmetry'])),
                         [Case('find_Emin', 'default', {}), Case('find_Emin', 'rnd', {}, ('rnd',), entry=True),
                          Case('chi_symmetry', 'default', {})])

    def test_a_private_function_has_the_name_of_the_rust_test_entry(self):
        names = ['find_Emin', 'jx']
        with patch.object(regression, 'execute') as execute, patch.object(regression, 'expose_private') as expose, \
                patch.object(cases, 'entry_flags', return_value=[]):
            drivers = cases.compile_drivers(names, ['cc'], Path('source'), self.root, {})
            cases.build_original(names, ['cc'], [], Path('source'), self.root / 'upstream', drivers, {}, 1)
        first, second = (call.args[0] for call in execute.call_args_list[:2])
        self.assertIn('-DPORT_UNIT_find_Emin', first)
        self.assertIn('-DPort_standalone_tools_helpers=__wrap_main', first)
        self.assertFalse([word for word in second if str(word).startswith('-D')])
        expose.assert_called_once_with(Path('source'), 'find_Emin', dict(rnd='port_test_find_Emin_rnd'), ['cc'], {})
        access = regression.PACKAGE / 'runtime/standalone_tools/find_Emin/port_test_probe.rs'
        self.assertIn('fn port_test_find_Emin_rnd(', access.read_text())

    def test_cases_name_known_programs_and_what_the_original_writes(self):
        with patch.object(cases, 'PROGRAMS', PROGRAMS):
            cases.check_cases([CASES[0], CASES[4]], ['first'])
            for wrong in ([CASES[0]] * 2, [], [CASES[0], Case('second', 'default', {})], [CASES[2]],
                          [CASES[0]._replace(products=('table.dat',))]):
                with self.assertRaises(ValueError):
                    cases.check_cases(wrong, ['first'])
            with self.assertRaisesRegex(ValueError, 'no test entry'):
                cases.check_cases([Case('second', 'default', {}, entry=True)], ['second'])

    def test_the_entry_requests_the_functions_that_the_objects_provide(self):
        def nm(command, **_):
            return ('printf U\nATM_Dos U\nOrderE U\n' if '-u' in command else
                    'DosMain.o:\nATM_Dos T 0 10\nmain T 10 10\n\nTetrahedron_Blochl.o:\nOrderE T 0 10\n')

        with patch.object(cases.subprocess, 'check_output', side_effect=nm):
            self.assertEqual(cases.entry_flags(Path('entry.o'), ['DosMain.o', 'Tetrahedron_Blochl.o']),
                             ['entry.o', '-Wl,--wrap=main', '-Wl,--undefined=ATM_Dos', '-Wl,--undefined=OrderE'])

    def test_only_the_digits_of_a_time_are_masked(self):
        path = self.root / 'stdout.txt'
        path.write_bytes(b'x 1.5\nElapsed 1.5 s\nElapsed 1.5 h\n')
        cases.mask_times(path, PROGRAMS['first'].times)
        self.assertEqual(path.read_bytes(), b'x 1.5\nElapsed <time> s\nElapsed 1.5 h\n')

    def compared(self, coverage=False):
        """Run the whole comparison with scripts: the candidate differs in the case whose table says so."""
        _, output = reference_tree(self, self.root)
        script = 'test -e table.dat || exit 1\n' + ENTRY
        changed = script + 'if grep -q rust table.dat; then echo changed; fi\n'
        note = 'echo "${0##*/} $*" >"$GCOV_PREFIX/0.gcda"\n'
        joined_counters(self, cases.gcov_report)

        def original(names, compiler, libs, source, folder, *_):
            self.assertEqual('--coverage' in compiler, coverage)
            return {key: driver(folder, '-'.join(map(str, key)), note*coverage + script)
                    for key in (('first', False), ('first', True))}

        def rust(names, source, folder, *_):
            return {key: driver(folder, '-'.join(map(str, key)), changed) for key in (('first', False), ('first', True))}

        entry = self.root / 'Port_first.o'
        entry.write_bytes(b'')
        with patch.object(cases, 'PROGRAMS', PROGRAMS), patch.object(regression, 'require_step'), \
                patch.object(regression, 'verify_sources'), \
                patch.object(cases, 'import_module', return_value=type('Module', (), dict(cases=lambda: CASES))), \
                patch.object(cases, 'compile_drivers', return_value=dict(first=entry)), \
                patch.object(cases, 'build_original', side_effect=original), \
                patch.object(cases, 'build_rust', side_effect=rust), \
                patch.object(cases.gcov_report, 'reports', return_value='static'), \
                patch.object(cases.gcov_report, 'write_units') as units:
            with patch.object(cases, 'check_cases'), self.assertRaisesRegex(ValueError, 'Failed cases'):
                cases.programs(output, 'cc -O0', '-lm', ['first'], workers=2, coverage=coverage)
        rows = [json.loads(line) for line in (output / 'results.jsonl').read_text().splitlines()]
        return output, {row['label']: row for row in rows}, units

    def test_status_streams_and_files_must_agree_and_the_original_must_end_as_stated(self):
        output, rows, units = self.compared()
        errors = {label: row['error'] for label, row in rows.items() if 'error' in row}
        self.assertEqual(sorted(errors), ['different', 'unexpected-file'])
        self.assertIn('Different exit status, streams or written files', errors['different'])
        self.assertIn("exit status 0 and files ['table.out']", errors['unexpected-file'])
        self.assertEqual(rows['refused']['observation']['status'], 1)
        stream = (output / str(rows['equal']['case']) / 'rust/stdout.txt').read_bytes()
        self.assertEqual(stream, b'1 2\n2\ntable.dat\nElapsed <time> s\n')
        self.assertEqual(json.loads((output / 'configuration.json').read_text())['threads'], 1)
        units.assert_not_called()

    def test_only_matched_cases_are_counted(self):
        output, rows, units = self.compared(coverage=True)
        self.assertEqual([label for label, row in rows.items() if 'error' not in row], ['equal', 'entry', 'refused'])
        self.assertEqual(counted_runs(units.call_args.args[3]), ['first-False ', 'first-False table.dat', 'first-True '])


if __name__ == '__main__':
    unittest.main()
