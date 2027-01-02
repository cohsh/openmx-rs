"""Build and compare independent OpenMX and Rust executables with the same observers."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
import argparse
import errno
import fcntl
import json
import math
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
from time import perf_counter

TOOLS = Path(__file__).resolve().parent
sys.path[:0] = [str(TOOLS), str(TOOLS / 'source_graph')]
from command_archive import file_sha, require_assertions, sha
from compare_scf import check_tolerances, compare, finite_double, rank_files, tolerance_options
from site_environment import (PACKAGE, cargo, fresh_directory, input_index, private_directory, reference,
                              require_step, setting, single_worker_environment, source_digest, upstream_bytes,
                              verify_sources)

# The objects that every pair links: a source file in tests and the functions that it wraps. These come from libraries.
CLOCK_AND_MEMORY = ('malloc', 'realloc', 'omp_get_wtime', 'MPI_Wtime', 'mpi_wtime_', 'time', 'fwrite')
OBSERVERS = {
    'input': ('methane_input_observer.c', 'readfile'), 'scf': ('methane_scf_observer.c', 'outputfile1'),
    'md': ('Port_md_observer.c', 'MD_pac'),
    'repeatable': ('Port_repeatable.c', 'DFT', *CLOCK_AND_MEMORY)}
SNAPSHOTS = ('input', 'scf', 'md')
# The exit status with which an observer ends a program that it cannot record.
OBSERVER_FAILURES = range(91, 99)
START, NORMAL_END = b'Welcome to OpenMX', b'The calculation was normally finished.'


def execute(command, **kwargs):
    subprocess.run(command, check=True, **kwargs)


def checks():
    cargo('metadata', '--format-version', '1', '--no-deps', stdout=subprocess.DEVNULL)
    cargo('test', '--test', 'Port_link')
    cargo('test', '--features', 'source-program', '--test', 'source_public', '--', '--test-threads=1')


def tool_checks():
    """Validate the inventory and discover both Python test suites."""
    verify_sources(reference())
    python = [sys.executable, '-IB']
    execute([*python, TOOLS / 'update_progress.py', '--check'], cwd=PACKAGE)
    for directory in (TOOLS, TOOLS / 'source_graph'):
        execute([*python, '-m', 'unittest', 'discover', '-s', directory, '-p', 'test_*.py'], cwd=PACKAGE)


def static_library(module, library, env, *flags):
    execute(['rustc', '--edition=2021', '--crate-type=staticlib', '-C', 'linker=gcc', *flags, module,
             '-o', library], env=env, cwd=library.parent)


# Private functions that nothing calls stay in the library.
ALL_FUNCTIONS = ('-Clink-dead-code',)


def cargo_product(folder, target, env, name, *options, link=None, rustc=()):
    """Use only the file reported by this Cargo invocation, including with a custom build target."""
    log = 'cargo.jsonl' if link is not None else f'{name}.jsonl'
    flags = [*rustc, *(f'-Clink-arg={arg}' for arg in link or ())]
    flags = ['--', *flags] if flags else []
    paths = []
    with (folder / log).open('x+b') as messages:
        cargo('rustc', '--target-dir', target, *options, '--message-format=json-render-diagnostics',
              *flags, env=env, stdout=messages)
        messages.seek(0)
        for record in map(json.loads, messages):
            if record.get('reason') != 'compiler-artifact' or record['target']['name'] != name:
                continue
            if link is None:
                # Cargo adds a hash to the name of a dependency.
                paths.extend(Path(p) for p in record['filenames'] if re.fullmatch(rf'lib{name}(-\w+)?\.a', Path(p).name))
            elif record.get('fresh') is False and record.get('executable'):
                paths.append(Path(record['executable']))
    if len(paths) != 1:
        kind = 'static library' if link is None else 'newly linked executable'
        raise ValueError(f'Expected one {kind} for {name} from Cargo')
    return artifact(target, paths[0].relative_to(target))


def probe_library(folder, target, env, directory, name, features, rustc=()):
    return cargo_product(folder, target, env, name, '--manifest-path', PACKAGE / 'runtime' / directory / 'Cargo.toml',
                         '--lib', '--crate-type', 'staticlib', *features, rustc=rustc)


def link_probe(compiler, inputs, folder, env):
    """Link once per implementation, including for probes with multiple modes."""
    probe = folder / 'probe'
    execute([*compiler, *inputs, '-Wl,--gc-sections', '-lm', '-ldl', '-lpthread', '-o', probe],
            env=env, cwd=folder)
    return probe


def run_probe(probe, env, mode=''):
    """Keep the full diagnostic stream even if the process fails."""
    observation = probe.parent / (f'{mode}.txt' if mode else 'observations.txt')
    try:
        with observation.open('xb') as log:
            execute([probe, mode] if mode else [probe], env=env, cwd=probe.parent, stdout=log, stderr=subprocess.STDOUT)
    except subprocess.CalledProcessError:
        print(f'See {observation} for probe diagnostics', file=sys.stderr)
        raise
    return observation


def compare_probes(label, compiler, driver, candidates, folder, env, complete, modes=None):
    """Run the same observer with each implementation and require complete, identical streams."""
    checks = {'': complete, **(modes or {})}
    results = {mode: {} for mode in checks}
    for name, objects in candidates.items():
        work = folder / Path(name).stem
        work.mkdir(mode=0o700)
        probe = link_probe(compiler, [driver, *objects], work, env)
        for mode, check in checks.items():
            observation = run_probe(probe, env, mode)
            if not check(observation.read_bytes()):
                raise ValueError(f'Incomplete {label} run for {name} in {observation}')
            results[mode][name] = file_sha(observation)
    print(json.dumps(results if modes else results[''], sort_keys=True))
    for mode, digests in results.items():
        if len(digests) < 2 or len(set(digests.values())) != 1:
            raise ValueError(f'{label} observations differ in {mode or "default"} mode')
    return results


def complex_check(output):
    """Compare GCC's C99 expressions to their lowered forms calling the Rust helpers."""
    require_step()
    clang = setting('CLANG_PATH')
    import complex_lowering
    from port_input import Frontend

    folder = fresh_directory(output)
    env = single_worker_environment(folder)
    env['CLANG_PATH'] = str(clang)
    frontend = Frontend(folder, env)
    fixture = PACKAGE / 'tests/complex_lowering_fixture.c'
    lowered = folder / 'lowered.c'
    flags = ['-std=gnu11']
    try:
        copy, report = frontend.lower_complex(fixture, flags, fixture.read_bytes(), folder)
        if not report['helpers']:
            raise ValueError('The complex fixture did not exercise any Rust helpers')
        lowered.write_bytes(copy)
        frontend.syntax(lowered, flags, lowered=True)
    except (RuntimeError, complex_lowering.Unsupported) as error:
        raise ValueError(str(error)) from error

    compiler = ['gcc', *flags, '-O2', '-ffp-contract=off']
    objects = []
    for name, source in [('C99', fixture), ('lowered', lowered)]:
        obj = folder / f'{name}.o'
        execute([*compiler, f'-Dport_complex_forms=port_complex_forms_{name}', '-c', source, '-o', obj],
                env=env, cwd=folder)
        objects.append(obj)
    library = folder / 'port_complex.a'
    static_library(PACKAGE / 'runtime/source/port_complex.rs', library, env, '-O')
    driver = PACKAGE / 'tests/complex_lowering_driver.c'
    observation = run_probe(link_probe(compiler, [driver, *objects, library], folder, env), env)
    data = observation.read_bytes()
    if not re.fullmatch(rb'CASES [1-9][0-9]* FORMS [1-9][0-9]* REALS [1-9][0-9]* MISMATCHES 0\n', data):
        raise ValueError(f'Invalid complex driver result in {observation}')
    print(data.decode('ascii'), end='')


