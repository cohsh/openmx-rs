"""Compare the two BoltzTraP converters with the CPU distribution's Bash scripts."""
import os
from itertools import product
import json
import re
import subprocess

import regression
from source_text import replaced, substituted
from update_progress import read_inventory


SCRIPTS = ('MX_TRAP.sh', 'MX_TRAP2.sh')
BASH = ('/bin/bash', '--noprofile', '--norc', '-p')
# Input SHA-256, spin branch, retained k points and atoms in the original examples.
EXAMPLES = {
    'Graphite4': ('deefb59004ab80bffa03179f725f65271b66d6652910de56805e1226e797c64f', 'off', 13, 4),
    'Crys-MnO': ('d9a9fa9d913f88ce3ca31d5aaf9b3be167d3835a71ee4192a8dac2e63335cd09', 'on', 63, 4),
    'GaAs': ('1517c9ef8fc049daeff98ef41915d7ece94dcb1fef8cb0b01b0e058e0bfe6e4b', 'nc', 172, 2),
}


def checked_inputs(folder):
    """Stage only pinned files. Both copies must agree before either script can run."""
    root = regression.reference()
    with (regression.PACKAGE / 'SOURCES.tsv').open(encoding='utf-8', newline='') as stream:
        units = read_inventory(stream)
    sources = {}
    for name in SCRIPTS:
        for prefix in ('work', 'work/work4.0'):
            path = f'{prefix}/{name}'
            digest = units[path][0]['upstream_sha256']
            if sources.setdefault(name, digest) != digest:
                raise ValueError(f'Inconsistent script copies for {name}')
            if regression.file_sha(regression.artifact(root, path)) != digest:
                raise ValueError(f'Original script differs at {path}')
        regression.copy_artifact(root / 'work', folder, name, digest)
    for name, (digest, *_) in EXAMPLES.items():
        regression.copy_artifact(root / 'work/input_example', folder, name + '.out', digest)
    return sources


def output_files(folder, second, spin, points, atoms, original):
    """Require a complete conversion, including the original output copied beside the results."""
    from port2rust_pin import core

    if not core.case_coverage(('sample.out', 'sample'), (p.name for p in folder.iterdir()))['complete']:
        raise ValueError('Unexpected files outside the conversion directory')
    directory = regression.private_directory(folder / 'sample')
    if second:
        energies = ['MXenergy']
    else:
        energies = {'nc': ['energyso'], 'on': ['energyup', 'energydn'], 'off': ['energy']}[spin]
    structure = 'MXstructure' if second else 'struct'
    expected = ['out', structure, *energies]
    if not second:
        expected.append('intrans')
    if not core.case_coverage(('sample.' + k for k in expected), (p.name for p in directory.iterdir()))['complete']:
        raise ValueError('Missing or unexpected conversion products')
    files = {k: regression.artifact(directory, 'sample.' + k) for k in expected}
    if any(not path.stat().st_size for path in files.values()):
        raise ValueError('Empty conversion product')
    hashes = {k: regression.file_sha(path) for k, path in files.items()}
    if hashes['out'] != original or regression.file_sha(regression.artifact(folder, 'sample.out')) != original:
        raise ValueError('Changed OpenMX input or output copy')
    title = b'BoltzTrap2' if second else b'BoltzTrap'
    rows = files[structure].read_bytes().splitlines()
    if (len(rows) != (5 + atoms if second else 6) or rows[0] != b'Structure file of ' + title + b' for OpenMX'
            or (second and rows[4] != str(atoms).encode())):
        raise ValueError('Incomplete structure')
    for key in energies:
        rows = files[key].read_bytes().splitlines()
        if len(rows) < 2 + 2 * points or rows[0] != b'Energy file of ' + title + b' for OpenMX':
            raise ValueError(f'Incomplete {key}')
        header = rows[1].split()
        if (len(header) != (4 if second else 1) or header[0] != str(points).encode()
                or (second and (header[1] != b'1' or header[3] != (b'0' if spin == 'off' else b'1')))):
            raise ValueError(f'Unexpected k-point count or spin in {key}')
    return hashes


