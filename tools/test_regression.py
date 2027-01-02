"""Exercise the comparison workflow without external compilers or OpenMX binaries."""
from io import StringIO
import json
import os
from pathlib import Path
import subprocess
import sys
import threading
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_support import workspace
import regression
from test_compare_scf import ONE, SNAPSHOT, rank_stream

INPUT = b'I atomnum 2\nS filepath ./\nS DATA.PATH ../DFT_DATA19\nV scf.criterion 1\n3ff0000000000000\nEND 1\n'
READER = (b'CASE input_open 1\n' + b'I input_int ok 1 1\n' * 45 + b'S input_string ok 1 word\n' * 6
          + b'F input_double 0 0 0x1p+0\n' * 13 + b'I input_open_nested 13 0\nEND Port_inputtools\n')


class Regression(unittest.TestCase):
    def setUp(self):
        self.root = workspace(self)
        self.reference = self.root / 'reference'
        for kind in ('VPS', 'PAO'):
            directory = self.reference / 'DFT_DATA19' / kind
            directory.mkdir(parents=True)
            (directory / 'sample').write_bytes(b'test')
        self.enterContext(patch.dict(os.environ, OPENMX_REFERENCE=str(self.reference), OPENMX_INPUT_STOP='1'))
        parent = self.root / 'results'
        parent.mkdir(mode=0o700)
        self.output = parent / 'batch'
        self.programs = [self.root / name for name in ('a', 'b')]
        for path in self.programs:
            path.write_text(path.name)
        self.input = self.root / 'case.dat'
        self.input.write_text('synthetic input')
        self.observed = SNAPSHOT
        self.incoming = INPUT

    def simulate(self, argv, *, cwd, env, stdout, stderr):
        """Both programs of a case run at once, so every reply depends on the call alone."""
        self.assertNotIn('OPENMX_INPUT_STOP', env)
        self.assertEqual(argv[1:], ['case.dat', '-nt', '1'])
        self.assertEqual((cwd / argv[1]).read_bytes(), self.input.read_bytes())
        self.assertEqual(Path(env['TMPDIR']), cwd)
        incoming = self.incoming(argv) if callable(self.incoming) else self.incoming
        Path(env['OPENMX_INPUT_SNAPSHOT']).write_bytes(incoming)
        Path(env['OPENMX_SCF_SNAPSHOT']).write_text(self.observed)
        stdout.write(b'The calculation was normally finished.\n')

    def simulate_ranks(self, argv, *, cwd, env, stdout, stderr):
        self.assertEqual((argv[:3], argv[4:]), (['start', '-n', '2'], ['case.dat', '-nt', '1']))
        for rank in range(2):
            Path(env['OPENMX_INPUT_SNAPSHOT'] + f'.rank{rank}').write_bytes(f'MPI {rank} 2\n'.encode() + self.incoming)
            Path(env['OPENMX_SCF_SNAPSHOT'] + f'.rank{rank}').write_text(self.observed[rank])
        stdout.write(b'The calculation was normally finished.\n')

    def batch(self, steps=1, count=1, workers=1, previous=None, **options):
        regression.run(self.output, *self.programs, [self.input] * count, 0.0, 0.0, steps, workers, previous,
                       **options)

    def save_reference(self, count=1):
        with patch.object(regression, 'execute', side_effect=self.simulate):
            self.batch(count=count)
        previous = self.output
        self.output = previous.with_name('next')
        return previous

    def test_reuse_executes_only_the_new_rust_binary_and_compares_again(self):
        previous = self.save_reference()
        self.programs[1].write_bytes(b'new Rust')
        with patch.object(regression, 'execute', side_effect=self.simulate) as runner:
            self.batch(previous=previous)
            runner.assert_called_once()
            self.assertEqual(runner.call_args.args[0][0], self.programs[1])
        self.assertTrue(json.loads((self.output / 'configuration.json').read_bytes())['upstream_reused'])
        self.assertEqual((self.output / 'results.jsonl').read_bytes(), (previous / 'results.jsonl').read_bytes())
        self.output = previous.with_name('divergent')
        self.observed = SNAPSHOT.replace(ONE, '3ff8000000000000', 1)
        with patch.object(regression, 'execute', side_effect=self.simulate):
            with self.assertRaisesRegex(ValueError, 'Failed cases'):
                self.batch(previous=previous)
        failure = json.loads((self.output / 'results.jsonl').read_bytes())
        self.assertIn('energy', failure['error'])
        failed_batch = self.output
        self.output = previous.with_name('fixed')
        self.observed = SNAPSHOT
        with patch.object(regression, 'execute', side_effect=self.simulate) as runner:
            self.batch(previous=failed_batch)
            runner.assert_called_once()

    def test_reuse_finds_completed_cases_by_number_after_interruption(self):
        previous = self.save_reference(count=3)
        (previous / 'summary.json').unlink()
        journal = previous / 'results.jsonl'
        first, _, third = journal.read_bytes().splitlines(keepends=True)
        journal.write_bytes(third + first)
        with patch.object(regression, 'execute', side_effect=self.simulate) as runner:
            with self.assertRaisesRegex(ValueError, r'Failed cases \[2\]'):
                self.batch(count=3, previous=previous)
        self.assertEqual([call.kwargs['cwd'].parent.name for call in runner.call_args_list], ['1', '3'])
        self.assertEqual([row['case'] for row in regression.read_results(self.output)], [1, 2, 3])

    def test_saved_cases_reject_ambiguous_numbers(self):
        self.output.mkdir()
        journal = self.output / 'results.jsonl'
        for keys in ([1, 1], [True], [1.0], [0], [-1], ['1'], [None]):
            journal.write_text(''.join(json.dumps(dict(case=key)) + '\n' for key in keys))
            with self.subTest(keys=keys), self.assertRaisesRegex(ValueError, 'case number'):
                regression.saved_cases(self.output)

    def test_reuse_rejects_stale_case_and_tampered_observations(self):
        previous = self.save_reference()
        source = previous / '1/upstream'
        for i, path in enumerate([self.input, source / 'run.log', source / 'input.snapshot', source / 'scf.snapshot']):
            self.output = previous.with_name(str(i))
            before = path.read_bytes()
            path.write_bytes(before + b'changed')
            with self.subTest(path.name), patch.object(regression, 'execute') as launch:
                with self.assertRaisesRegex(ValueError, 'Failed cases'):
                    self.batch(previous=previous)
                launch.assert_not_called()
            path.write_bytes(before)

    def test_reuse_checks_data_and_execution_context_before_launch(self):
        previous = self.save_reference()
        with patch.object(regression, 'execute') as launch:
            for field in ('upstream', 'context', 'sources', 'data', 'ranks', 'threads', 'steps'):
                self.output = previous.with_name(field)
                path = previous / 'configuration.json'
                before = path.read_bytes()
                changed = json.loads(before)
                del changed[field]
                path.write_text(json.dumps(changed))
                with self.subTest(field), self.assertRaisesRegex(ValueError, field):
                    self.batch(previous=previous)
                path.write_bytes(before)
            launch.assert_not_called()

    def test_reuse_rejects_linked_files_and_nested_outputs(self):
        previous = self.save_reference()
        saved = previous / '1/upstream/scf.snapshot'
        saved.unlink()
        saved.symlink_to(previous / '1/rust/scf.snapshot')
        with self.assertRaisesRegex(ValueError, 'Failed cases'):
            self.batch(previous=previous)
        self.output = previous / 'nested'
        with self.assertRaisesRegex(ValueError, 'fresh output'):
            self.batch(previous=previous)

    def test_separate_runs_and_complete_records(self):
        with patch.object(regression, 'execute', side_effect=self.simulate) as runner:
            self.batch(count=2)
            self.assertEqual(len({call.kwargs['cwd'] for call in runner.call_args_list}), 4)
            with self.assertRaises(FileExistsError):
                self.batch()
        rows = (self.output / 'results.jsonl').read_text().splitlines()
        self.assertEqual([json.loads(row)['md_steps'] for row in rows], [1, 1])

    def test_cpu_suite_rejects_repeated_cases_inactive_damping_and_wrong_profiles(self):
        rows = [dict(input=name + '.dat', solver=solver, spin=spin, atoms=atoms, final_UvdW=[energy]*2)
                for name, solver, spin, atoms, energy in [('Methane', 2, 0, 5, 0), ('Cdia', 3, 0, 2, 0),
                                                         ('Methyl', 2, 1, 4, 0), ('ZERO', 2, 0, 5, -1),
                                                         ('BJ', 2, 0, 5, -2)]]
        self.output.mkdir()

        def verify(items):
            (self.output / 'results.jsonl').write_text('\n'.join(map(json.dumps, items)))
            regression.verify_cpu_suite(self.output)

        verify(rows)
        for change in (dict(input='ZERO.dat'), dict(final_UvdW=[-2, 0]), dict(final_UvdW=[-1, -2]), dict(spin=1),
                       dict(final_UvdW=[]), dict(final_UvdW=[float('nan'), -2])):
            with self.subTest(change=change), self.assertRaises(ValueError):
                verify([*rows[:-1], rows[-1] | change])
        with self.assertRaisesRegex(ValueError, 'unmodified methane'):
            verify([rows[0] | dict(final_UvdW=[1, 1]), *rows[1:]])

    def test_cpu_suite_failure_overrides_individual_case_success(self):
        self.output.mkdir()
        with patch('sys.stdout', new_callable=StringIO) as out, self.assertRaisesRegex(ValueError, 'Incomplete CPU'):
            regression.batch_results(self.output, [(1, 'one')], lambda row, name: row.update(input=name),
                                     verify=regression.verify_cpu_suite)
        self.assertNotIn('matched', out.getvalue())
        record = json.loads((self.output / 'summary.json').read_bytes())
        self.assertFalse(record['passed'])
        self.assertIn('Incomplete CPU suite', record['error'])

    def test_failed_process_keeps_results_and_fails_batch(self):
        with patch.object(regression, 'execute', side_effect=subprocess.CalledProcessError(1, 'openmx')):
            with self.assertRaisesRegex(ValueError, 'Failed cases'):
                self.batch(count=2)
        rows = (self.output / 'results.jsonl').read_text().splitlines()
        self.assertEqual(len(rows), 2)
        self.assertTrue(all('error' in json.loads(line) for line in rows))

    def test_require_allocation_and_positive_worker_count_before_creating_a_batch(self):
        with patch.object(regression, 'require_step', side_effect=SystemExit) as allocation:
            with self.assertRaises(ValueError):
                self.batch(workers=0)
            with self.assertRaises(SystemExit):
                self.batch(count=2, workers=2)
        allocation.assert_called_once_with()
        self.assertFalse(self.output.exists())

    def test_completed_case_is_visible_before_an_earlier_case_and_order_is_restored(self):
        from port2rust_pin import core

        self.output.mkdir()
        journal = self.output / 'results.jsonl'
        items = [('early', 1), ('late', 2)]

        def reversed_completion(requests, run, *, workers, checkpoint):
            first, second = requests
            last = run(second)
            checkpoint(1, last)
            self.assertEqual(json.loads(journal.read_text()), dict(unit='late', value=2))
            self.assertFalse((self.output / 'summary.json').exists())
            initial = run(first)
            checkpoint(0, initial)
            return [initial, last]

        def verify(folder):
            rows = list(map(json.loads, journal.read_text().splitlines()))
            self.assertEqual([row['unit'] for row in rows], ['early', 'late'])
            self.assertFalse((folder / 'ordered.jsonl').exists())

        with patch.object(core, 'run_cases', side_effect=reversed_completion):
            regression.batch_results(self.output, items, lambda row, value: row.update(value=value),
                                     key='unit', verify=verify)

    def test_parallel_failure_preserves_case_order_and_other_observations(self):
        def fail_second(argv, **options):
            if options['cwd'].parent.name == '2':
                raise subprocess.CalledProcessError(1, argv)
            self.simulate(argv, **options)

        with patch.object(regression, 'require_step'), patch.object(regression, 'execute', side_effect=fail_second):
            with self.assertRaisesRegex(ValueError, r'Failed cases \[2\]'):
                self.batch(count=3, workers=2)
        rows = [json.loads(line) for line in (self.output / 'results.jsonl').read_text().splitlines()]
        self.assertEqual([row['case'] for row in rows], [1, 2, 3])
        self.assertEqual([row.get('md_steps') for row in rows], [1, None, 1])
        self.assertIn('error', rows[1])
        settings = json.loads((self.output / 'configuration.json').read_text())
        self.assertEqual((settings['ranks'], settings['threads'], settings['case_workers']), (1, 1, 2))

    def test_matching_invalid_profiles_or_incomplete_runs_fail(self):
        for i, (profile, incoming, steps) in enumerate((
                (SNAPSHOT.replace('PROFILE 1 1', 'PROFILE 1 2'), INPUT, 1),
                (SNAPSHOT, INPUT, 2), (SNAPSHOT, INPUT.replace(b'./\n', b'../\n'), 1),
                (SNAPSHOT, INPUT.replace(b'../DFT_DATA19', b'.'), 1), (SNAPSHOT, b'', 1),
                (SNAPSHOT, INPUT.replace(b'END 1', b'END 2'), 1),
                (SNAPSHOT, INPUT.replace(b'3ff0', b'7ff0'), 1))):
            self.output = self.output.parent / str(i)
            self.observed, self.incoming = profile, incoming
            with self.subTest(i=i), patch.object(regression, 'execute', side_effect=self.simulate):
                with self.assertRaisesRegex(ValueError, 'Failed cases'):
                    self.batch(steps)

    def test_identical_binaries_fail_before_launch(self):
        self.programs[1].write_bytes(self.programs[0].read_bytes())
        with self.assertRaisesRegex(ValueError, 'distinct binaries'):
            self.batch()
        self.assertFalse(self.output.exists())

    def test_replaced_or_swapped_binary_fails_before_launch(self):
        (self.root / 'build.json').write_text(json.dumps(dict(binaries=dict(
            upstream=regression.file_sha(self.programs[1]), rust=regression.file_sha(self.programs[0])))))
        with self.assertRaisesRegex(ValueError, 'build record'):
            self.batch()
        self.assertFalse(self.output.exists())

    def test_input_mismatch_is_not_an_scf_match(self):
        self.incoming = lambda argv: INPUT if argv[0] == self.programs[0] else INPUT.replace(b'3ff0', b'3ff1')
        with patch.object(regression, 'execute', side_effect=self.simulate):
            with self.assertRaisesRegex(ValueError, 'Failed cases'):
                self.batch()
        self.assertEqual(json.loads((self.output / 'results.jsonl').read_text())['error'], 'Input snapshots differ')

    def test_both_programs_of_a_case_run_at_the_same_time(self):
        together = threading.Barrier(2, timeout=10)

        def meet(argv, **options):
            together.wait()
            self.simulate(argv, **options)

        with patch.object(regression, 'execute', side_effect=meet) as runner:
            self.batch()
        self.assertEqual({call.args[0][0] for call in runner.call_args_list}, set(self.programs))

    def test_several_ranks_need_a_launcher_and_every_rank_is_compared(self):
        self.observed = rank_stream(0, 1), rank_stream(1, 2)
        with self.assertRaisesRegex(ValueError, 'launcher'):
            self.batch(ranks=2)
        self.assertFalse(self.output.exists())
        with patch.object(regression, 'execute', side_effect=self.simulate_ranks):
            self.batch(ranks=2, launcher='start -n')
        row = json.loads((self.output / 'results.jsonl').read_text())
        self.assertEqual((row['md_steps'], row['values'], row['atoms']), (1, 126, 2))
        self.assertEqual(sorted(row['upstream_files']), ['input.snapshot.rank0', 'input.snapshot.rank1', 'run.log',
                                                         'scf.snapshot.rank0', 'scf.snapshot.rank1'])
        self.assertEqual(row['snapshot_sha256'], row['upstream_files']['input.snapshot.rank0'])
        self.assertEqual(json.loads((self.output / 'configuration.json').read_text())['ranks'], 2)
        previous, self.output = self.output, self.output.with_name('reused')
        self.programs[1].write_bytes(b'new Rust')
        with patch.object(regression, 'execute', side_effect=self.simulate_ranks) as runner:
            self.batch(ranks=2, launcher='start -n', previous=previous)
            runner.assert_called_once()
        self.output = self.output.with_name('other-rank')
        with self.assertRaisesRegex(ValueError, 'ranks'):
            self.batch(ranks=1, previous=previous)

    def test_two_ranks_reject_a_wrong_rank_header_and_geometry_observation(self):
        self.observed = rank_stream(0, 1), rank_stream(1, 2)

        def repeat_first_rank(argv, **options):
            self.simulate_ranks(argv, **options)
            Path(options['env']['OPENMX_INPUT_SNAPSHOT'] + '.rank1').write_bytes(b'MPI 0 2\n' + INPUT)

        with patch.object(regression, 'execute', side_effect=repeat_first_rank):
            with self.assertRaisesRegex(ValueError, 'Failed cases'):
                self.batch(ranks=2, launcher='start -n')
        self.assertIn('rank at the start', json.loads((self.output / 'results.jsonl').read_text())['error'])
        self.output = self.output.with_name('geometry')
        with self.assertRaisesRegex(ValueError, 'one rank'):
            regression.run(self.output, *self.programs, [self.input], 0.0, 0.0, None, optimization=True, ranks=2)
        with self.assertRaisesRegex(ValueError, 'rank counts'):
            self.batch(ranks=0)
        self.assertFalse(self.output.exists())

    def test_focused_checks_use_the_locked_offline_manifest(self):
        with patch.object(subprocess, 'run') as runner:
            regression.checks()
        commands = [call.args[0] for call in runner.call_args_list]
        self.assertEqual([cmd[1] for cmd in commands], ['metadata', 'test', 'test'])
        self.assertTrue(all('--offline' in cmd and '--locked' in cmd for cmd in commands))
        self.assertIn('Port_link', commands[1])
        self.assertIn('source_public', commands[2])
        self.assertIn('--test-threads=1', commands[2])

    def complex_fixture(self, helpers=('Port_cneg',)):
        self.enterContext(patch.object(regression, 'require_step'))
        self.enterContext(patch.dict(os.environ, CLANG_PATH=str(self.root / 'clang')))
        return self.enterContext(patch('complex_lowering.lower', return_value=(b'lowered', dict(helpers=helpers))))

    def test_complex_probe_requires_absolute_clang(self):
        with patch.object(regression, 'require_step'), patch.dict(os.environ, CLANG_PATH='clang'):
            with self.assertRaisesRegex(SystemExit, 'CLANG_PATH'):
                regression.complex_check(self.output)
        self.assertFalse(self.output.exists())

    def test_complex_probe_rejects_unlowered_expressions_before_compiling(self):
        lower = self.complex_fixture()
        residual = dict(inner=[dict(loc=dict(offset=1), kind='DeclRefExpr', type=dict(qualType='_Complex double'))])
        trees = [subprocess.CompletedProcess([], 0, json.dumps(tree).encode(), b'')
                 for tree in [dict(inner=[]), residual]]
        with patch.object(subprocess, 'run', side_effect=trees) as clang:
            with self.assertRaisesRegex(ValueError, 'Unlowered complex expressions'):
                regression.complex_check(self.output)
        self.assertEqual(lower.call_count, 1)
        for call in clang.call_args_list:
            self.assertEqual(call.args[0][0], os.environ['CLANG_PATH'])
            self.assertIn('-ast-dump=json', call.args[0])
        self.assertEqual(clang.call_args_list[-1].args[0][-1].read_bytes(), b'lowered')

    def test_complex_probe_rejects_an_unused_library(self):
        self.complex_fixture(helpers=())
        with patch('port_input.Frontend.syntax', return_value={}):
            with self.assertRaisesRegex(ValueError, 'did not exercise'):
                regression.complex_check(self.output)

    def test_complex_probe_requires_a_complete_success_record(self):
        self.complex_fixture()
        self.enterContext(patch('port_input.Frontend.syntax', return_value={}))
        self.enterContext(patch.object(regression, 'execute'))
        record = self.root / 'observations.txt'
        self.enterContext(patch.object(regression, 'run_probe', return_value=record))
        valid = b'CASES 13 FORMS 2 REALS 1 MISMATCHES 0\n'
        for index, data in enumerate([b'', valid[:-1], valid.replace(b'13', b'0'), valid.replace(b'0', b'1'),
                                      valid + valid]):
            with self.subTest(data=data):
                record.write_bytes(data)
                with self.assertRaisesRegex(ValueError, 'observations.txt'):
                    regression.complex_check(self.output.with_name(f'invalid-{index}'))
        record.write_bytes(valid)
        with patch('sys.stdout', new_callable=StringIO) as out:
            regression.complex_check(self.output)
        self.assertEqual(out.getvalue().encode(), valid)

    def test_complex_probe_compiles_both_forms_and_preserves_driver_failure(self):
        self.complex_fixture()
        commands = []

        def simulate(args, **options):
            commands.append(args)
            self.assertTrue(options['check'])
            if len(args) == 1:
                options['stdout'].write(b'MISMATCH\n')
                raise subprocess.CalledProcessError(1, args)

        errors = self.enterContext(patch('sys.stderr', new_callable=StringIO))
        with patch('port_input.Frontend.syntax', return_value={}), patch.object(
                subprocess, 'run', side_effect=simulate):
            with self.assertRaises(subprocess.CalledProcessError):
                regression.complex_check(self.output)
        original, lowered, rust, link, _ = commands
        self.assertIn(regression.PACKAGE / 'tests/complex_lowering_fixture.c', original)
        self.assertIn(self.output / 'lowered.c', lowered)
        for command, name in [(original, 'C99'), (lowered, 'lowered')]:
            self.assertEqual(command[:4], ['gcc', '-std=gnu11', '-O2', '-ffp-contract=off'])
            self.assertIn(f'-Dport_complex_forms=port_complex_forms_{name}', command)
        self.assertIn('-O', rust)
        self.assertIn(regression.PACKAGE / 'runtime/source/port_complex.rs', rust)
        self.assertIn(regression.PACKAGE / 'tests/complex_lowering_driver.c', link)
        for command in (original, lowered, rust):
            self.assertIn(command[-1], link)
        self.assertEqual((self.output / 'observations.txt').read_bytes(), b'MISMATCH\n')
        self.assertIn(str(self.output / 'observations.txt'), errors.getvalue())

    def report_library(self, args, options, name, file=None):
        target = Path(args[args.index('--target-dir') + 1])
        path = target / 'platform/debug' / (file or f'lib{name}.a')
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(b'library')
        message = dict(reason='compiler-artifact', target=dict(name=name), fresh=True, filenames=[str(path)])
        options['stdout'].write(json.dumps(message).encode())

    def test_reader_probe_checks_program_and_kspin_libraries_against_originals(self):
        results = []
        builds = []
        libraries = iter(('openmx_kspin', 'openmx_kspin_sigmaek', 'openmx_source'))

        def simulate(args, **options):
            if args[0] == 'cargo':
                builds.append(args[args.index('--manifest-path') + 1].relative_to(regression.PACKAGE))
                self.assertEqual('program' in args, builds[-1].parent.name == 'source')
                self.report_library(args, options, next(libraries))
            elif len(args) == 1:
                results.append(options['cwd'].name)
                options['stdout'].write(READER)

        with patch.object(regression, 'upstream_bytes') as checked, patch.object(subprocess, 'run', side_effect=simulate):
            regression.inputtools(self.output, 'gcc', kspin=True, program=True)
        self.assertEqual([call.args[1] for call in checked.call_args_list],
                         ['source/Inputtools.c', 'source/Inputtools_kSpin.c'])
        self.assertEqual([str(p) for p in builds], ['runtime/kSpin/Cargo.toml', 'runtime/kSpin/SIGMAEK/Cargo.toml',
                                                   'runtime/source/Cargo.toml'])
        self.assertEqual(results, ['Inputtools', 'Inputtools_kSpin', 'reader', 'libopenmx_kspin',
                                   'libopenmx_kspin_sigmaek', 'libopenmx_source'])

    def test_reader_probe_rejects_different_or_incomplete_observations(self):
        def simulate(args, **options):
            if len(args) == 1:
                options['stdout'].write(stream.replace(b'word', options['cwd'].name.encode()))

        with patch.object(regression, 'upstream_bytes'), patch.object(regression, 'execute', side_effect=simulate):
            for i, (stream, error) in enumerate([(READER, 'observations differ'),
                                                 (b'END Port_inputtools\n', 'Incomplete'),
                                                 (READER.replace(b'F input_', b''), 'Incomplete')]):
                with self.subTest(case=i), self.assertRaisesRegex(ValueError, error):
                    regression.inputtools(self.output.parent / str(i), 'gcc')

    def test_elpa_observer_requires_complete_finite_records(self):
        from port2rust_pin import core

        grid = b'map nblk=1 np=1x1 me=0,0[1806]' + b' 0' * 1806 + b'\n'
        kernel = b'kernel parts=1 vectors=2 nb=2 nq=0 ldq=28\nq[84]' + b' -0x0p+0' * 84 + b'\n'
        end = b'END Port_elpa_local\n'
        stream = grid + kernel + end
        self.assertFalse(regression.elpa_complete(stream))
        coverage = core.case_coverage

        def one_case(required, observed):
            self.assertIn(len(required), (108, 312))
            return coverage([min(required)], observed)

        with patch.object(core, 'case_coverage', side_effect=one_case):
            self.assertTrue(regression.elpa_complete(stream))
            precision = b''.join(f'precision profile={i}[{n}]'.encode() + b' 0000000000000000' * n + b'\n'
                                 for i, n in enumerate((79, 79, 83, 83)))
            allocations = b''.join(f'aligned_mem alignment={a} bytes={n} error={err} allocated={int(err == 0)}\n'.encode()
                                   for (a, n, _), err in zip(regression.ELPA_ALLOCATIONS, (0, 0, 0, 22, 22, 12), strict=True))
            full = precision + allocations + stream
            self.assertTrue(regression.elpa_complete(full, require_bindings=True))
            for broken in (stream, precision + stream, allocations + stream, full.replace(b'profile=1', b'profile=0'),
                           full.replace(b'error=12', b'error=0'), full.replace(b'allocated=0', b'allocated=1')):
                self.assertFalse(regression.elpa_complete(broken, require_bindings=True))
            for bad in (end, grid + stream, kernel + stream, grid + kernel, stream + end,
                        stream.replace(b' -0x0p+0', b'', 1), stream.replace(b'-0x0p+0', b'nan')):
                with self.subTest(length=len(bad)):
                    self.assertFalse(regression.elpa_complete(bad))

    def test_elpa_links_one_driver_to_separate_implementations(self):
        commands = []
        elpa = self.reference / 'source/elpa-2018.05.001'
        elpa.mkdir(parents=True)
        names = [f'ELPA_TEST_{i}' for i in range(regression.ELPA_CONSTANTS)]
        (elpa / 'fortran_constants.F90').write_text(''.join(f'integer, parameter :: {name} = 1\n' for name in names))

        def simulate(args, **options):
            commands.append(args)
            if args[0] == 'cargo':
                self.report_library(args, options, 'openmx_source')
            elif len(args) == 1:
                options['stdout'].write(b'complete')

        with patch.object(regression, 'require_step'), patch.object(regression, 'verify_sources') as checked, \
                patch.object(subprocess, 'run', side_effect=simulate), patch.object(
                    regression, 'elpa_complete', return_value=True) as complete:
            regression.main(['elpa-local', str(self.output), '--cc', 'mpicc -O0', '--fc', 'mpif90 -O0'])
        checked.assert_called_once_with(self.reference)
        driver, original, rust, link_a, run_a, link_b, run_b = commands
        self.assertIn('-DPORT_ELPA_LOCAL', driver)
        self.assertEqual(original[:2], ['mpif90', '-O0'])
        self.assertIn('port-test-probes', rust)
        for link in (link_a, link_b):
            self.assertIn(driver[-1], link)
        self.assertIn(self.output / 'elpa_utilities.o', link_a)
        constants = (self.output / 'Port_elpa_constants.inc').read_text()
        self.assertEqual([word.strip(' ,&]') for word in constants.splitlines()], names)
        self.assertNotIn(self.output / 'elpa_utilities.o', link_b)
        self.assertIn(self.output / 'target/platform/debug/libopenmx_source.a', link_b)
        self.assertNotEqual(run_a, run_b)
        self.assertEqual(complete.call_count, 2)

    def test_named_real_arrays_allow_spaces_only_in_the_exact_label(self):
        line = b'built Hs2[1] -0x1p+0'
        self.assertTrue(regression.real_vector(line, b'built Hs2', 1))
        for label in (b'built', b'Hs2', b'built  Hs2', b''):
            self.assertFalse(regression.real_vector(line, label, 1))

    def test_d3_requires_both_orders_all_masks_and_every_pair(self):
        rows = []
        for d, z, cn in ((1, '1 1 2', [2, 2, 1]), (2, '2 1 1', [1, 2, 2])):
            fields = ['DFT-D3 parameter', f'damping={d} test', 'CN_TH=0', 'k1=0', 's6=0',
                      'alp6=0' if d == 1 else 'a1=0']
            rows.extend(f'<DFTD3vdW_init> {field}' for field in fields + ['fixture'] * 45)
            for step in range(1, 9):
                rows.append(f'D3 CELL {d} {step} {8-step} 0 1 2 3 4 5 6 parameters[6]' + ' 0x1p+0' * 6)
            rows.extend([f'D3 TABLE {d} 3', f'D3 Z[3] {z}', 'D3 CN[3] ' + ' '.join(map(str, cn))])
            for i in range(3):
                for j in range(3):
                    size = 3 + 3*cn[i]*cn[j]
                    rows.append(f'D3 PAIR {i} {j}[{size}]' + ' 0x1p+0' * size)
            rows.append('D3 TOTALS 9 25')
        stream = '\n'.join([*rows, 'END Port_d3', '']).encode()
        self.assertTrue(regression.d3_complete(stream, True))
        self.assertFalse(regression.d3_complete(stream))
        for key, replacement in [(b'2 8 0', b'2 7 1'), (b'PAIR 1 2', b'PAIR 2 1'), (b'TABLE 2', b'TABLE 1'),
                                 (b'TOTALS 9 25', b'TOTALS 9 24'), (b'END', b''), (b'damping=2', b'damping=1'),
                                 (b'Z[3] 2 1 1', b'Z[3] 1 1 2'), (b'CN[3] 2 2 1', b'CN[3] 1 2 2'),
                                 (b'CN[3] 2 2 1\n', b''), (b' 1 2 3 4 5 6 ', b' 1 '),
                                 (b'parameters[6] 0x1p+0', b'parameters[6]'), (b'[15]', b'[12]'),
                                 (b'[15] 0x1p+0', b'[15]'), (b'[15] 0x1p+0', b'[15] nan')]:
            with self.subTest(key=key):
                self.assertIn(key, stream)
                self.assertFalse(regression.d3_complete(stream.replace(key, replacement, 1), True))

    def test_d3_rejection_requires_the_expected_diagnostic(self):
        message = b'<DFTD3vdW_init> error in DFTD3vdw_init: DFTD3 only for atomic number supported 1 through 94.\n'
        for number in (-1, 95):
            marker = f'D3 INVALID {number}\n'.encode()
            self.assertTrue(regression.d3_invalid(marker + message, number))
            self.assertFalse(regression.d3_invalid(marker + message, -number))
            self.assertFalse(regression.d3_invalid(marker + b'error\n' + message, number))

    def test_c_entries_require_bodies_original_spelling_and_parameter_order(self):
        from identifier_audit import check_c_entries

        original = 'int fill(int index, int value) {return value;}'
        rust = 'pub unsafe extern "C" fn fill(index: i32, value: i32) -> i32 {value}'
        self.assertEqual(check_c_entries(original, rust), {'functions': 1, 'arguments': 2})
        for bad in (rust.replace('index', 'Index'), rust.replace('fill', 'Fill'), rust + '\n' + rust,
                    'fn other() {' + rust + '}', 'impl Other {' + rust + '}',
                    rust.replace('index: i32, ', ''), 'extern "C" { fn fill(index: i32, value: i32) -> i32; }'):
            with self.subTest(source=bad), self.assertRaises(ValueError):
                check_c_entries(original, bad)
        # A receiver is the only Rust parameter named self.
        self.assertEqual(check_c_entries(
            'int size(const Node *self) {return self->n;}',
            'trait Receiver { unsafe extern "C" fn size(self) -> i32; }\n'
            'impl Receiver for *const Node { unsafe extern "C" fn size(self) -> i32 {(*self).n} }'),
            {'functions': 1, 'arguments': 1})

    def test_source_local_links_once_per_mode_group_and_keeps_independent_results(self):
        commands = []
        source = self.reference / 'source'
        source.mkdir()
        for name in ('openmx_common.c', 'DFTD3vdW_init.c'):
            (source / name).write_text('void f(void) {}')
        module = self.root / 'unit.rs'
        module.write_text('pub fn f() {}')
        self.enterContext(patch.object(regression, 'input_index', return_value=({}, [
            (f'source/{name}', module) for name in ('openmx_common.c', 'DFTD3vdW_init.c')])))

        def simulate(args, **options):
            commands.append(args)
            if args[0] == 'cargo':
                self.report_library(args, options, 'openmx_source')
            elif '-c' in args:
                args[-1].write_bytes(b'compiled')
            elif len(args) < 3:
                line = b'valid'
                if args[1:] == ['above'] and options['cwd'].name == 'rust':
                    line = b'different'
                options['stdout'].write(line)

        with (patch.object(regression, 'require_step'), patch.object(regression, 'verify_sources'),
              patch.object(subprocess, 'run', side_effect=simulate), patch.object(regression, 'd3_complete', return_value=True),
              patch.object(regression, 'd3_invalid', return_value=True), patch.object(regression, 'common_complete', return_value=True),
              self.assertRaisesRegex(ValueError, 'Failed units .*d3')):
            regression.source_local(self.output, 'mpicc', '-lgfortran', ['d3', 'common', 'd3'])
        self.assertEqual(sum(cmd[0] == 'cargo' for cmd in commands), 1)
        self.assertEqual(sum('-Wl,--gc-sections' in cmd for cmd in commands), 4)
        self.assertEqual(sum(len(cmd) < 3 for cmd in commands), 10)
        first, second = map(json.loads, (self.output / 'results.jsonl').read_text().splitlines())
        self.assertIn('above', first['error'])
        self.assertEqual(second['unit'], 'common')
        self.assertEqual(set(second['observations']['']), {'rust', 'upstream'})

    def test_missing_cargo_record_cannot_reuse_an_old_probe_library(self):
        target = self.root / 'cargo'
        (target / 'debug').mkdir(parents=True)
        (target / 'debug/libopenmx_source.a').write_bytes(b'old')
        self.output.mkdir()
        with patch.object(regression, 'cargo'), self.assertRaisesRegex(ValueError, 'static library'):
            regression.probe_library(self.output, target, {}, 'source', 'openmx_source', ())

    def test_a_private_function_gets_the_same_name_on_both_sides(self):
        name = 'Port_Eigen_lapack_Eigen_HHQR'
        self.assertEqual(regression.export_name('Eigen_lapack', 'Eigen_HHQR'), name)
        with patch.object(regression, 'execute') as execute:
            regression.expose_private(self.root, 'Eigen_lapack', dict(Eigen_HHQR=name), ['cc', '-O0'], {})
        compiled, renamed = (call.args[0] for call in execute.call_args_list)
        self.assertEqual(compiled, ['cc', '-O0', '-fkeep-static-functions', '-c', 'Eigen_lapack.c'])
        self.assertEqual(renamed, ['objcopy', '--globalize-symbol=Eigen_HHQR', f'--globalize-symbol={name}',
                                   f'--redefine-sym=Eigen_HHQR={name}', 'Eigen_lapack.o'])
        with patch.object(regression, 'expose_private') as expose:
            regression.expose_entries(self.root, dict(Eigen_lapack=('Eigen_HHQR',), Gaunt=('s3j',)), ['cc'], {})
        self.assertCountEqual([call.args for call in expose.call_args_list],
                              [(self.root, 'Eigen_lapack', dict(Eigen_HHQR=name), ['cc'], {}),
                               (self.root, 'Gaunt', dict(s3j='Port_Gaunt_s3j'), ['cc'], {})])
        legacy = '_ZN13openmx_source12Eigen_lapack10Eigen_HHQR17h0123456789abcdefE'
        current = '_RNvNtCsabc_13openmx_source12Eigen_lapack10Eigen_HHQR'
        # A longer function name, another module, a local symbol and data are none of them.
        others = ('_ZN13openmx_source12Eigen_lapack10Eigen_HHQR9inner_one17h0123456789abcdefE T 0 1\n'
                  '_ZN13openmx_source13Eigen_lapack210Eigen_HHQR17h0123456789abcdefE T 0 1\n'
                  '_ZN13openmx_source12Eigen_lapack10Eigen_HHQR17h1123456789abcdefE t 0 1\n')
        for symbol in (legacy, current, current + 'B5_'):
            with patch.object(regression.subprocess, 'check_output', return_value=f'{others}{symbol} T 0 1\n'):
                self.assertEqual(regression.private_entries(Path('library.a'), dict(Eigen_lapack=('Eigen_HHQR',))),
                                 [f'-Wl,--undefined={symbol}', f'-Wl,--defsym={name}={symbol}'])
        external = 'Inverse T 0 1\nInverse2 T 0 1\nmy_Inverse T 0 1\n'
        with patch.object(regression.subprocess, 'check_output', return_value=others + external):
            self.assertEqual(regression.private_entries(Path('library.a'), dict(Set_XC_Grid=('Inverse',))),
                             ['-Wl,--undefined=Inverse', '-Wl,--defsym=Port_Set_XC_Grid_Inverse=Inverse'])
            with self.assertRaisesRegex(ValueError, 'Inverse of SetPara_DFT'):
                regression.private_entries(Path('library.a'), dict(SetPara_DFT=('Inverse',)))
        with patch.object(regression.subprocess, 'check_output', return_value=others), \
                self.assertRaisesRegex(ValueError, 'Eigen_HHQR of Eigen_lapack'):
            regression.private_entries(Path('library.a'), dict(Eigen_lapack=('Eigen_HHQR',)))

    def simulated_build(self, **settings):
        (self.reference / 'source').mkdir()
        commands = []

        def compile_command(args, **options):
            commands.append(list(map(str, args)))
            self.assertTrue(options['check'])
            if args[0] == 'make':
                (options['cwd'] / 'openmx').write_bytes(b'original')
            elif '--lib' in args:
                self.report_library(args, options, 'openmx_source', 'libopenmx_source-0123abcd.a')
            elif args[0] == 'cargo':
                binary = Path(args[args.index('--target-dir') + 1]) / 'release/openmx'
                binary.parent.mkdir(parents=True, exist_ok=True)
                binary.write_bytes(b'candidate')
                message = dict(reason='compiler-artifact', target=dict(name='openmx'), fresh=False,
                               executable=str(binary))
                options['stdout'].write(json.dumps(message).encode())
            else:
                args[-1].write_bytes(b'observer')

        self.enterContext(patch.object(regression, 'verify_sources'))
        self.enterContext(patch.object(subprocess, 'run', side_effect=compile_command))
        self.enterContext(patch.dict(os.environ, CARGO_PROFILE_RELEASE_OPT_LEVEL='0'))
        regression.build(self.output, 'mpicc', 'mpifort', '-lm', **settings)
        return commands

    def test_every_build_of_the_original_keeps_its_sine_and_cosine_calls(self):
        # Four band units override -O0 in a pragma, and sincos() can differ from the two calls in the last bit.
        make, = (command for command in self.simulated_build() if command[0] == 'make')
        compiler, = (arg for arg in make if arg.startswith('CC='))
        self.assertEqual(compiler, 'CC=mpicc -fno-builtin-sin -fno-builtin-cos -I./elpa-2018.05.001')
        record = json.loads((self.output / 'build.json').read_bytes())
        self.assertEqual('CC=' + record['original_cc'], compiler)
        self.assertEqual(record['cc'], 'mpicc')

    def test_a_shared_index_probe_also_builds_a_checked_synchronized_original(self):
        import team_probes

        def link(name, source, cc, folder, env, rust):
            obj = folder / ('probe-rust.o' if rust else 'probe-upstream.o')
            obj.write_bytes(b'probe')
            return [str(obj)]

        def copy_tree(name, source, folder):
            (folder / 'synchronized').mkdir()
            return folder / 'synchronized'

        with (patch.object(regression, 'require_step'), patch.object(team_probes, 'link_probe', side_effect=link),
              patch.object(team_probes, 'control_source', side_effect=copy_tree) as copied,
              patch.object(team_probes, 'check_control') as checked):
            commands = self.simulated_build(probe='Stress')
            with self.assertRaisesRegex(ValueError, 'compiles its own original'):
                regression.build(self.output.with_name('reused'), 'mpicc', 'mpifort', '-lm', probe='Stress',
                                 reuse_upstream=self.output)
        source = self.output / 'source'
        copied.assert_called_once_with('Stress', source, self.output)
        self.assertEqual(checked.call_args.args[:3], ('Stress', source, self.output / 'synchronized'))
        # Only the first make compiles every unit. The second one finds the copied objects.
        self.assertEqual(['-B' in command for command in commands if command[0] == 'make'], [True, False])
        record = json.loads((self.output / 'build.json').read_bytes())
        self.assertEqual(set(record['binaries']), {'upstream', 'rust', team_probes.CONTROL})
        self.assertEqual(record['binaries'][team_probes.CONTROL],
                         regression.file_sha(self.output / team_probes.CONTROL))

    def cycle_args(self):
        return ['cycle', str(self.output), str(self.input), '--cc=mpicc', '--fc=mpifort', '--libs=-lm',
                '--steps=1', '--atol=0', '--rtol=0', '--workers=2']

    def test_cycle_passes_one_reference_and_the_new_pair_to_the_existing_commands(self):
        old = self.output.with_name('previous')
        old.mkdir(mode=0o700)
        target = self.root / 'cargo'
        with (patch.object(regression, 'require_step'), patch.object(regression, 'build') as build,
              patch.object(regression, 'run') as run, patch.object(regression, 'perf_counter', side_effect=[2, 9, 12])):
            regression.main([*self.cycle_args(), '--reuse-upstream', str(old), '--target-dir', str(target)])
        pair = self.output / 'pair'
        build.assert_called_once_with(pair, 'mpicc', 'mpifort', '-lm', parallel=False, target_dir=target,
                                      reuse_upstream=old / 'pair')
        run.assert_called_once_with(self.output / 'batch', pair / 'upstream', pair / 'rust', inputs=[self.input],
                                    atol=0, rtol=0, steps=1, workers=2, ranks=1, launcher='',
                                    reuse_upstream=old / 'batch')
        self.assertEqual(json.loads((self.output / 'timing.json').read_bytes()),
                         dict(build_seconds=7, batch_seconds=3, total_seconds=10, passed=True))

    def test_cycle_rejects_bad_inputs_before_build_and_records_failures(self):
        with (patch.object(regression, 'require_step'), patch.object(regression, 'build') as build,
              patch.object(regression, 'run') as run, patch('sys.stderr', new_callable=StringIO)):
            with self.assertRaises(SystemExit):
                regression.main([*self.cycle_args(), '--atol=nan'])
            build.assert_not_called()
            build.side_effect = ValueError('build failed')
            with self.assertRaises(SystemExit):
                regression.main(self.cycle_args())
            run.assert_not_called()
            timing = json.loads((self.output / 'timing.json').read_bytes())
            self.assertIsNone(timing['batch_seconds'])
            self.assertFalse(timing['passed'])
            build.side_effect = None
            run.side_effect = ValueError('mismatch')
            self.output = self.output.with_name('mismatch')
            with self.assertRaises(SystemExit):
                regression.main(self.cycle_args())
            timing = json.loads((self.output / 'timing.json').read_bytes())
            self.assertIsNotNone(timing['batch_seconds'])
            self.assertFalse(timing['passed'])

    def test_stop_options_select_the_step_rule(self):
        base = ['run', str(self.output), str(self.input), '--upstream=a', '--rust=b', '--atol=0', '--rtol=0']
        with patch.object(regression, 'run') as run:
            for stop in (['--original-steps'], ['--until-converged'], ['--original-steps', '--optimization'],
                         ['--steps=2', '--optimization'], ['--steps=2']):
                regression.main([*base, *stop])
        self.assertEqual([(call.kwargs['steps'], call.kwargs.get('optimization', False))
                          for call in run.call_args_list],
                         [(None, False), (None, True), (None, True), (2, True), (2, False)])
        regression.check_cases([self.input], 0, 0, None, 1)
        with self.assertRaisesRegex(ValueError, 'positive step'):
            regression.check_cases([self.input], 0, 0, 0, 1)
        with patch('sys.stderr', new_callable=StringIO), self.assertRaises(SystemExit):
            regression.main([*base, '--steps=1', '--original-steps'])

    def test_a_failed_compiler_leaves_no_record_of_a_parallel_build(self):
        with patch.object(regression, 'require_step') as step, \
                patch.object(regression, 'make_upstream', side_effect=RuntimeError('make failed')) as make, \
                self.assertRaisesRegex(RuntimeError, 'make failed'):
            self.simulated_build(parallel=True)
        step.assert_called_once_with()
        make.assert_called_once()
        self.assertTrue((self.output / 'rust').is_file())
        self.assertFalse((self.output / 'build.json').exists())

    def test_the_counted_original_has_a_tree_of_its_own(self):
        import gcov_report

        makes = [command for command in self.simulated_build(coverage=True) if command[0] == 'make']
        compilers = [arg for command in makes for arg in command if arg.startswith('CC=')]
        self.assertEqual(['--coverage' in compiler for compiler in compilers], [False, True])
        self.assertEqual(makes[0][-1], makes[1][-1])
        record = json.loads((self.output / 'build.json').read_bytes())
        program, source = gcov_report.instrumented(self.output, record)
        self.assertEqual((program, source), (self.output / 'instrumented', self.output / 'coverage/source'))
        self.assertTrue(source.is_dir())
        with patch.object(regression, 'require_step'), self.assertRaisesRegex(ValueError, 'compiles its own original'):
            regression.build(self.output.with_name('probe'), 'mpicc', 'mpifort', '-lm', coverage=True, probe='Stress')

    def test_the_alternative_units_join_every_program_of_the_pair(self):
        import variant_probes

        made = []

        def compile_originals(source, compiler, env):
            made.append((source, '--coverage' in compiler))
            return [str(source / 'alternative.o')]

        with (patch.object(regression, 'require_step'),
              patch.object(variant_probes, 'rust_flags', return_value=['-kept']),
              patch.object(regression, 'private_entries', return_value=['-uncalled']) as entries,
              patch.object(variant_probes, 'compile_originals', side_effect=compile_originals),
              patch.dict(os.environ, RUSTFLAGS='-C linker=gcc')):
            commands = self.simulated_build(probe='variants', coverage=True)
        self.assertEqual(made, [(self.output / 'source', False), (self.output / 'coverage/source', True)])
        makes = [command for command in commands if command[0] == 'make']
        libraries = [arg for command in makes for arg in command if arg.startswith('LIB=')]
        for (source, _), command, library in zip(made, makes, libraries, strict=True):
            self.assertIn(f'{source}/alternative.o', library)
            self.assertIn(' -Wl,--wrap=Occupation_Number_LDA_U ', library)
            # The functions that nothing calls have external names in the objects of these units.
            self.assertEqual([arg for arg in command if arg.startswith('--old-file=')],
                             [f'--old-file={unit}.o' for unit in variant_probes.UNCALLED])
        library, cargo = (command for command in commands if command[0] == 'cargo')
        self.assertEqual(entries.call_args.args[0].name, 'libopenmx_source-0123abcd.a')
        for command in library, cargo:
            self.assertIn(','.join(('source-program', *variant_probes.FEATURES)), command)
        self.assertNotIn('alternative.o', ' '.join(cargo))
        self.assertLessEqual({'-Clink-arg=-uncalled', '-Clink-arg=-Wl,--gc-sections'}, {*cargo})
        record = json.loads((self.output / 'build.json').read_bytes())
        self.assertEqual(record['probe'], 'variants')
        self.assertEqual(record['rust_settings']['RUSTFLAGS'], '-C linker=gcc -Clink-dead-code')
        self.assertEqual(set(record['observer_objects']), {*regression.OBSERVERS, 'variants'})

    def test_external_target_is_private_and_must_report_a_new_link(self):
        target = self.root / 'cargo'
        target.mkdir(mode=0o700)
        self.simulated_build(target_dir=target)
        self.assertTrue(json.loads((self.output / 'build.json').read_bytes())['external_target'])
        self.assertFalse((target / 'release/openmx').samefile(self.output / 'rust'))
        next_pair = self.output.with_name('next')
        with patch.object(regression, 'cargo'), self.assertRaisesRegex(ValueError, 'newly linked'):
            regression.build(next_pair, 'mpicc', 'mpifort', '-lm', self.output, target_dir=target)
        self.assertFalse((next_pair / 'build.json').exists())
        with regression.cargo_target(self.output, target, None):
            with self.assertRaises(BlockingIOError), regression.cargo_target(next_pair, target, None):
                self.fail('Concurrent writers acquired the same target')
        with self.assertRaises(ValueError), regression.cargo_target(next_pair, self.output, self.output):
            self.fail('Reused an earlier pair as a Cargo target')

    def test_reuse_build_checks_observers_and_skips_only_upstream_make(self):
        commands = self.simulated_build()
        commands.clear()
        next_pair = self.output.with_name('next')
        regression.build(next_pair, 'mpicc', 'mpifort', '-lm', self.output)
        self.assertEqual([cmd[0] for cmd in commands], ['mpicc'] * len(regression.OBSERVERS) + ['cargo'])
        self.assertTrue(json.loads((next_pair / 'build.json').read_bytes())['upstream_reused'])
        self.assertFalse((next_pair / 'upstream').samefile(self.output / 'upstream'))
        with self.assertRaisesRegex(ValueError, 'libs'):
            regression.build(self.output.with_name('libs'), 'mpicc', 'mpifort', '-lother', self.output)
        with patch.dict(regression.OBSERVERS, {'extra': ('extra.c', 'new_function')}):
            with self.assertRaisesRegex(ValueError, 'observer_objects'):
                regression.build(self.output.with_name('changed'), 'mpicc', 'mpifort', '-lm', self.output)
        (self.output / 'upstream').write_bytes(b'modified')
        with self.assertRaisesRegex(ValueError, 'recorded digest'):
            regression.build(self.output.with_name('bad'), 'mpicc', 'mpifort', '-lm', self.output)

    def test_both_builds_link_the_same_observers(self):
        commands = self.simulated_build()
        receipt = json.loads((self.output / 'build.json').read_bytes())
        self.assertEqual(receipt['rust_settings']['CARGO_PROFILE_RELEASE_OPT_LEVEL'], '0')
        for command in commands[:-2]:
            self.assertIn('-fPIC', command)
        for key, (source, *symbols) in regression.OBSERVERS.items():
            self.assertTrue((regression.PACKAGE / 'tests' / source).is_file())
            for line in map(' '.join, commands[-2:]):
                self.assertIn(str(self.output / f'{key}.o'), line)
                for symbol in symbols:
                    self.assertIn(f'--wrap={symbol}', line)
                    # The replaced library functions must not enter only one of the programs through this option.
                    self.assertEqual(f'--undefined={symbol}' in line, symbol not in regression.CLOCK_AND_MEMORY)
        self.assertIn('--offline', commands[-1])
        self.assertIn('--locked', commands[-1])


if __name__ == '__main__':
    unittest.main()