def inputtools(output, cc, kspin=False, program=False):
    """Exercise the shared reader against each pinned original with the existing kSpin driver."""
    original = reference()
    names = ('source/Inputtools.c', 'source/Inputtools_kSpin.c')
    for name in names:
        upstream_bytes(original, name)
    _, pairs = input_index()
    matches = [(name, path) for name, path in pairs if name in names]
    sources = {path for _, path in matches}
    if len(sources) != 1 or len(matches) != len(names):
        raise ValueError('Expected one shared Inputtools module')
    module = PACKAGE / sources.pop()
    folder = fresh_directory(output)
    env = single_worker_environment(folder)
    compiler = shlex.split(cc)
    driver = folder / 'driver.o'
    execute([*compiler, '-DPORT_INPUTTOOLS_MAIN', '-c', PACKAGE / 'tests/Port_kSpin_helpers.c',
             '-o', driver], env=env, cwd=folder)
    library = folder / 'reader.a'
    static_library(module, library, env)
    candidates = [*(original / name for name in names), library]
    packages = []
    if kspin:
        packages.extend([('kSpin', 'openmx_kspin', ()), ('kSpin/SIGMAEK', 'openmx_kspin_sigmaek', ())])
    if program:
        packages.append(('source', 'openmx_source', ('--features', 'program')))
    candidates.extend(probe_library(folder, folder / 'target', env, *package) for package in packages)

    def complete(data):
        # Count driver records only. Both implementations also print diagnostic messages.
        counts = [sum(row.startswith(prefix) for row in data.splitlines())
                  for prefix in (b'I input_', b'S input_', b'F input_')]
        return (data.startswith(b'CASE input_open 1\n') and counts == [46, 6, 13]
                and data.endswith(b'I input_open_nested 13 0\nEND Port_inputtools\n'))

    compare_probes('input reader', compiler, driver, {path.name: [path] for path in candidates}, folder, env, complete)


def real_vector(line, label, size):
    """Validate one finite hexadecimal array printed by Port_d."""
    if not line.startswith(label):
        return False
    header, *values = line[len(label):].split(b' ')
    return (header == f'[{size}]'.encode() and len(values) == size
            and all(re.fullmatch(rb'-?0x[0-9a-f]+(?:\.[0-9a-f]+)?p[+-]\d+', x) for x in values))


# The first buffer holds the precision records. The allocator wrapper refuses
# the final request before libc sees the pointer-width size.
ELPA_ALLOCATIONS = ((64, 1024, '0'), (128, 257, '0'), (64, 0, '0'),
                    (4, 64, 'EINVAL'), (24, 64, 'EINVAL'), (64, sys.maxsize, 'ENOMEM'))
ELPA_CONSTANTS = 60


def elpa_complete(data, *, require_bindings=False):
    """Check the ELPA records. Older grid and kernel streams lack the binding probes."""
    from port2rust_pin import core

    maps = {(block, rows, cols, i, j) for block in (1, 2, 3, 16) for rows in (1, 2, 3) for cols in (1, 2)
            for i in range(rows + 1) for j in range(cols)}
    kernels = {(parts, vectors, nb, nq) for parts, vectors in ((1, 2), (2, 1), (2, 2), (2, 3))
               for nb in (2, 3, 5, 8) for nq in ((12, 8, 4) if vectors == 3 else range(25))}
    lines = iter(data.splitlines())
    if require_bindings or data.startswith(b'precision '):
        # Thirteen kinds and sixty ELPA constants precede each profile's own words.
        for profile, specific in enumerate((6, 6, 10, 10)):
            size = 13 + ELPA_CONSTANTS + specific
            header = f'precision profile={profile}[{size}]'.encode()
            line = next(lines, b'')
            if not line.startswith(header) or not re.fullmatch(rb'(?: [0-9A-F]{16}){%d}' % size, line[len(header):]):
                return False
        for alignment, size, error in ELPA_ALLOCATIONS:
            code = 0 if error == '0' else getattr(errno, error)
            header = f'aligned_mem alignment={alignment} bytes={size} error={code} allocated='.encode()
            allocated = rb'0' if code else rb'1' if size else rb'[01]'
            if not re.fullmatch(header + allocated, next(lines, b'')):
                return False
    grids, cases = [], []
    for line in lines:
        if line == b'END Port_elpa_local':
            return (data.endswith(line + b'\n') and next(lines, None) is None
                    and core.case_coverage(maps, grids)['complete'] and core.case_coverage(kernels, cases)['complete'])
        if match := re.fullmatch(rb'map nblk=(\d+) np=(\d+)x(\d+) me=(\d+),(\d+)\[1806\](?: -?\d+){1806}', line):
            grids.append(tuple(map(int, match.groups())))
            continue
        match = re.fullmatch(rb'kernel parts=(\d+) vectors=(\d+) nb=(\d+) nq=(\d+) ldq=28', line)
        if not match:
            return False
        case = tuple(map(int, match.groups()))
        cases.append(case)
        size = case[0] * 28 * (case[2] + 1)
        if not real_vector(next(lines, b''), b'q', size):
            return False
    return False


def common_complete(data):
    """Require every grid row and occupation combination, including repeated orbital matches."""
    from port2rust_pin import core
    grids = [(n, i) for n in (590, 1202, 2030) for i in range(n)]
    occupations = [(flag, states, spin, orb) for flag in (0, 1) for states in (0, 1)
                   for spin in (0, 1) for orb in range(1, 7)]
    counts = {b'exit case=': 5, b'complex[11]': 5, b'scalar i=': 23, b'harmonics ': 243, b'ComplexSH extended[6]': 1,
              b'BLACS[11]': 4, b'inverse_LU n=': 9, b'empty list ': 1, b'noncollinear ': 1}
    if not data.endswith(b'END Port_common\n') or any(data.count(tag) != count for tag, count in counts.items()):
        return False
    rows = re.findall(rb'^Lebedev Np=(\d+) row=(\d+)(\[.*)$', data, re.M)
    fermi = re.findall(rb'^Fermi occupation=(\d) states=(\d) spin=(\d) orb=(\d)( .*)$', data, re.M)
    return (all(real_vector(line, b'', 4) for _, _, line in rows)
            and all(real_vector(b'[2]' + row[-1], b'', 2) for row in fermi)
            and core.case_coverage(grids, ((int(n), int(i)) for n, i, _ in rows))['complete']
            and core.case_coverage(occupations, (tuple(map(int, row[:-1])) for row in fermi))['complete'])