def progress(data, second, spin, points):
    """Check point identities independently of the order of the eight background workers."""
    from port2rust_pin import core

    labels = {'off': (b'Nospin',), 'nc': (b'Non-colliner',),
              'on': (b'Colliner',) if second else (b'Colliner_upspin', b'Colliner_donwspin')}
    # Collinear scripts convert the last point after the worker loops.
    expected = [(label, i) for label in labels[spin] for i in range(points - (spin != 'nc'))]
    pattern = re.compile(rb'^(\w+(?:-\w+)?)::kloop kx ky kz:(\d+)/(\d+)\n', re.M)
    seen = [(m[1], int(m[2])) for m in pattern.finditer(data)]
    if not core.case_coverage(expected, seen)['complete']:
        raise ValueError('Missing, unexpected or repeated k point')
    return pattern.sub(b'', data), sorted(m[0] for m in pattern.finditer(data))


def diagnostics(data, second, spin):
    """Only the first converter can lose a harmless missing-file warning on each spin."""
    if not second and spin == 'on':
        for suffix in (b'up', b'dn'):
            warning = b"rm: cannot remove 'sample.energy" + suffix + b"': No such file or directory\n"
            data = data.replace(warning, b'', 1)
    return data


class EnergyRace(ValueError):
    """The original converter left two inputs for its single energy file."""


# The shell announces the source line of each command on a descriptor apart from the compared streams.
PS4 = '+ port-xtrace ${BASH_SOURCE} ${LINENO} '


def unquoted(row):
    """Blank the quoted text of one row and drop its comment. None stands for a form that hides commands."""
    out, quote, i = bytearray(), None, 0
    while i < len(row):
        char = row[i:i + 1]
        if quote is None:
            if char == b'#' and (not out or out[-1:].isspace()):
                break
            if char == b'\\':
                # A row that ends here continues on the next one.
                if i + 1 == len(row):
                    return None
                out += b'_'
                i += 1
            elif char in (b"'", b'"'):
                quote = char
                out += b'_'
            else:
                out += char
        elif char == quote:
            quote = None
        elif quote == b'"' and (char == b'`' or row[i:i + 2] == b'$('):
            return None
        elif quote == b'"' and char == b'\\':
            i += 1
        i += 1
    return None if quote else bytes(out).strip()


def command_lines(text):
    """Number the rows of a script whose rows hold one command, one `if` or `for` head, or one block keyword."""
    lines = set()
    for number, row in enumerate(text.split(b'\n'), 1):
        code = unquoted(row.strip())
        if code is not None and (not code or re.fullmatch(rb'then|else|fi|do|done(?:[ \t]*&)?', code)):
            continue
        # A traced line number shows that every command of a row ran only if the row is one pipeline,
        # in the foreground or in the background, or the head of a plain block.
        head = code is not None and re.fullmatch(rb'(?:if[ \t].*;[ \t]*then|for[ \t][^;]*)', code)
        if (code is None or b'<<' in code or b'&&' in code or b'||' in code
                or code.count(b';') != (1 if head and code.startswith(b'if') else 0)
                or code.count(b'(') != code.count(b')') or code.count(b'`') % 2
                or re.search(rb'\|[ \t]*(?:while|until|for|if|case|select)(?![\w=])|\|[ \t]*[{(]', code)
                or re.match(rb'(?:elif|while|until|case|esac|select|function|time|coproc|then|else|fi|do|done)(?![\w=])'
                            rb'|[{}()!]|\[\[|\w+[ \t]*\(\)', code)):
            raise ValueError(f'Unsupported shell construct at line {number}')
        lines.add(number)
    return lines


def traced_lines(data, script):
    """Collect the script lines announced by the shell. Concurrent workers may interleave long records."""
    path = os.fsencode(script)
    return {int(line) for source, line in re.findall(rb'port-xtrace (\S+) ([0-9]+) ', data) if source == path}


