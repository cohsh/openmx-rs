"""Exercise the build and the selection of the alternative source units with mocked compilers."""
from pathlib import Path
import re
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_support import workspace
import regression
import variant_probes as probes


class VariantProbes(unittest.TestCase):
    def setUp(self):
        self.root = workspace(self)

    def test_the_observer_calls_only_functions_that_both_sides_export(self):
        text = (regression.PACKAGE / 'tests' / probes.OBSERVER[0]).read_text()
        for name in probes.OBSERVER[1:]:
            self.assertIn(f' __wrap_{name}(', text)
        self.assertEqual(probes.exported('Occupation_Number_LDA_U-2'), {
            name: f'Port_Occupation_Number_LDA_U_2_{name}' for name in ('Occupation_Number_LDA_U', 'Calc_dSxyz')})
        # The name of this unit starts like that of another one.
        self.assertEqual(len(probes.exported('TRAN_Band')), 4)
        flags = probes.rust_flags()
        for unit in probes.NAMES:
            called = [name for name in probes.exported(unit).values() if f'{name}(' in text]
            self.assertTrue(called, unit)
            for name in called:
                self.assertIn(f'-Wl,--undefined={name}', flags)
        for name in probes.FORMER:
            self.assertIn(f'Port_enters("{name}")', text)
            self.assertIn(f'-Wl,--undefined={name}', flags)
        several = {name for names in probes.UNCALLED.values() if len(names) > 1 for name in names}
        parts = {*re.findall(r'Port_part\("(\w+)"\)', text)}
        self.assertLessEqual({*probes.PARTS}, parts)
        # One of two functions can stand for the other choice.
        self.assertEqual(several - parts, {'LNO_Col_Projection'})
        self.assertEqual(parts - {*probes.PARTS} - several, set())
        for unit, names in probes.UNCALLED.items():
            self.assertIn(f'Port_enters("{unit}")', text)
            port = (regression.PACKAGE / probes.PROGRAM / f'{unit}.rs').read_text()
            for name in names:
                self.assertIn(f'{regression.export_name(unit, name)}(', text)
                self.assertRegex(port, rf'\bfn {name}\(')

    def test_a_copy_for_the_compiler_names_the_original_file(self):
        for unit in probes.NAMES:
            (self.root / f'{unit}.c').write_text(f'/* {unit} */\n')

        def prepare(unit, data, folder, hide):
            self.assertFalse(hide)
            copied = unit == 'TRAN_Band'
            return dict(flags=['-include', 'header.h'], active_data=data.replace(b'/', b'?'),
                        translation_source=folder / f'{unit}.c' if copied else None)

        with patch.object(probes, 'prepare_frontend', side_effect=prepare), \
                patch.object(regression, 'execute') as execute, patch.object(regression, 'rename_functions') as rename:
            objects = probes.compile_originals(self.root, ['cc', '-O0'], {})
        units = [*probes.NAMES, *probes.EXCHANGE]
        self.assertEqual(objects, [*(str(self.root / f'{unit}.o') for unit in units),
                                   '-Wl,--defsym=EXX_Step1=0', '-Wl,--defsym=EXX_Step2=0'])
        commands = [call.args[0] for call in execute.call_args_list]
        self.assertIn(['cc', '-O0', '-c', 'exx_index.c'], commands)
        inputs = {command[-1]: command[-3] for command in commands if '-o' in command}
        copy = self.root / 'Port_prepared/TRAN_Band.c'
        self.assertEqual(inputs, {f'{unit}.o': self.root / f'{unit}.c' for unit in probes.NAMES} | {'TRAN_Band.o': copy})
        self.assertEqual(copy.read_text(), f'#line 1 "{self.root}/TRAN_Band.c"\n?* TRAN_Band *?\n')
        renamed = {call.args[1]: call.args[2] for call in rename.call_args_list}
        self.assertEqual({unit: renamed[unit] for unit in probes.NAMES},
                         {unit: probes.exported(unit) for unit in probes.NAMES})
        self.assertEqual({*renamed} - {*probes.NAMES}, {*probes.UNCALLED})
        self.assertEqual(renamed['Orbital_Moment'], dict(OM_onsite='Port_Orbital_Moment_OM_onsite'))

    def test_an_input_selects_one_unit(self):
        path = self.root / 'Base.dat'
        path.write_bytes(b'System.Name base\n')
        self.assertIsNone(probes.selected(path.read_bytes()))
        names = ['Initial_CntCoes', 'Band_DFT_Col_NEGF:special,exchange', 'init:MM,HGF']
        output = self.root / 'copies'
        with patch.object(regression, 'fresh_directory', side_effect=lambda folder: folder.mkdir() or folder):
            probes.variants(output, [path], names)
            self.assertEqual({copy.name: probes.selected(copy.read_bytes()) for copy in output.iterdir()}, {
                'Initial_CntCoes-Base.dat': names[0], 'Band_DFT_Col_NEGF-special-exchange-Base.dat': names[1],
                'init-MM-HGF-Base.dat': names[2]})
            for name in ('other', 'Embedded_GFM:couplings', 'Embedded_GFM:coupling,', 'init', 'init:special'):
                with self.assertRaisesRegex(ValueError, f'Unknown source variant {name}'):
                    probes.variants(self.root / 'other', [path], [name])
            with self.assertRaisesRegex(ValueError, 'only one LNO'):
                probes.variants(self.root / 'other', [path], ['LNO:LNO_Col_Schur,LNO_Col_Projection'])
        self.assertFalse((self.root / 'other').exists())


if __name__ == '__main__':
    unittest.main()
