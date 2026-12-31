"""Synthetic inputs for the density-of-states, COHP and optical conductivity programs.

The files have the formats of Band_DFT_Dosout.c, Cluster_DFT_Dosout.c, Divide_Conquer_Dosout.c and TRAN_DFT_Dosout.c.
Fixed formulas give every level, population and matrix element, so that a wrong index or factor changes the output.
"""
from functools import reduce
from itertools import product
import struct
from typing import NamedTuple

from program_cases import Case


SHELLS = 'spdfg'
# Functions of each shell by species. The species together hold every shell, and none of them holds all.
BASIS = ((2, 1, 0, 0, 0), (1, 0, 2, 0, 1), (1, 1, 0, 1, 0))
# NAME_MAX is 255. With this base name the input files can exist, but no output file can.
LONG_NAME = 'd' * (255 - len('.Dos.val'))
MESH = 60


class System(NamedTuple):
    """A calculation. For each spin channel, bands holds the lower edge and the width of every band.

    Energies are in hartree. Bands and window are relative to the chemical potential.
    """
    bands: tuple
    mode: int = 1                   # 1 k points or a cluster, 5 divide-conquer, 6 NEGF, 7 Gaussian broadening
    grid: tuple = (1, 1, 1)
    noncollinear: bool = False
    window: tuple = (-0.006, 0.008)
    chemical_potential: float = -0.2
    first: int = 3                  # index of the first band
    atoms: tuple = (1, 0, 2, 1)     # species
    basis: tuple = BASIS


# Bands below, across, inside and above the window. A flat one has equal levels at all corners of a tetrahedron.
BANDS = ((-0.04, 0.003), (-0.009, 0.005), (-0.003, 0.004), (0.002, 0.0), (0.004, 0.006), (0.03, 0.004))
# At the energy of a corner the original keeps the density that it evaluated last. The flat band lies exactly at the
# lower end of the window, so there the second spin starts with the density of the first spin at the upper end.
EDGE_BANDS = ((-0.006, 0.0), (-0.005, 0.004), (-0.001, 0.003), (0.0025, 0.002), (0.005, 0.005), (0.04, 0.002))
ENERGIES = tuple((-0.006 + 0.00035 * i, 0.0) for i in range(40))
SYSTEMS = {
    'unpolarized-bands': System((BANDS,), grid=(4, 3, 2)),
    'collinear-bands': System((BANDS, EDGE_BANDS), grid=(1, 3, 2), chemical_potential=0.0),
    'noncollinear-bands': System((BANDS,), grid=(1, 1, 4), noncollinear=True),
    'cluster': System((BANDS, EDGE_BANDS)),
    'unpolarized-divide-conquer': System((BANDS,), 5),
    'collinear-divide-conquer': System((BANDS, EDGE_BANDS), 5),
    'noncollinear-divide-conquer': System((BANDS,), 5, noncollinear=True),
    'unpolarized-transport': System((ENERGIES,), 6, first=0),
    'collinear-transport': System((ENERGIES,) * 2, 6, first=0),
    'collinear-broadened': System((ENERGIES,) * 2, 7, first=0),
    'noncollinear-broadened': System((ENERGIES,), 7, noncollinear=True, first=0),
}


def value(*index):
    """A number from 0 to 1 that differs clearly between neighbouring indices."""
    return reduce(lambda seed, i: (seed + i + 1) * 1597 % 8191, index, 1) / 8191


def level(system, spin, band, point):
    edge, width = system.bands[spin][band]
    return system.chemical_potential + edge + width * value(spin, band, *point)


def orbitals(system):
    return [sum(n * (2 * l + 1) for l, n in enumerate(shells)) for shells in system.basis]


def populations(system, spin, band, point, atom):
    return [0.01 + 0.1 * value(spin, band, *point, atom, i) for i in range(orbitals(system)[system.atoms[atom]])]


def points(system):
    return list(product(*map(range, system.grid)))