def d3_complete(data, verbose=False):
    """Check both initializations, every species pair and every periodicity mask."""
    from port2rust_pin import core

    species, slots = ([1, 1, 2], 25) if verbose else (range(1, 95), 64516)
    size = len(species)
    lines = iter(data.splitlines())
    if not verbose:
        limits = []
        for _ in range(10):
            match = re.fullmatch(rb'limit_c6\((-?\d+)\) = \d+, iat -?\d+', next(lines, b''))
            if not match:
                return False
            limits.append(int(match[1]))
        if len(set(limits)) != len(limits):
            return False
    pairs = [(i, j) for i in range(size) for j in range(size)]
    for damp, order in enumerate((species, species[::-1]), 1):
        cells, diagnostics = [], []
        for line in lines:
            if line == f'D3 TABLE {damp} {size}'.encode():
                break
            if verbose and line.startswith(b'<DFTD3vdW_init> '):
                diagnostics.append(line.split(b' ', 1)[1])
                continue
            match = re.fullmatch(rb'D3 CELL ([12]) ([1-8]) ([0-7]) 0 (?:\d+ ){6}(.*)', line)
            if not match or not real_vector(match[4], b'parameters', 6):
                return False
            cells.append(tuple(map(int, match.groups()[:3])))
        required = [(damp, step, 8-step) for step in range(1, 9)]
        if not core.case_coverage(required, cells)['complete']:
            return False
        if verbose and (len(diagnostics) != 51 or not diagnostics[1].startswith(f'damping={damp} '.encode())
                        or not diagnostics[5].startswith(b'alp6=' if damp == 1 else b'a1=')):
            return False
        if next(lines, b'') != f'D3 Z[{size}] '.encode() + b' '.join(str(z).encode() for z in order):
            return False
        fields = next(lines, b'').split(b' ')
        if (fields[:2] != [b'D3', f'CN[{size}]'.encode()] or len(fields) != size + 2
                or any(n not in (b'1', b'2', b'3', b'4', b'5') for n in fields[2:])):
            return False
        cn = list(map(int, fields[2:]))
        if sum(cn)**2 != slots:
            return False
        observed = []
        for line in lines:
            if line == f'D3 TOTALS {size*size} {slots}'.encode():
                break
            match = re.fullmatch(rb'D3 PAIR (\d{1,2}) (\d{1,2})(\[.*)', line)
            if not match:
                return False
            i, j = int(match[1]), int(match[2])
            if i >= size or j >= size or not real_vector(match[3], b'', 3 + 3*cn[i]*cn[j]):
                return False
            observed.append((i, j))
        if not core.case_coverage(pairs, observed)['complete']:
            return False
    return next(lines, None) == b'END Port_d3' and next(lines, None) is None and data.endswith(b'\n')


def d3_invalid(data, number):
    return data == (f'D3 INVALID {number}\n'.encode()
                    + b'<DFTD3vdW_init> error in DFTD3vdw_init: DFTD3 only for atomic number supported 1 through 94.\n')


def local_setup(output, cc):
    require_step()
    original = reference()
    verify_sources(original)
    folder = fresh_directory(output)
    env = single_worker_environment(folder)
    env.pop('PORT_ELPA_COUNT', None)
    source = original / 'source'
    elpa = source / 'elpa-2018.05.001'
    compiler = shlex.split(cc)

    def compile_object(path, obj, *flags):
        execute([*compiler, '-fcommon', '-ffunction-sections', '-fdata-sections', *flags,
                 f'-I{source}', f'-I{elpa}', '-c', path, '-o', obj], cwd=folder, env=env)
        return obj

    return folder, env, source, elpa, compiler, compile_object


@contextmanager
def source_library(folder, target_dir, env, features='port-test-probes', rustc=()):
    with cargo_target(folder, target_dir, None) as target:
        yield probe_library(folder, target, env, 'source', 'openmx_source', ('--features', features), rustc)


def source_local(output, cc, libs, units, target_dir=None):
    """Compare the selected C units against one build of the source library."""
    from identifier_audit import check_c_entries
    from port2rust_pin import PIN

    folder, env, source, _, compiler, compile_object = local_setup(output, cc)
    shared = compile_object(source / 'openmx_common.c', folder / 'openmx_common.o')
    flags = shlex.split(libs)
    _, pairs = input_index()

    def compare_unit(row, unit):
        work = folder / unit
        work.mkdir(mode=0o700)
        original = {'common': 'openmx_common.c', 'd3': 'DFTD3vdW_init.c'}[unit]
        module, = (PACKAGE / path for name, path in pairs if name == f'source/{original}')
        row['bindings'] = check_c_entries((source / original).read_text(), module.read_text())
        row['module'] = file_sha(module)
        objects = [shared]
        modes = {}
        if unit == 'd3':
            driver = compile_object(PACKAGE / 'tests/Port_d3.c', work / 'driver.o')
            objects.append(compile_object(source / original, work / 'init.o'))
            complete = d3_complete
            modes = {'verbose': lambda data: d3_complete(data, True),
                     'below': lambda data: d3_invalid(data, -1), 'above': lambda data: d3_invalid(data, 95)}
        elif unit == 'common':
            driver = compile_object(PACKAGE / 'tests/Port_unit_harness.c', work / 'driver.o', '-DPORT_COMMON_MAIN')
            complete = common_complete
        else:
            raise ValueError(f'Unknown source unit {unit}')
        row.update(driver=file_sha(driver), port2rust_sha256=PIN, sources=source_digest())
        candidates = {'upstream': [*objects, *flags], 'rust': [library, *flags]}
        row['observations'] = compare_probes(unit, compiler, driver, candidates, work, env, complete, modes)

    with source_library(folder, target_dir, env) as library:
        batch_results(folder, ((unit, unit) for unit in dict.fromkeys(units)), compare_unit, key='unit')


def elpa_local(output, cc, fc, target_dir=None):
    """Compare ELPA bindings, index mapping and Householder kernels in one pair of links."""
    folder, env, _, elpa, compiler, compile_object = local_setup(output, cc)
    requests = ','.join(f'{{{alignment},{size},{error}}}' for alignment, size, error in ELPA_ALLOCATIONS)
    driver = compile_object(PACKAGE / 'tests/Port_elpa_units.c', folder / 'driver.o',
                            '-DPORT_ELPA_LOCAL', f'-DPORT_ELPA_ALLOCATIONS={requests}')
    units = [elpa / f'{unit}.F90' for unit in ('aligned_mem', 'mod_precision', 'elpa_utilities', 'real', 'complex')]
    units.append(PACKAGE / 'tests/elpa_local/Port_elpa_local.F90')
    # Ask the original Fortran compiler for every constant in declaration order.
    constants = re.findall(r'\bparameter\s*::\s*(ELPA_\w+)\s*=', (elpa / 'fortran_constants.F90').read_text())
    if len(constants) != ELPA_CONSTANTS or len(set(constants)) != ELPA_CONSTANTS:
        raise ValueError('Unexpected ELPA constant declarations')
    (folder / 'Port_elpa_constants.inc').write_text('    ' + ', &\n    '.join(constants) + ' ]\n')
    execute([*shlex.split(fc), f'-I{elpa}', f'-I{folder}', '-c', *units], cwd=folder, env=env)
    with source_library(folder, target_dir, env) as library:
        objects = [folder / f'{unit.stem}.o' for unit in units]
        flags = ['-Wl,--wrap=posix_memalign', '-Wl,--wrap=free', '-lgfortran']
        compare_probes('ELPA', compiler, driver, {'upstream': [*objects, *flags], 'rust': [library, *flags]},
                       folder, env, lambda data: elpa_complete(data, require_bindings=True))


