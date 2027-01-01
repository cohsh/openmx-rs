"""Prepare inputs for full calculations from the examples of the CPU release."""
import re

from identifier_audit import without_comments
import regression
from source_text import substituted


# The largest number that a reduced example keeps after each keyword. A few steps on coarse grids reach the code of an
# option, and mixing schemes and optimizers that start later take over within these steps. OpenMX refuses RMM-DIIS
# with a smaller start.
LIMITS = {
    'scf.maxiter': 6, 'scf.energycutoff': 40, 'scf.ngrid': 40, 'scf.kgrid': 3, 'scf.mixing.startpulay': 4,
    'scf.mixing.history': 4, 'md.maxiter': 5, 'md.opt.startdiis': 2, 'md.opt.everydiis': 3, 'md.neb.number.images': 2,
    'orbitalopt.scf.maxiter': 3, 'orbitalopt.opt.maxiter': 3, 'orbitalopt.startpulay': 2,
    'dos.kgrid': 3, 'dosgauss.num.mesh': 50, 'unfolding.desired_totalnkpt': 6,
    'cddf.kgrid': 3, 'cddf.frequency.grid.total_number': 100, 'wannier.kgrid': 4,
    'negf.scf.kgrid': 2, 'negf.scf.iter.band': 2, 'negf.num.poles': 10, 'negf.tran.kgrid': 2, 'negf.tran.energydiv': 4,
    'negf.dos.kgrid': 2, 'negf.dos.energy.div': 4}
# The number of points on each line of a band path.
PATH_POINTS = 4
# The original files that read the keywords of openmx, and their calls with the names that a choice lists before its call.
READERS = ('Input_std.c', 'TRAN_Input_std.c', 'TRAN_Main_Analysis.c', 'neb_check.c', 'neb.c')
READ = re.compile(r's_vec\s*\[\s*(\w+)\s*\]\s*=\s*"([^"]*)"|'
                  r'\binput_(string2int|logical|int|double)\s*\(\s*"([^"]+)"([^;]*);')
# The values to try for a keyword of each other kind: both states, a selection by number, and the limits of a quantity.
TRIED = dict(logical=('on', 'off'), int=('-1', '0', '1', '2', '3'), double=('-1.0', '0.0'))
# A name that no choice lists, which the original refuses.
UNLISTED = 'unlisted'
# The end of the options -maketest and -runtest for each folder of examples that they run in one process.
MODE = re.compile(r'strcasecmp\(mode,"(\w+)"\)==0\)\{\s*dir = "(\w+)";')
# The modes that start ./openmx for every example of a folder, with their selections of energy terms. The last selection
# does not exist.
STARTING = dict(force_example=('-forcetest', range(10)), stress_example=('-stresstest', range(10)),
                ml_example=('-mltest', ('',)))
# The command that starts the program for these modes: four words before the input and two behind it.
STARTER = '"env A=1 B=2 ./openmx -nt 1"'
# A run looks for the commands that it starts first in this folder of its directory.
COMMANDS = 'commands'
# The fixed output of `ps` for the memory test, which finds the columns by their names, in two orders of the columns.
PROCESSES = [line.split(maxsplit=5) for line in (
    'USER %CPU %MEM VSZ RSS COMMAND', 'user 0.0 0.0 4000 300 sh', 'user 98.5 0.4 812345 67890 ./openmx ml_example/A.dat')]
PS = tuple('\n'.join(('#!/bin/sh', 'cat <<END', *(' '.join(row[k] for k in order) for row in PROCESSES), 'END', '')).encode()
           for order in (range(6), (0, 3, 4, 2, 1, 5)))


def keywords(content):
    """The value of every keyword of an input. OpenMX ignores the case and uses the first line of a keyword."""
    found = {}
    for line in content.decode('latin-1').splitlines():
        words = line.split()
        if len(words) > 1 and words[0][0] not in '#<':
            found.setdefault(words[0].lower(), words[1])
    return found