def joined(form, items):
    return ''.join(map(form.format, items))


def text(rows):
    return ''.join(row + '\n' for row in rows).encode()


def block(name, rows):
    return [f'<{name}', *rows, f'{name}>']


def values(system):
    """The .Dos.val file. The divide-conquer method has no k points and writes its levels to the other file."""
    sizes, count, levels = orbitals(system), len(system.bands[0]), system.mode != 5
    spins = range(2 if system.noncollinear else len(system.bands))
    limits = [f'irange      {system.first} {system.first + count - 1}']
    # Only the writer for collinear bands knows these limits before the grid.
    early = system.mode == 1 and system.grid != (1, 1, 1) and not system.noncollinear
    rows = [f'mode        {system.mode}', f'NonCol      {system.noncollinear:d}']
    if levels:
        rows.append(f'N           {sum(sizes[species] for species in system.atoms)}')
    rows += [f'Nspin       {len(spins) - 1}', 'Erange      {:f} {:f}'.format(*system.window)]
    if early:
        rows += limits
    if levels:
        rows.append('Kgrid       {} {} {}'.format(*system.grid))
    rows += [f'atomnum     {len(system.atoms)}', *block('WhatSpecies', [joined('{} ', system.atoms)]),
             f'SpeciesNum     {len(sizes)}', *block('Spe_Total_CNO', [joined('{} ', sizes)]),
             'MaxL           4', *block('Spe_Num_CBasis', [joined('{} ', shells) for shells in system.basis]),
             f'ChemP       {system.chemical_potential:f}']
    if system.noncollinear:
        rows += block('SpinAngle', [f'{30 * i + 10:f} {45 * i:f}' for i in range(len(system.atoms))])
    if levels and not early:
        rows += limits
    if levels:
        rows += block('Eigenvalues', [
            joined('{} ', point) + joined('{:f} ', [level(system, spin % len(system.bands), band, point)
                                                   for band in range(count)])
            for point in points(system) for spin in spins])
    return text(rows)


def vectors(system):
    """The .Dos.vec file. That of a band calculation joins the k points of two processes."""
    if system.mode == 5:
        return cluster_levels(system)
    out, order = [], points(system)
    for point, channel, band in product(order[::2] + order[1::2], range(len(system.bands)),
                                        range(len(system.bands[0]))):
        out.append(struct.pack('=3i', *point))
        for atom, spin in product(range(len(system.atoms)), (0, 1) if system.noncollinear else (channel,)):
            row = populations(system, spin, band, point, atom)
            out.append(struct.pack(f'={len(row)}f', *row))
    return b''.join(out)


def cluster_levels(system):
    """The levels of the truncated cluster around each atom. Every second cluster has one level less."""
    rows = []
    for channel, atom in product(range(len(system.bands)), range(len(system.atoms))):
        size = len(system.bands[channel]) - atom % 2
        lines = [f'{size} {size}' if system.noncollinear else f'{size}']
        for band in range(size):
            energy = level(system, channel, band, (atom,))
            row = populations(system, channel, band, (), atom)
            if system.noncollinear:
                pairs = [part for pair in zip(row, populations(system, 1, band, (), atom)) for part in pair]
                lines.append(f'{band + 1:4d}  {energy:10.6f} {energy:10.6f} ' + joined('{:8.5f} ', pairs))
            else:
                lines.append(f'{band + 1:4d}  {energy:10.6f}  ' + joined('{:8.5f}', row))
        rows += block(f'AN{atom + 1}' + ('' if system.noncollinear else f'AN{channel}'), lines)
    return text(rows)


def damaged(data, name):
    """Copies of a file without the start and without the end of one block."""
    name = name.encode()
    for part, mark in (('start', b'<' + name), ('end', name + b'>')):
        if data.count(mark) != 1:
            raise ValueError(f'Expected one {part} of the block {name}')
        yield part, data.replace(mark, name)


