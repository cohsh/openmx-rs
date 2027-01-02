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
LNO_PROFILE = 'PROFILE 1 1 12 0 0 2\n'
# Distinct synthetic UH_dc, Uxc0_dc and Uxc1_dc in Hartree (-2, 1/4, 1/8).
LNO_TERMS = ('F energy 19 c000000000000000\n'
             'F energy 20 3fd0000000000000\n'
             'F energy 21 3fc0000000000000\n')


def values(name, indices):
    return ''.join(f'F {name} {i} {ONE}\n' for i in indices)


def cluster_step(md=1, *, spin=0, lno=False, rank=0, atoms=(1, 2), iterations=2, converged=1):
    """Two one-orbital atoms, with only the on-site density blocks on each owner."""
    levels, tags = {
        0: ([1, 2], []),
        1: ([1, 2, 4, 5], ['SPIN 1']),
        3: ([1, 2, 3, 4], ['SPIN 1', 'SPIN 2', 'SPIN 3', 'IMAG 0', 'IMAG 1']),
    }[spin]
    head = (values('energy', [0]) + values('residual', [0, 1]) + values('eigenvalue', [0])
            + f'SHAPE 2 {len(atoms)} 2\n')
    spectrum = values('eigenvalue', levels) if rank == 0 else ''
    blocks = values('charge', [2, 3, 4, 5, 0, 1, 6])
    for channel, tag in enumerate(['', *tags]):
        if tag:
            blocks += tag + '\n'
        for local, atom in enumerate(atoms, 1):
            blocks += f'ATOM {local} {atom} 1 0\nNEIGHBOR 0 {atom} 1\n'
            blocks += values('density', [channel * len(atoms) + local - 1])
    iteration = head + ('' if lno else spectrum) + blocks
    text = ''.join(f'EVENT 1 {md} 1 1 {i}\n' + iteration for i in range(1, iterations + 1))
    text += (f'EVENT {3 if lno else 2} {md} 0 0 {iterations}\nCONVERGED {converged}\n'
             + head + spectrum + blocks)
    if rank == 0:
        text += (values('geometry', range(9))
                 + ''.join(values('geometry', [i + 9]) + values('force', [i]) for i in range(6))
                 + values('stress', range(9)) + values('energy', range(1, 19)))
        if lno:
            text += LNO_TERMS
    return text + f'END {iterations} {text.count("F ")}\n'


STEP = cluster_step()
SNAPSHOT = PROFILE + STEP
SECOND = cluster_step(2)


