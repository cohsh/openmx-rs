"""Compare alternative CPU source units through their existing OpenMX callers."""
import json
import math
import re
import shlex
import struct
from typing import NamedTuple

import gcov_report
import regression
from source_text import replaced, substituted
from source_variants_connect import PROGRAM_UNITS
from unit_connection import PROGRAM, module_name


OCCUPATION = 'Occupation_Number_LDA_U'
HAMILTONIAN = 'Hamiltonian_NC_Hs2'
OUTPUT = 'OutData_Binary'
NAMES = tuple(name for name in PROGRAM_UNITS
              if name.startswith(OCCUPATION + '-') or name in (HAMILTONIAN, OUTPUT))
WRAPPED = (OCCUPATION, 'MPI_Finalize', 'Hamiltonian_Cluster_NC_Hs2', 'OutData')


def link_variants(source, cc, folder, env, unit_flags=()):
    """Link the same observer to renamed original functions and to the Rust test exports."""
    observer = regression.PACKAGE / 'tests/Port_source_variants_observer.c'
    declarations = observer.read_text()
    labels = []

    def compile_unit(path, label, flags=()):
        labels.append(label)
        obj = folder / f'{label}.o'
        regression.execute([*shlex.split(cc), '-fcommon', '-fPIC', '-ffunction-sections', '-fdata-sections',
                            f'-I{source}', f'-I{source}/elpa-2018.05.001', *flags, '-c', path, '-o', obj],
                           cwd=folder, env=env)
        return str(obj)

    shared = [compile_unit(observer, 'variants'), '-Wl,--gc-sections']
    for name in WRAPPED:
        shared.extend([f'-Wl,--wrap={name}', f'-Wl,--undefined={name}'])
    original, rust = [], []
    for unit in NAMES:
        prefix = 'Port_' + module_name(unit) + '_'
        functions = re.findall(rf'^(?:double|void) {prefix}(\w+)\(', declarations, re.M)
        if not functions or len(set(functions)) != len(functions):
            raise ValueError(f'Invalid variant declarations for {unit}')
        original.append(compile_unit(source / f'{unit}.c', unit,
                                     [*(f'-D{name}={prefix}{name}' for name in functions), *unit_flags]))
        rust.extend(f'-Wl,--undefined={prefix}{name}' for name in functions)
    return shared + original, shared + rust, labels


class Case(NamedTuple):
    variant: str
    profile: str
    content: bytes
    spin: int
    atoms: int
    stop: int = 0


def cases(names):
    """Derive controlled variants of the pinned molecular cases, keeping their basis sets and SCF criteria."""
    examples = regression.cpu_inputs()
    methane, methyl = examples['Methane.dat'], examples['Methyl.dat']
    nc = replaced(methyl, b'scf.SpinPolarization on', b'scf.SpinPolarization nc')

    def atoms(content, count, angles=False):
        def append(row):
            suffix = b''
            if angles:
                # Polar and azimuthal angles in degrees and the site's constraint flag.
                suffix = b' 45 30 45 30 ' + (b'1' if row[1] == b'C' else b'0')
            return row[0].rstrip() + suffix + b' OFF'

        return substituted(rb'^[ \t]*[0-9]+[ \t]+([CH])[ \t]+[^\n]+', append, content, count)

    collinear = [(0, 5, atoms(methane, 5)), (1, 4, atoms(methyl, 4))]
    noncollinear = atoms(nc, 4, True)
    hubbard = b'\nscf.Hubbard.U on\n<Hubbard.U.values\nH s1 0.0\nC s1 0.0 p1 1.0\nHubbard.U.values>\n'
    simple = hubbard + b'scf.DFTU.Type 1\nscf.Hubbard.Occupation '
    general = (hubbard + b'scf.DFTU.Type 2\nscf.Hubbard.Occupation DUAL\nscf.Yukawa off\n'
               b'<Hund.J.values\nH s1 0.0\nC s1 0.0 p1 0.1\nHund.J.values>\nscf.dc.Type ')
    dual = simple + b'DUAL\n'
    for unit in names:
        if unit == HAMILTONIAN:
            yield Case(unit, 'cluster-nc', noncollinear, 3, 4)
        elif unit == OUTPUT:
            yield Case(unit, 'density', methane, 0, 5)
            yield Case(unit, 'spin-density', methyl, 1, 4)
        else:
            for spin, count, content in collinear:
                for form in ('ONSITE', 'FULL', 'DUAL'):
                    yield Case(unit, f'{form}-{spin}', content + simple + form.encode() + b'\n', spin, count)
            # The general form reads both spin channels. Never supply a single-channel density.
            if unit.endswith('-2'):
                for dc in ('sFLL', 'sAMF', 'cFLL', 'cAMF'):
                    yield Case(unit, dc, collinear[1][2] + general + dc.encode() + b'\n', 1, 4)
                # This original ends after the first potential, before a converged SCF or a file write.
                yield Case(unit, 'nc-type-1', noncollinear + dual, 3, 4, 1)
                yield Case(unit, 'nc-type-2', noncollinear + general + b'sFLL\n', 3, 4, 2)
            else:
                yield Case(unit, 'nc-dual', noncollinear + dual, 3, 4)