def broadenings(system):
    """The first answers for each broadening that input_main offers, by its name in the output files."""
    width = b'0.02\n'               # in eV
    if system.mode == 6:
        return {'NEGF': b''}
    if system.mode == 7:
        return {'Gaussian': b''}
    if system.mode == 5 or system.grid == (1, 1, 1):
        return {'Gaussian': width}
    return {'Tetrahedron': b'1\n', 'Gaussian': b'2\n' + width}


def projections(system, kind, atoms, name='sample'):
    """One file for each function of each occupied shell and one for each selected atom."""
    for atom in atoms:
        yield f'{name}.PDOS.{kind}.atom{atom}'
        for l, count in enumerate(system.basis[system.atoms[atom - 1]]):
            if count:
                yield from (f'{name}.PDOS.{kind}.atom{atom}.{SHELLS[l]}{m + 1}' for m in range(2 * l + 1))


def dos(label, system, answers, products=(), name='sample', mesh=None):
    """Run main, or with a mesh the entry that also reaches the histogram and the projections."""
    files = {f'{name}.Dos.val': values(system), f'{name}.Dos.vec': vectors(system)}
    arguments = (*files, *(() if mesh is None else (str(mesh), name)))
    return Case('DosMain', label, files, arguments, answers, products=tuple(products), entry=mesh is not None)


def dos_cases():
    # The original indexes the divide-conquer projections by atom, not by position in the answer. The exchange of
    # two atoms of one species shows that and stays inside its arrays.
    selected, line = (4, 2, 3, 1), b'2\n4 2 3 1\n'
    for title, system in SYSTEMS.items():
        for kind, start in broadenings(system).items():
            label = f'{title}-{kind.lower()}'
            yield dos(f'{label}-total', system, start + b'1\n', [f'sample.DOS.{kind}'])
            yield dos(f'{label}-projected', system, start + line, projections(system, kind, selected), mesh=MESH)
            if title.startswith('collinear'):       # one system for each output function
                yield dos(f'{label}-without-name', system, start + b'1\n', [f'DOS.{kind}'], '')
                yield dos(f'{label}-long-name', system, start + b'1\n', name=LONG_NAME)
                # Through main, no projection file may show the uninitialized Doss[spin][0].
                yield dos(f'{label}-projected-long-name', system, start + line, name=LONG_NAME)
                yield dos(f'{label}-no-atoms', system, start + b'2\nnone\n')
        if title.endswith('bands'):
            yield dos(f'{title}-histogram', system, b'3\n1\n', ['sample.DOS.Histgram'], mesh=MESH)

    bands = SYSTEMS['collinear-bands']
    atom = bands._replace(atoms=(2,))
    yield dos('one-atom', atom, b'1\n2\n', projections(atom, 'Tetrahedron', (1,)), mesh=MESH)
    # At the end of the answers input_main reads its previous line again.
    for label, line, atoms in (('no-line', b'', (2,)), ('word-at-end', b'3  1 end\n', (3, 1)),
                               ('comma', b' 2,4\n', (2,))):
        yield dos(f'atoms-{label}', bands, b'1\n2\n' + line, projections(bands, 'Tetrahedron', atoms), mesh=MESH)
    yield dos('unknown-method', bands, b'4\n1\n')
    yield dos('unknown-output', bands, b'1\n3\n')
    yield Case('DosMain', 'path-without-extension', {'plain': values(bands), 'levels': vectors(bands)},
               ('./plain', './levels'), b'1\n1\n', products=('plain.DOS.Tetrahedron',))

    # The entry without files: order and weights at the corners, then a histogram of five fixed levels.
    yield Case('DosMain', 'corners', {}, entry=True)
    for label, spin, name, products in (('unpolarized', '0', 'fixed', ('fixed.DOS.Histgram',)),
                                        ('collinear', '1', '', ('DOS.Histgram',)), ('long-name', '0', LONG_NAME, ())):
        yield Case('DosMain', f'histogram-{label}', {}, (spin, name), products=products, entry=True)
    clusters = SYSTEMS['collinear-divide-conquer']
    for case in (dos('divide-conquer-mesh', clusters, b'0.02\n1\n', ['sample.DOS.Gaussian']),
                 dos('divide-conquer-mesh-no-atoms', clusters, b'0.02\n2\nnone\n')):
        yield case._replace(arguments=(*case.files, str(MESH)), entry=True)

    yield dos('no-vectors', bands, b'')._replace(arguments=('sample.Dos.val', 'absent.Dos.vec'), status=10)
    header = ('WhatSpecies', 'Spe_Total_CNO', 'Spe_Num_CBasis', 'SpinAngle')
    for title, names, clusters in (('noncollinear-bands', (*header, 'Eigenvalues'), ()),
                                   ('noncollinear-divide-conquer', header, ('AN2',)),
                                   ('collinear-divide-conquer', (), ('AN2AN1',))):
        case = dos(title, SYSTEMS[title], b'')
        for file, name in (*product(('sample.Dos.val',), names), *product(('sample.Dos.vec',), clusters)):
            for part, data in damaged(case.files[file], name):
                yield case._replace(label=f'{title}-no-{part}-{name.lower().replace("_", "-")}',
                                    files={**case.files, file: data}, status=10)


