"""Generator regressions for the checked CPU mixer connection."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mixing_weights as rules
from identifier_audit import RustScan
from source_text import function_span, operation_text, replaced, scope_ids
from stress_providers import definitions, providers
from unit_connection import PACKAGE, PROGRAM


def unit(name):
    return (PACKAGE / PROGRAM / f'{name}.rs').read_text(encoding='utf-8')


def section(text, fn):
    return text[slice(*function_span(text, fn))]


class MixingWeights(unittest.TestCase):
    def test_provider_and_unrelated_unit(self):
        self.assertEqual(providers(rules.OWNER), ())
        for name in ('Simple_Mixing_DM', 'Mixing_H', 'Kerker_Mixing_Rhok'):
            self.assertEqual(providers(name), (rules.OWNER,))
        self.assertEqual(providers('Mixing_V'), ('Set_XC_Grid', rules.OWNER))
        note = {}
        self.assertEqual(rules.connect('Mixing_DM', 'unchanged', note), 'unchanged')
        self.assertFalse(note)

    def test_entry_by_name_and_argument_order(self):
        for name, names in rules.FUNCTIONS.items():
            if not set(names).intersection(rules.RECIPROCAL):
                continue
            path = PACKAGE / PROGRAM / f'{name}.rs'
            scan = RustScan(definitions(path), None, None, literals=True)
            if name in rules.IMPORTERS:
                with self.assertRaises(ValueError):
                    rules.definitions(path, replaced(unit(name), rules.IMPORT, ''))
            for fn in reversed(names):
                if fn not in rules.RECIPROCAL:
                    continue
                with self.subTest(fn=fn):
                    i, = (i for i, word in enumerate(scan.t) if word == 'Port_mixer'
                          and scan.t[i+1:i+4] == ['!', '(', fn])
                    end = scan.pair[i + 2]
                    macro = scan.macro_named('Port_mixer', i)
                    body = ' '.join(scan.expand(macro, i + 3, end))
                    field, stage = rules.RECIPROCAL[fn]
                    signature = body[:body.index('{')]
                    if field == 'Potential':
                        step = 'SCF_iter' if stage == 'diis' else 'Change_switch'
                        expected = f'unsafe extern "C" fn {fn}({step}: i32, Mix_wgt: f64)'
                    else:
                        public = section(unit(name), name)
                        header = rules.two_center_parameters(public[:public.index('{')])
                        expected = replaced(header.removeprefix('pub '), name + '(', fn + '(')
                    self.assertEqual(operation_text(signature), operation_text(expected))
                    target = operation_text(body)
                    self.assertIn(f'.{stage}(&rawmutfirsttime,', target)
                    self.assertIn('Waves::potential()' if field == 'Potential'
                                  else f'Field::{field},[ReRhok,ImRhok],[Residual_ReRhok,Residual_ImRhok],'
                                       '[ReVk,ImVk],[ReRhoAtomk,ImRhoAtomk]', target)
                    self.assertEqual(target.count('staticmutfirsttime:'), 1)
                    self.assertEqual(operation_text(rules.wrapper(body, fn)),
                                     operation_text(' '.join(scan.t[i:end+2])))
                    for old, new in (('Mix_wgt', 'Other'), ('1 as', '0 as')):
                        with self.assertRaises(AssertionError):
                            rules.wrapper(body.replace(old, new, 1), fn)

    def test_owner_bindings_and_complex_forwarding(self):
        text = unit(rules.OWNER)
        helper = (PACKAGE / rules.HELPER).read_text()
        operations = text[text.index('#[no_mangle]'):text.index(rules.STORAGE_MODULE)]
        check = lambda source: rules.check_bindings(rules.OWNER, source, operations, helper)
        self.assertTrue(check(text))
        for old, new in (('#[link_name = "port_MPI_Comm_rank"]', '#[link_name = "other"]'),
                         ('fn dgemm_(', 'fn changed_('),
                         ('static mut My_NumGridB_CB:', 'static mut wrong_width:')):
            with self.subTest(old=old), self.assertRaises(AssertionError):
                check(replaced(text, old, new))
        body = section(text, 'Complex_Inverse')
        forward = rules.complex_inverse(body, False)
        self.assertIn('::Complex_Inverse(n, a, ia, b, ib)', forward)
        with self.assertRaises(AssertionError):
            rules.complex_inverse(body.replace('da.offset', 'a.offset', 1), False)

    def test_original_expression_checks(self):
        text = unit(rules.OWNER)
        real = section(text, 'Inverse')
        self.assertEqual(rules.fingerprint(real), rules.FUNCTIONS[rules.OWNER]['Inverse'])
        self.assertNotEqual(rules.fingerprint(real.replace('dgetrf_(', 'dgetri_(', 1)), rules.fingerprint(real))
        label = next(iter(scope_ids(real)))
        self.assertEqual(rules.fingerprint(real), rules.fingerprint(replaced(real, label + ':', "'port_c_scope_0:")))
        with self.assertRaises(AssertionError):
            scope_ids(real + '\nbreak ' + label + ';')
        for old, new in (('Residual_ReRhok', 'Residual_ImRhok'), ('slot + k', 'slot - k'),
                         ('MPI_SUM', 'MPI_MAX'), ('0.1f64', '0.2f64'),
                         ('"%8.4f"', '"%8.4f "'), ('"T"', '"N"')):
            with self.subTest(old=old):
                self.assertNotEqual(rules.fingerprint(old), rules.fingerprint(new))
