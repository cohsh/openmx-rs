"""Compare the streams that tests/methane_scf_observer.c writes for two runs.

Use separate upstream and Rust runs with the same number of MPI ranks. Every F
field in its native units must satisfy
abs(candidate - reference) <= atol + rtol * abs(reference). Both tolerances are
required. Each rank writes one stream; the streams of one rank are compared
with each other, and together the ranks must own every atom once. This checks
the observed steps, not input provenance or the requested MD length. Solver 12
lacks a final event in this format.
"""
import argparse
from contextlib import contextmanager
from functools import cache
import json
import math
from pathlib import Path
import re
import sys

if __name__ == '__main__':
    sys.path.insert(0, str(Path(__file__).resolve().parent))


@cache
def _core():
    """Load the pinned comparison library only for commands that use it."""
    from port2rust_pin import core
    return core


def finite_double(bits):
    """Decode the hexadecimal binary64 representation used by both observers."""
    number = _core().decode_f64(int(bits, 16))
    if not math.isfinite(number):
        raise ValueError('non-finite value')
    return number


class _Comparison:
    """Consume both streams together using one copy of the observer grammar."""

    def __init__(self, reference, candidate, rule, ranks=1, rank=0):
        self.reference, self.candidate = reference, candidate
        self.core, self.rule = _core(), rule
        self.ranks, self.rank = ranks, rank
        self.line = self.values = 0
        self.max_error = 0.0
        self.atoms, self.owned = 0, []

    def fail(self, reason):
        raise ValueError(f'Line {self.line}: {reason}')

    def require(self, condition, reason):
        if not condition:
            self.fail(reason)

    def row(self, optional=False):
        self.line += 1
        a, b = self.reference.readline(), self.candidate.readline()
        if optional and not a and not b:
            return None
        self.require(a.endswith('\n') and b.endswith('\n'), 'missing or truncated record')
        return a.split(), b.split()

    def header(self, name, size, optional=False):
        pair = self.row(optional)
        if pair is None:
            return None
        fields, other = pair
        self.require(fields == other, f'{name} records differ')
        self.require(len(fields) == size + 1 and fields[0] == name
                     and all(x.isdecimal() for x in fields[1:]), f'invalid {name} record')
        return tuple(map(int, fields[1:]))

    def value(self, name, index):
        prefix = ['F', name, str(index)]
        words = []
        for fields in self.row():
            if len(fields) != 4 or fields[:3] != prefix or not re.fullmatch('[0-9a-f]{16}', fields[3]):
                # An invalid reference takes precedence over a malformed candidate.
                if words and not math.isfinite(self.core.decode_f64(words[0])):
                    self.fail(f'non-finite {name}[{index}]')
                self.fail(f'expected {name}[{index}]')
            words.append(int(fields[3], 16))
        result = self.core.compare_f64(*words, rule=self.rule, exact_zero=False)
        if not result.passed:
            if result.status == 'nonfinite_input':
                self.fail(f'non-finite {name}[{index}]')
            ref, actual = map(self.core.decode_f64, words)
            self.fail(f'{name}[{index}] differs, reference {ref}, candidate {actual}')
        self.max_error = max(result.error, self.max_error)
        self.values += 1
        return words

    def pair(self, name, index):
        """Return the checked values in reference, candidate order."""
        return [self.core.decode_f64(word) for word in self.value(name, index)]

    def density(self, atoms, local, orbitals, spin):
        """Read the blocks of this rank's atoms and return those atoms in stream order."""
        widths = {}
        index = 0
        owned = None
        for channel in range(6 if spin == 3 else spin + 1):
            if channel:
                tag, i = ('SPIN', channel) if channel <= 3 else ('IMAG', channel - 4)
                self.require(self.header(tag, 1) == (i,), f'invalid {tag} index')
            seen = []
            for place in range(1, local + 1):
                position, atom, rows, neighbors = self.header('ATOM', 4)
                self.require(position == place and 1 <= atom <= atoms and atom not in seen,
                             'invalid atom mapping')
                seen.append(atom)
                self.require(rows > 0 and widths.setdefault(atom, rows) == rows, 'invalid basis size')
                for offset in range(neighbors + 1):
                    k, other, cols = self.header('NEIGHBOR', 3)
                    self.require(k == offset and 1 <= other <= atoms and (k or other == atom),
                                 'invalid neighbor mapping')
                    self.require(cols > 0 and widths.setdefault(other, cols) == cols,
                                 'invalid neighbor basis size')
                    for _ in range(rows * cols):
                        self.value('density', index)
                        index += 1
            self.require(owned in (None, seen), 'atom mapping changed between channels')
            owned = seen
            total = sum(widths.values())
            self.require(total == orbitals if len(widths) == atoms else total < orbitals,
                         'basis size differs from SHAPE')
        return tuple(owned)

    def event(self, solver, spin, final):
        if final:
            self.require(self.header('CONVERGED', 1) == (1,), 'SCF did not converge')
        self.value('energy', 0)
        self.value('residual', 0)
        self.value('residual', 1)
        self.value('eigenvalue', 0)
        atoms, local, orbitals = self.header('SHAPE', 3)
        self.require(0 < atoms <= orbitals and (local == atoms if self.ranks == 1 else 0 <= local <= atoms),
                     'invalid SHAPE')
        # Only the first rank writes the cluster eigenvalues and the final geometry records.
        if solver == 2 and self.rank == 0:
            for channel in range(2 if spin == 1 else 1):
                for i in range(1, (2 if spin == 3 else 1) * orbitals + 1):
                    self.value('eigenvalue', channel * (orbitals + 1) + i)
        for i in range(2, 2 * atoms + 2):
            self.value('charge', i)
        for i in (0, 1, 2 * atoms + 2):
            self.value('charge', i)
        owned = self.density(atoms, local, orbitals, spin)
        if final and self.rank == 0:
            for i in range(9):
                self.value('geometry', i)
            for i in range(3 * atoms):
                self.value('geometry', 9 + i)
                self.value('force', i)
            for i in range(9):
                self.value('stress', i)
            for i in range(1, 19):
                if i == 14:  # UvdW in the final energy vector of methane_scf_observer.c
                    self.dispersion = self.pair('energy', i)
                else:
                    self.value('energy', i)
        return atoms, orbitals, owned

    def run(self, expected_threads=None, details=None):
        ranks, threads, solver, spin, cnt, _ = self.header('PROFILE', 6)
        self.require(expected_threads is None or threads == expected_threads, 'unexpected thread count')
        self.require(ranks == self.ranks and threads > 0 and 1 <= solver <= 11
                     and spin in (0, 1, 3) and cnt in (0, 1), 'unsupported PROFILE')
        self.require(ranks == 1 or self.header('RANK', 1) == (self.rank,), 'invalid RANK record')
        steps = iterations = count = start = 0
        shape = owned = None
        while event := self.header('EVENT', 5, optional=steps > 0 and count == 0):
            kind, md, opt, current, scf = event
            self.require(md == steps + 1 and kind in (1, 2), 'invalid MD step or event')
            if kind == 1:
                count += 1
            else:
                self.require(count > 0 and opt == current == 0, 'invalid final event')
            self.require(scf == count, 'invalid SCF iteration')
            *observed, local = self.event(solver, spin, kind == 2)
            self.require(shape is None or shape == observed, 'SHAPE changed')
            self.require(owned is None or owned == local, 'atom mapping changed within a step')
            shape, owned = observed, local
            if kind == 2:
                self.require(self.header('END', 2) == (count, self.values - start), 'wrong END counts')
                self.owned.append(owned)
                steps += 1
                iterations += count
                count, start, owned = 0, self.values, None
        self.atoms = shape[0]
        if details is not None and self.rank == 0:
            details.update(solver=solver, spin=spin, atoms=shape[0], final_UvdW=self.dispersion)
        return dict(md_steps=steps, scf_iterations=iterations, values=self.values,
                    max_abs_error=self.max_error)


