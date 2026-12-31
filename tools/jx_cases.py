"""Cases of the exchange coupling program jx on small scfout files with matrices from fixed formulas."""
from math import pi
import struct
from typing import NamedTuple

from program_cases import Case


HOME = (0, 0, 0)
LATTICE = (8.0, 9.0, 10.0)              # edges of the orthorhombic cell in Bohr
WRITTEN = 'temporal_12345.input'        # the copy of the OpenMX input that every read scfout file leaves


class Model(NamedTuple):
    orbitals: tuple[int, ...]           # basis functions of each atom
    bonds: tuple                        # atom, atom, cell of the second one; the reverse bond is added


TRIMER = Model((2, 3, 1), (
    (1, 2, HOME), (2, 3, HOME), (1, 3, HOME), (1, 1, (1, 0, 0)), (2, 1, (1, 0, 0)), (3, 2, (0, 1, 0)),
    (2, 2, (0, 0, 1)), (1, 3, (0, 1, -1))))
TETRAMER = Model((1, 5, 2, 3), (
    (1, 2, HOME), (2, 3, HOME), (3, 4, HOME), (4, 1, HOME), (4, 1, (1, 0, 0)), (2, 4, (0, 1, 0)), (3, 3, (1, -1, 0)),
    (1, 2, (0, 0, 1)), (3, 1, (-1, 0, 1))))


def element(kind, i, a, j, b, cell):
    """Return a value between -1 and 1 that depends on every index and is equal for the reverse of a pair."""
    number = kind
    for part in min((i, a, j, b, *cell), (j, b, i, a, *(-n for n in cell))):
        number = (37 * number + part + 11) % 1021
    return (number - 510) / 512


def packed(code, *values):
    return struct.pack(f'<{len(values)}{code}', *values)


def scfout(solver, model=TRIMER, spin=1, scale=1.0, version=3):
    """Write symmetric matrices in the order of the reader, with a positive definite overlap.

    The images of the home cell come first in the list of neighbours. The search for the pair of an atom with itself
    then passes other pairs, and the cluster solver, which keeps the last block of two atoms, keeps the home cell.
    """
    atoms = range(1, len(model.orbitals) + 1)
    pairs = {(i, i, HOME) for i in atoms}
    for i, j, cell in model.bonds:
        pairs |= {(i, j, cell), (j, i, tuple(-n for n in cell))}
    cells = sorted({cell for *_, cell in pairs}, key=lambda cell: (cell != HOME, cell))
    neighbours = {i: sorted(((cell == HOME, cell, j) for first, j, cell in pairs if first == i)) for i in atoms}

    def matrix(kind, size, diagonal=None):
        """List the blocks of all pairs. The diagonal depends on atom and orbital."""
        return [size * element(kind, i, a, j, b, cell)
                + (diagonal(i, a) if diagonal and home and (i, a) == (j, b) else 0)
                for i in atoms for home, cell, j in neighbours[i]
                for a in range(model.orbitals[i - 1]) for b in range(model.orbitals[j - 1])]

    def level(i, a, sign):
        return scale * (0.17 * a - 0.07 * i - 0.25 + sign * (0.05 + 0.02 * i + 0.01 * a))

    def three(edges):
        """Write three vectors along the axes. The first number of each vector is unused."""
        return [edge * (n == axis) for n, edge in enumerate(edges, 1) for axis in range(4)]

    # The two spins of a collinear calculation, then the real and imaginary off-diagonal parts of a noncollinear one.
    levels = [lambda i, a: level(i, a, -1), lambda i, a: level(i, a, 1), None, None]
    occupations = [lambda i, a: (0.95 - 0.02 * i) * 0.6 ** a, lambda i, a: (0.85 - 0.01 * i) * 0.5 ** a, None, None]
    text = (f'System.Name model{solver}\n', 'Atoms.Number %d\n' % len(atoms))
    return b''.join((
        packed('i', len(atoms), spin + 4 * version, 0, 0, 0, len(cells) - 1, 1),
        packed('d', *(x for cell in cells for x in (0, *(n * edge for n, edge in zip(cell, LATTICE))))),
        packed('i', *(n for cell in cells for n in (0, *cell))),
        packed('i', *model.orbitals, *(len(neighbours[i]) - 1 for i in atoms)),
        packed('i', *(j for i in atoms for *_, j in neighbours[i])),
        packed('i', *(cells.index(cell) for i in atoms for _, cell, _ in neighbours[i])),
        packed('d', *three(LATTICE), *three([2 * pi / edge for edge in LATTICE]),
               *(x for i in atoms for x in (0, 1.5 * i, 0.5 * i, 0.25 * i))),
        packed('d', *(x for s in range(spin + 1) for x in matrix(s, 0.1 * scale, levels[s]))),
        packed('d', *(x for s in range(3 * (spin == 3)) for x in matrix(4 + s, 0.05))),
        packed('d', *matrix(7, 0.04, lambda i, a: 1)),
        # The matrices of position and momentum, which jx does not use.
        packed('d', *(x for n in range(6) for x in matrix(8 + n, 0.5))),
        packed('d', *(x for s in range(spin + 1) for x in matrix(14 + s, 0.02, occupations[s]))),
        packed('d', *(x for s in range(2) for x in matrix(18 + s, 0.01))),
        packed('i', solver),
        # Chemical potential, temperature, two dipole moments, number of electrons and total spin.
        packed('d', -0.08 * scale, 2500.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 7.0, 0.5),
        packed('i', len(text)),
        *(line.encode().ljust(256, b'\0') for line in text)))


