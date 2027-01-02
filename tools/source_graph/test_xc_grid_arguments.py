"""Regression checks for the grid argument binding in generated Rust."""
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from source_text import operation_text
from xc_grid_arguments import bind_call, connect


DECLARATION = 'extern "C" { fn Set_XC_Grid(); }\n'
KERNEL = '''pub unsafe extern "C" fn Set_XC_Grid(Den2: *mut f64, Den3: *mut f64, Vxc2: *mut f64, Vxc3: *mut f64) {
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int &&
        (XC_P_switch == 1 as ::core::ffi::c_int || XC_P_switch == 2 as ::core::ffi::c_int) {
        theta = *Den2; phi = *Den3;
        *Vxc3 = im; *Vxc2 = re; *Vxc1 = down; *Vxc0 = up;
    }
}'''
COPY = '''
    while spin <= CGlobals::SpinP_switch {
        'port_c_scope_1: {
            *(*CGlobals::Vxc_Grid_B.offset(spin as isize)).offset(BN as isize)
                = *(*CGlobals::Vxc_Grid_D.offset(spin as isize)).offset(DN as isize);
        }
        spin += 1;
    }
    while spin <= spinmax { sum(spin); spin += 1; }
'''


def planes(grid):
    return [f'*CGlobals::{grid}_Grid_D.offset({i} as ::core::ffi::c_int as isize)' for i in range(4)]


TIMED = """unsafe extern "C" fn Stress() {
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
"""


def caller(function, mode='XC_P_switch', *, setup='', tail='', null='NULL.cast()'):
    iteration = 'SCF_iter' if function == 'Set_Vpot' else '2 as ::core::ffi::c_int'
    args = [iteration, mode, 'CGlobals::XC_switch', *planes('Density')]
    if function == 'Stress3':
        args += [null] * 4 + ['Axc_D', 'dDen_D']
    else:
        args += planes('Vxc') + [null, null]
    return (f'unsafe extern "C" fn {function}() {{\n{setup}\n'
            '    Set_XC_Grid(\n        ' + ',\n        '.join(args) + ',\n    );\n' + tail + '}\n')


class GridArguments(unittest.TestCase):
    def test_provider_shares_the_rotation_condition_and_preserves_alias_order(self):
        record = {}
        result = connect('Set_XC_Grid', KERNEL, record)
        self.assertEqual(result.count('include!("../port_xc_grid.rs")'), 1)
        self.assertIn('if Port_xc_grid::components(CGlobals::SpinP_switch, XC_P_switch).transverse {', result)
        self.assertIn(KERNEL[KERNEL.index('theta ='):], result)
        self.assertEqual(record['xc_grid_arguments']['provider'], 'Set_XC_Grid')
        for changed in (KERNEL.replace('== 2', '== 0'), KERNEL.replace('if CGlobals', 'read(Den3); if CGlobals'),
                        KERNEL.replace('*Vxc3', '*Vxc2')):
            with self.assertRaises(AssertionError):
                connect('Set_XC_Grid', changed, {})

    def test_each_direct_call_keeps_its_abi_and_defers_only_the_optional_slots(self):
        output = caller('out_Vxc', '1 as ::core::ffi::c_int')
        energy = (caller('Calc_Edc', setup='XC_P_switch = 1 as ::core::ffi::c_int;')
                  + caller('Calc_EXC_EH1', setup='XC_P_switch = 0 as ::core::ffi::c_int;', tail=COPY)
                  + caller('Energy_Decomposition_CWF', setup='XC_P_switch = 1 as ::core::ffi::c_int;'))
        for name, source, calls in (
                ('Set_Vpot', caller('Set_Vpot'), 1),
                ('OutData', output, 1),
                ('OutData_Binary', caller('out_Vxc', '1 as ::core::ffi::c_int',
                                          null='NULL.cast::<*mut *mut ::core::ffi::c_double>()'), 1),
                ('Stress', TIMED + caller('Stress3', 'XC_P_switch_stress', setup='XC_P_switch_stress = 3 as ::core::ffi::c_int;'), 1),
                ('Total_Energy', energy, 3)):
            with self.subTest(unit=name):
                with patch('xc_grid_arguments.transfer', side_effect=lambda body, fn: body):
                    result_record = {}
                    result = connect(name, DECLARATION + source, result_record)
                self.assertTrue(result.startswith(DECLARATION))
                if name == 'Stress':
                    self.assertIn('port_elapsed_after_barrier(', result)
                    self.assertNotIn('dtime(', result)
                modes = {'OutData': '1 as ::core::ffi::c_int', 'OutData_Binary': '1 as ::core::ffi::c_int',
                         'Stress': 'XC_P_switch_stress'}
                mode = modes.get(name, 'XC_P_switch')
                iteration = 'SCF_iter' if name == 'Set_Vpot' else '2 as ::core::ffi::c_int'
                gradients = 'Some((Axc_D, dDen_D))' if name == 'Stress' else 'None'
                call = f'super::Set_XC_Grid::Port_xc_grid::apply({iteration}, {mode}, {gradients})'
                self.assertEqual(result.count(call), calls)
                self.assertEqual(result.count('Grid_D.offset'), source.count('Grid_D.offset') - (4 if name == 'Stress' else 8) * calls)
                self.assertEqual(result.count('Set_XC_Grid('), 1)

    def test_unreviewed_calls_and_eager_argument_changes_stop_generation(self):
        source = caller('Set_Vpot')
        self.assertEqual(connect('Other', DECLARATION, {}), DECLARATION)
        for name, text in (
                ('Other', source), ('Set_Vpot', DECLARATION), ('Set_Vpot', source + source),
                ('Set_Vpot', source.replace('XC_P_switch', 'next_mode()')),
                ('Set_Vpot', source.replace(planes('Density')[2], planes('Density')[1])),
                ('Set_Vpot', source.replace(planes('Vxc')[3], 'NULL.cast()')),
                ('Stress', TIMED + caller('Stress3', 'XC_P_switch_stress', setup='XC_P_switch_stress = 1 as ::core::ffi::c_int;'))):
            with self.subTest(unit=name, text=text), self.assertRaises(AssertionError):
                connect(name, text, {})

    def test_energy_call_preserves_the_full_grid_transfer(self):
        function = 'Calc_EXC_EH1'
        source = caller(function, setup='XC_P_switch = 0 as ::core::ffi::c_int;', tail=COPY)
        self.assertIn(COPY, bind_call(source, function))
        with self.assertRaises(AssertionError):
            bind_call(source.replace('XC_P_switch = 0', 'XC_P_switch = 2'), function)
