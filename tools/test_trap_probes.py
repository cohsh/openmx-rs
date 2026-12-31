"""Exercise the BoltzTraP checks without invoking the converters or a shell."""
import json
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

    def test_trace_goes_to_its_own_descriptor_with_the_row_marker(self):
        def simulate(argv, cwd, env, input, capture_output, pass_fds):
            # Only the trace descriptor is inherited, and the marker names the source and the row.
            self.assertEqual((env['BASH_XTRACEFD'], pass_fds), ('7', [7]))
            self.assertEqual(env['PS4'], '+ port-xtrace ${BASH_SOURCE} ${LINENO} ')
            self.assertNotIn('BASH_ENV', env)
            return subprocess.CompletedProcess(argv, 1, b'Enter the .out file!!\n', b'')

        with patch.object(subprocess, 'run', side_effect=simulate) as commands:
            trap.observe(self.output / 'traced', ['convert'], b'output', False, 'invalid', 0, 0, trace=7)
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

    def test_command_lines_skip_structure_and_reject_split_commands(self):
        script = (b'#! /bin/csh\n\necho start   # note\nif [ `expr $n % 2` == 0 ] ; then  ##if 1\n rm $name.energy &\n'
                  b'else ###else 1\nfor i in `seq 0 $n`\ndo\nwait\ndone &\nfi  #fi 1\nexit 0\n')
        self.assertEqual(trap.command_lines(script), {3, 4, 5, 7, 9, 12})
        for row in (b'echo one \\', b"echo 'one", b'value=$(seq 1 2', b'cat << EOF', b'while read row', b'convert() {',
                    b'case $n in', b'{ wait; }', b'[[ $n == 1 ]]',
                    # A row with a list or a block gives one line number to commands that need not all run.
                    b'a && b', b'a || b', b'a ; b', b'if c ; then x ; fi', b'for i in 1 2 ; do x ; done', b'then x',
                    b'else x', b'do x', b'fi x', b'done | sort', b'cmd | while read row', b'a | { b; }', b'else#x',
                    # Quoted text may hide neither an open quote nor a substitution.
                    b'echo "it\'s" \'open', b'x="$(a; b)"', b'x="`a`"', b'x=`a; b`'):
            with self.subTest(row=row), self.assertRaisesRegex(ValueError, 'line 2'):
                trap.command_lines(b'wait\n' + row + b'\n')
        for row in (b"echo 'x ; y && z'", b'echo "it\'s" # c', b'a | b &', b'n=$(grep "a b" $f | awk \'{s=1; print s}\')',
                    b'a=$#', b'echo a\\;b'):
            with self.subTest(row=row):
                self.assertEqual(trap.command_lines(b'wait\n' + row + b'\n'), {1, 2})

    def test_trace_keeps_only_announced_script_lines(self):
        script = self.root / 'MX_TRAP.sh'
        mark = b'port-xtrace %s ' % os.fsencode(script)
        data = (b'+ ' + mark + b'5 echo -e start\n++ ' + mark + b'13 grep .out\nstart text 99 \n'
                b'+ port-xtrace  3 gate=fifo\n+ port-xtrace environment 2 command rm sample\n'
                # A long record of one worker can enclose the complete record of another.
                b"+ " + mark + b"120 value='first\n+ " + mark + b"185 wait\nlast'\n")
        self.assertEqual(trap.traced_lines(data, script), {5, 13, 120, 185})
        self.assertEqual(trap.traced_lines(data, self.root / 'MX_TRAP2.sh'), set())

    def test_traced_replay_must_reproduce_the_compared_run(self):
        script = self.root / 'MX_TRAP.sh'
        result = ({'energy': 'first'}, b'ok', [], b'')
        commands = []

        def simulate(folder, command, *case, trace=None):
            commands.append((folder.name, command[len(trap.BASH):]))
            if trace is None:
                return result
            self.assertEqual(command[len(trap.BASH)], '-x')
            os.write(trace, b'+ port-xtrace %s 24 rm sample.energy\n' % os.fsencode(script))
            return replay

        replay = result
        row = {}
        with patch.object(trap, 'observe', side_effect=simulate):
            trap.compare_case(row, self.output, script, self.root / 'convert', b'data', 'off', 2, 1)
            self.assertEqual(row['lines'], [24])
            self.assertEqual([name for name, _ in commands], ['upstream', 'rust', 'traced'])
            self.assertEqual(commands[2][1], ['-x', script])
            replay = ({'energy': 'other'}, b'ok', [], b'')
            (self.output / 'traced.xtrace').unlink()
            with self.assertRaisesRegex(ValueError, 'Traced replay differs'):
                trap.compare_case({}, self.output, script, self.root / 'convert', b'data', 'off', 2, 1)

    def test_traced_replay_without_a_script_record_fails(self):
        result = ({'energy': 'first'}, b'ok', [], b'')
        with (patch.object(trap, 'observe', return_value=result),
              self.assertRaisesRegex(ValueError, 'Missing shell trace')):
            trap.compare_case({}, self.output, self.root / 'MX_TRAP.sh', self.root / 'convert', b'data', 'off', 2, 1)

    def test_coverage_counts_only_lines_of_matched_cases(self):
        (self.output / 'MX_TRAP.sh').write_bytes(b'wait\nif [ $n = 0 ] ; then\necho zero\nelse\necho other\nfi\n')
        rows = [dict(case=1, script='MX_TRAP.sh', lines=[1, 2, 3]),
                dict(case=2, script='MX_TRAP.sh', lines=[1, 2, 5], error='Different converter files'),
                dict(case=3, script='MX_TRAP2.sh', lines=[4])]

        def measure():
            (self.output / 'results.jsonl').write_text(''.join(json.dumps(row) + '\n' for row in rows))
            trap.coverage(self.output, ['MX_TRAP.sh'])
            return json.loads((self.output / 'coverage.json').read_text())['MX_TRAP.sh']

        report = measure()
        self.assertEqual((report['total'], report['hit'], report['complete']), (4, 3, False))
        self.assertEqual((report['missing'], report['failed'], report['failed_only']), ([5], [2], [5]))
        rows[1] = dict(case=2, script='MX_TRAP.sh', lines=[1, 2, 4, 5])
        report = measure()
        self.assertEqual((report['hit'], report['complete'], report['unexpected']), (4, False, [4]))
        # Every command row reached by matching cases, and a row that failed before it named its script.
        rows[1:] = [dict(case=2, script='MX_TRAP.sh', lines=[1, 2, 5]), dict(case=3, error='Missing binary')]
        report = measure()
        self.assertEqual((report['hit'], report['complete'], report['missing'], report['unexpected']),
                         (4, True, [], []))

    def test_variants_reach_each_lattice_and_temperature_form(self):
        rows = b''.join(b'   kloop=%d\n   0.1 0.2\n' % i for i in range(20))
        for name, unit in (('Graphite4', b'Ang'), ('Crys-MnO', b'AU'), ('GaAs', b'Ang')):
            (self.output / f'{name}.out').write_bytes(
                b'Atoms.SpeciesAndCoordinates.Unit   ' + unit + b'\nAtoms.UnitVectors.Unit   ' + unit + b' # Ang|AU\n'
                b'<Atoms.UnitVectors\n 1 0 0\n 0 2 0\n 0 0 3\nAtoms.UnitVectors>\n'
                b'scf.ElectronicTemperature  300.0\n' + rows)
        cases = trap.examples(self.output)
        self.assertEqual(list(cases), ['Graphite4', 'Crys-MnO', 'GaAs', 'odd', 'odd-unit', 'Crys-MnO-vectors',
                                       'Crys-MnO-unit', 'Graphite4-vectors', 'Graphite4-unit', 'default', 'reject'])
        for name, base, unit in (('odd', 'GaAs', b'Ang'), ('Crys-MnO-vectors', 'Crys-MnO', b'AU'),
                                 ('Graphite4-vectors', 'Graphite4', b'Ang')):
            data = cases[name][0]
            self.assertTrue(data.endswith(b'a1 =  1 0 0\na2 =  0 2 0\na3 =  0 0 3\n'))
            self.assertIn(b'\n# scf.ElectronicTemperature  300.0\n', data)
            self.assertIn(b'Atoms.UnitVectors.Unit   ' + unit + b' #', data)
            self.assertEqual(cases[name][1:], (cases[base][1], 9 if name == 'odd' else cases[base][2], cases[base][3]))
        for name, unit in (('odd-unit', b'AU'), ('Crys-MnO-unit', b'Ang'), ('Graphite4-unit', b'AU')):
            data = cases[name][0]
            self.assertNotIn(b'scf.ElectronicTemperature', data)
            self.assertNotIn(b'a1 =', data)
            self.assertIn(b'Atoms.UnitVectors.Unit   ' + unit + b' #', data)
            # Only the lattice unit changes.
            self.assertIn(b'Atoms.SpeciesAndCoordinates.Unit   ' + {b'AU': b'Ang', b'Ang': b'AU'}[unit] + b'\n', data)
        for name in ('odd', 'odd-unit'):
            self.assertEqual(cases[name][0].count(b'kloop='), 18)
        self.assertEqual(cases['default'][0], cases['Graphite4'][0].replace(b'scf.ElectronicTemperature  300.0\n', b''))
        self.assertEqual(cases['reject'], (cases['Graphite4'][0], 'invalid', 0, 0))


if __name__ == '__main__':
    unittest.main()
