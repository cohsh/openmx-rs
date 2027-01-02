"""Exercise progress checks and explicit reviews in a synthetic project."""
from datetime import date
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_support import workspace
from port2rust_pin import core
from update_progress import END, START, summarize, update


REVIEW = date(2025, 4, 1)
SHARED = 'source/shared.h'
OTHER = 'source/other/shared.h'
INVENTORY = (
    'upstream_file\tupstream_sha256\tlocal_file\trelationship\tupstream_lines\tport_status\n'
    f'{SHARED}\t{"a" * 64}\truntime/a.rs\ttranslated\t3\tpartially_ported\n'
    f'{OTHER}\t{"b" * 64}\truntime/b.rs\ttranslated\t7\tported_unverified\n'
    f'{SHARED}\t{"a" * 64}\truntime/c.rs\ttranslated\t3\tpartially_ported\n'
)


class UpdateProgress(unittest.TestCase):
    def setUp(self):
        self.root = workspace(self)
        self.inventory = self.root / 'SOURCES.tsv'
        self.readme = self.root / 'README.md'
        self.inventory.write_text(INVENTORY)
        self.readme.write_text(f'Before\n{START}\nInventory as of 2025-03-31.\n{END}\nAfter\n')

    def snapshot(self):
        return {path.name: path.read_bytes() for path in self.root.iterdir()}

    def assert_rejected(self, error, *args):
        before = self.snapshot()
        with self.assertRaises(error):
            update(self.root, *args)
        self.assertEqual(self.snapshot(), before)

    def test_check_detects_stale_table_and_summary_without_writing(self):
        self.assert_rejected(SystemExit)
        for original in ('**0.00%**', '| 30.00% |'):
            with self.subTest(field=original):
                update(self.root, REVIEW)
                self.readme.write_text(self.readme.read_text().replace(original, '1.00%', 1))
                self.assert_rejected(SystemExit)

    def test_refresh_never_promotes_units(self):
        summary = update(self.root, REVIEW)
        self.assertEqual(self.inventory.read_text(), INVENTORY)
        text = self.readme.read_text()
        self.assertTrue(text.startswith(f'Before\n{START}'))
        self.assertTrue(text.endswith(f'{END}\nAfter\n'))
        self.assertIn('1 of 2 units implemented (50.00%)', text)
        self.assertIn('This includes partial ports.', text)
        self.assertIn('0 have passed whole-unit comparisons', text)
        self.assertIn('(0 of 10)', text)
        self.assertIn(str(REVIEW), text)
        self.assertIn('| Partially ported | 1 | 3 | 30.00% |', text)
        self.assertIn('| Verified against OpenMX | 0 | 0 | 0.00% |', text)
        self.assertEqual(set(self.snapshot()), {'README.md', 'SOURCES.tsv'})
        before = self.snapshot()
        self.assertEqual(update(self.root), summary)
        self.assertEqual(self.snapshot(), before)

    def test_review_updates_all_mappings_and_counts_each_path_once(self):
        update(self.root, REVIEW, [(SHARED, 'differential_verified')])
        self.assertEqual(self.inventory.read_text(), INVENTORY.replace('partially_ported', 'differential_verified'))
        with self.inventory.open() as stream, patch.object(core, 'tally', wraps=core.tally) as tally:
            totals, count, lines = summarize(stream)
        tally.assert_called_once()
        self.assertEqual((count, lines), (2, 10))
        self.assertEqual(totals, dict(differential_verified=[1, 3], ported_unverified=[1, 7],
                                      partially_ported=[0, 0], unported=[0, 0]))
        self.assertIn('2 of 2 units implemented (100.00%)', self.readme.read_text())
        self.assertIn('30.00%', self.readme.read_text())
        self.assertNotIn('This includes partial ports.', self.readme.read_text())
        update(self.root)

    def test_unported_units_keep_their_weight_and_zero_total_is_invalid(self):
        summary = update(self.root, REVIEW, [(SHARED, 'unported')])
        self.assertIn('1 of 2 tracked units (70.00%', summary)
        self.inventory.write_text(INVENTORY.replace('\t3\t', '\t0\t').replace('\t7\t', '\t0\t'))
        self.assert_rejected(ValueError, REVIEW)

    def test_invalid_or_conflicting_reviews_leave_files_unchanged(self):
        review = (SHARED, 'ported_unverified')
        for stamp, reviews in [(None, [review]), (REVIEW, [review, ('shared.h', 'unported')]),
                               (REVIEW, [review, (OTHER, 'unknown')]), (REVIEW, [review, (SHARED, 'unported')])]:
            with self.subTest(reviews=reviews):
                self.assert_rejected(ValueError, stamp, reviews)

    def test_review_cannot_mask_inconsistent_mappings(self):
        for old, new in [('a' * 64, 'c' * 64), ('\t3\t', '\t4\t'), ('partially_ported', 'ported_unverified')]:
            with self.subTest(field=old):
                self.inventory.write_text(INVENTORY.replace(old, new, 1))
                self.assert_rejected(ValueError, REVIEW, [(SHARED, 'ported_unverified')])


if __name__ == '__main__':
    unittest.main()
