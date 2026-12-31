"""Prepare inputs for full calculations from the examples of the CPU release."""
import regression
from source_text import substituted


def cpu_inputs():
    """Read CPU archive examples and derive the single-step suite."""
    work = regression.reference() / 'work'
    cases = {}
    for name, digest in (
            ('Methane.dat', '3b57ee7e83019b169a34e3de71a34b6099ece4121d17fe35d4742d07c28efe7a'),
            ('Cdia.dat', 'da5bf6796cc05f1e0748dd25dcf8d13e950f47856dcecc4520fd48fbd5775d65')):
        cases[name] = regression.artifact(work, name).read_bytes()
        if regression.sha(cases[name]) != digest:
            raise ValueError(f'Expected the original CPU example {name}')
    methane = cases['Methane.dat']
    for damp in ('ZERO', 'BJ'):
        settings = f'\nscf.dftD on\nversion.dftD 3\nDFTD3.damp {damp}\nDFTD.IntDirection 0 0 0\n'
        cases[damp + '.dat'] = methane + settings.encode()
    # Remove the fifth atom and start the remaining molecule with one unpaired electron.
    lines = []
    for line in methane.splitlines(keepends=True):
        fields = line.split()
        if fields[:1] == [b'Atoms.Number']:
            fields[1] = b'4'
        elif fields[:2] == [b'1', b'C']:
            fields[5:7] = [b'2.5', b'1.5']
        elif fields[:2] == [b'5', b'H']:
            continue
        elif fields[:1] == [b'scf.SpinPolarization']:
            fields[1] = b'on'
        else:
            lines.append(line)
            continue
        lines.append(b' '.join(fields) + b'\n')
    cases['Methyl.dat'] = b''.join(lines)
    return cases


def write_inputs(output, cases):
    folder = regression.fresh_directory(output)
    for name, data in cases.items():
        (folder / name).write_bytes(data)
    return [folder / name for name in cases]


def cpu_cases(output):
    return write_inputs(output, cpu_inputs())


def displace(data, atom, symbol, dx, dz):
    pattern = rb'^([ \t]*%d[ \t]+%s[ \t]+)([-.0-9]+)([ \t]+[-.0-9]+[ \t]+)([-.0-9]+)' % (atom, symbol)

    def shifted(m):
        return m[1] + b'%.6f' % (float(m[2]) + dx) + m[3] + b'%.6f' % (float(m[4]) + dz)

    return substituted(pattern, shifted, data)


def mechanical_inputs():
    """Break the symmetry of the CPU examples and request explicit stress or geometry updates."""
    examples = cpu_inputs()
    stress = b'\nscf.stress.tensor on\n'
    opt = substituted(rb'^(MD\.Type[ \t]+)nomd\b', rb'\g<1>Opt', examples['Methane.dat'])
    opt += b'\ngeoopt.restart off\n'
    def optimize(limit):
        return substituted(rb'^(MD\.maxIter[ \t]+)1\b', rb'\g<1>' + str(limit).encode(), opt)
    return {'Distorted.dat': displace(examples['BJ.dat'], 2, b'H', -0.05, 0.03) + stress,
            'Crystal.dat': displace(examples['Cdia.dat'], 2, b'C', 0.03, -0.015) + stress,
            'Spin.dat': examples['Methyl.dat'] + stress,
            'Opt.dat': optimize(3), 'Relax.dat': optimize(40)}


def mechanics(output):
    write_inputs(output, mechanical_inputs())


def restart_inputs():
    """Pair first calculations of methane and of the methyl radical with inputs that continue from their files.

    Both inputs of a pair have the same name and use the same restart files. The first Missing.dat asks for files
    that do not exist. In two second inputs a hydrogen atom has left the neighbor list that the files describe.
    """
    examples = cpu_inputs()
    methane, methyl = examples['Methane.dat'], examples['Methyl.dat']
    orbit = 'scf.SpinOrbit.Coupling on'
    hubbard = f'{orbit}\nscf.Hubbard.U on\n<Hubbard.U.values\n H 1s 0.0\n C 1s 0.0 1p 4.0\nHubbard.U.values>'
    turned = 'scf.Restart.Spin.Angle.Theta 30.0\nscf.Restart.Spin.Angle.Phi 40.0'

    def case(data, system, *settings):
        data = substituted(rb'^(System\.Name[ \t]+)met\b', rb'\g<1>' + system.encode(), data)
        data = substituted(rb'^(scf\.criterion[ \t]+)1\.0e-10', rb'\g<1>1.0e-7', data)
        return data + '\n'.join(('', *settings, '')).encode()

    def far(data):
        return displace(data, 2, b'H', -5.5, 0.0)

    def noncollinear(data, atoms):
        data = substituted(rb'^(scf\.SpinPolarization[ \t]+)\w+', rb'\g<1>NC', data)
        return substituted(rb'^([ \t]*\d[ \t]+[CH](?:[ \t]+[-.0-9]+){5})[ \t]*$', rb'\g<1> 50.0 20.0 50.0 20.0 0 off',
                           data, atoms)

    spin, spinor = methyl, noncollinear(methyl, 4)
    large = substituted(rb'C5\.0-s1p1', b'C5.0-s2p1', methane)
    return dict(
        first={
            'Closed.dat': case(methane, 'closed'), 'Missing.dat': case(methane, 'missing', 'scf.restart on'),
            'Basis.dat': case(methane, 'basis'), 'Cutoff.dat': case(methane, 'cutoff'),
            'Tilted.dat': case(methane, 'tilted'), 'Spin.dat': case(spin, 'spin'), 'Turned.dat': case(spin, 'turned'),
            'SpinCutoff.dat': case(spin, 'spincutoff'), 'Orbit.dat': case(spinor, 'orbit', orbit),
            'Hubbard.dat': case(spinor, 'hubbard', hubbard)},
        second={
            'Closed.dat': case(methane, 'closed', 'scf.restart on'), 'Basis.dat': case(large, 'basis', 'scf.restart on'),
            'Cutoff.dat': case(methane, 'cutoff2', 'scf.restart on', 'scf.restart.filename cutoff',
                               'scf.coulomb.cutoff on'),
            'Tilted.dat': case(noncollinear(methane, 5), 'tilted', 'scf.restart c2n', turned),
            'Spin.dat': case(far(spin), 'spin', 'scf.restart on'),
            'Turned.dat': case(spinor, 'turned', 'scf.restart c2n', turned),
            'SpinCutoff.dat': case(spin, 'spincutoff2', 'scf.restart on', 'scf.restart.filename spincutoff',
                                   'scf.coulomb.cutoff on'),
            'Orbit.dat': case(far(spinor), 'orbit', orbit, 'scf.restart on'),
            'Hubbard.dat': case(spinor, 'hubbard', hubbard, 'scf.restart on')})


def restarts(output):
    folder = regression.fresh_directory(output)
    for stage, cases in restart_inputs().items():
        write_inputs(folder / stage, cases)