def reduced(content):
    """Shorten an example. Its atoms, basis and options stay."""
    lines, path = [], False
    for line in content.splitlines(keepends=True):
        word = line.split(maxsplit=1)[0].decode('latin-1').lower() if line.strip() else ''
        path = word == '<band.kpath' or (path and word != 'band.kpath>')
        limit = PATH_POINTS if path else LIMITS.get(word)
        if limit is not None:
            values, mark, comment = line.partition(b'#')
            values = re.sub(rb'(?<!\S)\d+(?:\.\d*)?(?!\S)', lambda m: m[0] if float(m[0]) <= limit else b'%d' % limit,
                            values, count=path)
            line = values + mark + comment
        lines.append(line)
    return b''.join(lines)


def examples(output, atoms):
    """Write reduced copies of all example inputs with at most the given number of atoms.

    An example of the second stage continues from the restart or lead files of one of the first.
    """
    work = regression.reference() / 'work'
    stages = dict(first={}, second={})
    known = set()
    for path in sorted(path for pattern in ('*.dat', 'DFT-D3/*.dat', '*_example/*.dat') for path in work.glob(pattern)):
        content = path.read_bytes()
        settings = keywords(content)
        if not 1 <= int(settings.get('atoms.number', 0)) <= atoms or (content := reduced(content)) in known:
            continue
        known.add(content)
        continued = 'negf.filename.hks.l' in settings or settings.get('scf.restart', 'off').lower() != 'off'
        stages['second' if continued else 'first']['-'.join(path.relative_to(work).parts)] = content
    write_stages(output, stages)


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


def choices(text):
    """The keywords that an original source reads, each with all of its names and an unlisted one, or with some values
    of its kind."""
    found, names, position, size = {}, {}, 0, 0
    for place, name, kind, keyword, arguments in READ.findall(without_comments(text)):
        if place:
            position = int(place) if place.isdigit() else position
            names[position] = name
            position = size = position + 1
        elif kind == 'string2int':
            # The names of the next choice start again at the first place.
            count = arguments.split(',')[-3].strip()
            listed = tuple(names[k] for k in range(int(count) if count.isdigit() else size))
            if UNLISTED in map(str.lower, listed):
                raise ValueError(f'{keyword} lists the name that stands for an unlisted one')
            found.setdefault(keyword, (*listed, UNLISTED))
            position = 0
        else:
            found.setdefault(keyword, TRIED[kind])
    return found


def changed_blocks(content):
    """Yield the name of every block of an input, one change of it, and the input with this change.

    A changed block is missing, lacks its last row or its end, starts at another number, or gives every atom its initial
    numbers of up and down electrons in the other order.
    """
    lines = content.splitlines(keepends=True)
    start = None
    for end, line in enumerate(lines):
        word = (line.split() or [b''])[0]
        if word.startswith(b'<'):
            start = end
        elif start is not None and word.lower() == lines[start].split()[0][1:].lower() + b'>':
            head, rows, tail = lines[:start + 1], lines[start + 1:end], lines[end:]
            name = word[:-1].decode('latin-1')
            changes = dict(missing=head[:-1] + tail[1:], short=head + rows[:-1] + tail, open=head + rows + tail[1:])
            if rows and re.match(rb'\s*\d+\s', rows[0]):
                changes['renumbered'] = head + [re.sub(rb'\d+', lambda m: b'%d' % (int(m[0]) + 1), rows[0], count=1),
                                                *rows[1:]] + tail
            if name.lower().endswith('.speciesandcoordinates'):
                changes['flipped'] = head + [re.sub(rb'^((?:\s*\S+){5}\s+)(\S+)(\s+)(\S+)', rb'\1\4\3\2', row)
                                             for row in rows] + tail
            for change, made in changes.items():
                yield name, change, b''.join(made)
            start = None


def settings(output, inputs, groups=()):
    """Write copies of inputs that each change one keyword of the original program or one block of the input.

    OpenMX uses the first line of a keyword, so the new one goes to the top. A group is the first words of its keywords.
    """
    groups = tuple(f'{name.lower()}.' for name in groups)

    def grouped(name):
        return not groups or f'{name.lower()}.'.startswith(groups)

    keys = {}
    for name in READERS:
        text = regression.upstream_bytes(regression.reference(), f'source/{name}').decode('latin-1')
        for keyword, values in choices(text).items():
            if grouped(keyword):
                keys.setdefault(keyword.lower(), (keyword, values))
    cases = {}
    for path in inputs:
        content = path.read_bytes()
        present = keywords(content)
        for key, (keyword, values) in keys.items():
            for value in values:
                if value.lower() != present.get(key, '').lower():
                    cases[f'{path.stem}-{keyword}-{value}.dat'] = f'{keyword} {value}\n'.encode() + content
        for name, change, made in changed_blocks(content):
            if grouped(name) and made != content:
                cases[f'{path.stem}-{name}-{change}.dat'] = made
    write_inputs(output, cases)