# For each pair the atoms, their numbers of orbitals and the cell of the second atom.
PAIRS = ((1, 2, 2, 3, (0, 0, 0)), (2, 1, 3, 2, (0, 1, -1)), (3, 3, 1, 1, (1, 0, 0)))


def coefficients(system):
    """The binary .cohp file: consecutive integers and doubles without padding."""
    out = [struct.pack('=7id', 3, len(system.bands) - 1, *system.grid, len(system.bands[0]), len(PAIRS),
                       system.chemical_potential)]
    for point, spin, band in product(points(system), range(len(system.bands)), range(len(system.bands[0]))):
        out.append(struct.pack('=4id', spin, *point, level(system, spin, band, point)))
        for index, (first, second, rows, columns, cell) in enumerate(PAIRS):
            out.append(struct.pack('=8i', index, first, second, rows, columns, *cell))
            for row, quantity in product(range(rows), range(2)):
                out.append(struct.pack(f'={columns}d', *(value(spin, band, *point, index, quantity, row, column) - 0.5
                                                        for column in range(columns))))
    return b''.join(out)


def cohp_files(system, pair, method):
    """For each spin and quantity: the total, the sum over each row and every element."""
    rows, columns = PAIRS[pair - 1][2:4]
    parts = ['', *(f'_o{i}' for i in range(rows)), *(f'_o{i}_o{j}' for i in range(rows) for j in range(columns))]
    for spin, quantity, part in product(range(len(system.bands)), ('cohp', 'coop'), parts):
        yield f'pair_i{pair}{part}_s{spin}_{method}.{quantity}'