def check_tolerances(atol, rtol):
    return _core().Rule('absolute_relative', atol=atol, rtol=rtol)


def rank_files(path: Path, ranks: int):
    """The observers add the rank to the requested name when a run has several ranks."""
    if ranks < 1:
        raise ValueError('Expected a positive number of ranks')
    return [path] if ranks == 1 else [path.with_name(f'{path.name}.rank{rank}') for rank in range(ranks)]


@contextmanager
def snapshot_files(reference: Path, candidate: Path, atol: float, rtol: float, ranks: int = 1, rank: int = 0):
    """Read distinct observer streams using the same binary64 comparison rule."""
    rule = check_tolerances(atol, rtol)
    try:
        if not reference.is_file() or not candidate.is_file() or reference.samefile(candidate):
            raise ValueError('Expected two distinct regular snapshot files')
        with reference.open(encoding='ascii') as a, candidate.open(encoding='ascii') as b:
            yield _Comparison(a, b, rule, ranks, rank)
    except OSError as exc:
        raise ValueError(f'Cannot read snapshots: {exc}') from exc


def compare(reference: Path, candidate: Path, atol: float, rtol: float, *, expected_threads=None, details=None,
            ranks: int = 1) -> dict:
    """Return a summary or raise ValueError at the first invalid record or difference."""
    summaries, owned = [], []
    for rank, pair in enumerate(zip(rank_files(reference, ranks), rank_files(candidate, ranks))):
        try:
            with snapshot_files(*pair, atol, rtol, ranks, rank) as records:
                summaries.append(records.run(expected_threads, details))
                owned.append(records.owned)
                atoms = records.atoms
        except ValueError as error:
            raise ValueError(str(error) if ranks == 1 else f'Rank {rank}: {error}') from error
    first = summaries[0]
    if any((s['md_steps'], s['scf_iterations']) != (first['md_steps'], first['scf_iterations']) for s in summaries):
        raise ValueError('The ranks observed different steps')
    # The atoms move between ranks from one MD step to the next, so check each step.
    if any(sorted(atom for part in step for atom in part) != list(range(1, atoms + 1)) for step in zip(*owned)):
        raise ValueError('The ranks do not own every atom once')
    return dict(first, values=sum(s['values'] for s in summaries),
                max_abs_error=max(s['max_abs_error'] for s in summaries))


def tolerance_options(parser):
    parser.add_argument('--atol', type=float, required=True)
    parser.add_argument('--rtol', type=float, required=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('reference', type=Path)
    parser.add_argument('candidate', type=Path)
    parser.add_argument('--ranks', type=int, default=1, help='MPI ranks of both runs')
    tolerance_options(parser)
    args = parser.parse_args()
    try:
        print(json.dumps(compare(**vars(args)), sort_keys=True))
    except ValueError as exc:
        parser.error(str(exc))


if __name__ == '__main__':
    main()
