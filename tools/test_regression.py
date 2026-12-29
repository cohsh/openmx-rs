"""Exercise the comparison workflow without external compilers or OpenMX binaries."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import regression
from test_compare_scf import SNAPSHOT

INPUT = b'I atomnum 2\nS filepath ./\nS DATA.PATH ../DFT_DATA19\nV scf.criterion 1\n3ff0000000000000\nEND 1\n'
READER = (b'CASE input_open 1\n' + b'I input_int ok 1 1\n' * 45 + b'S input_string ok 1 word\n' * 6
          + b'F input_double 0 0 0x1p+0\n' * 13 + b'I input_open_nested 13 0\nEND Port_inputtools\n')


class Regression(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory(dir=Path.home()))).resolve()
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
        self.assertNotIn('OPENMX_INPUT_STOP', env)
        self.assertEqual(argv[1:], ['case.dat', '-nt', '1'])
        self.assertEqual((cwd / argv[1]).read_bytes(), self.input.read_bytes())
        self.assertEqual(Path(env['TMPDIR']), cwd)
        Path(env['OPENMX_INPUT_SNAPSHOT']).write_bytes(self.incoming)
        Path(env['OPENMX_SCF_SNAPSHOT']).write_text(self.observed)
        stdout.write(b'The calculation was normally finished.\n')

    def batch(self, steps=1, count=1):
        regression.run(self.output, *self.programs, [self.input] * count, 0.0, 0.0, steps)

    def test_separate_runs_and_complete_records(self):
        with patch.object(regression, 'execute', side_effect=self.simulate) as runner:
            self.batch(count=2)
            self.assertEqual(len({call.kwargs['cwd'] for call in runner.call_args_list}), 4)
            with self.assertRaises(FileExistsError):
                self.batch()
        rows = (self.output / 'results.jsonl').read_text().splitlines()
        self.assertEqual([json.loads(row)['md_steps'] for row in rows], [1, 1])

    def test_failed_process_keeps_results_and_fails_batch(self):
        with patch.object(regression, 'execute', side_effect=subprocess.CalledProcessError(1, 'openmx')):
            with self.assertRaisesRegex(ValueError, 'Failed cases'):
                self.batch(count=2)
        rows = (self.output / 'results.jsonl').read_text().splitlines()
        self.assertEqual(len(rows), 2)
        self.assertTrue(all('error' in json.loads(line) for line in rows))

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
        def change_input(*args, **kwargs):
            self.simulate(*args, **kwargs)
            self.incoming = self.incoming.replace(b'3ff0', b'3ff1')

        with patch.object(regression, 'execute', side_effect=change_input):
            with self.assertRaisesRegex(ValueError, 'Failed cases'):
                self.batch()
        self.assertEqual(json.loads((self.output / 'results.jsonl').read_text())['error'], 'Input snapshots differ')

    def test_focused_checks_use_the_locked_offline_manifest(self):
        with patch.object(subprocess, 'run') as runner:
            regression.checks()
        commands = [call.args[0] for call in runner.call_args_list]
        self.assertEqual([cmd[1] for cmd in commands], ['metadata', 'test', 'test'])
        self.assertTrue(all('--offline' in cmd and '--locked' in cmd for cmd in commands))
        self.assertIn('Port_link', commands[1])
        self.assertIn('source_public', commands[2])
        self.assertIn('--test-threads=1', commands[2])

    def test_reader_probe_checks_program_and_kspin_libraries_against_originals(self):
        results = []
        builds = []

        def simulate(args, **options):
            if args[0] == 'cargo':
                builds.append(args[args.index('--manifest-path') + 1].relative_to(regression.PACKAGE))
                self.assertEqual('program' in args, builds[-1].parent.name == 'source')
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

    def test_both_builds_link_the_same_observers(self):
        (self.reference / 'source').mkdir()
        commands = []

        def compile_command(args, **options):
            commands.append(list(map(str, args)))
            self.assertTrue(options['check'])
            if args[0] == 'make':
                (options['cwd'] / 'openmx').write_bytes(b'original')
            elif args[0] == 'cargo':
                binary = self.output / 'target/release/openmx'
                binary.parent.mkdir(parents=True)
                binary.write_bytes(b'candidate')
            else:
                args[-1].write_bytes(b'observer')

        with (patch.object(regression, 'verify_sources'), patch.object(subprocess, 'run', side_effect=compile_command),
              patch.dict(os.environ, CARGO_PROFILE_RELEASE_OPT_LEVEL='0')):
            regression.build(self.output, 'mpicc', 'mpifort', '-lm')
        receipt = json.loads((self.output / 'build.json').read_bytes())
        self.assertEqual(receipt['rust_settings']['CARGO_PROFILE_RELEASE_OPT_LEVEL'], '0')
        for command in commands[:-2]:
            self.assertIn('-fPIC', command)
        for key, symbol in regression.OBSERVERS.items():
            for line in commands[-2:]:
                self.assertIn(str(self.output / f'{key}.o'), ' '.join(line))
                self.assertIn(f'--wrap={symbol}', ' '.join(line))
                self.assertIn(f'--undefined={symbol}', ' '.join(line))
        self.assertIn('--offline', commands[-1])
        self.assertIn('--locked', commands[-1])


if __name__ == '__main__':
    unittest.main()