def compile_observers(cc, source, folder, env, observers=OBSERVERS):
    link = []
    for label, (filename, *symbols) in observers.items():
        obj = folder / f'{label}.o'
        execute([*shlex.split(cc), '-fcommon', '-fPIC', f'-I{source}', f'-I{source}/elpa-2018.05.001', '-c',
                 PACKAGE / 'tests' / filename, '-o', obj], env=env, cwd=folder)
        link.extend([str(obj), *(f'-Wl,--wrap={symbol}' for symbol in symbols)])
        # Cargo places the observers after the Rust archive. Pull in the real
        # function even when its only reference comes from a later wrapper.
        link.extend(f'-Wl,--undefined={symbol}' for symbol in symbols if symbol not in CLOCK_AND_MEMORY)
    return link


def working_directory(output, previous):
    """Keep new outputs separate from any earlier pair or batch."""
    if previous is None:
        return fresh_directory(output)
    return fresh_directory(output, private_directory(previous))


def reference_context(env):
    """Identify the runner and numerical environment without recording private paths."""
    keys = ('LD_LIBRARY_PATH', 'LIBRARY_PATH', 'CPATH', 'C_INCLUDE_PATH', 'MPICC',
            'OPENMX_SOURCE_LIB_DIRS', 'OPENMX_SOURCE_NUMERICAL_LIBS')
    settings = {k: v for k, v in env.items() if k in keys or k.startswith(('OMP_', 'MKL_', 'OPENBLAS_', 'BLIS_'))}
    return dict(runner=file_sha(Path(__file__)), machine=os.uname().machine,
                environment=sha(json.dumps(settings, sort_keys=True).encode()))


def artifact(folder, name):
    path = folder / name
    if path != path.resolve(strict=True) or not path.is_file():
        raise ValueError(f'Expected a regular file for {name}')
    return path


def read_results(folder):
    """Read the completed observations in the order written by the batch."""
    with artifact(folder, 'results.jsonl').open('rb') as stream:
        return [json.loads(line) for line in stream]


def saved_cases(folder):
    """Index numbered inputs even if a run ended before the final sort."""
    cases = {}
    for row in read_results(folder):
        key = row.get('case') if isinstance(row, dict) else None
        if type(key) is not int or key < 1 or key in cases:
            raise ValueError('Invalid or repeated case number')
        cases[key] = row
    return cases


def checked_record(previous, name, expected):
    record = json.loads(artifact(previous, name).read_bytes())
    for key, value in expected.items():
        if record.get(key) != value:
            raise ValueError(f'Upstream {key} differs from {name}')
    return record


def copy_artifact(previous, folder, name, digest):
    """Verify the bytes used in this run. Never link or modify the saved reference."""
    dest = folder / name
    shutil.copy2(artifact(previous, name), dest)
    if file_sha(dest) != digest:
        dest.unlink()
        raise ValueError(f'Upstream {name} differs from the recorded digest')


@contextmanager
def cargo_target(folder, target_dir, previous):
    """Hold a private Cargo target through the copy of the final executable."""
    if target_dir is None:
        yield folder / 'target'
        return
    target = private_directory(target_dir)
    for root in (folder, previous):
        if root and (target.is_relative_to(root) or root.is_relative_to(target)):
            raise ValueError('Keep the Cargo target separate from build outputs')
    fd = os.open(target / '.openmx-rs-build.lock', os.O_RDWR | os.O_CREAT | os.O_NOFOLLOW, 0o600)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        yield target
    finally:
        os.close(fd)


def original_compiler(cc):
    """Return the C compiler command of every original unit.

    Four band units request -O2 in a pragma, which overrides the command line. GCC then merges the sine and cosine
    of one argument into sincos(), whose last bit can differ. The options keep the two calls of the source.
    """
    return f'{cc} -fno-builtin-sin -fno-builtin-cos -I./elpa-2018.05.001'


def export_name(unit, function):
    """The name under which the tests call a function that other units also define or that its unit keeps private."""
    from unit_connection import module_name

    return f'Port_{module_name(unit)}_{function}'


def rename_functions(source, unit, names, env, *options):
    """Give functions other names in the object of an original unit and in the calls from this unit."""
    execute(['objcopy', *options, *(f'--redefine-sym={old}={new}' for old, new in names.items()), f'{unit}.o'],
            cwd=source, env=env)


def expose_private(source, unit, names, compiler, env):
    """Compile an unchanged original unit again and give its private functions external names.

    GCC leaves out a static function that nothing calls. The option keeps it and leaves the others as they are.
    """
    execute([*compiler, '-fkeep-static-functions', '-c', f'{unit}.c'], cwd=source, env=env)
    rename_functions(source, unit, names, env, *(f'--globalize-symbol={name}' for pair in names.items() for name in pair))


def expose_entries(source, functions, compiler, env):
    """Do that for the functions that `functions` names by unit. Each gets the name of export_name()."""
    def expose(unit):
        expose_private(source, unit, {name: export_name(unit, name) for name in functions[unit]}, compiler, env)

    with ThreadPoolExecutor() as pool:
        list(pool.map(expose, functions))


def private_entries(library, functions):
    """Link options for the private or uncalled functions of a Rust library that was built with ALL_FUNCTIONS.

    `functions` names them by unit. Each gets the name that expose_entries() gives the original function.
    """
    from unit_connection import EXPORTED_FUNCTION, module_name

    symbols = subprocess.check_output(['nm', '--defined-only', '-P', library], text=True, stderr=subprocess.DEVNULL)
    flags = []
    for unit, names in functions.items():
        for name in names:
            path = ''.join(f'{len(word)}{word}' for word in (module_name(unit), name))
            found = set(re.findall(rf'^(_[RZ]\w*{path}(?:17h[0-9a-f]{{16}}E)?) T ', symbols, re.M))
            # Several units have a private Inverse, and another exports a plain Inverse.
            # Accept a plain symbol only from a unit that actually exports it.
            if not found and re.search(rf'^{name} T ', symbols, re.M):
                _, pairs = input_index()
                if any(name in EXPORTED_FUNCTION.findall((PACKAGE / local).read_text())
                       for source, local in pairs if source == f'source/{unit}.c'):
                    found.add(name)
            if len(found) != 1:
                raise ValueError(f'Expected one Rust function {name} of {unit}')
            symbol, = found
            flags += [f'-Wl,--undefined={symbol}', f'-Wl,--defsym={export_name(unit, name)}={symbol}']
    return flags


def make_upstream(source, dest, cc, fc, libs, link, env, *, rebuild=True, made=()):
    """Build the distribution target. Relink only with objects from this same comparison.

    `made` names the units whose objects it takes as they are.
    """
    execute(['make', '-f', 'makefile', *(['-B'] if rebuild else []), *(f'--old-file={unit}.o' for unit in made), 'openmx',
             f'CC={original_compiler(cc)}', f'FC={fc} -I./elpa-2018.05.001',
             'LIB=' + shlex.join(link) + ' ' + libs], cwd=source, env=env)
    (source / 'openmx').rename(dest)


def program_environment(env):
    """Skip the link-time optimization of the release profile in every compared Rust program."""
    return dict(env, CARGO_PROFILE_RELEASE_LTO='off', CARGO_PROFILE_RELEASE_CODEGEN_UNITS='256')


