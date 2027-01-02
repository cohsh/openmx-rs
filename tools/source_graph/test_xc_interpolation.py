"""Check the Set_XC_Grid connector before and after a program regeneration."""
from pathlib import Path
import re
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import xc_interpolation as rules
from command_archive import file_sha, sha
from source_text import function_span, operation_text, replaced
from unit_connection import PACKAGE, PROGRAM


class XcInterpolation(unittest.TestCase):
    def test_program_uses_one_helper_and_keeps_the_two_passes(self):
        source = (PACKAGE / PROGRAM / 'Set_XC_Grid.rs').read_text()
        if rules.MODULE not in source:
            source = rules.connect(rules.ENTRY, source, {})
        self.assertEqual(source.count('include!("../port_xc_interpolation.rs")'), 1)
        body = operation_text(source[slice(*function_span(source, rules.ENTRY))])
        reset = operation_text('inv_calc_flag = 0 as ::core::ffi::c_int;')
        self.assertEqual(body.count(reset), 2)
        self.assertEqual(body.count('ifdDen_Grid_calc_method==1as::core::ffi::c_int{'), 2)
        calls = ['gather', 'gradient', 'lsda_pw', 'divergence']
        positions = []
        for name in calls:
            call = f'{rules.MODULE}::{name}('
            self.assertEqual(body.count(call), 1)
            positions.append(body.index(call))
        self.assertEqual(positions, sorted(positions))
        for old in ('Inverse(', 'pow(', 'XC_PW92C(', 'XC_EX(', 'ifinv_calc_flag=='):
            self.assertNotIn(old, body)
        self.assertIn('CGlobals::PCCDensity_Grid_D', body[positions[0]:positions[1]])
        self.assertIn('(&mutExc,&mutVxc),(Vxc0,Vxc1,MN)', body[positions[2]:positions[3]])
        self.assertNotIn('dEXC_dGD.offset(', body[body.rindex(reset):positions[3]])
        divergence = body[positions[3]:].replace(',]', ']')
        self.assertIn('dEXC_dGD,[[&mutup_x,&mutup_y,&mutup_z],[&mutdn_x,&mutdn_y,&mutdn_z]', divergence)
        for spin in range(2):
            for sign in ('-', '+'):
                self.assertIn(f'*Vxc{spin}.offset(MNasisize){sign}=sum{spin};', divergence)

    @classmethod
    def setUpClass(cls):
        # Keep exercising both sides of the edit even after the translated
        # loops have disappeared from the checked-in module. Only the small
        # fixture has different digests. It contains no numerical kernel.
        method = 'if dDen_Grid_calc_method == 2 as ::core::ffi::c_int'
        parts = {
            'gradient': method + """ {
                'port_c_scope_11: {
                    if inv_calc_flag == 0 { prepare(); }
                    """ + rules.INDEX + """
                    read_density(p, MN2);
                    p += 1;
                    differentiate();
                }
            }""",
            'lsda_pw': """3 => {
                'port_c_scope_12: {
                    if XC_P_switch == 0 { energy(); }
                    else if XC_P_switch == 1 { potential(); }
                    else if XC_P_switch == 2 { difference(); }
                }
            }""",
            'divergence': method + """ {
                'port_c_scope_13: {
                    if inv_calc_flag == 0 { prepare(); }
                    read_fields();
                    reduce();
                    if XC_P_switch == 1 as ::core::ffi::c_int { subtract(); }
                    else if XC_P_switch == 2 as ::core::ffi::c_int { add(); }
                }
            }""",
        }
        cls.digests = {key: sha(operation_text(part).encode()) for key, part in parts.items()}
        cls.fixture = '''extern "C" {
    #[link_name = "port_Set_XC_Grid_pow"]
    fn pow(x: f64, y: f64) -> f64;
}
pub unsafe extern "C" fn Set_XC_Grid() {
    %s
    match XC_switch { %s _ => {} }
    if dDen_Grid_calc_method == 1 as ::core::ffi::c_int { finite_difference(); } else %s
    finish();
}
pub unsafe extern "C" fn Inverse() { factor(); }
''' % (parts['gradient'], parts['lsda_pw'], parts['divergence'])

    def test_edits_keep_the_sample_and_potential_stores(self):
        record = {}
        source = replaced(self.fixture, 'port_c_scope_11', 'port_c_scope_901')
        with patch.dict(rules.OPERATIONS, self.digests):
            result = rules.connect(rules.ENTRY, source, record)
        for text in ('read_density(p, MN2);', 'subtract();', 'add();', 'finite_difference();',
                     'fn Inverse() { factor(); }', 'port_c_scope_901:', rules.INCLUDE):
            self.assertEqual(result.count(text), 1)
        for text in ('read_fields();', 'prepare();', 'reduce();', 'differentiate();', 'difference();'):
            self.assertNotRegex(result, r'\b' + re.escape(text))
        detail = record['xc_interpolation']
        self.assertEqual(detail['operations'], self.digests)
        self.assertEqual(detail['helper_sha256'], file_sha(PACKAGE / detail['helper_source']))
        with self.assertRaises(AssertionError):
            rules.connect(rules.ENTRY, result, {})

    def test_unrelated_units_and_changed_inputs(self):
        record = {}
        self.assertEqual(rules.connect('Mixing_V', self.fixture, record), self.fixture)
        with patch.dict(rules.OPERATIONS, self.digests):
            for old, new in (('read_density(p, MN2)', 'read_density(p, MN)'),
                             ('difference();', 'energy();'), ('read_fields();', 'other();'),
                             ('subtract();', 'add();'), ('3 =>', '4 =>'),
                             ('match XC_switch', 'match XC_P_switch'), ('finish();', 'consume(sum1);'),
                             ('finish();', 'XC_EX();'), ('port_Set_XC_Grid_pow', 'pow')):
                with self.subTest(old=old), self.assertRaises(AssertionError):
                    rules.connect(rules.ENTRY, replaced(self.fixture, old, new), record)
        self.assertEqual(record, {})
