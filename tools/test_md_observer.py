"""Synthetic geometry updates with a free y axis and two fixed axes."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_support import workspace
from md_observer import compare_md
from test_compare_scf import ONE, values


ZERO = '0000000000000000'
PROFILE = 'OPT 1 1 3 1 0 2 0\nF MD_Opt_criterion 0 3fe0000000000000\nFIXED 1 1 0 1\n'


def step(number, done=False, dy=ZERO):
    force = ZERO if done else ONE
    return (f'BEFORE {number} 0\nAFTER {number} {int(done)}\nF Max_Force 0 {force}\n'
            + values('SD_scaling', [0]) + f'F SD_scaling_user 0 {force}\n'
            + values('Past_Utot', range(1, 6)).replace(ONE, ZERO)
            + ''.join(f'F displacement {i} {delta}\nF force_change {i} {ZERO}\n'
                      for i, delta in enumerate((ZERO, dy, ZERO)))
            + f'END {number} 14\n')


MOVE = step(1, dy=ONE)
RUN = PROFILE + MOVE + step(2)


class CompareMD(unittest.TestCase):
    def setUp(self):
        self.folder = workspace(self)

    def compare(self, first=RUN, second=None, steps=2, atoms=1, atol=0.0):
        a, b = self.folder / 'a', self.folder / 'b'
        a.write_text(first)
        b.write_text(first if second is None else second)
        return compare_md(a, b, atol, 0.0, steps=steps, atoms=atoms)

    def test_limit_and_early_convergence_are_distinct(self):
        result = self.compare()
        self.assertFalse(result['md_converged'])
        self.assertEqual((result['md_moved_steps'], result['md_fixed_axes'], result['md_values']), (1, 2, 29))
        early = PROFILE.replace('FIXED 1 1 0 1', 'FIXED 1 1 1 1') + step(1, done=True)
        result = self.compare(early, steps=1)
        self.assertTrue(result['md_converged'])
        self.assertEqual((result['md_max_iter'], result['md_moved_steps'], result['md_fixed_axes']), (2, 0, 3))

    def test_matching_but_incomplete_or_inconsistent_streams_fail(self):
        for bad in (RUN[:-1], RUN + MOVE, RUN.replace('OPT 1 1 3', 'OPT 1 1 0'),
                    RUN.replace('BEFORE 2 0', 'BEFORE 2 1'), RUN.replace('AFTER 2 0', 'AFTER 2 1'),
                    RUN.replace('END 1 14', 'END 1 15'), RUN.replace('FIXED 1 1 0 1', 'FIXED 1 1 1 1'),
                    RUN.replace('force_change 0 ' + ZERO, 'force_change 0 ' + ONE),
                    RUN.replace('Past_Utot 1 ' + ZERO, 'Past_Utot 1 7ff0000000000000'),
                    PROFILE + MOVE + step(2, dy=ONE), PROFILE + step(1, done=True) + step(2)):
            with self.subTest(stream=bad), self.assertRaises(ValueError):
                self.compare(bad)
        with self.assertRaises(ValueError):
            self.compare(PROFILE + MOVE, steps=1)
        with self.assertRaises(ValueError):
            self.compare(atoms=2)

    def test_numerical_tolerance_never_masks_a_changed_decision(self):
        scaled = RUN.replace('SD_scaling 0 ' + ONE, 'SD_scaling 0 3ff8000000000000', 1)
        with self.assertRaisesRegex(ValueError, 'SD_scaling'):
            self.compare(second=scaled)
        result = self.compare(second=scaled, atol=0.5)
        self.assertEqual(result['md_sd_scaling'][0], [1.0, 1.5])
        self.assertEqual(result['md_max_abs_error'], 0.5)
        with self.assertRaisesRegex(ValueError, 'movement'):
            self.compare(second=PROFILE + step(1) + step(2), atol=1.0)


if __name__ == '__main__':
    unittest.main()
