"""The two original entries and the boundaries of the allowed kSpin layout differences."""
from pathlib import Path
from tempfile import TemporaryDirectory
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import kSpin_connect as kSpin
from source_text import replaced


class ConditionalSources(unittest.TestCase):
    folder = kSpin.PACKAGE / kSpin.FOLDER

    def test_original_entries_and_scope_counts(self):
        kSpin.check_layout(self.folder)
        accepted = kSpin.accepted_objects()
        for name, count in kSpin.SCOPES.items():
            with self.subTest(name):
                text = (self.folder / (name + '.rs')).read_text()
                plain = kSpin.extract(name, text, 'plain')
                self.assertEqual(kSpin.sha(plain.encode()), accepted['plain/' + name])
                sigma = kSpin.extract(name, text, 'SIGMAEK')
                self.assertIn(f'pub unsafe extern "C" fn {name}()', sigma)
                self.assertIn(f'CGlobals::mode = Some({name} as ', sigma)
                self.assertNotIn('fn main(', sigma)
                self.assertNotIn('MPI_Init(&', sigma)
                self.assertNotIn('fn func_Newton(', sigma)
                self.assertEqual(len(kSpin.scope_ids(sigma)), count)

    def test_changed_cfg_identifier_literal_or_comment_cannot_pass_the_byte_check(self):
        text = (self.folder / 'MulPOnly.rs').read_text()
        original = kSpin.extract('MulPOnly', text, 'plain').encode()
        flag = '\n    {\n        fo_inp = 1'
        for before, after in ((kSpin.SIGMA_CFG + flag, kSpin.PLAIN_CFG + flag),
                              ('mut argc:', 'mut Argc:'),
                              ('Filename.kpointdata', 'Filename.Kpointdata'),
                              ('// Additional Rust storage', '// Changed Rust storage')):
            with self.subTest(before):
                changed = replaced(text, before, after)
                with self.assertRaisesRegex(AssertionError, 'different after cfg selection'):
                    kSpin.check_object('MulPOnly', changed, 'plain', original)

    def test_referenced_or_repeated_scope_is_not_a_renaming(self):
        label = "'port_c_scope_7"
        for text in (f"{label}: {{ break {label}; }}", f"{label}: {{}} {label}: {{}}"):
            with self.assertRaises(AssertionError):
                kSpin.scope_ids(text)

    def test_old_copy_and_switch_in_an_unconditional_module_are_refused(self):
        with TemporaryDirectory() as directory:
            folder = Path(directory)
            old = folder / 'SIGMAEK' / 'examples'
            old.mkdir(parents=True)
            for path in (old / 'old.rs', folder / 'Tools_BandCalc.rs', folder / 'Inputtools_kSpin.rs'):
                path.write_text(kSpin.SIGMA_CFG if path.stem == 'Tools_BandCalc' else '')
                with self.assertRaises(AssertionError):
                    kSpin.check_layout(folder)
                path.unlink()


if __name__ == '__main__':
    unittest.main()