def cube(path, atoms):
    """Read the defined title strings, lattice, atom records and complete binary grid."""
    layout = struct.Struct('=i3di3di3di3d')
    with path.open('rb') as stream:
        # The C writer copies 200 bytes after sprintf. Skip the uninitialized bytes after each NUL.
        for offset in (0, 200):
            stream.seek(offset)
            if stream.read(7) != b' SYS1\n' + bytes(1):
                raise ValueError(f'Invalid cube title in {path.name}')
        stream.seek(400)
        body = stream.read()
    if len(body) < layout.size:
        raise ValueError(f'Missing cube header in {path.name}')
    header = layout.unpack_from(body)
    shape = header[4::4]
    if (header[0] != atoms or min(shape) < 1 or not all(map(math.isfinite, header))
            or len(body) != layout.size + 8 * (5 * atoms + math.prod(shape))):
        raise ValueError(f'Invalid cube dimensions in {path.name}')
    if not all(math.isfinite(x) for x, in struct.iter_unpack('=d', memoryview(body)[layout.size:])):
        raise ValueError(f'Non-finite cube data in {path.name}')
    return shape, regression.sha(body)


def binary_output(folder, case):
    from port2rust_pin import core

    expected = ['dden', 'tden', 'vhart', 'v0']
    if case.spin:
        expected.extend(('den0', 'den1', 'sden', 'v1'))
    names = [f'met.{label}.cube.bin' for label in expected]
    if not core.case_coverage(names, (p.name for p in folder.glob('*.cube.bin*')))['complete']:
        raise ValueError('Missing, extra or unfinished output grids')
    grids = {name: cube(regression.artifact(folder, name), case.atoms) for name in names}
    if len({value[0] for value in grids.values()}) != 1:
        raise ValueError('Inconsistent output grids')
    xyz = regression.artifact(folder, 'met.xyz')
    rows = xyz.read_bytes().splitlines()
    if (len(rows) != case.atoms + 2 or rows[0].strip() != str(case.atoms).encode()
            or any(len(line.split()) != 7 or not all(map(math.isfinite, map(float, line.split()[1:])))
                   for line in rows[2:])):
        raise ValueError('Incomplete atomic coordinates')
    return dict(grids=grids, xyz=regression.file_sha(xyz))


def occupation_output(folder, case):
    """Merge_LogFile appends the occupation report to the main output and removes the original."""
    text = regression.artifact(folder, 'met.out').read_bytes()
    marker = b'Occupation Number in LDA+U and Constraint DFT'
    if text.count(marker) != 1:
        raise ValueError('Expected one occupation report')
    body = text.split(marker)[1].split(b'*' * 59 + b'\n\n', 1)
    if len(body) != 2:
        raise ValueError('Incomplete occupation heading')
    section = re.split(rb'(?m)^\*{10,}', body[1], maxsplit=1)[0]
    sums = b'Sum of occupancy numbers =' if case.spin == 3 else b'Sum ='
    count = case.atoms * (2 if case.spin == 1 else 1)
    if (section.count(sums) != count or re.search(rb'(?i)\b(?:nan|inf)\b', section)
            or (case.spin != 3 and section.count(b'Individual') != count)):
        raise ValueError('Invalid occupation report')
    return dict(occupations=regression.sha(section))