def build(output, cc, fc, libs, reuse_upstream=None, parallel=False, target_dir=None, coverage=False, *, probe=None,
          objects=None):
    """Use the original make target unchanged, with the observer objects appended to LIB.

    With `coverage` the pair also gets an original that gcov can count. With `probe='variants'` every program of the pair
    holds the units of variant_probes.py besides the built ones, and an input can also select functions that nothing calls.
    """
    if parallel or probe:
        require_step()
    variants = probe == 'variants'
    if (objects and not probe) or (probe and reuse_upstream) or (probe and coverage and not variants):
        raise ValueError('A probe build compiles its own original, and only it can reuse build objects')
    original = reference()
    verify_sources(original)
    folder = working_directory(output, reuse_upstream)
    source = objects or original / 'source'
    if not reuse_upstream and not objects:
        source = shutil.copytree(source, folder / 'source')
    env = single_worker_environment(folder)
    features = ['source-program']
    control = None
    if variants:
        import variant_probes
        observers = dict(OBSERVERS, variants=variant_probes.OBSERVER)
        link = compile_observers(cc, source, folder, env, observers)
        rust_link = [*link, *variant_probes.rust_flags()]
        labels = observers
        features.extend(variant_probes.FEATURES)
    elif probe:
        from team_probes import CONTROL, SHARED_LOOPS, check_control, control_source, link_probe as team_link
        link, rust_link = (team_link(probe, source, cc, folder, env, rust) for rust in (False, True))
        labels = ('probe-upstream', 'probe-rust')
        if probe in SHARED_LOOPS:
            control = CONTROL
    else:
        link = rust_link = compile_observers(cc, source, folder, env)
        labels = OBSERVERS
    receipt = dict(cc=cc, original_cc=original_compiler(cc), fc=fc, libs=libs, context=reference_context(env),
                   sources=source_digest(), probe=probe,
                   observer_objects={key: file_sha(folder / f'{key}.o') for key in labels})
    if reuse_upstream:
        previous = checked_record(reuse_upstream, 'build.json', receipt)
        copy_artifact(reuse_upstream, folder, 'upstream', previous.get('binaries', {}).get('upstream'))

    def compile_original(tree, name, cc, fc, **options):
        units = variant_probes.compile_originals(tree, shlex.split(original_compiler(cc)), env) if variants else []
        make_upstream(tree, folder / name, cc, fc, libs, [*units, *link], env,
                      made=variant_probes.UNCALLED if variants else (), **options)

    def compile_upstream():
        compile_original(source, 'upstream', cc, fc, rebuild=not objects)
        if control:
            copy = control_source(probe, source, folder)
            make_upstream(copy, folder / control, cc, fc, libs, link, env, rebuild=False)
            check_control(probe, source, copy, env)

    def compile_instrumented():
        from gcov_report import instrumented_compilers

        (folder / 'coverage').mkdir(mode=0o700)
        copy = shutil.copytree(original / 'source', folder / 'coverage/source')
        compile_original(copy, 'instrumented', *instrumented_compilers(cc, fc))

    rust_env = program_environment(env)
    if variants:
        rust_env['RUSTFLAGS'] = ' '.join((*filter(None, [rust_env.get('RUSTFLAGS')]), *ALL_FUNCTIONS))

    def compile_rust():
        options, more = ('--release', '--features', ','.join(features)), ()
        if variants:
            library = cargo_product(folder, target, rust_env, 'openmx_source', *options, '--lib')
            more = *private_entries(library, variant_probes.UNCALLED), '-Wl,--gc-sections'
        # Reuse Cargo dependencies, but require a new link with this pair's observer objects.
        binary = cargo_product(folder, target, rust_env, 'openmx', *options, '--bin', 'openmx', link=[*rust_link, *more])
        shutil.copy2(binary, folder / 'rust')

    originals = [compile_upstream] * (not reuse_upstream) + [compile_instrumented] * coverage
    concurrent = parallel and bool(originals)
    with cargo_target(folder, target_dir, reuse_upstream) as target:
        with ThreadPoolExecutor(3 if concurrent else 1) as pool:
            for task in [pool.submit(task) for task in (*originals, compile_rust)]:
                task.result()
    settings = ('MPICC', 'OPENMX_SOURCE_LIB_DIRS', 'OPENMX_SOURCE_NUMERICAL_LIBS', 'RUSTFLAGS',
                'CARGO_PROFILE_RELEASE_LTO', 'CARGO_PROFILE_RELEASE_CODEGEN_UNITS', 'CARGO_PROFILE_RELEASE_OPT_LEVEL',
                'CARGO_INCREMENTAL')
    receipt.update(upstream_reused=bool(reuse_upstream), parallel=concurrent, external_target=bool(target_dir),
                   rust_settings={key: rust_env.get(key) for key in settings},
                   binaries={name: file_sha(folder / name)
                             for name in ('upstream', 'rust', control, 'instrumented' if coverage else None) if name})
    (folder / 'build.json').write_text(json.dumps(receipt, indent=2) + '\n')


def teams(output, inputs, cc, fc, libs, names, threads, workers, target_dir=None):
    """Reuse the original objects and the Cargo target across separately linked observers."""
    import team_probes

    require_step()
    if not inputs or not names or not set(names) <= set(team_probes.NAMES):
        raise ValueError('Select at least one team probe and input')
    team_probes.validate_threads(names, threads)
    folder = fresh_directory(output)
    target = target_dir or folder / 'target'
    if not target_dir:
        target.mkdir(mode=0o700)
    objects = None

    def compare_team(row, name):
        nonlocal objects
        pair = folder / f'{name}-pair'
        build(pair, cc, fc, libs, parallel=True, target_dir=target, probe=name, objects=objects)
        if objects is None:
            objects = pair / 'source'
        team_probes.run(pair, folder / name, inputs, name, threads, workers)
        row['comparisons'] = len(inputs) * len(threads)

    batch_results(folder, ((name, name) for name in dict.fromkeys(names)), compare_team, key='probe')


def case_directory(folder, i, data):
    case = folder / str(i)
    case.mkdir(mode=0o700)
    (case / 'DFT_DATA19').symlink_to(data, target_is_directory=True)
    return case


def place_files(folder, files):
    """Write each file from its content or copy it from its source with its mode. A link stays a link.

    None stands for a file that can neither be read nor written: a link into a directory that does not exist.
    """
    for name, data in files.items():
        path = folder / name
        path.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
        if data is None:
            path.symlink_to('absent/file')
        elif isinstance(data, bytes):
            path.write_bytes(data)
        else:
            shutil.copy(data, path, follow_symlinks=False)


def ranked(command, ranks, launcher):
    """Start several ranks with the launcher of the system. The number of ranks and the program follow it."""
    if ranks == 1:
        return command
    if not launcher:
        raise ValueError('More than one rank needs the launcher of this system')
    return [*shlex.split(launcher), str(ranks), *command]


def launch(executable, folder, name, content, env, threads, ranks=1, launcher=''):
    with (folder / name).open('xb') as stream:
        stream.write(content)
    command = ranked([executable, name, '-nt', str(threads)], ranks, launcher)
    with (folder / 'run.log').open('xb') as log:
        execute(command, cwd=folder, env=env, stdout=log, stderr=subprocess.STDOUT)


def count_into(env, counters):
    """Keep the gcov counters of one instrumented run in a directory of its own."""
    counters.mkdir(mode=0o700)
    env.update(GCOV_PREFIX=str(counters), GCOV_PREFIX_STRIP='0')


