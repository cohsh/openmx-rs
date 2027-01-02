"""Check dispatch and provider identity in the generated occupation modules."""
from pathlib import Path
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import occupation_providers as rules
from source_text import function_span, operation_text
from unit_connection import PACKAGE, PROGRAM


class OccupationProviders(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.program = PACKAGE / PROGRAM
        cls.owner = (cls.program / (rules.OWNER + '.rs')).read_text()

    def test_variants_use_the_same_derivative_and_occupation_updates(self):
        for variant in rules.VARIANTS:
            path = self.program / (variant + '.rs')
            source = path.read_text()
            self.assertEqual(source.count(rules.INCLUDE), 1)
            self.assertIn(operation_text(rules.profile(variant)), operation_text(source))
            for name in rules.COMMON:
                self.assertNotIn('fn ' + name + '(', source)
            merged = rules.definitions(path)
            for name in (*rules.COMMON, *rules.EXCHANGES, rules.OWNER):
                self.assertEqual(merged.count('fn ' + name + '('), 1, name)

    def test_dispatch_keeps_the_standard_initialization_and_legacy_stops(self):
        def body(name):
            return self.owner[slice(*function_span(self.owner, name))]
        collinear = body('Port_collinear')
        self.assertIn('for clearing in [true, false]', collinear)
        self.assertEqual(collinear.count('exchange.collinear()'), 1)
        spinors = body('Port_spinors')
        self.assertEqual(spinors.count('profile.finish(1)'), 1)
        self.assertEqual(spinors.count('profile.finish(2)'), 1)
        self.assertLess(spinors.index('profile.finish(2)'), spinors.index('Constraint_NCS_switch'))
        self.assertEqual(spinors.count('exchange.spinors('), 1)
        legacy, diagnostic = map(rules.profile, rules.VARIANTS)
        self.assertNotIn('MPI_Finalize', legacy)
        self.assertLess(diagnostic.index('MPI_Finalize()'), diagnostic.index('exit(0)'))

    def test_output_failure_does_not_skip_receives_or_use_a_null_stream(self):
        a = self.owner.index('unsafe fn ' + rules.OUTPUT + '<')
        b, _ = function_span(self.owner, rules.WRITERS[0])
        kernel = operation_text(self.owner[a:b])
        self.assertEqual(kernel.count('fopen('), 1)
        self.assertEqual(kernel.count('port_transfer_doubles('), 2)
        self.assertIn('Host_ID,tag,true,&mutnum,tmp_vec', kernel)
        self.assertIn('ID,tag,false,&mutnum,tmp_vec', kernel)
        check = 'if!fp_DM_onsite.is_null()'
        self.assertEqual(kernel.count(check), 3)
        self.assertLess(kernel.index('setvbuf('), kernel.index('port_transfer_doubles('))
        self.assertLess(kernel.rindex('port_transfer_doubles('), kernel.index('visit('))
        self.assertIn(check + '{visit(', kernel)
        self.assertIn(check + '{{fclose(fp_DM_onsite);', kernel)
        self.assertLess(kernel.index('fclose('), kernel.index('port_free_matrix('))
        for name in rules.WRITERS:
            body = self.owner[slice(*function_span(self.owner, name))]
            self.assertEqual(body.count(rules.OUTPUT + '::'), 1)
            self.assertNotIn('fopen(', body)
            self.assertNotIn('MPI_Recv(', body)

    def test_diagnostic_only_prints_for_an_owned_atom(self):
        entry = rules.profile(rules.VARIANTS[1])
        start, end = function_span(entry, 'Port_stop')
        stop = operation_text(entry[start:end])
        self.assertIn('ifCGlobals::Matomnum>0{printf(', stop)
        self.assertTrue(stop.endswith('}MPI_Finalize();exit(0)}'))

    def test_unrelated_modules_are_unchanged(self):
        record = {}
        self.assertEqual(rules.connect('Other', None, 'untouched', record), 'untouched')
        self.assertFalse(record)