CELL_PAIRS = ((1, 2, 0, 0, 0), (2, 3, 1, 0, 0), (3, 1, 0, -1, 1), (2, 2, 0, 1, 2), (1, 1, -1, 2, 0))
HOME_PAIRS = ((2, 1), (1, 3), (2, 2), (3, 2), (3, 3))


def configuration(keywords='', cellid=CELL_PAIRS, nocellid=HOME_PAIRS):
    """Give both lists by default, so the choice between them matters. Both have the same length."""
    lines = [f'Num.ij.pairs {len(cellid or nocellid)}']
    for name, rows in (('cellid', cellid), ('nocellid', nocellid)):
        if rows:
            lines += [f'<ijpairs.{name}', *(' '.join(map(str, row)) for row in rows), f'ijpairs.{name}>']
    return keywords + ''.join(line + '\n' for line in lines)


def cases():
    """Reach every line of the jx units. The test entry covers what the program itself does not reach."""
    def run(label, data, text, *rank, **changes):
        files = {}
        if data is not None:
            files['model.scfout'] = data
        if text is not None:
            files['jx.config'] = text.encode()
        return Case('jx', label, files, ('model.scfout', 'jx.config', *rank), **{'products': (WRITTEN,), **changes})

    band = scfout(3)
    total, orbitals = 'Flag.PeriodicSum on\n', 'Flag.LNO on\n'
    yield run('cluster', scfout(2), configuration())
    yield run('cluster2', scfout(7, TETRAMER), configuration(orbitals, nocellid=()))
    # The growth test of the inverse iteration in DSYEVX depends on the norm, so it reports these vectors as failed.
    yield run('cluster-small-norm', scfout(2, scale=1e-3), configuration())
    yield run('cluster-without-configuration', scfout(2, spin=0), None)
    for solver in (1, 4, 5, 6):
        yield run(f'no-calculation-solver-{solver}', scfout(solver), configuration())

    yield run('sum', band, configuration(total + 'Num.Kgrid 3 2 1\nBunch.ij.pairs 2\n'))
    yield run('sum-cell-list', scfout(3, TETRAMER), configuration(
        total + 'Num.Kgrid 2 1 3\n', ((4, 2, 1), (1, 3, 0, 1), (3, 4, 0, 0, 1)), ()))
    yield run('sum-orbitals', scfout(3, TETRAMER), configuration(
        total + orbitals + 'LNO.occ.cutoff 0.5\nNum.Kgrid 1 3 2\nBunch.ij.pairs 4\n'))
    yield run('sum-without-pairs', scfout(3, spin=0), total)

    yield run('pairs', band, configuration('Num.Poles 7\nNum.Kgrid 2 3 1\nBunch.ij.pairs 2\n'))
    yield run('pairs-defaults', band, configuration())
    yield run('pairs-orbitals-default', scfout(3, TETRAMER), configuration(orbitals + 'Num.Poles 5\nNum.Kgrid 1 2 3\n'))
    yield run('pairs-orbitals', scfout(3, TETRAMER), configuration(
        orbitals + 'LNO.occ.cutoff 0.3\nNum.Poles 5\nNum.Kgrid 1 2 3\nBunch.ij.pairs 3\n'))
    yield run('pairs-without-orbitals', band, configuration(
        orbitals + 'LNO.occ.cutoff 2.0\nNum.Poles 3\nNum.Kgrid 2 2 2\nBunch.ij.pairs 9\n'))
    yield run('pairs-noncollinear', scfout(3, spin=3), configuration('Num.Poles 4\nNum.Kgrid 1 2 2\n'))
    yield run('without-pairs', band, '')

    def entry(label, *arguments, **changes):
        return Case('jx', label, {}, arguments, entry=True, **changes)

    yield entry('functions', 'functions')
    yield entry('dsyevx-refused', 'dsyevx', status=10)
    yield entry('zheev-refused', 'zheev', status=10)
    yield entry('without-arguments')
    yield entry('without-second-argument', 'model.scfout')
    yield run('without-scfout', None, configuration(), entry=True, status=1, products=())
    yield run('older-scfout', scfout(3, version=2), configuration(), entry=True, products=())
    yield run('band-without-configuration', band, None, entry=True)
    for n, mesh in enumerate(('0 2 3', '2 0 3', '2 3 -1'), 1):
        yield run(f'invalid-mesh-{n}', band, configuration(f'Num.Kgrid {mesh}\n'), entry=True)
    # An atom without basis functions gives LAPACK a leading dimension of zero.
    yield run('atom-without-orbitals', scfout(3, Model((2, 3, 1, 0), (*TRIMER.bonds, (4, 1, HOME)))), configuration(
        orbitals + 'LNO.occ.cutoff 0.5\nNum.Poles 2\n'), entry=True)
    yield run('observed-sum', band, configuration(
        total + orbitals + 'LNO.occ.cutoff 0.4\nNum.Kgrid 2 2 2\nBunch.ij.pairs 9\n'), entry=True)
    yield run('observed-pairs', band, configuration(
        orbitals + 'LNO.occ.cutoff 0.5\nNum.Poles 3\nNum.Kgrid 2 1 2\nBunch.ij.pairs 2\n'), entry=True)
    yield run('cluster-two-ranks', scfout(2), configuration(), '0/2', entry=True)
    for rank in range(2):
        yield run(f'sum-rank-{rank}', band, configuration(
            total + 'Num.Kgrid 3 2 1\nBunch.ij.pairs 2\n'), f'{rank}/2', entry=True)
        yield run(f'pairs-rank-{rank}', band, configuration(
            'Num.Poles 3\nNum.Kgrid 1 2 2\nBunch.ij.pairs 2\n'), f'{rank}/2', entry=True)
