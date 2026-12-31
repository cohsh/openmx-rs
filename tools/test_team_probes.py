"""Small synthetic observations for the single-rank OpenMP entry probes."""
import inspect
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
import team_probes
from test_compare_scf import ONE


def vector(label, size):
    return f'D {label} {size}' + (' ' + ONE) * size


def overlap(rust):
    # Two atoms in reversed local order with one and two orbitals respectively.
    rows = ['PROFILE 1 0 1 2 2', f'WORKER 0 9 {4 if rust else 0}', 'CLOCK 2 2']
    for pair in [(1, 2, 0, 2, 1, 1), (1, 2, 1, 1, 1, 2), (2, 1, 0, 1, 2, 2), (2, 1, 1, 2, 2, 1)]:
        rows.append('PAIR ' + ' '.join(map(str, pair)))
        for label, count in [('OLP', 4), ('H0', 4), ('OLP_L', 3)]:
            for k in range(count):
                for i in range(pair[4]):
                    rows.append(f'{label} {k} {i}[{pair[5]}]' + ' 0x1p+0' * pair[5])
    return '\n'.join([*rows, 'END 4 99', ''])


def observation(name, threads):
    profile = f'PROFILE 1 0 {threads} 1 1'
    rows = []

    def workers(team, counters):
        rows.extend(f'WORKER {team} {i} {counters}' for i in range(threads))

    if name == 'truncation':
        rows.extend([profile, 'I M2G 1 1'])
        frames = [1, 1, 1, 2, 2, 1]
        for site, calls in enumerate(frames):
            rows.extend(f'FRAME {site} {call}' for call in range(1, calls + 1))
        rows.extend(['RETURNED_TRUNCATION 1 1 1 1 2 3 4', vector('Cell_Gxyz', 3),
                     'I GridN_Atom 1 1', 'I GridListAtom 1 0', 'I CellListAtom 1 0', 'I MGridListAtom 1 0',
                     'GRID_PARTITIONS 1 1 1 1 1'])
        for direction in ('A2B', 'B2C', 'B2D'):
            rows.extend([f'COMM {direction}', 'I send 1 0', 'I receive 1 0', 'I send-index 0', 'I receive-index 0'])
        for site, calls in enumerate(frames):
            workers(site, f'{calls} 0 0 0 0 0')
        rows.extend(['COVERAGE 1 0', 'END 11 3'])
    elif name == 'Force':
        rows.extend([profile + ' 0 0', 'FLAGS 0 1 1 0 0 0 0 2 1', 'INPUT', 'MEMORY 128 Force: Hx'])
        for site in range(11):
            rows.append(f'TEAM {site} 717 0 0 {threads}')
            workers(site, f'1 {int(threads > 1)}' + ' 0' * 12)
        rows.extend(['RETURNED_FORCE', 'FORCE_ATOM 1 1', vector('Gxyz17', 3), vector('Gxyz41', 3),
                     'PROJECTOR_BLOCK 1 0 1 0', 'F DS_VNA 1 3f800000', 'I FNAN0 1 0',
                     'I F_Snd_Num_WK 1 0', 'I F_Rcv_Num_WK 1 0', 'COVERAGE 11 0 0 0 0 0 0', 'END 6 1 3'])
    elif name == 'Stress':
        rows.extend([profile + ' 1 0 0 0', 'FLAGS 0 1 1 1 0 0 0 1 1', 'REDUCTION_ORDER worker-ascending',
                     f'TEAM 0 2260 0 0 {threads}'])
        workers(0, f'1 {int(threads > 1)}' + ' 0' * 11)
        order = ' '.join(map(str, range(threads)))
        rows.extend([f'MERGE_ORDER 0 {threads} {order}', 'RETURNED_STRESS', vector('Stress_Tensor', 9),
                     vector('Gxyz41', 3), 'END 12 1 0 0'])
    else:
        rows.extend([profile + ' 0 0 1 1', 'FLAGS 0 1 1 1 1 0 0 0 1 0 1 590', vector('ECE_before', 20),
                     'FORCES before', vector('Gxyz17', 3), vector('Stress_before', 9), 'JOIN 0 1011 1 1 0'])
        workers(0, f'0 0 1 {int(threads > 1)} 0 0 0 0')
        rows.extend([vector('ECE_after', 20), 'FORCES after', vector('Gxyz17', 3), vector('Stress_after', 9),
                     vector('EH0_scaling', 1), vector('Vxc_Grid_B', 1), vector('RefVxc_Grid_B', 1), 'END 67 1 0 0 0'])
    return '\n'.join(rows) + '\n'