def cohp_cases():
    up = ((-0.5, 0.2), (-0.1, 0.25), (0.2, 0.0), (0.25, 0.3))
    down = ((-0.4, 0.15), (-0.2, 0.25), (0.1, 0.2), (0.35, 0.3))
    unpolarized = System((up,), grid=(3, 2, 2), chemical_potential=0.05)
    collinear = System((up, down), grid=(1, 3, 2), chemical_potential=-0.1)
    # The first and the last band alone set the window. The other levels lie below, across and above its ends.
    unordered = System((((0.1, 0.1), (-1.5, 0.1), (-0.15, 0.1), (0.9, 0.1), (0.45, 0.1), (0.2, 0.1)),), grid=(1, 1, 4))

    def cohp(label, data, answers, products=(), name='pair'):
        return Case('cohp', label, {f'{name}.cohp': data}, (f'{name}.cohp',), answers, products=tuple(products))

    # The program reads the mesh with %i, which also takes hexadecimal and octal numbers.
    for title, system, pair, mesh in (('unpolarized', unpolarized, 1, b'60'), ('collinear', collinear, 2, b'0x2f'),
                                      ('unordered', unordered, 3, b'074')):
        for method, suffix, start in (('tetrahedron', 'tetra', b'1\n'), ('gaussian', 'gauss', b'2\n1.5\n')):
            yield cohp(f'{title}-{method}', coefficients(system), start + b'%s\n%d\n' % (mesh, pair),
                       cohp_files(system, pair, suffix))
    cluster = System((up, down))
    yield cohp('one-k-point', coefficients(cluster), b'0.8\n41\n1\n', cohp_files(cluster, 1, 'gauss'))
    data = coefficients(collinear)
    path = cohp('path', data, b'1\n41\n3\n', cohp_files(collinear, 3, 'tetra'))
    yield path._replace(arguments=('./pair.cohp',))
    for method, start in (('tetrahedron', b'1\n'), ('gaussian', b'2\n1.5\n')):
        yield cohp(f'{method}-long-name', data, start + b'41\n1\n', name='c' * (255 - len('.cohp')))
        for label, answers in (('mesh-0', b'0\n'), ('mesh-empty', b'\n'), ('pair-empty', b'41\n\n'),
                               ('pair-4', b'41\n4\n')):
            yield cohp(f'{method}-{label}', data, start + answers)
    yield cohp('negative-width', data, b'2\n-0.1\n')
    yield cohp('unknown-method', data, b'3\n')
    # These runs end while they read the file. Each has one wrong integer.
    for label, offset, number in (('noncollinear', 4, 3), ('other-spin', 36, 1), ('other-k1', 40, 1),
                                  ('other-k2', 44, 1), ('other-k3', 48, 1), ('other-pair', 60, 1)):
        yield cohp(label, data[:offset] + struct.pack('=i', number) + data[offset + 4:], b'1\n41\n1\n')


def matrix_elements(system):
    """The .optical file of a cluster. Its end marks do not repeat the start marks."""
    size = len(system.bands[0])
    rows = [f'nspin   {len(system.bands) - 1}', f'N       {size}']
    for spin, axis in product(range(len(system.bands)), range(3)):
        rows += [f'<barJ.spin={spin}.axis={axis + 1}',
                 *(joined('{:f} ', [value(spin, axis, i, j) - 0.5 for j in range(size)]) for i in range(size)),
                 f'barJ.spin={spin}.dim={axis + 1}>']
    return text(rows)


def optical_cases():
    # The program compares the levels with zero, not with the chemical potential.
    bands = ((-0.3, 0.05), (-0.006, 0.004), (0.0005, 0.002), (0.02, 0.03), (0.25, 0.1))
    collinear = System((bands, bands), chemical_potential=0.0, first=1, atoms=(0,))
    unpolarized = collinear._replace(bands=(bands,))

    def optical(label, system, answers, products=('sample.spectrum',)):
        files = {'sample.optical': matrix_elements(system), 'sample.Dos.val': values(system)}
        return Case('OpticalConductivityMain', label, files, (*files, 'sample.spectrum'), answers, products=products)

    yield optical('unpolarized', unpolarized, b'0.5\n100\n')
    yield optical('collinear', collinear, b'0.5 100\n')
    yield optical('levels-above-mesh', collinear, b'0.2\n50\n')
    # Without readable answers the program keeps its default mesh.
    yield optical('no-answers', collinear, b'')
    yield optical('no-numbers', unpolarized, b'none\n')
    # These runs end before the first question.
    case = optical('no-matrix', collinear, b'0.5\n100\n', ())
    _, data = next(damaged(case.files['sample.optical'], 'barJ.spin=1.axis=3'))
    yield case._replace(files={**case.files, 'sample.optical': data})
    yield case._replace(label='no-output-name', arguments=case.arguments[:2])


def cases():
    yield from dos_cases()
    yield from cohp_cases()
    yield from optical_cases()