def observe(executable, folder, name, content, saved=None, *, counters=None, optimization=False, ranks=1, launcher=''):
    folder.mkdir(mode=0o700)
    snapshots = {label: f'{label}.snapshot' for label in SNAPSHOTS if optimization or label != 'md'}
    files = ['run.log', *(path.name for filename in snapshots.values() for path in rank_files(Path(filename), ranks))]
    if name in files:
        raise ValueError('Input name would overwrite an observation')
    if saved is None:
        env = single_worker_environment(folder)
        if counters is not None:
            count_into(env, counters)
        for label, filename in snapshots.items():
            env[f'OPENMX_{label.upper()}_SNAPSHOT'] = str(folder / filename)
        launch(executable, folder, name, content, env, 1, ranks, launcher)
    else:
        (folder / name).write_bytes(content)
        previous, recorded = saved
        for filename in files:
            copy_artifact(previous, folder, filename, recorded.get(filename))
    with (folder / 'run.log').open('rb') as log:
        if not any(NORMAL_END in line for line in log):
            raise ValueError(f'No normal termination in {folder.name}')
    for rank, snapshot in enumerate(rank_files(folder / 'input.snapshot', ranks)):
        with snapshot.open('rb') as stream:
            # With several ranks every stream starts with its own rank and the number of ranks.
            if ranks > 1 and next(stream, b'') != f'MPI {rank} {ranks}\n'.encode():
                raise ValueError('Expected the rank at the start of the input observation')
            first = next(stream, b'')
            paths = {}
            count = 0
            for line in stream:
                if line.startswith(b'END '):
                    if count and line == f'END {count}\n'.encode() and not stream.read(1):
                        break
                    raise ValueError('Inconsistent input snapshot length')
                if re.fullmatch(rb'[0-9a-f]{16}\n', line):
                    finite_double(line.decode('ascii'))
                    count += 1
                elif line.startswith((b'S filepath ', b'S DATA.PATH ')):
                    _, key, value = line.rstrip(b'\n').split(b' ', 2)
                    paths[key] = (folder / os.fsdecode(value)).resolve(strict=True)
            else:
                raise ValueError(f'Incomplete input observation in {folder.name}')
        if not re.fullmatch(rb'I atomnum [1-9][0-9]*\n', first):
            raise ValueError('Expected an input with atoms')
        if paths != {b'filepath': folder, b'DATA.PATH': (folder.parent / 'DFT_DATA19').resolve()}:
            raise ValueError('Unexpected data or output directory in input snapshot')
    return saved[1] if saved is not None else {filename: file_sha(folder / filename) for filename in files}


def check_cases(inputs, atol, rtol, steps, workers, cpu_suite=False, optimization=False, ranks=1, launcher=''):
    check_tolerances(atol, rtol)
    if not inputs or workers < 1 or ranks < 1 or (steps is not None and steps < 1):
        raise ValueError('Specify at least one input and positive step, worker and rank counts')
    if cpu_suite and (steps != 1 or optimization or ranks != 1):
        raise ValueError('The CPU suite requires one step and one rank')
    if optimization and ranks != 1:
        raise ValueError('The geometry observer reads one rank')
    ranked([], ranks, launcher)


def verify_cpu_suite(folder):
    """Confirm that the paired calculations actually exercised all five requested profiles."""
    from port2rust_pin import core

    rows = read_results(folder)
    profiles = {'Methane.dat': (2, 0, 5), 'Cdia.dat': (3, 0, 2), 'Methyl.dat': (2, 1, 4),
                'ZERO.dat': (2, 0, 5), 'BJ.dat': (2, 0, 5)}
    if not core.case_coverage(profiles, (row['input'] for row in rows))['complete']:
        raise ValueError('Incomplete CPU suite')
    for row in rows:
        if (row['solver'], row['spin'], row['atoms']) != profiles[row['input']]:
            raise ValueError(f"Unexpected solver, spin or atom count for {row['input']}")
    energy = {row['input']: row['final_UvdW'] for row in rows}
    if any(len(pair) != 2 or not all(map(math.isfinite, pair)) for pair in energy.values()):
        raise ValueError('Expected two finite dispersion energies per input')
    if any(energy['Methane.dat']):
        raise ValueError('Unexpected dispersion contribution in the unmodified methane example')
    for zero, bj in zip(energy['ZERO.dat'], energy['BJ.dat'], strict=True):
        if zero == 0 or bj == 0 or zero == bj:
            raise ValueError('Expected distinct nonzero DFT-D3 contributions for both damping options')


def checked_pair(upstream, rust):
    binaries = [path.resolve(strict=True) for path in (upstream, rust)]
    digests = [file_sha(path) for path in binaries]
    if len(set(digests)) != 2:
        raise ValueError('Use distinct binaries')
    for binary, label, digest in zip(binaries, ('upstream', 'rust'), digests):
        receipt = binary.parent / 'build.json'
        if receipt.exists() and json.loads(receipt.read_bytes()).get('binaries', {}).get(label) != digest:
            raise ValueError(f'{label} differs from the build record')
    data = reference() / 'DFT_DATA19'
    if not all((data / name).is_dir() and any((data / name).iterdir()) for name in ('VPS', 'PAO')):
        raise ValueError('Expected the VPS and PAO directories in the reference database')
    return binaries, digests, data


def recorded_pair(pair, probes=(None, 'variants')):
    """Check a pair with one of these probes against its record, the current sources and the reference database."""
    pair = private_directory(pair)
    build = checked_record(pair, 'build.json', dict(sources=source_digest()))
    if build.get('probe') not in probes:
        raise ValueError(f'Expected a pair that was built for {" or ".join(map(str, probes))}')
    return pair, build, *checked_pair(pair / 'upstream', pair / 'rust')


def data_digests(data):
    return {str(p.relative_to(data)): file_sha(p) for p in sorted(data.rglob('*')) if p.is_file()}


def compare_calculation(row, runs, files, candidate, atol, rtol, steps, *, optimization=False, ranks=1):
    """Check complete, paired observations of every rank in a fixed input profile."""
    first, *others = (path.name for path in rank_files(Path('input.snapshot'), ranks))
    if any(files[name] != candidate[name] for name in (first, *others)):
        raise ValueError('Input snapshots differ')
    row['snapshot_sha256'] = files[first]
    summary = compare(*(dest / 'scf.snapshot' for dest in runs), atol, rtol, expected_threads=1, details=row,
                      ranks=ranks)
    if steps is not None and summary['md_steps'] != steps:
        raise ValueError('Unexpected number of completed MD steps')
    row.update(summary)
    if optimization:
        from md_observer import compare_md
        row.update(compare_md(*(dest / 'md.snapshot' for dest in runs), atol, rtol,
                              steps=row['md_steps'], atoms=row['atoms']))
        if steps is None and not row['md_converged']:
            raise ValueError('Geometry did not converge before the input iteration limit')


