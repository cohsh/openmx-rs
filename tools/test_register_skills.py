"""Check discovery and collision handling without changing a real installation."""
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from register_skills import register


class SkillRegistration(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory(dir=Path.home()))).resolve()
        self.names = ['openmx-rs-one', 'openmx-rs-two']
        for name in self.names:
            source = self.root / 'skills' / name
            source.mkdir(parents=True)
            (source / 'SKILL.md').write_text(name)
        self.links = self.root / '.agents/skills'

    def test_install_once_and_verify(self):
        with self.assertRaisesRegex(ValueError, 'Missing links'):
            register(self.root, check=True)
        self.assertFalse(self.links.exists())
        self.assertEqual(register(self.root), self.names)
        self.assertEqual(register(self.root, check=True), self.names)
        self.assertEqual(register(self.root), self.names)
        for name in self.names:
            link = self.links / name
            self.assertFalse(link.readlink().is_absolute())
            self.assertTrue(link.samefile(self.root / 'skills' / name))

    def test_conflict_leaves_all_entries_in_place(self):
        self.links.mkdir(parents=True)
        existing = self.links / self.names[1]
        existing.write_text('existing entry')
        with self.assertRaisesRegex(ValueError, 'Conflicting skill'):
            register(self.root)
        self.assertEqual(list(self.links.iterdir()), [existing])
        self.assertEqual(existing.read_text(), 'existing entry')

    def test_redirected_destination_is_rejected(self):
        self.links.parent.symlink_to(self.root, target_is_directory=True)
        with self.assertRaisesRegex(ValueError, 'local directory'):
            register(self.root)


if __name__ == '__main__':
    unittest.main()
