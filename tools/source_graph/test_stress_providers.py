"""Exercise the shared Stress definitions with the generated program modules."""
from pathlib import Path
import re
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import stress_providers as rules
from source_text import function_span, replaced


class StressProviders(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        # Both the tree before the first conversion and an already shared
        # tree must support a new generation, in either processing order.
        folder = tempfile.TemporaryDirectory(dir=Path.home())
        cls.addClassCleanup(folder.cleanup)
        cls.folder = Path(folder.name)
        cls.generated, cls.records = {}, {}
        for name in ('Stress', *rules.providers('Stress')):
            text = (rules.PACKAGE / rules.PROGRAM / f'{name}.rs').read_text(encoding='utf-8')
            cls.records[name] = {}
            cls.generated[name] = rules.connect(name, text, cls.records[name])
            (cls.folder / f'{name}.rs').write_text(cls.generated[name], encoding='utf-8')
        cls.consumer = cls.folder / 'Stress.rs'
        cls.expanded = rules.definitions(cls.consumer)

    def test_one_body_per_pair_and_real_provider_in_the_header_check(self):
        self.assertEqual(rules.providers('Stress'), ('Force', 'Total_Energy'))
        self.assertEqual(rules.providers('Force'), ())
        self.assertEqual(rules.providers('Total_Energy'), ())
        self.assertEqual(len(rules.PROVIDERS), 4)
        for function, owner in rules.PROVIDERS.items():
            with self.subTest(function=function):
                source = self.generated[owner]
                target = self.generated['Stress']
                self.assertEqual(source.count(f'pub(super) unsafe extern "C" fn {function}('), 1)
                self.assertNotIn(f'fn {function}(', target)
                self.assertEqual(target.count(f'use super::{owner}::{function};'), 1)
                self.assertEqual(self.expanded.count(f'fn {function}('), 1)
                self.assertIn(source[slice(*function_span(source, function))], self.expanded)
                detail = self.records['Stress']['stress_providers'][function]
                self.assertEqual(detail, self.records[owner]['stress_providers'][function])
                self.assertEqual(detail['provider'], owner)
                self.assertTrue(detail['globals'])
        olp = self.records['Stress']['stress_providers']['MPI_OLP']
        self.assertIn('mpi_comm_level1', olp['globals'])
        self.assertIn('ompi_mpi_double', olp['globals'])
        self.assertIn('ompi_status_public_t', olp['declarations'])
        self.assertIn('MPI_Isend', olp['declarations'])

    def test_grid_inverse_checks_the_numeric_body_and_the_lapack_binding(self):
        module = rules.PACKAGE / rules.PROGRAM / 'Set_XC_Grid.rs'
        text = module.read_text()
        record = {}
        self.assertEqual(rules.inverse('Set_XC_Grid', text, record), text)
        self.assertEqual(rules.providers('Mixing_V'), ('Set_XC_Grid', 'DIIS_Mixing_Rhok'))
        private = replaced(text, '#[no_mangle]\npub unsafe extern "C" fn Inverse(',
                           'unsafe extern "C" fn Inverse(')
        self.assertIn('super::Set_XC_Grid::Inverse(n, a, ia)', rules.inverse('Mixing_V', private, {}))
        for before, after in (('method_flag: ::core::ffi::c_int = 1', 'method_flag: ::core::ffi::c_int = 0'),
                              ('fn dgetri_(', 'fn renamed_(')):
            with self.subTest(before=before), self.assertRaises(AssertionError):
                rules.inverse('Set_XC_Grid', replaced(text, before, after), {})

    def test_restored_copies_and_independent_regeneration(self):
        with patch.object(rules, 'PROGRAM', self.folder):
            for name in rules.UNITS:
                self.assertEqual(rules.connect(name, self.generated[name], {}), self.generated[name])
            text = self.expanded
            a, b = function_span(text, 'MPI_OLP')
            body = re.sub(r"'port_c_scope_(\d+):", r"'port_c_scope_99\1:", text[a:b])
            self.assertNotEqual(body, text[a:b])
            text = text[:a] + body.replace('{', '{\n    // same operations', 1) + text[b:]
            self.assertEqual(rules.connect('Stress', text, {}), self.generated['Stress'])

    def test_changed_declarations_and_storage_are_refused_before_removal(self):
        for before, after in (
                ('fn MPI_OLP(mut OLP1:', 'fn MPI_OLP(mut other:'),
                ('fn MPI_OLP(mut OLP1: *mut', 'fn MPI_OLP(mut OLP1: *const'),
                ('static mut SpinP_switch: ::core::ffi::c_int;', 'static mut SpinP_switch: i64;'),
                ('pub(super) static mut FNAN:', '#[link_name = "other"] pub(super) static mut FNAN:'),
                ('pub mod CGlobals {\n    use super::{', 'pub mod CGlobals {\n    use other::{'),
                ('pub _ucount: size_t,', 'pub _ucount: i32,'),
                ('#[link_name = "port_MPI_Comm_size"]', '#[link_name = "other"]'),
                ('CGlobals::ompi_mpi_double).cast();', 'CGlobals::ompi_mpi_float).cast();'),
                ('MPI_OLP(OLP);', 'other::MPI_OLP(OLP);')):
            with self.subTest(before=before):
                record = {}
                changed = replaced(self.expanded, before, after)
                with self.assertRaises(AssertionError):
                    rules.connect('Stress', changed, record)
                self.assertEqual(record, {})

    def test_changed_body_on_either_side_and_stale_import_are_refused(self):
        with patch.object(rules, 'PROGRAM', self.folder):
            for function, owner in rules.PROVIDERS.items():
                with self.subTest(function=function):
                    source = self.generated[owner]
                    a, b = function_span(source, function)
                    body = source[a:b]
                    changed = body.replace('0 as ::core::ffi::c_int', '1 as ::core::ffi::c_int', 1)
                    self.assertNotEqual(body, changed)
                    with self.assertRaises(AssertionError):
                        rules.connect(owner, source[:a] + changed + source[b:], {})
                    raw = replaced(self.expanded, body, changed)
                    with self.assertRaises(AssertionError):
                        rules.connect('Stress', raw, {})

    def test_a_referenced_scope_number_cannot_be_ignored(self):
        a, b = function_span(self.expanded, 'MPI_OLP')
        body = self.expanded[a:b]
        label = re.search(r"'port_c_scope_\d+", body)[0]
        changed = body.replace(label + ': {', label + ': { break ' + label + ';', 1)
        with self.assertRaises(AssertionError):
            rules.routine(changed, 'MPI_OLP')

    def test_header_reader_rejects_a_missing_or_changed_provider_and_wrong_import(self):
        with tempfile.TemporaryDirectory(dir=Path.home()) as folder:
            root = Path(folder)
            stress = root / 'Stress.rs'
            force = root / 'Force.rs'
            original = self.generated['Force']
            stress.write_text(self.generated['Stress'], encoding='utf-8')
            (root / 'Total_Energy.rs').write_text(self.generated['Total_Energy'], encoding='utf-8')
            with self.assertRaises(ValueError):
                rules.definitions(stress)
            for before, after in (
                    ('pub(super) unsafe extern "C" fn MPI_OLP', 'unsafe extern "C" fn MPI_OLP'),
                    ('fn MPI_OLP(mut OLP1:', 'fn MPI_OLP(mut other:'),
                    ('static mut SpinP_switch: ::core::ffi::c_int;', 'static mut SpinP_switch: i64;')):
                force.write_text(replaced(original, before, after), encoding='utf-8')
                with self.assertRaises(ValueError):
                    rules.definitions(stress)
            force.write_text(original, encoding='utf-8')
            stress.write_text(replaced(self.generated['Stress'], 'super::Force::MPI_OLP',
                                       'super::Total_Energy::MPI_OLP'), encoding='utf-8')
            with self.assertRaises(ValueError):
                rules.definitions(stress)

    def test_other_units_keep_their_own_reader(self):
        self.assertEqual(rules.connect('DFT', 'unchanged', {}), 'unchanged')
        path = Path('Overlap_Cluster_NC_Ss2.rs')
        with patch.object(rules.cluster_matrices, 'definitions', return_value='matrix') as existing:
            self.assertEqual(rules.definitions(path), 'matrix')
            existing.assert_called_once_with(path)


if __name__ == '__main__':
    unittest.main()