def observe(folder, command, source, second, spin, points, atoms, trace=None):
    """Run a checked script or its Rust executable in its own fresh directory."""
    work = regression.fresh_directory(folder)
    # The original uses unquoted paths, wildcard copies and recursive removal.
    # Only fixed basenames are supplied. No inherited shell hooks or user commands.
    if not re.fullmatch(r'/[A-Za-z0-9_./-]+', str(work)):
        raise ValueError('Use a simple absolute directory for the Bash converters')
    env = dict(PATH='/usr/bin:/bin', LC_ALL='C', HOME=str(work), TMPDIR=str(work))
    options = {}
    if trace is not None:
        env.update(BASH_XTRACEFD=str(trace), PS4=PS4)
        options['pass_fds'] = [trace]
    (work / 'sample.out').write_bytes(source)
    reject = spin == 'invalid'
    result = subprocess.run(command, cwd=work, env=env, input=b'invalid\n' if reject else b'sample.out\n',
                            capture_output=True, **options)
    for label, data in [('stdout', result.stdout), ('stderr', result.stderr)]:
        (folder.parent / f'{folder.name}.{label}').write_bytes(data)
    if result.returncode != int(reject):
        raise ValueError(f'Unexpected converter exit {result.returncode} in {folder.name}')
    stdout, stderr = (data.replace(os.fsencode(work), b'<work>') for data in (result.stdout, result.stderr))
    if reject:
        if (not stdout.endswith(b'Enter the .out file!!\n') or stderr
                or list(work.iterdir()) != [work / 'sample.out'] or (work / 'sample.out').read_bytes() != source):
            raise ValueError('Invalid input must be rejected without writes')
        return {}, stdout, [], stderr
    messages, jobs = progress(stdout, second, spin, points)
    if second and spin == 'on' and re.search(rb'^cp: target .*sample_BTP2/sample\.energy', stderr, re.M):
        raise EnergyRace('MX_TRAP2 left sample.energyup beside sample.energy')
    files = output_files(work, second, spin, points, atoms, regression.sha(source))
    return files, messages, jobs, diagnostics(stderr, second, spin)


# The two asynchronous commands on lines 751-752 can run in either order.
# In a separate replay, let the real touch finish before the real rm. Supply
# the reviewed file as $0 and leave all other commands and arguments intact.
TOUCH_FIRST = r'''
gate=$1
rm() {
    if [[ $# == 1 && $1 == sample.energyup ]]; then read -r < "$gate"; fi
    command rm "$@"
}
touch() {
    command touch "$@"
    local result=$?
    if [[ $# == 1 && $1 == sample.energyup ]]; then echo ready > "$gate"; fi
    return "$result"
}
source "$0"
'''


def original(folder, script, args, trace=False):
    """Run the reviewed script. If its known race leaves two inputs, replay it with the touch finished first."""
    labels = ('traced', 'traced-touch-first') if trace else ('upstream', 'touch-first')
    shell = [*BASH, '-x'] if trace else BASH

    def attempt(label, *command):
        if not trace:
            return observe(folder / label, [*shell, *command], *args), None
        record = folder / f'{label}.xtrace'
        with record.open('xb') as stream:
            result = observe(folder / label, [*shell, *command], *args, trace=stream.fileno())
        lines = traced_lines(record.read_bytes(), script)
        if not lines:
            raise ValueError(f'Missing shell trace in {folder}')
        return result, lines

    try:
        return *attempt(labels[0], script), None
    except EnergyRace as error:
        gate = folder / 'touch-finished'
        os.mkfifo(gate, 0o600)
        try:
            return *attempt(labels[1], '-c', TOUCH_FIRST, script, gate), str(error)
        finally:
            gate.unlink()


def compare_case(row, folder, script, binary, source, spin, points, atoms):
    """Keep a failed original schedule distinct from a usable transport conversion."""
    second = script.name == 'MX_TRAP2.sh'
    args = source, second, spin, points, atoms
    upstream, _, race = original(folder, script, args)
    if race:
        row['original_race'] = race
    candidate = observe(folder / 'rust', [binary], *args)
    for name, expected, rust in zip(('files', 'messages', 'workers', 'diagnostics'), upstream, candidate, strict=True):
        if expected != rust:
            raise ValueError(f'Different converter {name} in {folder}')
    row.update(products=upstream[0], worker_records=len(upstream[2]))
    # Only a traced replay that reproduces the compared run can report executed lines.
    replay, lines, raced = original(folder, script, args, trace=True)
    if replay != upstream:
        raise ValueError(f'Traced replay differs from the original run in {folder}')
    if raced:
        row['traced_race'] = raced
    row['lines'] = sorted(lines)