def modes(output, inputs):
    """Write a case for every mode of the command line that runs a folder of examples, and for refused command lines.

    The line Port.Arguments of a case holds the command line. The directory of the case holds the folder of examples,
    the results that the release stores for them, and a result file that the mode replaces. An example has the name of
    its folder in front. A mode whose folder has none here gets those of the first folder.
    """
    root = regression.reference()
    table = MODE.findall(regression.upstream_bytes(root, 'source/Maketest.c').decode('latin-1'))
    examples = {}
    for path in inputs:
        place, _, name = path.name.partition('-')
        examples.setdefault(place, {})[name] = path.read_bytes()
    if not table or not all((root / 'work' / place).is_dir() for place in examples):
        raise ValueError('Expected examples with the names of their folders in the release')
    first, (content, *_) = next((place, [*found.values()]) for place, found in examples.items())
    folder = regression.fresh_directory(output)

    def case(name, arguments, files, content=b''):
        regression.place_files(folder, {f'{name}.dat': f'Port.Arguments {arguments}\n'.encode() + content})
        regression.place_files(folder / name, files)
        for command in (folder / name / COMMANDS).glob('*'):
            command.chmod(0o700)

    def stored(source, place, content):
        system = keywords(content)['system.name']
        results = (root / 'work' / source / f'{system}{suffix}' for suffix in ('.out', '.df_re', '.df_im'))
        return {f'{place}/{path.name}': path.read_bytes() for path in results if path.is_file()}

    for mode, place in table:
        suffix = '' if mode == 'S' else mode
        test, source = f'runtest{suffix}', place if place in examples else first
        given = {f'{place}/{name}': data for name, data in examples[source].items()}
        results = {name: stored(source, place, data) for name, data in given.items()}
        for option in f'maketest{suffix}', test:
            case(f'{option}-absent', f'-{option} -nt 1', {})
        case(f'maketest{suffix}', f'-maketest{suffix} -nt 1', given)
        # The original cannot compare an example without a stored result.
        given = {name: data for name, data in given.items() if results[name]}
        if given:
            case(test, f'-{test} -nt 1', {f'{test}.result': b'old\n', **given,
                                          **{name: data for example in given for name, data in results[example].items()}})
        if given and place == first:
            example, data = next(iter(given.items()))
            for name, result in results[example].items():
                for block, change, made in changed_blocks(result):
                    if block.lower() == 'coordinates.forces':
                        case(f'{test}-{change}', f'-{test} -nt 1', {example: data, name: made})
    for place, (option, selections) in STARTING.items():
        if place not in examples:
            continue
        test = option[1:]
        given = {f'{test}.result': b'old\n', **{f'{place}/{name}': data for name, data in examples[place].items()}}
        given[f'{COMMANDS}/ps'], swapped = PS
        for selection in selections:
            case(f'{test}{selection}', f'{option} {selection}', given)
        call = f'{option} {selections[0]}'
        case(f'{test}-started', f'{call} {STARTER}', {**given, f'{COMMANDS}/ps': swapped})
        case(f'{test}-list', call, {**given, 'ls_dat000000': None})
        # A started process by itself, so that copies of this case can each lack one file of the process.
        case(f'{test}-one', f'INPUT {option}2 {selections[0]}', given, next(iter(examples[place].values())))
    case('show', f'-show {first}', {f'{first}/shown.dat': content})
    case('show-absent', '-show absent', {})
    for block, change, made in changed_blocks(content):
        if block.lower() == 'definition.of.atomic.species':
            case(f'show-{change}', f'-show {first}', {f'{first}/shown.dat': made})
    case('none', '', {})
    case('threads', 'INPUT -nt', {})
    case('threads0', 'INPUT -nt 0', {})


def write_stages(output, stages):
    folder = regression.fresh_directory(output)
    for stage, cases in stages.items():
        write_inputs(folder / stage, cases)


def restarts(output):
    write_stages(output, restart_inputs())
