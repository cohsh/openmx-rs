"""Check the scalar cube connectors and their two generated callers."""
from pathlib import Path
import re
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import output_grid as grid
from command_archive import file_sha
from source_text import function_span, operation_text, replaced
from unit_connection import PACKAGE, PROGRAM


def function(text, name):
    return text[slice(*function_span(text, name))]


class OutputGrid(unittest.TestCase):
    def test_program_and_variant_share_the_rank_writer(self):
        outputs = {
            'out_density': ('Density', []),
            'out_Partial_Charge_Density': ('Partial', []),
            'out_Vhart': ('Hartree', ['.vhart']),
            'out_Vna': ('Neutral', ['.vna']),
            'out_Vxc': ('Xc', ['.vxc0', '.vxc1']),
            'out_Veff': ('Effective', ['.v0', '.v1']),
        }
        for name in grid.UNITS:
            text = (PACKAGE / PROGRAM / f'{name}.rs').read_text(encoding='utf-8')
            binary = name == grid.VARIANT
            if 'Port_output_grid' not in text:
                record = {}
                text = grid.connect(name, text, record)
                self.assertEqual(record['output_grid']['helper_sha256'], file_sha(PACKAGE / grid.HELPER))
            self.assertEqual(text.count('include!("../port_output_grid.rs")'), int(not binary))
            self.assertEqual(text.count(grid.IMPORT), int(binary))
            self.assertEqual(text.count('const Port_cube_writer:'), 1)
            self.assertIn('Print_CubeTitle(fp,0,0.0' + ('' if binary else ',0.0') + ');', operation_text(text))
            self.assertIn('data: Print_CubeData,', text)
            self.assertIn('Some(Print_VectorData)', text)
            self.assertEqual('Some(Print_VectorData_bin)' in text, not binary)
            with self.assertRaises(AssertionError):
                grid.connect(name, text, {})
            for entry, (kind, suffixes) in outputs.items():
                with self.subTest(unit=name, entry=entry):
                    body = function(text, entry)
                    compact = operation_text(body)
                    self.assertEqual(compact.count('Port_cube_writer.write('), 1)
                    self.assertIn(f'Port_output_grid::Grid::{kind}(', compact)
                    names = suffixes
                    if kind == 'Density':
                        names = ['.ncsden.xsf.bin' if binary else '.ncsden.xsf']
                    self.assertEqual(re.findall(r'c"(\.[.a-z0-9]+)"', body), names)
                    # The entries supply the original suffixes, mode and buffer only.
                    self.assertNotRegex(body, r'\b(let|sprintf|fopen|strcat|port_comm_info|Print_CubeData)\b')
                    buffered = kind == 'Density' or binary and kind in ('Hartree', 'Neutral', 'Partial')
                    self.assertEqual('Some(&mut[0;fp_bsizeasusize])' in compact, buffered)
                    mode = 'wb' if buffered else 'w'
                    self.assertEqual(re.findall(r'Some\(c"(wb?)"\)', compact), [mode] if binary else [])
                    if kind == 'Partial':
                        self.assertIn('Set_Partial_Density_Grid(CGlobals::Partial_DM)', compact)

            partial = operation_text(function(text, grid.PARTIAL))
            if binary:
                self.assertIn('{super::OutData::Set_Partial_Density_Grid(CDM)}', partial)
                self.assertNotIn('Tmp_Den_Grid', partial)
            else:
                self.assertEqual(partial.count('::spin_limit(CGlobals::SpinP_switch)'), 2)
                self.assertEqual(partial.count('elseifspinmax==1{'), 2)
                self.assertLess(partial.index('port_openmp::parallel'), partial.index('MPI_Isend('))
                self.assertLess(partial.index('MPI_Wait'), partial.index('Data_Grid_Copy_B2C_2('))
            for entry in (['out_Bulk_MO'] if binary else ['out_Bulk_MO', 'out_LNAO', 'out_LNBO']):
                self.assertEqual(function(text, entry).count('::spin_limit('), 1)

    def test_distinct_temporaries_literals_and_scope_references(self):
        source = """'port_c_scope_2: { let fresh2 = a; let fresh3 = b; add(fresh2, fresh3, 2); }"""
        digest = grid.operations(source, 2)
        self.assertEqual(digest, grid.operations(source.replace('2:', '9:').replace('fresh2', 'fresh0'), 2))
        for change in ('fresh3, fresh2, 2', 'fresh2, fresh3, 3'):
            self.assertNotEqual(digest, grid.operations(replaced(source, 'fresh2, fresh3, 2', change), 2))
        with self.assertRaises(AssertionError):
            grid.operations(source + " break 'port_c_scope_2;", 2)

    def test_two_channel_order_and_diagonal_bounds(self):
        integer = 'as ::core::ffi::c_int'

        def branch(spin, action):
            return f'else if CGlobals::SpinP_switch == {spin} {integer} {{ {action} }}'

        pair = ' '.join(branch(spin, 'first(); second();') for spin in (1, 3))
        both = pair + '\n' + pair
        merged = grid.paired_channels(both)
        self.assertEqual(merged.count('first(); second();'), 2)
        with self.assertRaises(AssertionError):
            grid.paired_channels(both.replace('first(); second();', 'second(); first();', 1))
        bound = (f'let mut spinmax: ::core::ffi::c_int = 0; '
                 f'if CGlobals::SpinP_switch == 0 {integer} {{ spinmax = 0 {integer}; }} '
                 + ' '.join(branch(s, f'spinmax = 1 {integer};') for s in (1, 3)))
        self.assertIn('::spin_limit(', grid.diagonal(bound, 1))
        with self.assertRaises(AssertionError):
            grid.diagonal(replaced(bound, '== 3', '== 2'), 1)

    def test_orbital_fields_keep_the_callers_stream(self):
        for unit in grid.UNITS:
            text = (PACKAGE / PROGRAM / f'{unit}.rs').read_text(encoding='utf-8')
            binary = unit == grid.VARIANT
            wrapper = operation_text(function(text, 'out_OrbOpt'))
            self.assertIn(f'Port_optimized_orbitals(inputfile,{str(not binary).lower()})', wrapper)
            if not binary:
                body = function(text, 'Port_optimized_orbitals')
                self.assertEqual(body.count('if synchronize {'), 3)
            for name in grid.BINARY_ORBITALS if binary else grid.ORBITALS:
                body = function(text, name)
                self.assertIn('Port_output_grid::', body)
                self.assertNotRegex(body, r'\b(setvbuf|fclose)\b')
                self.assertEqual('OutData_bin_flag' in body, not binary and name == 'Print_CubeData_MO')
            with self.assertRaises(AssertionError):
                grid.orbital_fields(text, binary)

    def test_only_expected_inputs_are_accepted(self):
        record = {}
        self.assertEqual(grid.connect('Other', 'unchanged', record), 'unchanged')
        for name in grid.UNITS:
            with self.assertRaises(AssertionError):
                grid.connect(name, 'unsafe extern "C" fn out_Vna() {}', record)
            with self.assertRaises(AssertionError):
                grid.scalar_output('unsafe extern "C" fn out_Vna() { skip(); }', 'out_Vna', name == grid.VARIANT)
        self.assertEqual(record, {})


if __name__ == '__main__':
    unittest.main()
