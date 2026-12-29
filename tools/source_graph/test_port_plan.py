"""Planning from the checked-in inventory and translation rules."""
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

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
        cases = {item['unit'] for item in report['regeneration']['requests'] if item['input'] == 'source/FermiLoop.c'}
        self.assertEqual(cases, {'FermiLoop', 'SIGMAEK/FermiLoop'})

    def test_header_product_selects_its_connector(self):
        name = 'source/jx_total_mem.h'
        plan = self.inspect(name)['regeneration']
        self.assertEqual(plan['selectors'], ['jx_total_mem'])
        header, = [row for row in plan['requests'] if row['input'] == name]
        self.assertTrue(header['from_header'])
        self.assertEqual(header['output'], 'runtime/jx/jx_total_mem.rs')
        self.assertIn('source/jx_config.c', plan['additional_inputs'])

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
