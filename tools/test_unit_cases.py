"""Exercise the function-level case comparison with synthetic drivers and mocked compilers."""
import json
import os
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_support import counted_runs, joined_counters, reference_tree, workspace
import regression
import unit_cases as cases


def driver(folder, name, body):
    """A stand-in for a linked driver: a script that receives the case, the directory and its arguments."""
    folder.mkdir(mode=0o700, exist_ok=True)
    path = folder / name
    path.write_text('#!/bin/sh\n' + body)
    path.chmod(0o700)
    return path


class UnitCases(unittest.TestCase):
    def setUp(self):
        self.root = workspace(self)

    def test_every_case_is_listed_once(self):
        self.assertEqual(len(set(cases.CASES)), len(cases.CASES))
        self.assertTrue(all(case and all(type(word) is str for word in case) for case in cases.CASES))

    def test_spinor_case_links_the_same_alternative_as_the_whole_program_probe(self):
        import variant_probes

        self.assertIn(('cluster-spinor',), cases.CASES)
        self.assertTrue({'MPI_Barrier', 'MPI_Isend', 'MPI_Recv'} <= set(cases.WRAPPED))
        unit = 'Hamiltonian_NC_Hs2'
        self.assertIn(unit, variant_probes.NAMES)
        exports = variant_probes.exported(unit)
        self.assertEqual(set(exports), {unit})
        with patch.object(regression, 'make_upstream'), patch.object(regression, 'execute') as compile_unit, \
                patch.object(regression, 'rename_functions') as rename, patch.object(regression, 'expose_entries'):
            cases.build_original(self.root, self.root / 'program', 'cc', 'fc', '-lm', {})
        commands = [call.args[0] for call in compile_unit.call_args_list if call.args[0][-1] == unit + '.c']
        self.assertEqual(len(commands), 1)
        self.assertIn('-c', commands[0])
        rename.assert_any_call(self.root, unit, exports, {})

    def test_both_links_wrap_the_same_calls(self):
        with patch.object(regression, 'execute') as run:
            cases.link(['cc'], ['driver.o', 'group.o'], ['original.o'], ['-lm'], self.root / 'upstream', {})
            cases.link(['cc'], ['driver.o', 'group.o'], ['library.a'], ['-lm'], self.root / 'rust', {},
                       *cases.RUST_ONLY)
        original, rust = (call.args[0] for call in run.call_args_list)
        for name in cases.WRAPPED:
            self.assertIn('-Wl,--wrap=' + name, original)
            self.assertIn('-Wl,--wrap=' + name, rust)
        self.assertEqual(original[:3], rust[:3])
        self.assertNotIn(cases.RUST_ONLY[0], original)
        self.assertIn(cases.RUST_ONLY[0], rust)

    def test_original_objects_leave_out_main(self):
        for name in ('openmx.o', 'Force.o', 'elpa1.o', 'notes.gcno'):
            (self.root / name).write_bytes(b'')
        self.assertEqual([path.name for path in cases.original_objects(self.root)], ['Force.o', 'elpa1.o'])
        with self.assertRaisesRegex(ValueError, 'No original objects'):
            cases.original_objects(self.root / 'absent')

    def test_an_observation_holds_the_status_both_streams_and_every_written_file(self):
        body = 'echo "$1 $2 $3"; echo note >&2; echo data >written.txt; mkdir sub; echo more >sub/second.txt; exit 0\n'
        probe = driver(self.root / 'bin', 'probe', body)
        command = cases.command(probe, ('lu', '7'))
        first = cases.observe(command, self.root / 'first', dict(os.environ))
        self.assertEqual(first['status'], 0)
        self.assertEqual(sorted(first['files']),
                         ['files/sub/second.txt', 'files/written.txt', 'stderr.txt', 'stdout.txt'])
        self.assertEqual((self.root / 'first/stdout.txt').read_bytes(), b'lu . 7\n')
        other = driver(self.root / 'bin', 'other', body.replace('more', 'less'))
        second = cases.observe([other, *command[1:]], self.root / 'second', dict(os.environ))
        self.assertNotEqual(first, second)
        self.assertEqual(first['files']['stdout.txt'], second['files']['stdout.txt'])
        self.assertEqual(json.loads(json.dumps(first)), first)

    def test_an_observation_holds_the_kind_and_the_mode_of_every_other_entry(self):
        probe = driver(self.root / 'bin', 'probe', 'umask 077; mkdir sub; ln -s away link; mkfifo pipe; echo >run; chmod 700 run\n')
        found = cases.observe([probe], self.root / 'run', dict(os.environ), links={'data': self.root})
        self.assertEqual(found['others'], {
            'files/link': 'link to away', 'files/pipe': 'prw-------', 'files/run': '-rwx------', 'files/sub': 'drwx------'})
        self.assertEqual(sorted(found['files']), ['files/run', 'stderr.txt', 'stdout.txt'])
        closed = driver(self.root / 'bin', 'closed', 'mkdir sub; chmod 000 sub\n')
        with self.assertRaises(PermissionError):
            cases.observe([closed], self.root / 'refused', dict(os.environ))
        (self.root / 'refused/files/sub').chmod(0o700)

    def test_an_observed_program_reads_its_files_and_answers(self):
        probe = driver(self.root / 'bin', 'probe', 'cat table.dat -; echo >>table.dat\n')
        found = cases.observe([probe], self.root / 'run', dict(os.environ), {'table.dat': b'1 2\n'}, b'3\n')
        self.assertEqual((self.root / 'run/stdout.txt').read_bytes(), b'1 2\n3\n')
        self.assertEqual(sorted(found['files']), ['files/table.dat', 'stderr.txt', 'stdout.txt'])
        self.assertEqual(found['files']['files/table.dat'], regression.sha(b'1 2\n\n'))

    def test_a_complete_stream_ends_with_the_end_of_its_own_case(self):
        def complete(stream, case=('lu',), status=0):
            (self.root / 'stdout.txt').write_bytes(stream)
            return cases.complete(self.root, dict(status=status), case)

        self.assertTrue(complete(b'values\ndone lu\n'))
        self.assertTrue(complete(b'\nexit 0, MPI finalized\n', ('asbessel-unsupported',)))
        self.assertTrue(complete(b'\nMPI_Abort(MPI_COMM_WORLD) -3, MPI not finalized\n', ('elpa1-stop', '0', '3', '1')))
        self.assertTrue(complete(b'zero_cfrac2 n=1 exit\n zp[2] (0x1p+0,0x0p+0)\n Rp[2] (0x1p+0,0x0p+0)\n',
                                 ('zero-cfrac2', '1')))
        self.assertFalse(complete(b'values\ndone relu\n'))
        self.assertFalse(complete(b'values\ndone lu\n', status=9))
        self.assertFalse(complete(b'values\ndone lu'))
        self.assertFalse(complete(b'values\n'))
        self.assertFalse(complete(b''))

    def compared(self, coverage=False):
        """Run the whole comparison with stand-in drivers: the candidate differs in one case, another one is cut."""
        joined_counters(self, cases.gcov_report)
        tree, output = reference_tree(self, self.root)
        end = 'case "$1" in asbessel-unsupported) echo; echo "exit 0, MPI finalized";; smoothing) ;; *) echo "done $1";; esac\n'
        made = []
        count = 'echo "$1" >"$GCOV_PREFIX/$GCOV_PREFIX_STRIP.gcda"\n' * coverage
        scripts = dict(upstream='echo "$@"; echo kept >kept.txt\n' + count + end,
                       rust='echo "$@"; echo kept >kept.txt; test "$1" = angular && echo extra\n' + end)

        def make(source, program, *compilers_and_libs):
            for name in ('openmx.o', 'Force.o'):
                (source / name).write_bytes(b'')
            self.assertEqual(['--coverage' in word for word in compilers_and_libs[:2]], [coverage]*2)
            made.append(source)

        def link(compiler, entry, objects, libs, folder, env, *extra):
            self.assertEqual('-Wl,--defsym=entry=symbol' in extra, folder.name == 'rust')
            self.assertEqual('--coverage' in libs, coverage and folder.name == 'upstream')
            return driver(folder, 'probe', scripts[folder.name])

        class Library:
            def __enter__(self):
                return tree / 'library.a'

            def __exit__(self, *error):
                return False

        with patch.object(regression, 'require_step'), patch.object(regression, 'verify_sources'), \
                patch.object(regression, 'execute') as execute, patch.object(regression, 'expose_private') as expose, \
                patch.object(regression, 'source_library', return_value=Library()) as library, \
                patch.object(regression, 'private_entries', return_value=['-Wl,--defsym=entry=symbol']), \
                patch.object(regression, 'make_upstream', side_effect=make), patch.object(cases, 'link', side_effect=link), \
                patch.object(cases.gcov_report, 'reports', return_value='static') as static, \
                patch.object(cases.gcov_report, 'write_units') as units:
            with self.assertRaisesRegex(ValueError, 'Failed cases'):
                cases.unit_cases(output, 'cc -O0', 'fc', '-lm', workers=4, coverage=coverage)
        # The built tree also compiles the units outside the makefile target.
        unbuilt = [call.kwargs['cwd'] for call in execute.call_args_list if call.args[0][-1] == 'Set_Initial_DM.c']
        self.assertEqual(unbuilt, made)
        self.assertEqual(made, [output / 'source'])
        # The private functions keep external names in it, and the Rust library keeps all its functions.
        self.assertCountEqual([call.args[:2] for call in expose.call_args_list],
                              [(made[0], unit) for unit in cases.PRIVATE])
        for call in expose.call_args_list:
            self.assertEqual(call.args[2], {name: regression.export_name(call.args[1], name)
                                            for name in cases.PRIVATE[call.args[1]]})
        self.assertIn(regression.ALL_FUNCTIONS, library.call_args.args)
        self.assertIn('source-variants', library.call_args.args[3].split(','))
        self.assertIn('port-test-probes', library.call_args.args[3].split(','))
        rows = [json.loads(line) for line in (output / 'results.jsonl').read_text().splitlines()]
        return output, rows, static, units

    def test_each_case_needs_a_complete_original_stream_and_an_equal_candidate(self):
        output, rows, static, units = self.compared()
        self.assertEqual([row['arguments'] for row in rows], [list(case) for case in cases.CASES])
        errors = {row['arguments'][0]: row['error'] for row in rows if 'error' in row}
        self.assertEqual(sorted(errors), ['angular', 'smoothing'])
        self.assertIn('Different exit status, streams or written files', errors['angular'])
        self.assertIn('Incomplete original run', errors['smoothing'])
        passed = next(row for row in rows if row['arguments'] == ['zero-cfrac2', '3', 'fail'])
        self.assertEqual(passed['observation']['status'], 0)
        self.assertIn('files/kept.txt', passed['observation']['files'])
        self.assertEqual(json.loads((output / 'configuration.json').read_text())['ranks'], 1)
        static.assert_not_called()
        units.assert_not_called()

    def test_only_matched_cases_are_counted(self):
        output, rows, static, units = self.compared(coverage=True)
        self.assertEqual({row['arguments'][0] for row in rows if 'error' in row}, {'angular', 'smoothing'})
        static.assert_called_once()
        folder, source, inventory, counters, failed, noun = units.call_args.args
        self.assertEqual((folder, source, inventory, failed, noun), (output, output / 'source', 'static', (), 'units'))
        self.assertEqual(counted_runs(counters), sorted(row['arguments'][0] for row in rows if 'error' not in row))


if __name__ == '__main__':
    unittest.main()