def coverage(folder, scripts):
    """Describe which commands the matched cases executed. No outcome changes SOURCES.tsv."""
    from port2rust_pin import core

    rows = [json.loads(line) for line in (folder / 'results.jsonl').read_bytes().splitlines()]
    report = {}
    for script in scripts:
        required = command_lines((folder / script).read_bytes())
        result = core.execution_coverage(required, [(row['case'], 'error' not in row, row.get('lines', ()))
                                                    for row in rows if row.get('script') == script])
        report[script] = dict(total=len(required), hit=len(result['covered']), complete=result['complete'],
                              missing=sorted(required - result['covered']), failed=sorted(result['failed']),
                              failed_only=sorted(result['failed_only']), unexpected=sorted(result['unexpected']))
        print(f"{script}: {report[script]['hit']} of {len(required)} command lines traced, "
              f"{len(report[script]['unexpected'])} unexpected, complete {report[script]['complete']}")
    (folder / 'coverage.json').write_text(json.dumps(report, sort_keys=True) + '\n')


def examples(folder):
    """Use the three shipped band outputs and variants that reach the optional paths of each spin branch."""
    cases = {name: ((folder / (name + '.out')).read_bytes(), spin, points, atoms)
             for name, (_, spin, points, atoms) in EXAMPLES.items()}

    def default_temperature(data):
        return substituted(rb'^scf\.ElectronicTemperature.*\n', b'', data)

    def named_vectors(data):
        """Append the lattice as `a1 =` rows and comment out the temperature."""
        rows = data.split(b'<Atoms.UnitVectors', 1)[1].splitlines()[1:4]
        lattice = b''.join(b'a%d = %s\n' % (i, row) for i, row in enumerate(rows, 1))
        return replaced(data, b'scf.ElectronicTemperature', b'# scf.ElectronicTemperature') + lattice

    def other_unit(data):
        """Exchange the unit of the lattice vectors and leave the temperature to the default."""
        units = {b'Ang': b'AU', b'AU': b'Ang'}
        return default_temperature(substituted(rb'^(Atoms\.UnitVectors\.Unit[ \t]+)(Ang|AU)\b',
                                               lambda m: m[1] + units[m[2]], data))

    # Retain the first 18 points to exercise the odd last index of the NC branch.
    data, spin, _, atoms = cases['GaAs']
    short = data.split(b'   kloop=18\n', 1)[0]
    cases['odd'] = named_vectors(short), spin, 9, atoms
    cases['odd-unit'] = other_unit(short), spin, 9, atoms
    for name in ('Crys-MnO', 'Graphite4'):
        data, spin, points, atoms = cases[name]
        cases[name + '-vectors'] = named_vectors(data), spin, points, atoms
        cases[name + '-unit'] = other_unit(data), spin, points, atoms
    data, spin, points, atoms = cases['Graphite4']
    cases['default'] = default_temperature(data), spin, points, atoms
    cases['reject'] = data, 'invalid', 0, 0
    return cases


def trap_probes(output, workers=1):
    """Build both converters with a shared Cargo target and compare their complete file sets."""
    from port2rust_pin import PIN

    regression.require_step()
    if workers < 1:
        raise ValueError('Expected a positive worker count')
    folder = regression.fresh_directory(output)
    scripts = checked_inputs(folder)
    inputs = examples(folder)
    binaries = {}
    for script in scripts:
        name = script.replace('.', '_')
        build = regression.fresh_directory(folder / name)
        binaries[script] = regression.cargo_product(
            build, folder / 'target', regression.single_worker_environment(build), name,
            '--features', 'source-scripts-build', '--bin', name, link=[])

    def check(row, item):
        script, case = item
        binary = binaries[script]
        row.update(script=script, script_sha256=scripts[script], binary_sha256=regression.file_sha(binary),
                   example=case, input_sha256=regression.sha(inputs[case][0]), port2rust_sha256=PIN)
        directory = regression.fresh_directory(folder / str(row['case']))
        compare_case(row, directory, folder / script, binary, *inputs[case])

    try:
        regression.batch_results(folder, enumerate(product(scripts, inputs), 1), check, workers=workers)
    finally:
        coverage(folder, scripts)