def rank_stream(rank, *atoms, lno=False):
    return f'PROFILE 2 1 {12 if lno else 2} 0 0 2\nRANK {rank}\n' + ''.join(
        cluster_step(i, rank=rank, atoms=(atom,), lno=lno) for i, atom in enumerate(atoms, 1))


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
        for spin, last_tag, count in [(1, 'SPIN 1', 105), (3, 'IMAG 1', 129)]:
            stream = f'PROFILE 1 1 2 {spin} 0 2\n' + cluster_step(spin=spin)
            with self.subTest(spin=spin):
                self.reference.write_text(stream)
                self.candidate.write_text(stream)
                self.assertEqual(compare(self.reference, self.candidate, 0, 0)['values'], count)
                self.candidate.write_text(stream.replace(last_tag, 'SPIN 0'))
                with self.assertRaisesRegex(ValueError, 'records differ'):
                    compare(self.reference, self.candidate, 0, 0)

    def test_cluster_lno_final_spectrum_and_double_counting(self):
        for spin, library, count in [(0, 2, 92), (1, 1, 100)]:
            with self.subTest(spin=spin, library=library):
                stream = f'PROFILE 1 1 12 {spin} 0 {library}\n' + cluster_step(spin=spin, lno=True)
                self.reference.write_text(stream)
                self.candidate.write_text(stream)
                details = {}
                self.assertEqual(compare(self.reference, self.candidate, 0, 0, details=details),
                                 dict(md_steps=1, scf_iterations=2, values=count, max_abs_error=0))
                self.assertEqual(details, dict(solver=12, spin=spin, atoms=2, final_UvdW=[1.0, 1.0]))
                for field in [values('eigenvalue', [5 if spin else 2]), *LNO_TERMS.splitlines(keepends=True)]:
                    key, bits = field.rsplit(' ', 1)
                    self.candidate.write_text(stream.replace(field, key + ' 0000000000000000\n'))
                    with self.assertRaisesRegex(ValueError, 'differs'):
                        compare(self.reference, self.candidate, 0, 0)
                    self.assertEqual(compare(self.reference, self.candidate, 0, 1)['max_abs_error'],
                                     abs(finite_double(bits)))

    def test_cluster_lno_requires_its_own_complete_converged_final_event(self):
        stream = LNO_PROFILE + cluster_step(lno=True)
        first = LNO_PROFILE + cluster_step(lno=True, iterations=1)
        cases = [
            (LNO_PROFILE + cluster_step(lno=True, iterations=1, converged=0), 'SCF did not converge'),
            (first, 'Cluster-LNO cannot converge'),
            (stream + cluster_step(2, lno=True, iterations=1), 'Cluster-LNO cannot converge'),
            (first.replace(ONE, '7ff8000000000000', 1), r'non-finite energy\[0\]'),
            (stream.partition('EVENT 3')[0], 'missing or truncated'),  # Old iteration-only snapshot.
            (stream.replace('EVENT 3', 'EVENT 2'), 'invalid MD step or event'),
            (SNAPSHOT.replace('EVENT 2', 'EVENT 3'), 'invalid MD step or event'),
            (stream.replace('EVENT 3 1 0 0 2', 'EVENT 3 1 1 0 2'), 'invalid final event'),
            (stream.replace('CONVERGED 1', 'CONVERGED 0'), 'SCF did not converge'),
            (stream.replace(LNO_TERMS, ''), r'expected energy\[19\]'),
            (stream.replace('3fc0000000000000', '7ff0000000000000'), r'non-finite energy\[21\]'),
            (stream.replace('F charge 2', values('eigenvalue', [1]) + 'F charge 2', 1), r'expected charge\[2\]'),
            (stream.replace(values('eigenvalue', [2]), ''), r'expected eigenvalue\[2\]'),
            (stream.replace('END 2 92', 'END 2 89'), 'wrong END counts'),
        ]
        for profile in ('3 0 2', '0 1 2', '0 0 0'):
            cases.append((stream.replace(LNO_PROFILE, f'PROFILE 1 1 12 {profile}\n'), 'unsupported Cluster-LNO'))
        for index, (text, reason) in enumerate(cases):
            with self.subTest(case=index), self.assertRaisesRegex(ValueError, reason):
                self.reference.write_text(text)
                self.candidate.write_text(text)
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

    def test_cluster_lno_all_ranks_close_each_step(self):
        first, second = rank_stream(0, 1, 2, lno=True), rank_stream(1, 2, 1, lno=True)
        for path in (self.reference, self.candidate):
            self.write_ranks(path, first, second)
        self.assertEqual(compare(self.reference, self.candidate, 0, 0, ranks=2),
                         dict(md_steps=2, scf_iterations=4, values=250, max_abs_error=0))
        before, final = second.split('EVENT 3', 1)
        extra = final.replace('F charge 2', values('eigenvalue', [1]) + 'F charge 2', 1)
        for other, reason in [
                (before + 'EVENT 3' + extra, r'expected charge\[2\]'),
                (rank_stream(1, 2, 1), 'different profiles'),
                (second.replace('SHAPE 2 1 2', 'SHAPE 2 1 3'), 'global dimensions'),
                (second.replace('EVENT 1 2 1 1 2', 'EVENT 1 2 1 2 2'), 'different steps'),
                (second.replace('CONVERGED 1', 'CONVERGED 0'), 'SCF did not converge'),
                (second.partition('EVENT 3 2')[0], 'missing or truncated'),
                (second.replace('END 2 36', 'END 2 89'), 'wrong END counts')]:
            with self.subTest(reason=reason), self.assertRaisesRegex(ValueError, '^Rank 1: .*' + reason):
                for path in (self.reference, self.candidate):
                    self.write_ranks(path, first, other)
                compare(self.reference, self.candidate, 0, 0, ranks=2)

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
                 (good[0], rank_stream(1, 2, 2)),                   # the ranks disagree on the steps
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
