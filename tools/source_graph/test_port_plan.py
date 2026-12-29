"""Planning from the checked-in inventory and translation rules."""
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import port_plan


class PortPlan(unittest.TestCase):
    def inspect(self, upstream):
        with patch.object(port_plan, 'dependencies', return_value={}), redirect_stdout(StringIO()) as output:
            port_plan.main([upstream])
        return json.loads(output.getvalue())

    def test_group_by_upstream_path(self):
        name = 'source/openmx_common.h'
        report = self.inspect(name)
        self.assertEqual(report['shared_inputs']['runtime/source/src/openmx_common.rs'], ['source/openmx_common.c'])
        self.assertEqual(report['regeneration']['requests'], [])
        with redirect_stdout(StringIO()) as output:
            port_plan.main(['--status', report['port_status']])
        row, = [line for line in output.getvalue().splitlines() if line.startswith(name + '\t')]
        self.assertEqual(row.split('\t')[-1].split(','), report['local_files'])

    def test_same_stem_expands_only_for_regeneration(self):
        with redirect_stderr(StringIO()), self.assertRaises(SystemExit):
            port_plan.main(['mpao'])
        report = self.inspect('DFT_DATA19/PAO/mpao.c')
        self.assertEqual(report['local_files'], ['runtime/postprocess/DFT_DATA19/PAO/mpao.rs'])
        plan = report['regeneration']
        self.assertEqual(plan['selectors'], ['mpao'])
        self.assertEqual(plan['additional_inputs'], ['source/expao.c', 'source/gen_defile.c', 'source/mpao.c'])
        pao, = [row for row in plan['requests'] if row['input'] == report['upstream_file']]
        self.assertEqual(pao['frontend_options'], ['--serial-openmp', '--source-directory', 'DFT_DATA19/PAO'])

    def test_shared_input_reader_has_one_generation_request(self):
        path = 'runtime/source/program/Inputtools.rs'
        report = self.inspect('source/Inputtools_kSpin.c')
        self.assertEqual(report['local_files'], [path])
        self.assertIn('source/Inputtools.c', report['shared_inputs'][path])
        self.assertEqual(report['regeneration']['selectors'], ['Inputtools'])
        target, = port_plan.regenerate.chosen(['Inputtools_kSpin'])
        self.assertEqual(target.units, {'Inputtools': (path, ())})

    def test_both_preprocessing_conditions_are_visible(self):
        report = self.inspect('source/FermiLoop.c')
        cases = {row['unit']: row for row in report['regeneration']['requests'] if row['input'] == 'source/FermiLoop.c'}
        self.assertEqual(set(cases), {'FermiLoop', 'SIGMAEK/FermiLoop'})
        self.assertEqual(cases['FermiLoop']['frontend_options'], ['--serial-openmp'])
        sigma = cases['SIGMAEK/FermiLoop']
        self.assertEqual(sigma['frontend_options'], ['--serial-openmp', '--define', 'SIGMAEK'])
        self.assertEqual(sigma['generation_record'], 'raw/kSpin/kSpin/SIGMAEK/FermiLoop/generation.json')
        self.assertEqual(sigma['frontend_log'], 'raw/kSpin/kSpin/SIGMAEK/FermiLoop.log')

    def test_header_product_selects_its_connector(self):
        name = 'source/jx_total_mem.h'
        plan = self.inspect(name)['regeneration']
        self.assertEqual(plan['selectors'], ['jx_total_mem'])
        header, = [row for row in plan['requests'] if row['input'] == name]
        self.assertTrue(header['from_header'])
        self.assertEqual(header['output'], 'runtime/jx/jx_total_mem.rs')
        self.assertEqual(header['connect_log'], 'connected/jx/jx/connect.log')
        self.assertFalse({'frontend_options', 'generation_record', 'frontend_log'}.intersection(header))
        self.assertIn('source/jx_config.c', plan['additional_inputs'])

    def test_diagnostics_match_tool_invocations(self):
        for source in ('Force.c', 'FermiLoop.c', 'frac2xyz.c', 'jx_total_mem.h', 'Unfolding_Bands.c.c'):
            with self.subTest(source=source):
                plan = self.inspect('source/' + source)['regeneration']
                target, = port_plan.regenerate.chosen(plan['selectors'])
                run = Mock(output=Path('output'))
                records = []
                for row in plan['requests']:
                    if row['from_header']:
                        continue
                    records.append(run.output / row['generation_record'])
                    port_plan.regenerate.Run.generate(run, target, row['unit'])
                    run.tool.assert_called_with(run.output / row['frontend_log'], 'port_input.py',
                                                '--output', records[-1].parent, *row['frontend_options'],
                                                Path(row['input']).stem)
                # Stop at the connector invocation, before inspecting any output files.
                run.tool.side_effect = InterruptedError
                with self.assertRaises(InterruptedError):
                    port_plan.regenerate.Run.connect(run, target)
                for row in plan['requests']:
                    log = run.output / row['connect_log']
                    run.tool.assert_called_with(log, row['connector'], '--generation', *records,
                                                '--output', log.parent, *row['connector_options'])

    def test_declarations_literals_and_comments_are_not_calls(self):
        text = 'fn read(); // read()\nlet s = "read()"; obj.read();\nread(CGlobals::value); read();'
        self.assertEqual(port_plan.references(text, {'read'}), ({'read': 3}, {'value'}))

    def test_program_call_sites_and_global_storage(self):
        dft, caller, force = [f'runtime/source/program/{name}.rs' for name in ('DFT', 'openmx', 'Force')]
        common = 'runtime/source/src/openmx_common.rs'
        candidates = port_plan.dependencies({dft}, {dft, caller, force, common})[dft]
        self.assertIn('DFT', candidates['callers'][caller])
        self.assertIn('Force', candidates['callees'][force])
        self.assertIn('atomnum', candidates['shared_globals'][common])


if __name__ == '__main__':
    unittest.main()