def trace(folder, case, iterations):
    """Check every wrapper entry, including the two original noncollinear exit paths."""
    log = regression.artifact(folder, 'run.log').read_bytes()
    lines = log.splitlines()
    entries = [line for line in lines if line.startswith(b'ENTER ')]
    unit = case.variant.encode()
    count = 1 if case.stop or case.variant == OUTPUT else iterations + int(case.variant != HAMILTONIAN)
    if entries != [b'ENTER %s %d' % (unit, i) for i in range(1, count + 1)]:
        raise ValueError(f'Missing or unexpected observer entries for {case.variant}')
    report = dict(entries=count)
    if case.variant == OUTPUT:
        return report | binary_output(folder, case)
    if case.variant == HAMILTONIAN:
        # C s1p1 and three H s1 basis sets give seven orbitals, doubled for spin.
        records = [line for line in lines if line.startswith((b'Hs2[', b'built Hs2['))]
        if len(records) != 2 * count or any(
                not regression.real_vector(line, (b'Hs2', b'built Hs2')[i % 2], 2 * (2 * 7)**2)
                for i, line in enumerate(records)):
            raise ValueError('Incomplete noncollinear Hamiltonian')
    else:
        calls = [line for line in lines if line.startswith(b'SCF_iter ')]
        expected = [b'SCF_iter %d read 0 mode stdout' % i for i in range(1, iterations + 1)]
        if case.stop:
            if ([line for line in lines if line.startswith(b'ABC')] != [b'ABC%d' % case.stop]
                    or b'The calculation was normally finished.' in log or b'dSx,dSy,dSz[' in log):
                raise ValueError('Unexpected termination of the noncollinear occupation variant')
            label = b'NC_v_eff'
            # Four spin blocks with four rows for the first atom (C s1p1).
            rows, columns = 16, 8
        else:
            expected.append(b'SCF_iter %d read 0 mode write' % iterations)
            report.update(occupation_output(folder, case))
            label, rows, columns = b'dSx,dSy,dSz', count, 24
        records = [line for line in lines if line.startswith(label + b'[')]
        if calls != expected or len(records) != rows or any(
                not regression.real_vector(line, label, columns) for line in records):
            raise ValueError('Incomplete occupation observations')
    return report | dict(vectors=regression.sha(b'\n'.join(records)))


def observe_stop(binary, directory, case, counters=None):
    """The early exit has no final SCF event. Check the input and first potential separately."""
    directory.mkdir(mode=0o700)
    env = regression.single_worker_environment(directory)
    env.update(PORT_SOURCE_VARIANT=case.variant, PORT_SOURCE_VARIANT_THREADS='1',
               OPENMX_INPUT_SNAPSHOT=str(directory / 'input.snapshot'))
    if counters is not None:
        regression.count_into(env, counters)
    regression.launch(binary, directory, 'variant.dat', case.content, env, 1)
    snapshot = regression.artifact(directory, 'input.snapshot').read_bytes()
    if (not snapshot.startswith(f'I atomnum {case.atoms}\n'.encode()) or b'I SpinP_switch 3\n' not in snapshot
            or b'I Solver 2\n' not in snapshot or not re.search(rb'\nEND [1-9][0-9]*\n\Z', snapshot)):
        raise ValueError('Missing noncollinear cluster input before exit')
    return regression.sha(snapshot)


def compare_case(row, case, binaries, folder, data, atol, rtol):
    work = regression.case_directory(folder, row['case'], data)
    runs = [work / label for label in ('upstream', 'rust')]
    row.update(variant=case.variant, profile=case.profile, input_sha256=regression.sha(case.content))
    if case.stop:
        first, second = [observe_stop(binary, run, case) for binary, run in zip(binaries, runs, strict=True)]
        if first != second:
            raise ValueError('Different input snapshots before the first potential')
        row.update(snapshot_sha256=first, original_exit=f'ABC{case.stop}')
        iterations = 1
    else:
        files = [regression.observe(binary, run, 'variant.dat', case.content, variant=case.variant)
                 for binary, run in zip(binaries, runs, strict=True)]
        regression.compare_calculation(row, runs, *files, atol, rtol, 1)
        if (row['solver'], row['spin'], row['atoms']) != (2, case.spin, case.atoms):
            raise ValueError('Unexpected solver, spin or atom count')
        iterations = row['scf_iterations']
    reference, candidate = [trace(run, case, iterations) for run in runs]
    if reference != candidate:
        raise ValueError('Variant observations differ')
    row.update(reference)


