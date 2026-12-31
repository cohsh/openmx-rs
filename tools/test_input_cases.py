"""Prepared inputs, checked with synthetic examples."""
from pathlib import Path
import re
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_support import reference_tree, workspace
import input_cases as cases


class InputCases(unittest.TestCase):
    def setUp(self):
        self.root = workspace(self)
        self.reference, self.output = reference_tree(self, self.root)

    def test_cpu_suite_checks_archive_inputs_before_creating_files(self):
        work = self.reference / 'work'
        work.mkdir()
        (work / 'Methane.dat').write_bytes(b'other release')
        with self.assertRaisesRegex(ValueError, 'Methane.dat'):
            cases.cpu_cases(self.output)
        self.assertFalse(self.output.exists())

    def test_keywords_ignore_case_and_use_the_first_line(self):
        content = b'#scf.restart on\nSCF.Restart off # comment\nscf.restart on\n<Atoms.x\n 1 H\nempty\n'
        self.assertEqual(cases.keywords(content), {'scf.restart': 'off', '1': 'H'})

    def test_a_reduced_example_keeps_its_options_and_comments(self):
        content = (b'scf.maxIter   100  # default=40\nSCF.Kgrid 1 12 2.\nscf.energycutoff 80.5\nscf.criterion 100\n'
                   b'\n<Band.kpath\n 15 0.0 50.0 1.0 G X\n3 0.5 9.0 1.0 X L\nBand.kpath>\n15 1.0 # atom\n')
        self.assertEqual(cases.reduced(content), (
            b'scf.maxIter   6  # default=40\nSCF.Kgrid 1 3 2.\nscf.energycutoff 80.5\nscf.criterion 100\n'
            b'\n<Band.kpath\n 4 0.0 50.0 1.0 G X\n3 0.5 9.0 1.0 X L\nBand.kpath>\n15 1.0 # atom\n'))

    def test_examples_are_selected_by_size_and_ordered_by_the_files_that_they_read(self):
        texts = {'A.dat': 'Atoms.Number 2\n', 'Large.dat': 'Atoms.Number 3\n', 'broken.dat': 'binary\n',
                 'x_example/A.dat': 'Atoms.Number 2\n', 'x_example/B.dat': 'Atoms.Number 1\nscf.restart off\n',
                 'x_example/C.dat': 'Atoms.Number 1\nscf.restart c2n\n',
                 'negf_example/D.dat': 'Atoms.Number 1\nNEGF.filename.hks.l lead.hks\n', 'other/E.dat': 'Atoms.Number 1\n'}
        for name, text in texts.items():
            path = self.reference / 'work' / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        cases.examples(self.output, 2)
        found = {stage: sorted(path.name for path in (self.output / stage).iterdir()) for stage in ('first', 'second')}
        self.assertEqual(found, dict(first=['A.dat', 'x_example-B.dat'], second=['negf_example-D.dat', 'x_example-C.dat']))

    def test_every_continued_input_names_the_files_of_one_first_input(self):
        rows = ''.join(f'{i} {name} 0.0 0.1 0.2 1.0 1.0\n' for i, name in enumerate('CHHHH', 1))
        methane = f'System.Name met\nC C5.0-s1p1 C_PBE19\n{rows}scf.SpinPolarization off\nscf.criterion 1.0e-10\n'
        examples = {'Methane.dat': methane.encode(), 'Methyl.dat': methane.replace(rows.splitlines(True)[-1], '').encode()}
        with patch.object(cases, 'cpu_inputs', return_value=examples):
            cases.restarts(self.output)
        names = {}
        for stage in ('first', 'second'):
            for path in (self.output / stage).iterdir():
                settings = dict(re.findall(r'^(\S+)[ \t]+(\S+)', path.read_text(), re.M))
                names[stage, path.name] = settings.get('scf.restart.filename', settings['System.Name'])
        first = {name: value for (stage, name), value in names.items() if stage == 'first'}
        self.assertEqual(len(set(first.values())), len(first))
        self.assertEqual({name: value for (stage, name), value in names.items() if stage == 'second'},
                         {name: value for name, value in first.items() if name != 'Missing.dat'})
        turned = (self.output / 'second/Tilted.dat').read_text()
        self.assertEqual(turned.count(' 50.0 20.0 50.0 20.0 0 off\n'), 5)
        self.assertIn('2 H -5.500000 0.1 0.200000 1.0 1.0\n', (self.output / 'second/Spin.dat').read_text())


if __name__ == '__main__':
    unittest.main()