class TeamProbes(unittest.TestCase):
    def setUp(self):
        self.work = workspace(self)
        self.streams = [self.work / name for name in ('original', 'candidate')]

    def test_link_matches_compiled_wrapper_symbols(self):
        for rust in (False, True):
            clock = 'port_dtime' if rust else 'dtime'
            names = ['Force', 'GOMP_parallel', 'malloc', 'free', 'port_malloc', clock, '__printf_chk']
            table = ''.join(f'__wrap_{symbol} T 0 0\n' for symbol in names)
            with patch.object(regression, 'execute') as compiler, patch('subprocess.check_output', return_value=table):
                flags = team_probes.link_probe('Force', self.work, 'mpicc -O0', self.work, {}, rust)
            self.assertEqual('-DPORT_RUST' in compiler.call_args.args[0], rust)
            self.assertEqual('-Wl,--wrap=port_malloc' in flags, rust)
            self.assertIn(f'-Wl,--wrap={clock}', flags)
            self.assertIn('-Wl,--wrap=__printf_chk', flags)
            self.assertIn('-Wl,--undefined=Force', flags)

    def test_all_four_profiles_require_matching_complete_data(self):
        for name in team_probes.DEFAULT_NAMES:
            with self.subTest(name=name):
                stream = observation(name, 2)
                for path in self.streams:
                    path.write_text(stream)
                team_probes.compare(name, 2, *self.streams)
                self.streams[1].write_text(stream.replace(ONE, '8000000000000000', 1))
                with self.assertRaisesRegex(ValueError, 'reference .*candidate'):
                    team_probes.compare(name, 2, *self.streams)
                for bad in (stream + 'END 0\n', stream.replace(ONE, '7ff0000000000000'),
                            stream.replace('WORKER 0 1', 'WORKER 0 0'), stream.replace('PROFILE 1 0 2', 'PROFILE 1 0 4'),
                            stream.replace('\nEND ', '\nEND 0 ')):
                    for path in self.streams:
                        path.write_text(bad)
                    with self.assertRaises(ValueError):
                        team_probes.compare(name, 2, *self.streams)

    def test_ordered_merges_cannot_be_replaced_by_an_uncontrolled_run(self):
        for path in self.streams:
            path.write_text(observation('Stress', 2).replace('MERGE_ORDER 0 2 0 1', 'MERGE_ORDER 0 2 1 0'))
        with self.assertRaisesRegex(ValueError, 'worker-ascending'):
            team_probes.compare('Stress', 2, *self.streams)

    def test_identical_malformed_records_fail_on_both_sides(self):
        for name in team_probes.DEFAULT_NAMES:
            stream = observation(name, 2)
            rows = stream.splitlines()
            worker = next(row for row in rows if row.startswith('WORKER '))
            final_vector = next(row for row in reversed(rows) if row.startswith('D '))
            for bad in (stream.replace(worker, worker.rsplit(' ', 1)[0]), stream.replace(worker, worker + ' 1'),
                        stream.replace(worker, 'WORKER 0 0 invalid'), stream.replace(worker, worker + '\nUNKNOWN 1'),
                        stream.replace(final_vector, final_vector.replace(final_vector.split()[1], 'other')),
                        stream.replace(rows[-2] + '\n', ''), stream.removesuffix(rows[-1] + '\n'), stream[:-1]):
                with self.subTest(probe=name, size=len(bad)):
                    for path in self.streams:
                        path.write_text(bad)
                    with self.assertRaises(ValueError):
                        team_probes.compare(name, 2, *self.streams)

    def test_overlap_wrapper_inventory_and_single_worker_reference(self):
        self.assertEqual(team_probes.DEFAULT_NAMES, ('Force', 'Stress', 'Total_Energy', 'truncation'))
        self.assertIn('Set_OLP_Kin', team_probes.NAMES)
        for rust in (False, True):
            clock = 'port_dtime' if rust else 'dtime'
            symbols = ['Set_OLP_Kin', 'GOMP_critical_start', clock, 'rand']
            table = [f'__wrap_{symbol} T 0 0\n' for symbol in symbols]
            with patch.object(regression, 'execute') as compiler, patch(
                    'subprocess.check_output', side_effect=[''.join(table), ''.join(table[:-1])]):
                flags = team_probes.link_probe('Set_OLP_Kin', self.work, 'mpicc -DNDEBUG', self.work, {}, rust)
                args = compiler.call_args.args[0]
                self.assertGreater(args.index('-UNDEBUG'), args.index('-DNDEBUG'))
                self.assertEqual('-DPORT_RUST' in args, rust)
                for symbol in symbols:
                    self.assertIn(f'-Wl,--wrap={symbol}', flags)
                with self.assertRaisesRegex(ValueError, 'wrapper'):
                    team_probes.link_probe('Set_OLP_Kin', self.work, 'mpicc', self.work, {}, rust)
        with self.assertRaisesRegex(ValueError, '--threads 1'):
            team_probes.validate_threads(team_probes.NAMES, [1, 2])

    def test_overlap_requires_exact_matrix_values_and_distinct_clock_counts(self):
        for rust, path in enumerate(self.streams):
            path.write_text(overlap(rust))
        result = team_probes.compare('Set_OLP_Kin', 1, *self.streams)
        self.assertEqual(result['clock_locks'], [0, 4])
        self.assertEqual(result['end'], [4, 99])
        with self.assertRaisesRegex(ValueError, '--threads 1'):
            team_probes.compare('Set_OLP_Kin', 2, *self.streams)
        self.streams[1].write_text(overlap(True).replace('0x1p+0', '-0x1p+0', 1))
        with self.assertRaisesRegex(ValueError, 'reference .*candidate'):
            team_probes.compare('Set_OLP_Kin', 1, *self.streams)
        for rust in (False, True):
            for path in self.streams:
                path.write_text(overlap(rust))
            with self.assertRaisesRegex(ValueError, 'critical'):
                team_probes.compare('Set_OLP_Kin', 1, *self.streams)

    def test_overlap_rejects_the_same_bad_record_in_both_links(self):
        for old, new in [
            ('WORKER 0 9', 'WORKER 0 8'), ('CLOCK 2 2', 'CLOCK 2 1'), ('PROFILE 1', 'PROFILE 2'),
            ('PAIR 1 2 0 2', 'PAIR 1 2 0 1'), ('PAIR 2 1 1 2', 'PAIR 2 1 2 2'),
            ('PAIR 1 2 1 1 1 2', 'PAIR 1 2 1 1 1 1'), ('H0 1 0', 'H0 0 0'),
            ('OLP_L 2 0[1] 0x1p+0\n', ''), ('0x1p+0', 'nan'), ('[1]', '[2]'),
            ('END 4 99', 'END 4 98'), ('END 4 99\n', ''), ('END 4 99\n', 'END 4 99\nEXTRA\n'),
        ]:
            with self.subTest(old=old, new=new):
                for rust, path in enumerate(self.streams):
                    stream = overlap(rust)
                    self.assertIn(old, stream)
                    path.write_text(stream.replace(old, new, 1))
                with self.assertRaises(ValueError):
                    team_probes.compare('Set_OLP_Kin', 1, *self.streams)

    def test_fine_correction_requires_each_force_fold(self):
        name = 'Total_Energy'
        text = observation(name, 1).replace('1 0 0 0 1 0 1 590', '1 0 0 1 1 0 1 590')
        before = 'FINE 1 1\nFORCES fine_fold\n' + vector('Gxyz17', 3) + '\n' + vector('Gxyz41', 3) + '\n'
        text = text.replace('D ECE_after', before + 'D ECE_after')
        text = text.replace('D Stress_after', vector('Gxyz41', 3) + '\nD Stress_after')
        text = text.replace('END 67 1 0 0 0', 'END 76 1 0 1 0')
        for path in self.streams:
            path.write_text(text)
        team_probes.compare(name, 1, *self.streams)
        for path in self.streams:
            path.write_text(text.replace('FORCES fine_fold\n', ''))
        with self.assertRaisesRegex(ValueError, 'Incomplete|Missing'):
            team_probes.compare(name, 1, *self.streams)

    def linked_pair(self):
        """One input, a data directory and a pair whose record names the synchronized original."""
        source = self.work / 'single.dat'
        source.write_bytes(b'case')
        pair = self.work / 'pair'
        pair.mkdir(mode=0o700)
        data = self.work / 'reference' / 'DFT_DATA19'
        data.mkdir(parents=True)
        self.enterContext(patch.dict(os.environ, OPENMX_REFERENCE=str(data.parent)))
        self.enterContext(patch.object(regression, 'require_step'))
        binaries = [pair / 'upstream', pair / 'rust']
        self.enterContext(patch.object(regression, 'checked_pair', return_value=(binaries, ['a', 'b'], data)))
        control = pair / team_probes.CONTROL
        control.write_bytes(b'synchronized')
        results = self.work / 'results'
        results.mkdir(mode=0o700)

        def record(name):
            (pair / 'build.json').write_text(json.dumps(
                {'probe': name, 'sources': regression.source_digest(),
                 'binaries': {team_probes.CONTROL: regression.file_sha(control)}}))

        return source, pair, data, binaries, control, results, record

    def test_real_entry_uses_its_requested_team_and_an_isolated_working_directory(self):
        source, pair, data, binaries, control, results, record = self.linked_pair()

        def simulate(argv, *, cwd, env, stdout, stderr):
            self.assertEqual((cwd / 'single.dat').read_bytes(), b'case')
            self.assertEqual((cwd.parent / 'DFT_DATA19').resolve(), data)
            if name == 'Set_OLP_Kin':
                self.assertEqual(argv[-2:], ['-nt', '1'])
                self.assertEqual(env['OPENMX_OLP_SNAPSHOT'], str(cwd / 'C.state'))
                (cwd / 'C.state.rank0').write_text(overlap(cwd.name == 'rust'))
                stdout.write(b'PORT_SET_OLP_RETURNED\n')
                return
            early = name == 'truncation'
            snapshot = env['OPENMX_TRUNCATION_SNAPSHOT' if early else 'OPENMX_FORCE_ENERGY_SNAPSHOT']
            threads = int(argv[-1] if early else env['OPENMX_FORCE_ENERGY_WORKERS'])
            self.assertEqual(argv[-2:], ['-nt', str(threads) if early else '1'])
            self.assertEqual(env['OMP_NUM_THREADS'], argv[-1])
            if name == 'Stress':
                self.assertEqual(env['OPENMX_STRESS_REDUCTION_ORDER'], 'worker-ascending')
            Path(snapshot + '.rank0').write_text(observation(name, threads))
            stdout.write(b'PORT_TRUNCATION_RETURNED: finite entry fixture; SCF not executed\n' if early
                         else b'PORT_STRESS_RETURNED: finite prefix\n')

        for name in ('Stress', 'truncation', 'Set_OLP_Kin'):
            counts = [1] if name == 'Set_OLP_Kin' else [1, 2, 4]
            record(name)
            output = results / name
            with patch.object(regression, 'execute', side_effect=simulate) as execute:
                team_probes.run(pair, output, [source], name, counts, 2)
            # Stress also runs its synchronized original.
            programs = 3 if name == 'Stress' else 2
            self.assertEqual(execute.call_count, programs * len(counts))
            self.assertEqual({call.args[0][0] for call in execute.call_args_list},
                             {*binaries, control} if name == 'Stress' else set(binaries))
            rows = list(map(json.loads, (output / 'results.jsonl').read_text().splitlines()))
            self.assertEqual([row['threads'] for row in rows], counts)
            self.assertFalse(any('original_race' in row for row in rows))
            # Only a unit with a synchronized control records the outcome of the unmodified original.
            self.assertEqual([row.get('original_matched') for row in rows],
                             [True] * 3 if name == 'Stress' else [None] * len(counts))
            if name == 'Set_OLP_Kin':
                self.assertNotEqual(rows[0]['snapshot_sha256'], rows[0]['rust_snapshot_sha256'])
            self.assertTrue(json.loads((output / 'summary.json').read_bytes())['passed'])
        record('Stress')
        control.write_bytes(b'another build')
        with self.assertRaisesRegex(ValueError, 'differs from the build record'):
            team_probes.run(pair, results / 'changed', [source], 'Stress', [1], 1)

    def test_only_larger_teams_of_the_unmodified_original_may_differ(self):
        source, pair, _, _, _, results, record = self.linked_pair()
        record('Stress')
        changed = {}

        def simulate(argv, *, cwd, env, stdout, stderr):
            threads = int(env['OPENMX_FORCE_ENERGY_WORKERS'])
            if changed.get((cwd.name, threads)) == 'abort':
                raise subprocess.CalledProcessError(134, argv)
            if changed.get((cwd.name, threads)) == 'unwritable':
                raise OSError(122, 'Disk quota exceeded')
            data = observation('Stress', threads)
            if (cwd.name, threads) in changed:
                data = data.replace(ONE, '3ff0000000000001', 1)
            Path(env['OPENMX_FORCE_ENERGY_SNAPSHOT'] + '.rank0').write_text(data)
            stdout.write(b'PORT_STRESS_RETURNED: finite prefix\n')

        def run(label):
            output = results / label
            with patch.object(regression, 'execute', side_effect=simulate):
                team_probes.run(pair, output, [source], 'Stress', [1, 2, 4], 1)
            return list(map(json.loads, (output / 'results.jsonl').read_text().splitlines()))

        changed.update({('upstream', 2): 'value', ('upstream', 4): 'abort'})
        rows = run('races')
        self.assertEqual(['original_race' in row for row in rows], [False, True, True])
        self.assertEqual([row['original_matched'] for row in rows], [True, False, False])
        self.assertIn('Line 9 field 3', rows[1]['original_race'])
        self.assertFalse(any('error' in row for row in rows))
        # A run that could not start or write is no property of the original.
        for case, kind in ((('upstream', 1), 'value'), (('synchronized', 2), 'value'), (('rust', 4), 'value'),
                           (('upstream', 2), 'unwritable'), (('upstream', 4), 'unwritable')):
            changed.clear()
            changed[case] = kind
            with self.subTest(case=case, kind=kind), self.assertRaisesRegex(ValueError, 'Failed cases'):
                run('-'.join(map(str, (*case, kind))))
            rows = list(map(json.loads, (results / '-'.join(map(str, (*case, kind))) / 'results.jsonl')
                            .read_text().splitlines()))
            self.assertFalse(any('original_race' in row for row in rows))

    def test_control_serializes_exactly_the_recorded_shared_loops(self):
        import Stress_openmp
        import Total_Energy_openmp

        loops = team_probes.SHARED_LOOPS
        self.assertEqual({line: len(scopes) for line, scopes in Stress_openmp.SHARED_I.items()},
                         {line: len(lines) for line, lines in loops['Stress'].items()})
        record = inspect.getsource(Total_Energy_openmp.restore)
        self.assertIn("line == 1891", record)
        self.assertIn("region.serialize_loops('i', 30781)", record)
        self.assertEqual(loops['Total_Energy'], {1891: (1916,)})
        region = b'#pragma omp parallel shared(My_sumr,Dr) private(OMPID,ir,ia,sumt)'
        loop = b'\t  for (i=0; i<(FNAN[Gc_AN]+1); i++){'
        for name, regions in loops.items():
            rows = [b''] * 1920
            lines = sorted(line for group in regions.values() for line in group)
            for line in regions:
                rows[line - 1] = region
            for line in lines:
                rows[line - 1] = loop
            result = team_probes.synchronized(name, b'\n'.join(rows)).split(b'\n')
            # One row before each recorded loop and nothing else.
            added = [line - 1 + k for k, line in enumerate(lines)]
            self.assertEqual([i for i, row in enumerate(result) if row == b'#pragma omp critical(port_shared_i)'],
                             added)
            self.assertEqual([row for i, row in enumerate(result) if i not in added], rows)
        rows = [b''] * 1920
        rows[1890], rows[1915] = region, loop
        for line, row in ((1891, region.replace(b'ir,ia', b'ir,i,ia')), (1891, region.replace(b'ir,ia', b'ir, i ,ia')),
                          (1891, b'#pragma omp parallel for'), (1916, b'\t  for (j=0; j<3; j++){')):
            broken = list(rows)
            broken[line - 1] = row
            with self.subTest(row=row), self.assertRaisesRegex(ValueError, f'line {line} of Total_Energy.c'):
                team_probes.synchronized('Total_Energy', b'\n'.join(broken))

    def test_control_build_must_change_only_the_synchronized_object(self):
        source = self.work / 'source'
        (source / 'elpa').mkdir(parents=True)
        unit = b'\n'.join([b''] * 1890 + [b'#pragma omp parallel shared(My_sumr,Dr) private(OMPID,ir,ia,sumt)']
                          + [b''] * 24 + [b'\t  for (i=0; i<(FNAN[Gc_AN]+1); i++){', b''])
        for name, data in (('Total_Energy.c', unit), ('Total_Energy.o', b'object'), ('Force.o', b'force'),
                           ('elpa/real.o', b'kernel')):
            (source / name).write_bytes(data)
        copy = team_probes.control_source('Total_Energy', source, self.work)
        self.assertEqual(copy, self.work / 'synchronized')
        self.assertEqual((copy / 'Total_Energy.c').read_bytes().count(b'#pragma omp critical(port_shared_i)'), 1)
        # The object of the changed unit is gone, so that make has to compile it again.
        self.assertFalse((copy / 'Total_Energy.o').exists())
        self.assertEqual((source / 'Total_Energy.o').read_bytes(), b'object')
        symbols = 'GOMP_critical_name_start U\nGOMP_parallel U\n'
        with patch.object(subprocess, 'check_output', side_effect=lambda *args, **kwargs: symbols) as nm:
            with self.assertRaises(FileNotFoundError):
                team_probes.check_control('Total_Energy', source, copy, {})
            (copy / 'Total_Energy.o').write_bytes(b'object')
            with self.assertRaisesRegex(ValueError, 'change only Total_Energy.o'):
                team_probes.check_control('Total_Energy', source, copy, {})
            (copy / 'Total_Energy.o').write_bytes(b'synchronized object')
            team_probes.check_control('Total_Energy', source, copy, {})
            self.assertEqual(nm.call_args.args[0], ['nm', '-u', '-P', copy / 'Total_Energy.o'])
            (copy / 'elpa/real.o').write_bytes(b'another kernel')
            with self.assertRaisesRegex(ValueError, 'change only Total_Energy.o'):
                team_probes.check_control('Total_Energy', source, copy, {})
            (copy / 'elpa/real.o').write_bytes(b'kernel')
            symbols = 'GOMP_critical_start U\nGOMP_parallel U\n'
            with self.assertRaisesRegex(ValueError, 'change only Total_Energy.o'):
                team_probes.check_control('Total_Energy', source, copy, {})


if __name__ == '__main__':
    unittest.main()
