"""Synthetic snapshots for the SCF comparator."""
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_support import workspace
from compare_scf import compare, finite_double
from port2rust_pin import core


ONE = '3ff0000000000000'
PROFILE = 'PROFILE 1 1 2 0 0 2\n'


def values(name, indices):
    return ''.join(f'F {name} {i} {ONE}\n' for i in indices)


def density(first_index):
    """Two atoms with one orbital each and only the on-site density blocks."""
    return ('ATOM 1 1 1 0\nNEIGHBOR 0 1 1\n' + values('density', [first_index])
            + 'ATOM 2 2 1 0\nNEIGHBOR 0 2 1\n' + values('density', [first_index + 1]))


STATE = (values('energy', [0]) + values('residual', [0, 1]) + values('eigenvalue', [0])
         + 'SHAPE 2 2 2\n' + values('eigenvalue', [1, 2]) + values('charge', [2, 3, 4, 5, 0, 1, 6])
         + density(0))
STEP = ('EVENT 1 1 1 1 1\n' + STATE + 'EVENT 1 1 1 1 2\n' + STATE
        + 'EVENT 2 1 0 0 2\nCONVERGED 1\n' + STATE + values('geometry', range(9))
        + ''.join(values('geometry', [i + 9]) + values('force', [i]) for i in range(6))
        + values('stress', range(9)) + values('energy', range(1, 19)) + 'END 2 93\n')
SNAPSHOT = PROFILE + STEP
SECOND = STEP.replace('EVENT 1 1 ', 'EVENT 1 2 ').replace('EVENT 2 1 ', 'EVENT 2 2 ')


def rank_step(rank, atom, step=1):
    """One MD step as the given rank of two writes it while it owns the given atom."""
    block = f'ATOM 1 {atom} 1 0\nNEIGHBOR 0 {atom} 1\n' + values('density', [0])
    state = (STATE.replace('SHAPE 2 2 2', 'SHAPE 2 1 2').replace(density(0), block))
    text = STEP.replace(STATE, state)
    if rank:
        state = state.replace(values('eigenvalue', [1, 2]), '')
        text = ('EVENT 1 1 1 1 1\n' + state + 'EVENT 1 1 1 1 2\n' + state + 'EVENT 2 1 0 0 2\nCONVERGED 1\n'
                + state + 'END 2 36\n')
    return (text.replace('END 2 93', 'END 2 90').replace('EVENT 1 1 ', f'EVENT 1 {step} ')
            .replace('EVENT 2 1 ', f'EVENT 2 {step} '))


def rank_stream(rank, *atoms):
    return f'PROFILE 2 1 2 0 0 2\nRANK {rank}\n' + ''.join(rank_step(rank, atom, i) for i, atom in enumerate(atoms, 1))


