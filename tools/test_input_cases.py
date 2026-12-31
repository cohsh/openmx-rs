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
