"""Connector scheduling and byte comparison diagnostics."""
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
from tempfile import TemporaryDirectory
import sys
import unittest
from unittest.mock import Mock, call, patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import regenerate


class Scheduling(unittest.TestCase):
    def test_ready_connector_runs_before_the_next_request_in_the_same_group(self):
        pair, single = regenerate.chosen(['DosMain', 'cohp'])
        work = [(pair, 'Tetrahedron_Blochl'), (single, 'cohp'), (pair, 'DosMain')]
        run = Mock()
        run.connect.side_effect = ['cohp failed', {}]
        # A synchronous map fixes the order without depending on worker timing.
        results = regenerate.Run.generate_and_connect(run, Mock(map=map), [pair, single], work)
        self.assertEqual(run.mock_calls, [
            call.generate(pair, 'Tetrahedron_Blochl'), call.generate(single, 'cohp'),
            call.connect(single), call.generate(pair, 'DosMain'), call.connect(pair)])
        self.assertEqual(results, [{}, 'cohp failed'])

    def test_failed_last_variant_prevents_connection_of_shared_outputs(self):
        selected = regenerate.chosen(['kSpin'])
        work = list(regenerate.generation_plan(selected))
        run = Mock()
        run.generate.side_effect = [None] * (len(work) - 1) + [RuntimeError('frontend failed')]
        with self.assertRaisesRegex(RuntimeError, 'frontend failed'):
            regenerate.Run.generate_and_connect(run, Mock(map=map), selected, work)
        run.connect.assert_not_called()


class Comparison(unittest.TestCase):
    def test_only_scope_numbers_change_but_file_still_differs(self):
        old = b"'port_c_scope_1: {\n    'port_c_scope_20: { f(); }\n}\n"
        new = old.replace(b'_20:', b'_345:')
        with TemporaryDirectory() as directory, patch.object(regenerate, 'destination') as dest:
            output = Path(directory)
            dest.return_value.read_bytes.return_value = old
            made = output / 'made.rs'
            made.write_bytes(new)
            with redirect_stdout(StringIO()):
                row = regenerate.compared(output, 'runtime/f.rs', made)
            self.assertFalse(row['same'])
            self.assertEqual(row['renumbered_scopes'], 1)
            self.assertEqual(row['changed_lines'], 2)
            self.assertEqual(row['sha256'], regenerate.sha(new))
            self.assertEqual(row['committed_sha256'], regenerate.sha(old))
            self.assertEqual(made.read_bytes(), new)
            diff = (output / 'diff/runtime_f.rs.diff').read_bytes()
            self.assertIn(b'-' + old.splitlines()[1], diff)
            self.assertIn(b'+' + new.splitlines()[1], diff)

    def test_diagnosis_requires_unreferenced_unique_definitions_and_identical_surroundings(self):
        label = "'port_c_scope_7"
        block = f"{label}: {{ f(); }}"
        for old in (f"{label}: {{ break {label}; }}", block + block, f'/* {block} */', f'"{block}"',
                    f"{label}: loop {{}}"):
            with self.subTest(old):
                self.assertEqual(regenerate.renumbered_scopes(old, old.replace('_7', '_8')), 0)
        changed = block.replace('_7', '_8')
        for new in (block, changed + ' ', changed + '\r\n', changed + block, changed.replace('f()', 'g()')):
            with self.subTest(new):
                self.assertEqual(regenerate.renumbered_scopes(block, new), 0)


if __name__ == '__main__':
    unittest.main()