def run(output, upstream, rust, inputs, atol, rtol, steps, workers=1, reuse_upstream=None, cpu_suite=False,
        optimization=False, ranks=1, launcher=''):
    """Run trusted inputs that use ../DFT_DATA19 and write into their current directory."""
    from port2rust_pin import PIN

    check_cases(inputs, atol, rtol, steps, workers, cpu_suite, optimization, ranks, launcher)
    if workers > 1:
        require_step()
    workers = min(workers, len(inputs))
    binaries, digests, data = checked_pair(upstream, rust)
    folder = working_directory(output, reuse_upstream)
    report = dict(upstream=digests[0], steps=steps, ranks=ranks, threads=1,
                  optimization=optimization,
                  context=reference_context(single_worker_environment(folder)), sources=source_digest(),
                  data=data_digests(data))
    if reuse_upstream:
        checked_record(reuse_upstream, 'configuration.json', report)
        saved_rows = saved_cases(reuse_upstream)
    report.update(rust=digests[1], atol=atol, rtol=rtol, case_workers=workers,
                  comparator=file_sha(TOOLS / 'compare_scf.py'), port2rust_sha256=PIN,
                  upstream_reused=bool(reuse_upstream), launcher=launcher)
    (folder / 'configuration.json').write_text(json.dumps(report, indent=2) + '\n')

    def compare_case(row, path):
        i = row['case']
        row['input'] = path.name
        case = case_directory(folder, i, data)
        runs = [case / 'upstream', case / 'rust']
        content = path.read_bytes()
        row['input_sha256'] = sha(content)
        saved = None
        if reuse_upstream:
            prior = saved_rows.get(i, {})
            if not prior.get('upstream_files') or any(prior.get(k) != v for k, v in row.items()):
                raise ValueError('Missing or different upstream case')
            saved = private_directory(reuse_upstream / str(i) / 'upstream'), prior['upstream_files']
        # The two programs of a case are independent, so a case takes as long as the slower of them.
        with ThreadPoolExecutor(2) as both:
            original = both.submit(observe, binaries[0], runs[0], path.name, content, saved,
                                   optimization=optimization, ranks=ranks, launcher=launcher)
            if saved is not None:
                original.result()  # Check a saved observation before the Rust program starts.
            port = both.submit(observe, binaries[1], runs[1], path.name, content, optimization=optimization,
                               ranks=ranks, launcher=launcher)
        files = original.result()
        row['upstream_files'] = files
        compare_calculation(row, runs, files, port.result(), atol, rtol, steps, optimization=optimization,
                            ranks=ranks)

    batch_results(folder, enumerate(inputs, 1), compare_case, workers=workers,
                  verify=verify_cpu_suite if cpu_suite else None)