def measure(folder, inputs, data, workers):
    """Replay the compared cases with only the original variants instrumented. No outcome changes SOURCES.tsv."""
    from port2rust_pin import core

    pair = regression.private_directory(folder / 'pair')
    build = regression.checked_record(pair, 'build.json', dict(sources=regression.source_digest(), probe='variants'))
    work = regression.fresh_directory(folder / 'coverage')
    env = regression.single_worker_environment(work)
    source = pair / 'source'
    common = regression.compile_observers(build['cc'], source, work, env)
    original, _, labels = link_variants(source, build['cc'], work, env, gcov_report.INSTRUMENTED)
    # The observers must be those of the compared pair. Only the variant units differ.
    if any(regression.file_sha(work / f'{label}.o') != build['observer_objects'][label]
           for label in (*regression.OBSERVERS, labels[0])):
        raise ValueError('Different observer build')
    program = work / 'instrumented'
    regression.make_upstream(source, program, build['cc'], build['fc'], build['libs'] + ' --coverage',
                             common + original, env, rebuild=False)
    static = gcov_report.reports(source, work / 'static', objects=work)
    saved = {row['case']: row for row in map(json.loads, (folder / 'results.jsonl').read_bytes().splitlines())}
    if not core.case_coverage(range(1, len(inputs) + 1), saved)['complete']:
        raise ValueError('Incomplete case list')

    def replay(row, case):
        compared = saved[row['case']]
        row.update(variant=case.variant, profile=case.profile)
        run = regression.case_directory(work, row['case'], data) / 'observed'
        counters = run.parent / 'counts'
        reference = folder / str(row['case']) / 'upstream'
        if case.stop:
            digest = observe_stop(program, run, case, counters)
        else:
            files = regression.observe(program, run, 'variant.dat', case.content, variant=case.variant,
                                       counters=counters)
            if any(regression.file_sha(regression.artifact(reference, name)) != files[name]
                   for name in files if name.endswith('.snapshot')):
                raise ValueError('Instrumented snapshots differ from the numerical reference')
            digest = files['input.snapshot']
        if 'error' in compared:
            raise ValueError('Original comparison failed')
        observed = dict(snapshot_sha256=digest) | trace(run, case, 1 if case.stop else compared['scf_iterations'])
        # The saved row holds the same observations after a JSON round trip.
        if any(compared.get(key) != value for key, value in json.loads(json.dumps(observed)).items()):
            raise ValueError('Instrumented observations differ from the compared run')

    try:
        regression.batch_results(work, enumerate(inputs, 1), replay, workers=min(workers, len(inputs)))
    finally:
        cases = []
        for line in (work / 'results.jsonl').read_bytes().splitlines():
            row = json.loads(line)
            counts = work / str(row['case']) / 'counts'
            report = None
            if counts.is_dir() and any(counts.rglob('*.gcda')):
                report = gcov_report.reports(source, counts.parent / 'report', counts, objects=work)
            cases.append((row['case'], 'error' not in row, report))
        units = gcov_report.combine(static, cases)
        (folder / 'coverage.json').write_text(json.dumps(units, sort_keys=True) + '\n')
        print(f'{len(units)} variants measured, {sum(row["complete"] for row in units.values())} with all items reached')


def variants(output, cc, fc, libs, atol, rtol, workers=1, target_dir=None, names=None, coverage=False):
    """Compare distinct source variants with one independently linked pair."""
    from port2rust_pin import PIN

    regression.require_step()
    selected = tuple(dict.fromkeys(NAMES if names is None else names))
    if not selected or not set(selected) <= set(NAMES):
        raise ValueError('Select at least one known source variant')
    inputs = list(cases(selected))
    regression.check_cases(inputs, atol, rtol, 1, workers)
    folder = regression.fresh_directory(output)
    pair = folder / 'pair'
    regression.build(pair, cc, fc, libs, parallel=True, target_dir=target_dir, probe='variants')
    binaries, digests, data = regression.checked_pair(pair / 'upstream', pair / 'rust')
    record = dict(upstream=digests[0], rust=digests[1], ranks=1, threads=1, atol=atol, rtol=rtol,
                  sources=regression.source_digest(), data=regression.data_digests(data), port2rust_sha256=PIN,
                  comparator=regression.file_sha(regression.TOOLS / 'compare_scf.py'),
                  modules={name: regression.file_sha(regression.PACKAGE / PROGRAM / (name + '.rs')) for name in selected})
    (folder / 'configuration.json').write_text(json.dumps(record, indent=2) + '\n')

    def check(row, case):
        compare_case(row, case, binaries, folder, data, atol, rtol)

    try:
        regression.batch_results(folder, enumerate(inputs, 1), check, workers=min(workers, len(inputs)))
    finally:
        if coverage:
            measure(folder, inputs, data, workers)