class CompareSCF(unittest.TestCase):
    def setUp(self):
        folder = workspace(self)
        self.reference = folder / 'reference'
        self.candidate = folder / 'candidate'
        self.reference.write_text(SNAPSHOT)

    def test_multiple_steps(self):
        for path in (self.reference, self.candidate):
            path.write_text(SNAPSHOT + SECOND)
        self.assertEqual(compare(self.reference, self.candidate, 0, 0),
                         dict(md_steps=2, scf_iterations=4, values=186, max_abs_error=0))

    def test_details_use_the_last_dispersion_component_in_reference_order(self):
        for path, bits in [(self.reference, '4000000000000000'), (self.candidate, '4008000000000000')]:
            path.write_text(SNAPSHOT + SECOND.replace('energy 14 ' + ONE, 'energy 14 ' + bits))
        details = {}
        compare(self.reference, self.candidate, 1, 0, details=details)
        self.assertEqual(details, dict(solver=2, spin=0, atoms=2, final_UvdW=[2.0, 3.0]))

    def test_collinear_and_noncollinear_density_records(self):
        for spin, extra_levels, tags, count in [
                (1, [4, 5], ['SPIN 1'], 105),
                (3, [3, 4], ['SPIN 1', 'SPIN 2', 'SPIN 3', 'IMAG 0', 'IMAG 1'], 129)]:
            blocks = ''.join(tag + '\n' + density(i * 2) for i, tag in enumerate(tags, 1))
            extra = values('eigenvalue', extra_levels)
            state = STATE.replace('F charge 2', extra + 'F charge 2') + blocks
            step = STEP.replace(STATE, state).replace('END 2 93', f'END 2 {count}')
            stream = f'PROFILE 1 1 2 {spin} 0 2\n' + step
            with self.subTest(spin=spin):
                self.reference.write_text(stream)
                self.candidate.write_text(stream)
                self.assertEqual(compare(self.reference, self.candidate, 0, 0)['values'], count)
                self.candidate.write_text(stream.replace(tags[-1], 'SPIN 0'))
                with self.assertRaisesRegex(ValueError, 'records differ'):
                    compare(self.reference, self.candidate, 0, 0)

    def test_first_difference_and_combined_tolerance(self):
        for name, i in [('residual', 1), ('density', 1), ('eigenvalue', 2), ('force', 5), ('energy', 16)]:
            with self.subTest(name=name):
                field = values(name, [i])
                self.candidate.write_text(SNAPSHOT.replace(field, field.replace(ONE, '3ff8000000000000'), 1))
                with self.assertRaisesRegex(ValueError, name):
                    compare(self.reference, self.candidate, 0.25, 0.2)
                self.assertEqual(compare(self.reference, self.candidate, 0.25, 0.25)['max_abs_error'], 0.5)

    def test_shared_rule_preserves_word_order_and_signed_zero_policy(self):
        self.reference.write_text(SNAPSHOT.replace(ONE, '8000000000000000', 1))
        self.candidate.write_text(SNAPSHOT.replace(ONE, '0000000000000000', 1))
        with patch.object(core, 'compare_f64', wraps=core.compare_f64) as compare_word:
            summary = compare(self.reference, self.candidate, 0.25, 0.125)
        self.assertEqual(summary['max_abs_error'], 0)
        self.assertEqual(compare_word.call_count, 93)
        first = compare_word.call_args_list[0]
        self.assertEqual(first.args, (1 << 63, 0))
        rule = first.kwargs['rule']
        self.assertEqual(rule, core.Rule('absolute_relative', atol=0.25, rtol=0.125))
        for call in compare_word.call_args_list:
            self.assertIs(call.kwargs['rule'], rule)
            self.assertIs(call.kwargs['exact_zero'], False)

    def test_first_bad_field_preserves_diagnostics(self):
        largest = sys.float_info.max
        for original, rust, reason in [
                (ONE, '7ff0000000000000', r'non-finite energy\[0\]'),
                ('7ff8000000000000', 'invalid', r'non-finite energy\[0\]'),
                ('7fefffffffffffff', 'ffefffffffffffff', r'energy\[0\] differs, reference .*?, candidate -')]:
            with self.subTest(original=original, rust=rust):
                self.reference.write_text(SNAPSHOT.replace(ONE, original, 1))
                self.candidate.write_text(SNAPSHOT.replace(ONE, rust, 1))
                with self.assertRaisesRegex(ValueError, '^Line 3: ' + reason):
                    compare(self.reference, self.candidate, largest, largest)
        with self.assertRaisesRegex(ValueError, 'non-finite value'):
            finite_double('7ff0000000000000\n')

    def test_matching_but_invalid_streams(self):
        cases = ['', PROFILE, SNAPSHOT[:-1], SNAPSHOT + STEP, SNAPSHOT + 'garbage\n',
                 SNAPSHOT.replace('PROFILE 1', 'PROFILE 2'), SNAPSHOT.replace('CONVERGED 1', 'CONVERGED 0'),
                 SNAPSHOT.replace('EVENT 1 1 1 1 2', 'EVENT 1 1 1 1 3'),
                 SNAPSHOT.replace('SHAPE 2 2 2', 'SHAPE 2 1 2'), SNAPSHOT.replace('ATOM 2 2', 'ATOM 2 1'),
                 SNAPSHOT.replace('NEIGHBOR 0 2', 'NEIGHBOR 0 1'), SNAPSHOT.replace('END 2 93', 'END 2 92'),
                 SNAPSHOT.replace(values('force', [4]), '').replace('END 2 93', 'END 2 92'),
                 SNAPSHOT.replace(ONE, '7ff8000000000000', 1), SNAPSHOT.replace(ONE, '7ff0000000000000', 1)]
        for i, text in enumerate(cases):
            with self.subTest(case=i), self.assertRaises(ValueError):
                self.reference.write_text(text)
                self.candidate.write_text(text)
                compare(self.reference, self.candidate, 0, 0)

    def write_ranks(self, path, first, second):
        for rank, text in enumerate((first, second)):
            path.with_name(f'{path.name}.rank{rank}').write_text(text)

    def test_two_ranks_share_the_atoms_in_every_step(self):
        for path in (self.reference, self.candidate):
            self.write_ranks(path, rank_stream(0, 1, 2), rank_stream(1, 2, 1))
        self.assertEqual(compare(self.reference, self.candidate, 0, 0, ranks=2),
                         dict(md_steps=2, scf_iterations=4, values=252, max_abs_error=0))
        details = {}
        compare(self.reference, self.candidate, 0, 0, ranks=2, details=details)
        self.assertEqual(details, dict(solver=2, spin=0, atoms=2, final_UvdW=[1.0, 1.0]))

    def test_two_ranks_report_the_rank_of_the_first_difference(self):
        self.write_ranks(self.reference, rank_stream(0, 1), rank_stream(1, 2))
        self.write_ranks(self.candidate, rank_stream(0, 1), rank_stream(1, 2).replace(ONE, '3ff8000000000000', 1))
        with self.assertRaisesRegex(ValueError, r'^Rank 1: Line 4: energy\[0\] differs'):
            compare(self.reference, self.candidate, 0, 0, ranks=2)
        self.assertEqual(compare(self.reference, self.candidate, 0.5, 0, ranks=2)['max_abs_error'], 0.5)

    def test_invalid_rank_streams(self):
        good = rank_stream(0, 1), rank_stream(1, 2)
        cases = [(good[0], rank_stream(1, 1)),                       # one atom twice, the other never
                 (good[0], good[1].replace('RANK 1', 'RANK 0')),
                 (good[0], good[1].replace('PROFILE 2', 'PROFILE 3')),
                 (good[0], good[1] + rank_step(1, 2, 2)),            # the ranks disagree on the steps
                 (rank_stream(0, 1, 1), rank_stream(1, 2, 1)),       # the second step leaves atom 2 out
                 (good[0], good[1].replace('SHAPE 2 1 2', 'SHAPE 2 3 2')),
                 (good[0].replace('F geometry 0 ' + ONE + '\n', ''), good[1]),
                 (SNAPSHOT, SNAPSHOT)]
        for i, streams in enumerate(cases):
            with self.subTest(case=i), self.assertRaises(ValueError):
                for path in (self.reference, self.candidate):
                    self.write_ranks(path, *streams)
                compare(self.reference, self.candidate, 0, 0, ranks=2)
        self.write_ranks(self.reference, *good)
        self.candidate.with_name('candidate.rank0').write_text(good[0])
        self.candidate.with_name('candidate.rank1').unlink()
        with self.assertRaisesRegex(ValueError, 'Rank 1: Expected two distinct regular snapshot files'):
            compare(self.reference, self.candidate, 0, 0, ranks=2)
        with self.assertRaisesRegex(ValueError, 'positive number of ranks'):
            compare(self.reference, self.candidate, 0, 0, ranks=0)

    def test_different_lengths_and_metadata(self):
        for text in (SNAPSHOT[:-12], SNAPSHOT.replace('PROFILE 1 1', 'PROFILE 1 2')):
            self.candidate.write_text(text)
            with self.assertRaises(ValueError):
                compare(self.reference, self.candidate, 0, 0)

    def test_absent_or_same_file(self):
        with self.assertRaises(ValueError):
            compare(self.reference, self.candidate, 0, 0)
        self.candidate.hardlink_to(self.reference)
        with self.assertRaises(ValueError):
            compare(self.reference, self.candidate, 0, 0)

    def test_invalid_tolerances(self):
        self.candidate.write_text(SNAPSHOT)
        for atol, rtol in [(-1, 0), (0, float('nan')), (float('inf'), 0)]:
            with self.assertRaises(ValueError):
                compare(self.reference, self.candidate, atol, rtol)


if __name__ == '__main__':
    unittest.main()
