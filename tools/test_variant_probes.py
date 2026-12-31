"""Exercise the source-variant controls with synthetic records and mocked compilers."""
import json
import os
from pathlib import Path
import shutil
import struct
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_support import joined_counters, workspace
import gcov_report
import regression
import variant_probes as probes


class VariantProbes(unittest.TestCase):
    def setUp(self):
        self.root = workspace(self)
        self.log = self.root / 'run.log'

    def test_same_observer_and_distinct_providers(self):
        with patch.object(regression, 'execute') as compile_object:
            c, rust, labels = probes.link_variants(self.root, 'mpicc -O0', self.root, {})
        self.assertEqual(compile_object.call_count, len(probes.NAMES) + 1)
        self.assertEqual(c[0], rust[0])
        self.assertEqual(labels[1:], list(probes.NAMES))
        for name in probes.WRAPPED:
            self.assertIn('-Wl,--wrap=' + name, c)
            self.assertIn('-Wl,--wrap=' + name, rust)
        for call in compile_object.call_args_list[1:]:
            command = call.args[0]
            self.assertIn(str(command[-1]), c)
            self.assertNotIn(str(command[-1]), rust)
            defines = [arg.split('=')[1] for arg in command if isinstance(arg, str) and arg.startswith('-D')]
            self.assertTrue(defines)
            for entry in defines:
                self.assertIn('-Wl,--undefined=' + entry, rust)
            self.assertNotIn('--coverage', command)
        with patch.object(regression, 'execute') as compile_object:
            probes.link_variants(self.root, 'mpicc -O0', self.root, {}, gcov_report.INSTRUMENTED)
        observer, *units = (call.args[0] for call in compile_object.call_args_list)
        self.assertFalse(set(gcov_report.INSTRUMENTED) & set(observer))
        for command in units:
            self.assertLess(set(gcov_report.INSTRUMENTED), set(command))

    def test_instrumented_replay_must_reproduce_each_compared_case(self):
        reference = self.root / 'reference'
        (reference / 'DFT_DATA19').mkdir(parents=True)
        self.enterContext(patch.dict(os.environ, OPENMX_REFERENCE=str(reference)))
        folder = self.root / 'output'
        pair = folder / 'pair'
        (pair / 'source').mkdir(parents=True, mode=0o700)
        for directory in (folder, pair):
            directory.chmod(0o700)
        labels = [*regression.OBSERVERS, 'variants']
        (pair / 'build.json').write_text(json.dumps(dict(
            sources=regression.source_digest(), probe='variants', cc='mpicc -O0', fc='mpif90', libs='-lmkl',
            observer_objects={label: regression.sha(label.encode()) for label in labels})))
        unit = probes.HAMILTONIAN
        inputs = [probes.Case(unit, 'cluster-nc', b'input', 3, 4), probes.Case(probes.OCCUPATION + '-2', 'nc-type-1',
                                                                              b'stop', 3, 4, 1)]
        grids = {'met.v0.cube.bin': ((2, 3, 4), 'grid')}
        saved = [dict(case=1, snapshot_sha256=regression.sha(b'input.snapshot'), scf_iterations=7, entries=7,
                      grids=grids), dict(case=2, snapshot_sha256='stopped', entries=1, original_exit='ABC1')]
        (folder / 'results.jsonl').write_text(''.join(json.dumps(row) + '\n' for row in saved))
        compared = folder / '1' / 'upstream'
        compared.mkdir(parents=True)
        for name in ('input.snapshot', 'scf.snapshot'):
            (compared / name).write_bytes(name.encode())
        static = {f'source/{unit}.c': ({('line', 10), ('line', 20)}, set())}
        changed = {}

        def observers(cc, source, work, env):
            self.assertEqual((cc, source), ('mpicc -O0', pair / 'source'))
            for label in regression.OBSERVERS:
                (work / f'{label}.o').write_bytes(label.encode())
            return ['observers']

        def link(source, cc, work, env, flags):
            self.assertEqual((cc, flags), ('mpicc -O0', gcov_report.INSTRUMENTED))
            (work / 'variants.o').write_bytes(changed.get('observer', b'variants'))
            return ['units'], [], ['variants', unit]

        def run(program, directory, name, content, *, variant, counters):
            self.assertEqual((program.name, name, content, variant), ('instrumented', 'variant.dat', b'input', unit))
            directory.mkdir()
            counters.mkdir()
            (counters / 'unit.gcda').touch()
            return {'run.log': 'log', 'input.snapshot': regression.sha(b'input.snapshot'),
                    'scf.snapshot': regression.sha(changed.get('scf', b'scf.snapshot'))}

        def stop(program, directory, case, counters):
            # The original leaves through exit(0), which still writes the counters.
            counters.mkdir()
            if 'silent' not in changed:
                (counters / 'unit.gcda').touch()
            return 'stopped'

        def reports(source, directory, counters=None, objects=None):
            self.assertEqual((source, objects.name), (pair / 'source', 'coverage'))
            return static if counters is None else {f'source/{unit}.c': (static[f'source/{unit}.c'][0], {('line', 10)})}

        joined_counters(self, gcov_report)

        def measure():
            with (patch.object(regression, 'compile_observers', side_effect=observers),
                  patch.object(probes, 'link_variants', side_effect=link),
                  patch.object(regression, 'make_upstream') as make,
                  patch.object(regression, 'observe', side_effect=run),
                  patch.object(probes, 'observe_stop', side_effect=stop),
                  patch.object(probes, 'trace', side_effect=lambda run, case, iterations: dict(
                      entries=iterations, **({} if case.stop else {'grids': grids}))),
                  patch.object(gcov_report, 'reports', side_effect=reports)):
                try:
                    probes.measure(folder, inputs, reference / 'DFT_DATA19', 2)
                finally:
                    if make.called:
                        command = make.call_args.args
                        self.assertEqual(command[2:6], ('mpicc -O0', 'mpif90', '-lmkl --coverage',
                                                        ['observers', 'units']))
                        self.assertEqual(make.call_args.kwargs, dict(rebuild=False))
            return json.loads((folder / 'coverage.json').read_text())[f'source/{unit}.c']

        report = measure()
        self.assertEqual((report['line'], report['complete'], report['missing'], report['failed']),
                         (dict(total=2, hit=1), False, [['line', 20]], []))
        for key, value, message in (('scf', b'other', 'Failed cases'), ('observer', b'other', 'Different observer'),
                                    ('silent', True, 'Failed cases')):
            changed.clear()
            changed[key] = value
            shutil.rmtree(folder / 'coverage')
            (folder / 'coverage.json').unlink(missing_ok=True)
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, message):
                measure()

    def test_inputs_reserve_two_channels_for_general_hubbard_cases(self):
        def system(spin, count):
            return (b'scf.SpinPolarization ' + spin + b'\n1 C 0 0 0 2 2\n'
                    + b''.join(b'%d H 0 0 1 0.5 0.5\n' % i for i in range(2, count+1)))

        inputs = {'Methane.dat': system(b'off', 5), 'Methyl.dat': system(b'on', 4)}
        with patch.object(probes.input_cases, 'cpu_inputs', return_value=inputs):
            cases = list(probes.cases(probes.NAMES))
        self.assertEqual({case.variant for case in cases}, set(probes.NAMES))
        self.assertEqual([case.stop for case in cases if case.stop], [1, 2])
        self.assertEqual(len({(case.variant, case.profile) for case in cases}), len(cases))
        for case in cases:
            if case.variant.startswith(probes.OCCUPATION):
                self.assertEqual(case.content.count(b' OFF\n'), case.atoms)
            if b'scf.DFTU.Type 2' in case.content:
                self.assertIn(case.spin, (1, 3))
                self.assertIn(b'<Hund.J.values', case.content)

    def test_matching_exit_code_alone_is_not_an_observation(self):
        case = probes.Case(probes.OCCUPATION + '-2', 'nc-type-1', b'', 3, 4, 1)
        potential = b'NC_v_eff[8]' + b' 0x1p+0'*8 + b'\n'
        log = b'ENTER %s 1\nSCF_iter 1 read 0 mode stdout\nABC1\n' % case.variant.encode() + potential*16
        self.log.write_bytes(log)
        self.assertEqual(probes.trace(self.root, case, 1)['entries'], 1)
        for bad in (log.replace(b'ABC1', b'ABC2'), log + potential, log.replace(b'ENTER', b'other'),
                    log.replace(b'0x1p+0', b'nan', 1), log + b'The calculation was normally finished.\n'):
            self.log.write_bytes(bad)
            with self.subTest(length=len(bad)), self.assertRaises(ValueError):
                probes.trace(self.root, case, 1)

    def test_collinear_write_and_merged_occupation_section(self):
        case = probes.Case(probes.OCCUPATION + '-0', 'DUAL-0', b'', 0, 1)
        header = b'Occupation Number in LDA+U and Constraint DFT\n' + b'*'*59 + b'\n\n'
        report = self.root / 'met.out'
        report.write_bytes(header + b'Sum = 2.0\nIndividual 2.0\n')
        derivative = b'dSx,dSy,dSz[24]' + b' 0x1p+0'*24 + b'\n'
        log = b''.join(b'ENTER %s %d\nSCF_iter 1 read 0 mode %s\n' % (case.variant.encode(), i, mode) + derivative
                       for i, mode in enumerate((b'stdout', b'write'), 1))
        self.log.write_bytes(log)
        self.assertEqual(probes.trace(self.root, case, 1)['entries'], 2)
        self.log.write_bytes(log.replace(b'write', b'stdout'))
        with self.assertRaises(ValueError):
            probes.trace(self.root, case, 1)
        self.log.write_bytes(log)
        report.write_bytes(header)
        with self.assertRaises(ValueError):
            probes.trace(self.root, case, 1)

    def test_only_undefined_cube_padding_is_excluded(self):
        path = self.root / 'cube'
        heading = (b' SYS1\n' + bytes(1)).ljust(200, b'#') * 2
        data = struct.pack('=i3di3di3di3d6d', *([1, 0., 0., 0.]*4), *([0.0]*6))
        path.write_bytes(heading + data)
        result = probes.cube(path, 1)
        path.write_bytes(heading.replace(b'#', b'?') + data)
        self.assertEqual(probes.cube(path, 1), result)
        path.write_bytes(heading + data[:-8] + struct.pack('=d', 1.0))
        self.assertNotEqual(probes.cube(path, 1), result)
        for bad in (heading[1:] + data, heading + data[:-1], heading + data[:-8] + struct.pack('=d', float('nan'))):
            path.write_bytes(bad)
            with self.assertRaises(ValueError):
                probes.cube(path, 1)


if __name__ == '__main__':
    unittest.main()
