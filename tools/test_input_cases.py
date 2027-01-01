"""Prepared inputs, checked with synthetic examples."""
from pathlib import Path
import re
import subprocess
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
        content = (b'scf.maxIter   100  # default=40\nSCF.Kgrid 1 12 2.\nscf.energycutoff 30.5\nscf.criterion 100\n'
                   b'\n<Band.kpath\n 15 0.0 50.0 1.0 G X\n3 0.5 9.0 1.0 X L\nBand.kpath>\n15 1.0 # atom\n')
        self.assertEqual(cases.reduced(content), (
            b'scf.maxIter   6  # default=40\nSCF.Kgrid 1 3 2.\nscf.energycutoff 30.5\nscf.criterion 100\n'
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

    def test_the_choices_of_a_keyword_are_the_names_before_its_call(self):
        text = """
          i=0; s_vec[i]="NOMD"; i_vec[i]=0; i++;   /* s_vec[i]="old"; i++; */
          s_vec[ i]="Opt" ;     i_vec[i]=3; i++;
          j = input_string2int("MD.Type", &MD_switch, i, s_vec,i_vec);
          s_vec[0]="Off"; s_vec[1]="On"; s_vec[2]="NC"; i_vec[0]=0;
          input_string2int("scf.Spin",&SpinP_switch, 2, s_vec,i_vec);
          input_string2int("scf.Again",&k,3,s_vec, i_vec);
          input_logical("Dos.fileout",&Dos_fileout,0); // input_int("scf.old",&k,1);
          input_int("scf.maxIter",&DFTSCF_loop,40); input_double("scf.criterion",&c,(double)1.0e-6);
          input_string("System.Name",filename,"default"); input_int("SCF.maxIter",&k,1);
        """
        self.assertEqual(cases.choices(text), {
            'MD.Type': ('NOMD', 'Opt', 'unlisted'), 'scf.Spin': ('Off', 'On', 'unlisted'),
            'scf.Again': ('Off', 'On', 'NC', 'unlisted'),
            'Dos.fileout': ('on', 'off'), 'scf.maxIter': ('-1', '0', '1', '2', '3'), 'scf.criterion': ('-1.0', '0.0'),
            'SCF.maxIter': ('-1', '0', '1', '2', '3')})
        # The name that stands for an unlisted one must not be a choice of the original.
        with self.assertRaisesRegex(ValueError, 'scf.Spin lists the name'):
            cases.choices('s_vec[0]="Off"; s_vec[1]="Unlisted"; input_string2int("scf.Spin",&k,2,s_vec,i_vec);')

    def test_each_changed_input_starts_with_one_new_value(self):
        base = self.root / 'Base.dat'
        base.write_bytes(b'SCF.Spin on\nscf.other 1\n')
        texts = {'source/Input_std.c': b's_vec[0]="Off"; s_vec[1]="On"; input_string2int("scf.Spin",&k,2,s_vec,i_vec);',
                 'source/neb.c': b'input_logical("SCF.spin",&k,0); input_logical("scf.new",&k,0);'}
        with patch.object(cases.regression, 'upstream_bytes', side_effect=lambda root, name: texts.get(name, b'')):
            cases.settings(self.output, [base])
        self.assertEqual({path.name: path.read_bytes() for path in self.output.iterdir()}, {
            f'Base-{name}-{value}.dat': f'{name} {value}\n'.encode() + base.read_bytes()
            for name, value in (('scf.Spin', 'Off'), ('scf.Spin', 'unlisted'), ('scf.new', 'on'), ('scf.new', 'off'))})
        texts['source/neb.c'] += (b'input_int("MD.maxIter",&k,1); input_logical("MD.Opt.a",&k,1); '
                                  b'input_logical("MDx",&k,1);')
        steps = [f'Base-MD.maxIter-{n}.dat' for n in ('-1', '0', '1', '2', '3')]
        options = ['Base-MD.Opt.a-on.dat', 'Base-MD.Opt.a-off.dat']
        for group, expected in (('md', steps + options), ('MD.opt', options), ('MD.maxIter', steps)):
            output = self.output.parent / group
            with patch.object(cases.regression, 'upstream_bytes', side_effect=lambda root, name: texts.get(name, b'')):
                cases.settings(output, [base], [group])
            self.assertEqual({path.name for path in output.iterdir()}, set(expected))

    def test_each_block_of_an_input_is_changed_in_every_way_that_fits_its_rows(self):
        atoms = b'<Atoms.SpeciesAndCoordinates # Unit=Ang\n 1 H 0.0 0.1 0.2 1.0 0.5\n 2 C 0.0 0.1 0.3 2.0 2.0 off\n'
        species = b'<Definition.of.Atomic.Species\n H H5.0-s1 H_PBE19\n'
        content = (species + b'Definition.of.Atomic.Species>\nAtoms.Number 2\n' + atoms
                   + b'atoms.speciesandcoordinates>\nlast 1\n<Open.block\n 1\n')
        with patch.object(cases.regression, 'upstream_bytes', return_value=b''):
            for group in 'definition.of', 'atoms':
                base = self.root / 'Base.dat'
                base.write_bytes(content)
                cases.settings(self.output.parent / group, [base], [group])
        found = {path.name: path.read_bytes() for path in (self.output.parent / 'definition.of').iterdir()}
        rest = content.partition(b'Species>\n')[2]
        self.assertEqual(found, {
            'Base-Definition.of.Atomic.Species-missing.dat': rest,
            'Base-Definition.of.Atomic.Species-short.dat':
                b'<Definition.of.Atomic.Species\nDefinition.of.Atomic.Species>\n' + rest,
            'Base-Definition.of.Atomic.Species-open.dat': species + rest})
        found = {path.name.split('-')[2]: path.read_bytes() for path in (self.output.parent / 'atoms').iterdir()}
        self.assertEqual({*found}, {'missing.dat', 'short.dat', 'open.dat', 'renumbered.dat', 'flipped.dat'})
        self.assertEqual(found['renumbered.dat'], content.replace(b' 1 H ', b' 2 H '))
        self.assertEqual(found['flipped.dat'], content.replace(b'1.0 0.5', b'0.5 1.0'))

    def test_each_mode_of_the_command_line_gets_its_examples_and_their_stored_results(self):
        table = ''.join('if (strcasecmp(mode,"%s")==0){  \n    dir = "%s_example";\n  }\n' % row for row in (
            ('S', 'input'), ('L', 'large'), ('CDDF', 'cddf')))
        stored = b'Utot. -1.0\n<coordinates.forces\n 1\n 1 C 0. 0. 0. 0. 0. 0.\ncoordinates.forces>\n'
        for name, content in {'input_example/met.out': stored, 'cddf_example/si.out': b'', 'cddf_example/si.df_re': b'1',
                              'cddf_example/si.df_im': b'2', 'ml_example/met.out': stored}.items():
            path = self.reference / 'work' / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
        contents = {'input_example-Methane.dat': b'System.Name met\n<Definition.of.Atomic.Species\n C a b\n'
                                                 b'Definition.of.Atomic.Species>\n',
                    'input_example-New.dat': b'System.Name new\n', 'cddf_example-Si-2.dat': b'System.Name si\n',
                    'ml_example-Methane.dat': b'System.Name met\n', 'other-A.dat': b''}
        for name, content in contents.items():
            (self.root / name).write_bytes(content)
        paths = [self.root / name for name in contents]
        with patch.object(cases.regression, 'upstream_bytes', return_value=table.encode()):
            with self.assertRaisesRegex(ValueError, 'names of their folders'):
                cases.modes(self.output, paths)
            cases.modes(self.output, paths[:-1])
        found = {path.stem: path.read_text().splitlines()[0].removeprefix('Port.Arguments ')
                 for path in self.output.glob('*.dat')}
        self.assertEqual({name: call for name, call in found.items() if '-' not in name}, {
            'maketest': '-maketest -nt 1', 'runtest': '-runtest -nt 1', 'maketestL': '-maketestL -nt 1',
            'runtestL': '-runtestL -nt 1', 'maketestCDDF': '-maketestCDDF -nt 1', 'runtestCDDF': '-runtestCDDF -nt 1',
            'mltest': '-mltest ', 'show': '-show input_example', 'none': '', 'threads': 'INPUT -nt',
            'threads0': 'INPUT -nt 0'})
        self.assertEqual({name for name in found if '-' in name}, {
            *(f'{option}test{end}-absent' for option in ('make', 'run') for end in ('', 'L', 'CDDF')),
            *(f'runtest-{change}' for change in ('missing', 'short', 'open', 'renumbered')), 'mltest-started',
            'mltest-list', 'mltest-one', 'show-absent', 'show-missing', 'show-short', 'show-open'})

        def files(name):
            folder = self.output / name
            return sorted(path.relative_to(folder).as_posix() for path in folder.rglob('*') if not path.is_dir())

        for name, expected in {
                'maketest': ['input_example/Methane.dat', 'input_example/New.dat'],
                'runtest': ['input_example/Methane.dat', 'input_example/met.out', 'runtest.result'],
                'runtestL': ['large_example/Methane.dat', 'large_example/met.out', 'runtestL.result'],
                'runtestCDDF': ['cddf_example/Si-2.dat', 'cddf_example/si.df_im', 'cddf_example/si.df_re',
                                'cddf_example/si.out', 'runtestCDDF.result'],
                'mltest-list': ['commands/ps', 'ls_dat000000', 'ml_example/Methane.dat', 'mltest.result']}.items():
            self.assertEqual(files(name), expected)
        self.assertFalse((self.output / 'mltest-list/ls_dat000000').exists())
        self.assertNotIn(b'forces>', (self.output / 'runtest-open/input_example/met.out').read_bytes())
        columns = [subprocess.run([self.output / name / 'commands/ps', 'uxw'], capture_output=True, text=True,
                                  check=True).stdout.splitlines() for name in ('mltest', 'mltest-started')]
        self.assertEqual([dict(zip(rows[0].split(), rows[2].split()))['VSZ'] for rows in columns], ['812345'] * 2)
        self.assertNotEqual(columns[0][0], columns[1][0])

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
