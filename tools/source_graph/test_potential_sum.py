"""Check the Set_Vpot rewrite before and after updating the generated program."""
from itertools import count
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from command_archive import file_sha
from potential_sum import HELPER, connect
from source_text import function_span, operation_text, replaced
from unit_connection import PACKAGE, PROGRAM


CALL = 'Port_potential_sum::diagonal();'
PREFIX = '''#[no_mangle]
pub unsafe extern "C" fn Set_Vpot() {
    if prepare {
        'port_c_scope_1: {
            Data_Grid_Copy_B2C_1(CGlobals::VEF_Grid_B, CGlobals::VEF_Grid);
        }
    }
'''
SUFFIX = '''    if CGlobals::Mixing_switch == 7 as ::core::ffi::c_int {
        mix();
    }
    Data_Grid_Copy_B2C_2(CGlobals::Vpot_Grid_B, CGlobals::Vpot_Grid);
}
unsafe extern "C" fn Make_VNA_Grid() { other(spin, MN); }
'''


def translated():
    """Compact frontend spelling of the reviewed region, independent of scope IDs."""
    ids = count(100)
    integer = 'as ::core::ffi::c_int'

    def scope(body):
        return f"'port_c_scope_{next(ids)}: {{ {body} }}"

    def branch(condition, yes, no):
        return f'if CGlobals::{condition} {integer} {{ {scope(yes)} }} else {{ {scope(no)} }}'

    def loop(index, initial, bound, body):
        return scope(f'{index} = {initial} {integer}; while {index} {bound} {{ {scope(body)} {index} += 1; }}')

    def grid(name):
        base = f'CGlobals::{name}_Grid_B'
        if name in ('Vpot', 'Vxc'):
            base = f'(*{base}.offset(spin as isize))'
        return f'*{base}.offset(MN as isize)'

    def store(first, last, *terms):
        rhs = ' + '.join(f'CGlobals::F_{term}_flag as ::core::ffi::c_double * {grid(term)}' for term in terms)
        points = loop('MN', 0, '< CGlobals::My_NumGridB_AB', f'{grid("Vpot")} = {rhs};')
        return loop('spin', first, '<= ' + last, points)

    def diagonal(last):
        def arm(*tail):
            return store(0, last, 'dVHart', 'Vxc', *tail)

        return branch('E_Field_switch == 1',
                      branch('ProExpn_VNA == 0', arm('VNA', 'VEF'), arm('VEF')),
                      branch('ProExpn_VNA == 0', arm('VNA'), arm()))

    transverse = store(2, '3 ' + integer, 'Vxc')
    sums = branch('SpinP_switch == 3', diagonal('1 ' + integer) + transverse, diagonal('CGlobals::SpinP_switch'))
    return PREFIX + sums + '\n' + SUFFIX, transverse


class PotentialSum(unittest.TestCase):
    def test_only_diagonal_stores_move(self):
        text, transverse = translated()
        record = {}
        result = connect('Set_Vpot', text, record)
        self.assertIn(PREFIX + '    ' + CALL, result)
        self.assertTrue(result.endswith(SUFFIX))
        self.assertIn(transverse, result)
        self.assertLess(result.index(CALL), result.index('if CGlobals::SpinP_switch == 3'))
        self.assertNotIn('F_dVHart_flag', result)
        self.assertEqual(result.count('F_Vxc_flag'), 1)
        self.assertEqual(record['potential_sum']['helper_source'], HELPER)
        self.assertEqual(record['potential_sum']['helper_sha256'], file_sha(PACKAGE / HELPER))
        with self.assertRaises(AssertionError):
            connect('Set_Vpot', result, {})

    def test_program_keeps_the_transverse_loop_between_sum_and_mixing(self):
        text = (PACKAGE / PROGRAM / 'Set_Vpot.rs').read_text()
        if CALL not in text:
            text = connect('Set_Vpot', text, {})
        self.assertEqual(text.count('include!("../port_potential_sum.rs")'), 1)
        start, end = function_span(text, 'Set_Vpot')
        body = text[start:end]
        self.assertEqual(body.count(CALL), 1)
        _, transverse = translated()
        expected = CALL + 'if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int { {' + transverse + '} }'
        self.assertIn(operation_text(expected + 'if CGlobals::Mixing_switch'), operation_text(body))

    def test_rejects_changes_in_either_arm_or_later_index_use(self):
        text, _ = translated()
        for before, after in (
                ('E_Field_switch == 1', 'E_Field_switch != 0'),
                ('ProExpn_VNA == 0', 'ProExpn_VNA == 1'),
                ('F_VNA_flag', 'F_VEF_flag'),
                (' + CGlobals::F_VEF_flag', ' - CGlobals::F_VEF_flag'),
                ('Vxc_Grid_B.offset(spin', 'Vxc_Grid_B.offset(MN'),
                ('while spin <= CGlobals::SpinP_switch', 'while spin < CGlobals::SpinP_switch'),
                ('spin = 2', 'spin = 1'),
                ('MN += 1;', 'report(MN); MN += 1;'),
                ('mix();', 'mix(spin);'),
                ('mix();', 'mix(MN);')):
            with self.subTest(change=after):
                self.assertIn(before, text)
                record = {}
                with self.assertRaises(AssertionError):
                    connect('Set_Vpot', text.replace(before, after, 1), record)
                self.assertEqual(record, {})

    def test_requires_one_entry_and_both_boundaries(self):
        text, _ = translated()
        for changed in (text + text, replaced(text, 'VEF_Grid_B,', 'VNA_Grid_B,'),
                        replaced(text, 'Mixing_switch == 7', 'Mixing_switch == 6')):
            with self.assertRaises(AssertionError):
                connect('Set_Vpot', changed, {})
        record = {}
        self.assertEqual(connect('Other', text, record), text)
        self.assertEqual(record, {})
