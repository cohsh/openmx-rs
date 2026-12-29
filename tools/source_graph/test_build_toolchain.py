"""Check the compiler release, local transpiler override and receipts without building."""
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from generator_toolchain.build_toolchain import redirect_transpiler
import site_environment as site
from site_environment import C2RUST_VERSION, TOOL_INPUT, source_digest, tool_inputs
from test_update_progress import INVENTORY, OTHER


class CompilerInputs(unittest.TestCase):
    def test_release_and_patch_match_the_archive(self):
        cfg = json.loads(TOOL_INPUT.read_bytes())
        archive = Path(cfg['crate']['url'])
        self.assertEqual(archive.name, f'c2rust-{C2RUST_VERSION}.crate')
        self.assertEqual(tool_inputs()[archive.with_suffix('.patch').name], cfg['patch_sha256'])

    def test_only_the_pinned_transpiler_loses_its_registry_fields(self):
        lock = Mock(spec=Path)
        fields = 'source = "registry+example"\nchecksum = "abc"\n'
        other = '[[package]]\nname = "other"\nversion = "1.0.0"\n' + fields
        target = f'[[package]]\nname = "c2rust-transpile"\nversion = "{C2RUST_VERSION}"\n'
        lock.read_text.return_value = other + target + fields
        redirect_transpiler(lock, 'abc')
        lock.write_text.assert_called_once_with(other + target)

        lock.write_text.reset_mock()
        lock.read_text.return_value = other + target.replace(C2RUST_VERSION, '0.0.0') + fields
        with self.assertRaisesRegex(ValueError, 'unexpected transpiler lock entry'):
            redirect_transpiler(lock, 'abc')
        lock.write_text.assert_not_called()


class SourceReceipts(unittest.TestCase):
    def setUp(self):
        root = Path(self.enterContext(TemporaryDirectory(dir=Path.home()))).resolve()
        self.folder = root / 'tools'
        self.folder.mkdir(mode=0o700)
        self.sources = root / 'SOURCES.tsv'
        self.sources.write_text(INVENTORY)
        self.enterContext(patch.object(site, 'SOURCES', self.sources))
        self.enterContext(patch.object(site, 'reference', return_value=root / 'original'))
        self.addCleanup(site.receipt.cache_clear)

    def test_receipt_requires_the_digest_and_accepts_review_changes(self):
        path = self.folder / 'tools.json'
        report = dict(sources=site.file_sha(self.sources), tool_inputs=tool_inputs())
        path.write_text(json.dumps(report))
        with self.assertRaisesRegex(ValueError, 'out of date'):
            site.receipt(self.folder)
        report['source_digest'] = source_digest()
        path.write_text(json.dumps(report))
        self.sources.write_text(INVENTORY.replace('runtime/c.rs', 'runtime/d.rs'))
        with self.assertRaisesRegex(ValueError, 'out of date'):
            site.receipt(self.folder)
        self.sources.write_text(INVENTORY.replace('partially_ported', 'differential_verified'))
        self.assertEqual(site.receipt(self.folder), report)

    def test_all_rows_and_columns_remain_bound_to_the_build(self):
        text = INVENTORY.replace(OTHER, 'notes.txt')
        self.sources.write_text(text)
        digest = source_digest()
        header, first, other, last = text.splitlines(keepends=True)
        for changed in (header + first + last + other, text.replace('notes.txt', 'other.txt'),
                        text.replace('b' * 64, 'c' * 64), text.replace('translated', 'adapted'),
                        text.replace('\t3\t', '\t4\t'), text.replace('relationship', 'category')):
            self.sources.write_text(changed)
            self.assertNotEqual(source_digest(), digest)
        for invalid in (text.replace('relationship', 'local_file'), text.replace('partially_ported', 'unknown'),
                        text.replace('partially_ported', 'ported_unverified', 1)):
            self.sources.write_text(invalid)
            with self.assertRaises(ValueError):
                source_digest()


if __name__ == '__main__':
    unittest.main()
