"""Exercise the comparison of whole runs with stand-in programs."""
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_support import counted_runs, joined_counters, reference_tree, workspace
import file_cases
import regression

# Write the streams of the observers, a density, a restart directory and the inputs of the clock and the observers.
PROGRAM = '''#!/bin/sh
for snapshot in "$OPENMX_INPUT_SNAPSHOT" "$OPENMX_SCF_SNAPSHOT"; do
  echo 'F energy 0 3ff0000000000000' >>"$snapshot${PORT_RANKS:+.rank$PMI_RANK}"
done
name=$(sed -n 's/^System.Name *//p' "$1")
echo "$PORT_REPEATABLE $OPENMX_INPUT_SNAPSHOT $OPENMX_SCF_SNAPSHOT $2 $3" >settings.txt
ls -d ../DFT_DATA19/VPS >>settings.txt
test -f "${name}_rst/$name.crst" && cp "${name}_rst/$name.crst" read.txt
test -f lead.hks && cat lead.hks >device.txt
mkdir -p "${name}_rst"
echo density >"${name}_rst/$name.crst"
echo lead >"$name.hks"
%s
echo 'The calculation was normally finished.'
'''


class FileCases(unittest.TestCase):
    def setUp(self):
        self.root = workspace(self)
        tree, output = reference_tree(self, self.root)
        self.results = output.parent
        for kind in ('VPS', 'PAO'):
            (tree / 'DFT_DATA19' / kind).mkdir(parents=True)
            (tree / 'DFT_DATA19' / kind / 'sample').write_bytes(b'')
        self.enterContext(patch.object(regression, 'require_step'))
        self.pair = self.results / 'pair'
        self.pair.mkdir(mode=0o700)
        self.programs()

    def programs(self, **bodies):
        for side in ('upstream', 'rust', 'instrumented'):
            path = self.pair / side
            path.write_text(PROGRAM % bodies.get(side, f': {side}'))
            path.chmod(0o700)
        binaries = {side: regression.file_sha(self.pair / side) for side in ('upstream', 'rust', 'instrumented')}
        (self.pair / 'build.json').write_text(json.dumps(dict(
            sources=regression.source_digest(), probe=None, binaries=binaries)))

    def inputs(self, **contents):
        paths = [self.root / f'{name}.dat' for name in contents]
        for path, content in zip(paths, contents.values()):
            path.write_text(content)
        return paths

    def compare(self, label, inputs, **options):
        file_cases.files(self.results / label, self.pair, inputs, **options)
        return self.rows(label)

    def rows(self, label):
        return [json.loads(line) for line in (self.results / label / 'results.jsonl').read_text().splitlines()]

    def test_every_written_file_is_compared_and_the_second_copy_removed(self):
        a, b = self.inputs(a='System.Name a\n', b='System.Name b\n')
        rows = self.compare('first', [a, b], workers=2)
        self.assertEqual([row['input'] for row in rows], ['a.dat', 'b.dat'])
        self.assertEqual(sorted(rows[0]['observation']['files']), [
            'ends.txt', 'files/a.dat', 'files/a.hks', 'files/a_rst/a.crst', 'files/input.snapshot', 'files/scf.snapshot',
            'files/settings.txt', 'stderr.txt', 'stdout.txt'])
        case = self.results / 'first/1'
        self.assertEqual((case / 'upstream/ends.txt').read_text(), '0 a.dat -nt 1\n')
        self.assertEqual((case / 'upstream/files/settings.txt').read_text(),
                         '0 input.snapshot scf.snapshot -nt 1\n../DFT_DATA19/VPS\n')
        self.assertFalse((case / 'rust').exists())
        self.assertTrue((regression.reference() / 'DFT_DATA19/VPS/sample').exists())
        self.assertEqual(self.compare('digests', [a], discard=True)[0]['observation'], rows[0]['observation'])
        self.assertEqual([*(self.results / 'digests/1').iterdir()], [])
        self.compare('filled', [a], memory=63)
        self.assertIn('63 input', (self.results / 'filled/1/upstream/files/settings.txt').read_text())
        self.assertEqual(json.loads((self.results / 'filled/configuration.json').read_text())['settings'][
            'PORT_REPEATABLE'], '63')

    def outcomes(self, label, cases, **options):
        """Run one input for each case with the commands of its two sides. Return the errors or the reasons to stop."""
        self.programs(**{side: 'case $name in\n' + '\n'.join(f'{name}) {both[k]};;' for name, both in cases.items())
                         + f'\nesac # {side}' for k, side in enumerate(('upstream', 'rust'))})
        inputs = self.inputs(**{name: f'System.Name {name}\n' for name in cases})
        try:
            self.compare(label, inputs, workers=4, **options)
        except ValueError as error:
            self.assertIn('Failed cases', str(error))
        return {row['input'].removesuffix('.dat'): row.get('error', row.get('stopped')) for row in self.rows(label)}

    def test_any_difference_fails_the_case(self):
        changes = dict(byte='echo changed >byte.hks', extra='echo >new.txt', folder='mkdir new', output='echo more',
                       error='echo more >&2', snapshot='echo more >>scf.snapshot', killed='kill -9 $$',
                       status='echo "The calculation was normally finished."; exit 3')
        cases = {name: (':', change) for name, change in changes.items()} | dict(original=('echo >new.txt', ':'))
        found = self.outcomes('different', cases)
        self.assertEqual({*found.values()}, {'Different exit status, streams or written files'})
        self.assertTrue((self.results / 'different/1/rust/files/byte.dat').exists())

    def test_an_early_end_of_the_original_is_compared_on_request(self):
        later = 'echo "The calculation was normally finished."; echo " Welcome to OpenMX"; echo refused; exit 0'
        cases = {name: (command, command) for name, command in dict(
            status0='echo refused; exit 0', status10='echo refused; exit 10', later=later, complete=':',
            killed='kill -9 $$', launched='exit 137', silent='exit 1').items()}
        cases['refusals'] = 'echo solver; exit 1', 'echo file; exit 1'
        found = self.outcomes('stops', cases, stops=True)
        self.assertEqual({name: found.pop(name) for name in ('status0', 'status10', 'later', 'complete', 'refusals')}, dict(
            status0='refused', status10='refused', later='refused', complete=None,
            refusals='Different exit status, streams or written files'))
        self.assertEqual({error.rpartition(' ')[0] for error in found.values()}, {'Incomplete original run with exit status'})
        found = self.outcomes('ends', cases)
        self.assertEqual([name for name, error in found.items() if error is None], ['complete'])

    def test_a_run_without_finite_observations_is_no_evidence(self):
        found = self.outcomes('empty', {name: (command, command) for name, command in dict(
            absent='rm scf.snapshot', nan='echo "F energy 1 fff8000000000000" >>scf.snapshot', observer='exit 91',
            outside='echo >../../new.txt').items()}, stops=True)
        self.assertEqual(found, dict(
            absent='The observers recorded nothing', nan='The original computed a number that is not finite',
            observer='An observer could not record the original',
            outside='A program wrote beside the directory of its run'))

    def test_the_ends_of_started_processes_are_compared(self):
        start = 'test "$2" = child && {}; test "$2" = child || ./openmx "$1" child 1 2>/dev/null'
        good, bad = start.format('exit 0'), start.format('kill -9 $$')
        found = self.outcomes('started', dict(alike=(good, good), one=(good, bad), both=(bad, bad)), stops=True)
        self.assertEqual(found, dict(alike=None, one='Different exit status, streams or written files',
                                     both='Incomplete original run with exit status 0'))
        self.assertEqual((self.results / 'started/1/upstream/ends.txt').read_text(),
                         '0 alike.dat child 1\n0 alike.dat -nt 1\n')

    def test_a_late_input_is_recorded_as_not_started(self):
        a, b, c = self.inputs(a='System.Name a\n', b='System.Name b\n', c='System.Name c\n')
        with patch.object(regression, 'perf_counter', side_effect=(0, 5, 11, 12)), \
                self.assertRaisesRegex(ValueError, r'Failed cases \[2, 3\]'):
            self.compare('late', [a, b, c], start_within=10)
        self.assertEqual([row.get('error') for row in self.rows('late')],
                         [None, *['Not started within 10 seconds'] * 2])
        self.assertFalse((self.results / 'late/2').exists())

    def test_an_input_continues_from_the_files_that_it_names(self):
        a, lead = self.inputs(a='System.Name a\n', lead='System.Name lead\n')
        self.compare('first', [a, lead])
        again, device, other = self.inputs(
            again='System.Name again\nscf.restart.filename a\n',
            device='System.Name device\nNEGF.filename.hks.l lead.hks\nNEGF.filename.hks.r lead.hks\n',
            other='System.Name other\n')
        rows = self.compare('second', [a, again, device], after=[self.results / 'first'])
        self.assertIn('files/read.txt', rows[0]['observation']['files'])
        self.assertIn('files/a_rst/a.crst', rows[1]['observation']['files'])
        self.assertEqual((self.results / 'second/3/upstream/files/device.txt').read_text(), 'lead\n')
        for error, inputs, batches in (('No earlier run wrote', [other], ['first']),
                                       ('Several earlier runs wrote a_rst', [a], ['first', 'second'])):
            with self.assertRaisesRegex(ValueError, error):
                self.compare('third', inputs, after=[self.results / name for name in batches])
            self.assertFalse((self.results / 'third').exists())

    def test_an_input_can_select_an_alternative_unit_of_a_pair_that_holds_it(self):
        a, b = self.inputs(a='System.Name a\nPort.Source.Variant Embedded_GFM:coupling\n', b='System.Name b\n')
        with self.assertRaisesRegex(ValueError, 'built for variants'):
            self.compare('plain', [a, b])
        entry = 'test -z "$PORT_SOURCE_VARIANT" || echo "ENTER $PORT_SOURCE_VARIANT 1"\n: '
        self.programs(upstream=entry + 'original', rust=entry + 'port')
        record = self.pair / 'build.json'
        record.write_text(json.dumps(json.loads(record.read_text()) | dict(probe='variants')))
        first, second = self.compare('variants', [a, b])
        self.assertEqual((first['entries'], 'entries' in second), (1, False))
        self.assertIn('ENTER Embedded_GFM:coupling 1', (self.results / 'variants/1/upstream/stdout.txt').read_text())
        self.programs()
        record.write_text(json.dumps(json.loads(record.read_text()) | dict(probe='variants')))
        with self.assertRaisesRegex(ValueError, 'Failed cases'):
            self.compare('unused', [a])
        self.assertIn('never entered Embedded_GFM:coupling', self.rows('unused')[0]['error'])

    def test_an_input_can_give_the_command_line_and_the_commands_of_its_run(self):
        a, = self.inputs(a='System.Name a\n port.arguments INPUT "two words" 3\n')
        tool = self.root / 'a/commands/sizes'
        tool.parent.mkdir(parents=True)
        tool.write_text('#!/bin/sh\necho 5\n')
        tool.chmod(0o700)
        self.programs(**{side: f'sizes >sizes.txt; ls openmx >>sizes.txt; : {side}' for side in ('upstream', 'rust')})
        row, = self.compare('called', [a])
        self.assertEqual((row['arguments'], row['found']), (['a.dat', 'two words', '3'], ['commands/sizes']))
        files = self.results / 'called/1/upstream/files'
        self.assertEqual((files / 'sizes.txt').read_text(), '5\nopenmx\n')
        self.assertIn(' two words 3\n', (files / 'settings.txt').read_text())
        file_cases.blocked(self.results / 'inputs', self.results / 'called')
        again = {row['input']: (row['arguments'][0], [*row['observation']['files']])
                 for row in self.compare('again', sorted((self.results / 'inputs').glob('*.dat')))}
        # The command itself and the observations stay.
        self.assertEqual(sorted(again), ['a-a.hks.dat', 'a-a_rst-a.crst.dat', 'a-settings.txt.dat', 'a-sizes.txt.dat'])
        self.assertTrue(all(called == name and 'files/commands/sizes' in written
                            for name, (called, written) in again.items()))

    def test_no_file_beside_an_input_can_stand_for_a_program(self):
        a, = self.inputs(a='System.Name a\n')
        (self.root / 'a').mkdir()
        for name, error in (('openmx', 'already has a file named openmx'), ('lead.hks', 'no link to a file beside a.dat')):
            path = self.root / 'a' / name
            path.write_text('changed') if name == 'openmx' else path.symlink_to(a)
            with self.assertRaisesRegex(ValueError, error):
                self.compare('replaced', [a])
            path.unlink()

    def test_a_blocked_file_can_neither_be_read_nor_written(self):
        a, = self.inputs(a='System.Name a\n')
        self.compare('first', [a])
        folder, batch = self.results / 'inputs', self.results / 'first'
        with self.assertRaisesRegex(ValueError, 'Name matched inputs'):
            file_cases.blocked(folder, batch, ['a.dat', 'b.dat'])
        file_cases.blocked(folder, batch, ['a.dat'])
        self.programs(**{side: f'mkdir x; echo 1 >x/y; echo 2 >x-y # {side}' for side in ('upstream', 'rust')})
        self.compare('alike', [a])
        file_cases.blocked(self.results / 'distinct', self.results / 'alike')
        closed = [path.relative_to(self.results / 'distinct').parts for path in (self.results / 'distinct').rglob('*')
                  if path.is_symlink() and path.name in ('y', 'x-y')]
        self.assertEqual({parts[1:]: parts[0].rstrip('-') for parts in closed}, {('x', 'y'): 'a-x-y', ('x-y',): 'a-x-y'})
        self.programs()
        paths = sorted(folder.glob('*.dat'))
        self.assertEqual([path.stem for path in paths], ['a-a.hks', 'a-a_rst-a.crst', 'a-settings.txt'])
        written = [set(row['observation']['files']) for row in self.compare('second', paths)]
        self.assertEqual([names & {'files/a.hks', 'files/a_rst/a.crst'} for names in written],
                         [{'files/a_rst/a.crst'}, {'files/a.hks'}, {'files/a.hks', 'files/a_rst/a.crst'}])
        for number, read in ((0, True), (1, False)):
            row, = self.compare(f'third{number}', [paths[number]], after=[batch])
            self.assertEqual('files/read.txt' in row['observation']['files'], read)

    def test_every_rank_has_streams_of_its_own(self):
        launcher = self.root / 'launch'
        launcher.write_text('#!/bin/sh\necho "$1 ranks $$"\nranks=$1 rank=0\nshift\nwhile test $rank -lt $ranks; do\n'
                            '  PMI_RANK=$rank "$@" || status=$?\n  rank=$((rank + 1))\ndone\nexit ${status-0}\n')
        launcher.chmod(0o700)
        differs = 'Different exit status, streams or written files'
        found = self.outcomes('ranks', dict(alike=(':', ':'), second=(':', 'test $PMI_RANK = 1 && echo more'),
                                            refusals=('echo solver; exit 1', 'echo file; exit 1')),
                              ranks=2, launcher=str(launcher), stops=True)
        self.assertEqual(found, dict(alike=None, second=differs, refusals=differs))
        files = self.rows('ranks')[0]['observation']['files']
        self.assertTrue({'stdout.0.txt', 'stderr.1.txt', 'ends.1.txt', 'files/scf.snapshot.rank1'} <= {*files})
        self.assertNotIn('stdout.txt', files)
        self.assertIn(b'2 ranks', (self.results / 'ranks/1/upstream/stdout.txt').read_bytes())
        for name, script in (('idle', 'exit 0'), ('partial', f'shift; exec {launcher} 1 "$@"')):
            path = self.root / name
            path.write_text(f'#!/bin/sh\n{script}\n')
            path.chmod(0o700)
            found = self.outcomes(f'{name}-ranks', dict(a=(':', ':')), ranks=2, launcher=str(path), stops=True)
            self.assertIn('Not every rank started', found['a'])
        with self.assertRaisesRegex(ValueError, 'needs the launcher'):
            self.compare('none', self.inputs(a='System.Name a\n'), ranks=2)

    def test_the_original_that_counts_its_lines_is_compared_itself(self):
        a, b = self.inputs(a='System.Name a\n', b='System.Name b\n')
        self.programs(instrumented='echo "$name" >"$GCOV_PREFIX/0.gcda"; test "$name" = b && echo rounded >b.hks')
        joined_counters(self, file_cases.gcov_report)
        with patch.object(file_cases.gcov_report, 'reports', return_value='static') as static, \
                patch.object(file_cases.gcov_report, 'write_units') as units, \
                self.assertRaisesRegex(ValueError, r'Failed cases \[2\]'):
            self.compare('counted', [a, b], coverage=True)
        self.assertEqual(static.call_args.args[0], self.pair / 'coverage/source')
        rows = self.rows('counted')
        self.assertEqual(['error' in row for row in rows], [False, True])
        self.assertEqual(counted_runs(units.call_args.args[3]), ['a'])
        folder = self.results / 'counted'
        self.assertEqual([(folder / f'{case}/rust').exists() for case in (1, 2)], [False, True])
        configuration = json.loads((folder / 'configuration.json').read_text())
        self.assertEqual(configuration['upstream'], regression.file_sha(self.pair / 'instrumented'))
        (self.pair / 'instrumented').write_text('changed')
        with self.assertRaisesRegex(ValueError, 'instrumented original differs from the build record'):
            self.compare('changed', [a], coverage=True)


if __name__ == '__main__':
    unittest.main()
