"""Exercise the BoltzTraP checks without invoking the converters or a shell."""
import os
from pathlib import Path
import subprocess
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_support import workspace
import regression
import trap_probes as trap


class TrapProbes(unittest.TestCase):
    def setUp(self):
        self.root = workspace(self)
        self.reference = self.root / 'reference'
        (self.reference / 'work').mkdir(parents=True)
        self.enterContext(patch.dict(os.environ, OPENMX_REFERENCE=str(self.reference), BASH_ENV='unexpected'))
        self.output = self.root / 'output'
        self.output.mkdir(mode=0o700)

    def test_unverified_script_stops_before_build_or_run(self):
        (self.reference / 'work/MX_TRAP.sh').write_text('unreviewed')
        with (patch.object(regression, 'require_step'), patch.object(subprocess, 'run') as commands,
              self.assertRaisesRegex(ValueError, 'Original script differs')):
            trap.trap_probes(self.output / 'check')
        commands.assert_not_called()

    def test_only_worker_order_is_ignored(self):
        first = b'Nospin::kloop kx ky kz:0/1\n'
        last = b'Nospin::kloop kx ky kz:1/1\n'
        stages = b'start\n'

        def check(data):
            return trap.progress(data, False, 'off', 3)

        self.assertEqual(check(stages + first + last), check(stages + last + first))
        self.assertNotEqual(check(first + last), check(stages + last + first))
        for data in (first, first + last + last, first + first, first + last.replace(b'Nospin', b'Colliner')):
            with self.subTest(data=data), self.assertRaises(ValueError):
                check(data)

    def test_rejection_has_no_shell_hooks_or_side_effects(self):
        def simulate(argv, cwd, env, input, capture_output):
            self.assertNotIn('BASH_ENV', env)
            self.assertEqual(env['TMPDIR'], str(cwd))
            self.assertEqual(input, b'invalid\n')
            return subprocess.CompletedProcess(argv, 1, b'Enter the .out file!!\n', b'')

        with patch.object(subprocess, 'run', side_effect=simulate) as commands:
            trap.observe(self.output / 'reject', ['convert'], b'output', False, 'invalid', 0, 0)
            with self.assertRaisesRegex(ValueError, 'simple absolute'):
                trap.observe(self.output / 'two names', ['convert'], b'output', False, 'invalid', 0, 0)
            self.assertEqual(commands.call_count, 1)

    def test_incomplete_energy_or_residual_files_fail(self):
        (self.output / 'sample.out').write_bytes(b'original')
        target = self.output / 'sample'
        target.mkdir(mode=0o700)
        (target / 'sample.out').write_bytes(b'original')
        (target / 'sample.MXstructure').write_bytes(
            b'Structure file of BoltzTrap2 for OpenMX\n1 0 0\n0 1 0\n0 0 1\n1\nC 0 0 0\n')
        energy = target / 'sample.MXenergy'
        stream = b'Energy file of BoltzTrap2 for OpenMX\n1 1 -0.2 1\n0 0 0 1\n-0.7\n'

        def check():
            return trap.output_files(self.output, True, 'on', 1, 1, regression.sha(b'original'))

        for data in (b'1 1 -0.2 1\n', stream.replace(b'-0.2 1', b'-0.2 0'), stream.replace(b'1 1', b'2 1')):
            energy.write_bytes(data)
            with self.subTest(data=data), self.assertRaises(ValueError):
                check()
        energy.write_bytes(stream)
        self.assertEqual(check()['MXenergy'], regression.sha(stream))
        (target / 'sample.energyup').touch()
        with self.assertRaises(ValueError):
            check()

    def test_race_replay_is_recorded_and_must_match_the_rust_results(self):
        row = {}
        reference = ({'MXenergy': 'first'}, b'ok', [], b'')
        candidate = ({'MXenergy': 'other'}, b'ok', [], b'')
        results = [trap.EnergyRace('conflicting files'), reference, candidate]
        with (patch.object(trap, 'observe', side_effect=results) as run,
              self.assertRaisesRegex(ValueError, 'Different converter files')):
            trap.compare_case(row, self.output, self.root / 'MX_TRAP2.sh', self.root / 'convert', b'data', 'on', 2, 1)
        self.assertEqual(run.call_count, 3)
        self.assertIn('original_race', row)
        self.assertFalse((self.output / 'touch-finished').exists())


if __name__ == '__main__':
    unittest.main()
