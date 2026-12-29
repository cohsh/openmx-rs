"""Check the compiler release and the local transpiler override without building."""
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import Mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
from generator_toolchain.build_toolchain import redirect_transpiler
from site_environment import C2RUST_VERSION, TOOL_INPUT, tool_inputs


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


if __name__ == '__main__':
    unittest.main()