def batch_results(folder, items, action, *, key='case', workers=1, verify=None, start_within=None):
    """Flush each completion immediately. Restore input order before checking the batch.

    An item whose turn comes after `start_within` seconds is recorded as not started.
    """
    from port2rust_pin import core

    begin = perf_counter()

    def observe_item(item):
        identifier, payload = item
        row = {key: identifier}
        try:
            if start_within is not None and perf_counter() - begin > start_within:
                raise ValueError(f'Not started within {start_within} seconds')
            action(row, payload)
        except (OSError, ValueError, subprocess.CalledProcessError) as exc:
            row['error'] = str(exc)
        return row[key], 'error' in row, json.dumps(row) + '\n'

    path = folder / 'results.jsonl'
    count = 0
    ordered = True
    with path.open('x', encoding='utf-8') as results:
        def checkpoint(position, record):
            nonlocal count, ordered
            ordered &= position == count
            results.write(record[2])
            results.flush()
            count += 1

        rows = core.run_cases(items, observe_item, workers=workers, checkpoint=checkpoint)
    if not ordered:
        # Keep the journal intact until the entire replacement can be read.
        replacement = folder / 'ordered.jsonl'
        with replacement.open('x', encoding='utf-8') as stream:
            stream.writelines(line for _, _, line in rows)
        replacement.replace(path)
    failed = [identifier for identifier, error, _ in rows if error]
    summary = dict(count=count, failed=failed, passed=False)
    try:
        if failed or not count:
            raise ValueError(f'Failed {key}s {failed}. See {results.name}')
        if verify is not None:
            verify(folder)
        summary['passed'] = True
    except (OSError, ValueError) as error:
        summary['error'] = str(error)
        raise
    finally:
        (folder / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(f'{count} {key}s matched. See {results.name}')


def cycle(output, cc, fc, libs, parallel, target_dir, reuse_upstream, **cases):
    """Keep a paired build and its comparison batch together in one allocation."""
    require_step()
    check_cases(**cases)
    for path in cases['inputs']:
        if not path.is_file():
            raise ValueError(f'Missing input {path}')
    folder = working_directory(output, reuse_upstream)
    pair = folder / 'pair'
    start = perf_counter()
    finished = None
    passed = False
    try:
        build(pair, cc, fc, libs, parallel=parallel, target_dir=target_dir,
              reuse_upstream=reuse_upstream / 'pair' if reuse_upstream else None)
        finished = perf_counter()
        run(folder / 'batch', pair / 'upstream', pair / 'rust', **cases,
            reuse_upstream=reuse_upstream / 'batch' if reuse_upstream else None)
        passed = True
    finally:
        end = perf_counter()
        times = dict(build_seconds=(end if finished is None else finished) - start,
                     batch_seconds=None if finished is None else end - finished,
                     total_seconds=end - start, passed=passed)
        (folder / 'timing.json').write_text(json.dumps(times, indent=2) + '\n')


def main(argv=None):
    require_assertions()
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(required=True)
    import input_cases
    inputs = commands.add_parser('mechanics', help='prepare stress and geometry optimization inputs')
    inputs.add_argument('output', type=Path)
    inputs.set_defaults(action=input_cases.mechanics)
    pairs = commands.add_parser('restarts', help='prepare first calculations and inputs that continue from them')
    pairs.add_argument('output', type=Path)
    pairs.set_defaults(action=input_cases.restarts)
    shortened = commands.add_parser('examples', help='prepare reduced copies of the example inputs of the CPU release')
    shortened.add_argument('output', type=Path)
    shortened.add_argument('--atoms', type=int, required=True, help='largest number of atoms')
    shortened.set_defaults(action=input_cases.examples)
    changed = commands.add_parser('settings', help='prepare copies of inputs that each change one keyword or block')
    changed.add_argument('output', type=Path)
    changed.add_argument('inputs', nargs='+', type=Path)
    changed.add_argument('--groups', nargs='+', default=(), help='only keywords that start with one of these words')
    changed.set_defaults(action=input_cases.settings)
    called = commands.add_parser('modes', help='prepare a case for each mode of the command line that runs examples')
    called.add_argument('output', type=Path)
    called.add_argument('inputs', nargs='+', type=Path, help='examples with the names that the command `examples` gives')
    called.set_defaults(action=input_cases.modes)
    from trap_probes import trap_probes
    trap = commands.add_parser('trap-probes', help='compare the two transport converters with the CPU scripts')
    trap.add_argument('output', type=Path)
    trap.add_argument('--workers', type=int, default=1, help='independent conversions to run at once in an allocation')
    trap.set_defaults(action=trap_probes)
    from gcov_report import coverage, remaining
    measured = commands.add_parser('coverage', help='measure C execution for previously compared batches')
    measured.set_defaults(action=coverage)
    measured.add_argument('output', type=Path)
    measured.add_argument('pair', type=Path)
    measured.add_argument('batches', nargs='+', type=Path)
    launcher_help = 'command that starts several ranks; their number and the program are appended'
    measured.add_argument('--launcher', default='', help=launcher_help)
    open_lines = commands.add_parser('remaining', help='rank the unrecorded units by the lines that no batch reached')
    open_lines.set_defaults(action=remaining)
    open_lines.add_argument('records', nargs='+', type=Path, help='coverage.json of each batch')
    open_lines.add_argument('--units', nargs='+', default=(), help='print the unreached lines of these upstream files')
    commands.add_parser('check', help='run the focused Cargo checks').set_defaults(action=checks)
    commands.add_parser('check-tools', help='validate the porting tools and source inventory').set_defaults(
        action=tool_checks)
    complex_probe = commands.add_parser('complex', help='compare C99 complex expressions and their Rust helpers')
    complex_probe.set_defaults(action=complex_check)
    complex_probe.add_argument('output', type=Path)
    reader = commands.add_parser('inputtools', help='compare the shared input reader to both C originals')
    reader.set_defaults(action=inputtools)
    reader.add_argument('output', type=Path)
    reader.add_argument('--cc', default='gcc')
    reader.add_argument('--kspin', action='store_true', help='also test both kSpin library configurations')
    reader.add_argument('--program', action='store_true', help='also test the program library and its file wrappers')
    local = commands.add_parser('elpa-local', help='compare ELPA bindings, index mapping and local Householder kernels')
    local.set_defaults(action=elpa_local)
    local.add_argument('output', type=Path)
    units = commands.add_parser('source-local', help='compare common functions and DFT-D3 initialization')
    units.set_defaults(action=source_local)
    units.add_argument('output', type=Path)
    units.add_argument('units', nargs='+', choices=('common', 'd3'))
    from team_probes import DEFAULT_NAMES, NAMES
    team = commands.add_parser('teams', help='compare the selected OpenMP routines after a real input prefix')
    team.set_defaults(action=teams)
    team.add_argument('output', type=Path)
    team.add_argument('inputs', nargs='+', type=Path)
    team.add_argument('--names', nargs='+', choices=NAMES, default=DEFAULT_NAMES)
    team.add_argument('--threads', nargs='+', type=int, choices=(1, 2, 4), default=(1, 2, 4))
    import variant_probes
    variants = commands.add_parser('variants', help='prepare copies of inputs that each select a unit that OpenMX never runs')
    variants.set_defaults(action=variant_probes.variants)
    variants.add_argument('output', type=Path)
    variants.add_argument('inputs', nargs='+', type=Path)
    variants.add_argument('--names', nargs='+', default=variant_probes.CHOICES, metavar='UNIT[:NAME,...]',
                          help='a unit, with its parts or its uncalled functions behind a colon; without the option '
                               + ', '.join(variant_probes.CHOICES))
    import unit_cases
    functions = commands.add_parser('unit-cases', help='compare the function-level cases of the unit driver')
    functions.set_defaults(action=unit_cases.unit_cases)
    functions.add_argument('output', type=Path)
    import program_cases
    programs = commands.add_parser('programs', help='compare the stand-alone programs on prepared input files')
    programs.set_defaults(action=program_cases.programs)
    programs.add_argument('output', type=Path)
    programs.add_argument('--names', nargs='+', choices=program_cases.PROGRAMS)
    import file_cases
    whole = commands.add_parser('files', help='compare every file that both programs of a pair write for whole inputs')
    whole.set_defaults(action=file_cases.files)
    whole.add_argument('output', type=Path)
    whole.add_argument('pair', type=Path)
    whole.add_argument('inputs', nargs='+', type=Path)
    whole.add_argument('--after', nargs='+', type=Path, default=(), metavar='BATCH',
                       help='earlier outputs of this command with the restart or lead files that every input reads')
    whole.add_argument('--stops', action='store_true', help='also compare inputs that OpenMX itself refuses or stops at')
    whole.add_argument('--discard', action='store_true', help='keep only the digests of the files of a matched case')
    whole.add_argument('--memory', type=int, choices=range(256), default=0, metavar='BYTE',
                       help='value of every byte of new memory in both programs')
    whole.add_argument('--start-within', type=float, metavar='SECONDS',
                       help='record the inputs whose turn comes later as not started, to end within an allocation')
    unopened = commands.add_parser('blocked', help='prepare copies of compared inputs that each cannot open one file')
    unopened.set_defaults(action=file_cases.blocked)
    unopened.add_argument('output', type=Path)
    unopened.add_argument('batch', type=Path, help='earlier output of `files` that names the files of each run')
    unopened.add_argument('--names', nargs='+', default=(), metavar='INPUT', help='only these inputs of the batch')
    for command in (functions, programs, whole):
        command.add_argument('--coverage', action='store_true',
                             help='also run the original compiled for gcov and count the lines of each case')
    import header_cases
    declarations = commands.add_parser('headers', help='compare the Rust declarations with the original headers')
    declarations.set_defaults(action=header_cases.headers)
    declarations.add_argument('output', type=Path)
    compile_pair = commands.add_parser('build', help='build an observed pair outside the source trees')
    compile_pair.set_defaults(action=build)
    compile_pair.add_argument('--coverage', action='store_true', help='also compile the original for gcov')
    compile_pair.add_argument('--variants', dest='probe', action='store_const', const='variants',
                              help='let an input select the alternative source units and the functions that nothing calls')
    batch = commands.add_parser('run', help='compare a batch of single-rank, single-thread cases')
    batch.set_defaults(action=run)
    combined = commands.add_parser('cycle', help='build and compare a batch in one allocation')
    combined.set_defaults(action=cycle)
    for command in (compile_pair, batch, combined):
        command.add_argument('output', type=Path)
        command.add_argument('--reuse-upstream', type=Path,
                             help='reuse checked OpenMX artifacts from an earlier output of this command')
    for command in (compile_pair, combined, local, units, team, functions, programs):
        command.add_argument('--target-dir', type=Path, help='existing private Cargo target for development builds')
    for command in (compile_pair, combined, local, units, team, functions, programs, declarations):
        command.add_argument('--cc', required=True)
    for command in (measured, team, functions, programs, whole, declarations):
        command.add_argument('--workers', type=int, default=1)
    for command in (compile_pair, combined, local, team, functions):
        command.add_argument('--fc', required=True)
    for command in (compile_pair, combined, units, team, functions, programs):
        command.add_argument('--libs', required=True)
    for command in (compile_pair, combined):
        command.add_argument('--parallel', action='store_true', help='build OpenMX and Rust concurrently in an allocation')
    for command in (batch, combined, whole):
        command.add_argument('--ranks', type=int, default=1, help='MPI ranks of each program')
        command.add_argument('--launcher', default='', help=launcher_help)
    batch.add_argument('--upstream', type=Path, required=True)
    batch.add_argument('--rust', type=Path, required=True)
    for command in (batch, combined):
        stop = command.add_mutually_exclusive_group(required=True)
        stop.add_argument('--steps', type=int, help='expected MD steps for each input')
        stop.add_argument('--original-steps', action='store_const', dest='steps', const=None,
                          help='compare every MD step that OpenMX completes for the unchanged input')
        stop.add_argument('--until-converged', action='store_true', default=argparse.SUPPRESS,
                          help='the same with --optimization, which requires convergence for MD.Type Opt')
        command.add_argument('--optimization', action='store_true', default=argparse.SUPPRESS,
                             help='also check every MD_pac update for a fresh MD.Type Opt run')
        command.add_argument('--workers', type=int, default=1,
                             help='independent cases to run at once in an allocation; each runs both programs together')
        command.add_argument('inputs', nargs='*', type=Path)
        command.add_argument('--cpu-suite', type=Path, metavar='INPUT_DIR',
                             help='prepare and check the five single-step CPU cases instead of explicit inputs')
        tolerance_options(command)
    options = vars(parser.parse_args(argv))
    try:
        action = options.pop('action')
        if options.pop('until_converged', False):
            options['optimization'] = True
        suite = options.pop('cpu_suite', None)
        if suite is not None:
            if options['inputs'] or options['steps'] != 1:
                raise ValueError('The CPU suite requires --steps 1 and no explicit inputs')
            options['inputs'] = input_cases.cpu_cases(suite)
            options['cpu_suite'] = True
        action(**options)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.error(str(error))


if __name__ == '__main__':
    main()
