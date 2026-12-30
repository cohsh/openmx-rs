"""Build and compare independent OpenMX and Rust executables with the same observers."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
import argparse
import fcntl
import json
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
from compare_scf import check_tolerances, compare, finite_double, tolerance_options
from site_environment import (PACKAGE, cargo, fresh_directory, input_index, private_directory, reference,
                              require_step, setting, single_worker_environment, source_digest, upstream_bytes,
                              verify_sources)

OBSERVERS = {'input': 'readfile', 'scf': 'outputfile1'}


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


def cargo_product(folder, target, env, name, *options, link=None):
    """Use only the file reported by this Cargo invocation, including with a custom build target."""
    log = 'cargo.jsonl' if link is not None else f'{name}.jsonl'
    flags = [] if link is None else ['--', *(f'-Clink-arg={arg}' for arg in link)]
    paths = []
    with (folder / log).open('x+b') as messages:
        cargo('rustc', '--target-dir', target, *options, '--message-format=json-render-diagnostics',
              *flags, env=env, stdout=messages)
        messages.seek(0)
        for record in map(json.loads, messages):
            if record.get('reason') != 'compiler-artifact' or record['target']['name'] != name:
                continue
            if link is None:
                paths.extend(Path(p) for p in record['filenames'] if Path(p).name == f'lib{name}.a')
            elif record.get('fresh') is False and record.get('executable'):
                paths.append(Path(record['executable']))
    if len(paths) != 1:
        kind = 'static library' if link is None else 'newly linked executable'
        raise ValueError(f'Expected one {kind} for {name} from Cargo')
    return artifact(target, paths[0].relative_to(target))


def probe_library(folder, target, env, directory, name, features):
    return cargo_product(folder, target, env, name, '--manifest-path', PACKAGE / 'runtime' / directory / 'Cargo.toml',
                         '--lib', '--crate-type', 'staticlib', *features)


def run_probe(compiler, inputs, folder, env):
    """Link a C driver against the selected objects and keep its diagnostics even on failure."""
    probe = folder / 'probe'
    execute([*compiler, *inputs, '-Wl,--gc-sections', '-lm', '-ldl', '-lpthread', '-o', probe],
            env=env, cwd=folder)
    observation = folder / 'observations.txt'
    try:
        with observation.open('xb') as log:
            execute([probe], env=env, cwd=folder, stdout=log, stderr=subprocess.STDOUT)
    except subprocess.CalledProcessError:
        print(f'See {observation} for probe diagnostics', file=sys.stderr)
        raise
    return observation


def compare_probes(label, compiler, driver, candidates, folder, env, complete):
    """Run the same observer with each implementation and require complete, identical streams."""
    results = {}
    for name, objects in candidates.items():
        work = folder / Path(name).stem
        work.mkdir(mode=0o700)
        observation = run_probe(compiler, [driver, *objects], work, env)
        if not complete(observation.read_bytes()):
            raise ValueError(f'Incomplete {label} run for {name}')
        results[name] = file_sha(observation)
    print(json.dumps(results, sort_keys=True))
    if len(results) < 2 or len(set(results.values())) != 1:
        raise ValueError(f'{label} observations differ')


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
    observation = run_probe(compiler, [driver, *objects, library], folder, env)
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


def elpa_complete(data):
    """Check the ELPA observer's grid, kernel selections and array extents independently of the values."""
    from port2rust_pin import core

    maps = {(block, rows, cols, i, j) for block in (1, 2, 3, 16) for rows in (1, 2, 3) for cols in (1, 2)
            for i in range(rows + 1) for j in range(cols)}
    kernels = {(parts, vectors, nb, nq) for parts, vectors in ((1, 2), (2, 1), (2, 2), (2, 3))
               for nb in (2, 3, 5, 8) for nq in ((12, 8, 4) if vectors == 3 else range(25))}
    lines = iter(data.splitlines())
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
        header, *values = next(lines, b'').split(b' ')
        if (header != f'q[{size}]'.encode() or len(values) != size
                or not all(re.fullmatch(rb'-?0x[0-9a-f]+(?:\.[0-9a-f]+)?p[+-]\d+', x) for x in values)):
            return False
    return False


def elpa_local(output, cc, fc, target_dir=None):
    """Compare the bundled ELPA index mapping and local Householder kernels in one pair of links."""
    require_step()
    original = reference()
    verify_sources(original)
    folder = fresh_directory(output)
    env = single_worker_environment(folder)
    env.pop('PORT_ELPA_COUNT', None)
    source = original / 'source'
    elpa = source / 'elpa-2018.05.001'
    compiler = shlex.split(cc)
    driver = folder / 'driver.o'
    execute([*compiler, '-fcommon', '-ffunction-sections', '-fdata-sections', '-DPORT_ELPA_LOCAL',
             f'-I{source}', f'-I{elpa}', '-c', PACKAGE / 'tests/Port_elpa_units.c', '-o', driver], cwd=folder, env=env)
    units = ('mod_precision', 'elpa_utilities', 'real', 'complex')
    execute([*shlex.split(fc), f'-I{elpa}', '-c', *(elpa / f'{unit}.F90' for unit in units)], cwd=folder, env=env)
    with cargo_target(folder, target_dir, None) as target:
        library = probe_library(folder, target, env, 'source', 'openmx_source', ('--features', 'port-test-probes'))
        objects = [folder / f'{unit}.o' for unit in units]
        compare_probes('ELPA', compiler, driver, {'upstream': [*objects, '-lgfortran'], 'rust': [library, '-lgfortran']},
                       folder, env, elpa_complete)


def compile_observers(cc, source, folder, env):
    link = []
    for label, symbol in OBSERVERS.items():
        obj = folder / f'{label}.o'
        execute([*shlex.split(cc), '-fcommon', '-fPIC', f'-I{source}', f'-I{source}/elpa-2018.05.001', '-c',
                 PACKAGE / 'tests' / f'methane_{label}_observer.c', '-o', obj], env=env, cwd=folder)
        # Cargo places the observers after the Rust archive. Pull in the real
        # function even when its only reference comes from a later wrapper.
        link.extend([str(obj), f'-Wl,--wrap={symbol}', f'-Wl,--undefined={symbol}'])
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


def build(output, cc, fc, libs, reuse_upstream=None, parallel=False, target_dir=None):
    """Use the original make target unchanged, with the observer objects appended to LIB."""
    if parallel:
        require_step()
    original = reference()
    verify_sources(original)
    folder = working_directory(output, reuse_upstream)
    source = original / 'source'
    if not reuse_upstream:
        source = shutil.copytree(source, folder / 'source')
    env = single_worker_environment(folder)
    link = compile_observers(cc, source, folder, env)
    receipt = dict(cc=cc, fc=fc, libs=libs, context=reference_context(env), sources=source_digest(),
                   observer_objects={key: file_sha(folder / f'{key}.o') for key in OBSERVERS})
    if reuse_upstream:
        previous = checked_record(reuse_upstream, 'build.json', receipt)
        copy_artifact(reuse_upstream, folder, 'upstream', previous.get('binaries', {}).get('upstream'))

    def compile_upstream():
        # -B also relinks when the distribution includes a previously built executable.
        execute(['make', '-f', 'makefile', '-B', 'openmx', f'CC={cc} -I./elpa-2018.05.001',
                 f'FC={fc} -I./elpa-2018.05.001', 'LIB=' + shlex.join(link) + ' ' + libs],
                cwd=source, env=env)
        (source / 'openmx').rename(folder / 'upstream')

    rust_env = dict(env, CARGO_PROFILE_RELEASE_LTO='off', CARGO_PROFILE_RELEASE_CODEGEN_UNITS='256')

    def compile_rust():
        # Reuse Cargo dependencies, but require a new link with this pair's observer objects.
        binary = cargo_product(folder, target, rust_env, 'openmx', '--release', '--features', 'source-program',
                               '--bin', 'openmx', link=link)
        shutil.copy2(binary, folder / 'rust')

    concurrent = parallel and reuse_upstream is None
    with cargo_target(folder, target_dir, reuse_upstream) as target:
        if concurrent:
            with ThreadPoolExecutor(2) as pool:
                original_build = pool.submit(compile_upstream)
                compile_rust()
                original_build.result()
        else:
            if not reuse_upstream:
                compile_upstream()
            compile_rust()
    settings = ('MPICC', 'OPENMX_SOURCE_LIB_DIRS', 'OPENMX_SOURCE_NUMERICAL_LIBS', 'RUSTFLAGS',
                'CARGO_PROFILE_RELEASE_LTO', 'CARGO_PROFILE_RELEASE_CODEGEN_UNITS', 'CARGO_PROFILE_RELEASE_OPT_LEVEL',
                'CARGO_INCREMENTAL')
    receipt.update(upstream_reused=bool(reuse_upstream), parallel=concurrent, external_target=bool(target_dir),
                   rust_settings={key: rust_env.get(key) for key in settings},
                   binaries={name: file_sha(folder / name) for name in ('upstream', 'rust')})
    (folder / 'build.json').write_text(json.dumps(receipt, indent=2) + '\n')


def observe(executable, folder, name, content, saved=None):
    folder.mkdir(mode=0o700)
    snapshots = {label: f'{label}.snapshot' for label in OBSERVERS}
    files = ['run.log', *snapshots.values()]
    if name in files:
        raise ValueError('Input name would overwrite an observation')
    (folder / name).write_bytes(content)
    if saved is None:
        env = single_worker_environment(folder)
        env.pop('OPENMX_INPUT_STOP', None)
        for label, filename in snapshots.items():
            env[f'OPENMX_{label.upper()}_SNAPSHOT'] = str(folder / filename)
        with (folder / 'run.log').open('xb') as log:
            execute([executable, name, '-nt', '1'], cwd=folder, env=env, stdout=log, stderr=subprocess.STDOUT)
    else:
        previous, recorded = saved
        for filename in files:
            copy_artifact(previous, folder, filename, recorded.get(filename))
    with (folder / 'run.log').open('rb') as log:
        if not any(b'The calculation was normally finished.' in line for line in log):
            raise ValueError(f'No normal termination in {folder.name}')
    snapshot = folder / 'input.snapshot'
    with snapshot.open('rb') as stream:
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
        raise ValueError('Expected single-rank input with atoms')
    if paths != {b'filepath': folder, b'DATA.PATH': (folder.parent / 'DFT_DATA19').resolve()}:
        raise ValueError('Unexpected data or output directory in input snapshot')
    return saved[1] if saved is not None else {filename: file_sha(folder / filename) for filename in files}


def check_cases(inputs, atol, rtol, steps, workers):
    check_tolerances(atol, rtol)
    if not inputs or min(steps, workers) < 1:
        raise ValueError('Specify at least one input and positive step and worker counts')


def run(output, upstream, rust, inputs, atol, rtol, steps, workers=1, reuse_upstream=None):
    """Run trusted inputs that use ../DFT_DATA19 and write into their current directory."""
    from port2rust_pin import PIN

    check_cases(inputs, atol, rtol, steps, workers)
    if workers > 1:
        require_step()
    workers = min(workers, len(inputs))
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
    folder = working_directory(output, reuse_upstream)
    report = dict(upstream=digests[0], steps=steps, ranks=1, threads=1,
                  context=reference_context(single_worker_environment(folder)), sources=source_digest(),
                  data={str(p.relative_to(data)): file_sha(p) for p in sorted(data.rglob('*')) if p.is_file()})
    if reuse_upstream:
        checked_record(reuse_upstream, 'configuration.json', report)
        saved_rows = [json.loads(line) for line in artifact(reuse_upstream, 'results.jsonl').read_bytes().splitlines()]
    report.update(rust=digests[1], atol=atol, rtol=rtol, case_workers=workers,
                  comparator=file_sha(TOOLS / 'compare_scf.py'), port2rust_sha256=PIN,
                  upstream_reused=bool(reuse_upstream))
    (folder / 'configuration.json').write_text(json.dumps(report, indent=2) + '\n')

    def compare_case(item):
        i, path = item
        row = dict(case=i, input=path.name)
        try:
            case = folder / str(i)
            case.mkdir(mode=0o700)
            (case / 'DFT_DATA19').symlink_to(data, target_is_directory=True)
            runs = [case / 'upstream', case / 'rust']
            content = path.read_bytes()
            row['input_sha256'] = sha(content)
            saved = None
            if reuse_upstream:
                prior = saved_rows[i - 1] if i <= len(saved_rows) else {}
                if not prior.get('upstream_files') or any(prior.get(k) != v for k, v in row.items()):
                    raise ValueError('Missing or different upstream case')
                saved = private_directory(reuse_upstream / str(i) / 'upstream'), prior['upstream_files']
            files = observe(binaries[0], runs[0], path.name, content, saved)
            row['upstream_files'] = files
            candidate = observe(binaries[1], runs[1], path.name, content)
            if files['input.snapshot'] != candidate['input.snapshot']:
                raise ValueError('Input snapshots differ')
            row['snapshot_sha256'] = files['input.snapshot']
            summary = compare(*(dest / 'scf.snapshot' for dest in runs), atol, rtol, expected_threads=1)
            if summary['md_steps'] != steps:
                raise ValueError('Unexpected number of completed MD steps')
            row.update(summary)
        except (OSError, ValueError, subprocess.CalledProcessError) as exc:
            row['error'] = str(exc)
        return row

    failed = []
    with (folder / 'results.jsonl').open('x', encoding='utf-8') as results, ThreadPoolExecutor(workers) as pool:
        for row in pool.map(compare_case, enumerate(inputs, 1)):
            if 'error' in row:
                failed.append(row['case'])
            print(json.dumps(row), file=results, flush=True)
    if failed:
        raise ValueError(f'Failed cases {failed}. See {results.name}')
    print(f'{len(inputs)} cases matched. See {results.name}')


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
    local = commands.add_parser('elpa-local', help='compare ELPA index mapping and local Householder kernels')
    local.set_defaults(action=elpa_local)
    local.add_argument('output', type=Path)
    compile_pair = commands.add_parser('build', help='build an observed pair outside the source trees')
    compile_pair.set_defaults(action=build)
    batch = commands.add_parser('run', help='compare a batch of single-rank, single-thread cases')
    batch.set_defaults(action=run)
    combined = commands.add_parser('cycle', help='build and compare a batch in one allocation')
    combined.set_defaults(action=cycle)
    for command in (compile_pair, batch, combined):
        command.add_argument('output', type=Path)
        command.add_argument('--reuse-upstream', type=Path,
                             help='reuse checked OpenMX artifacts from an earlier output of this command')
    for command in (compile_pair, combined, local):
        command.add_argument('--target-dir', type=Path, help='existing private Cargo target for development builds')
        for option in ('cc', 'fc'):
            command.add_argument('--' + option, required=True)
    for command in (compile_pair, combined):
        command.add_argument('--parallel', action='store_true', help='build OpenMX and Rust concurrently in an allocation')
        command.add_argument('--libs', required=True)
    batch.add_argument('--upstream', type=Path, required=True)
    batch.add_argument('--rust', type=Path, required=True)
    for command in (batch, combined):
        command.add_argument('--steps', type=int, required=True, help='expected MD steps for each input')
        command.add_argument('--workers', type=int, default=1, help='independent cases to run at once in an allocation')
        command.add_argument('inputs', nargs='+', type=Path)
        tolerance_options(command)
    options = vars(parser.parse_args(argv))
    try:
        options.pop('action')(**options)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.error(str(error))


if __name__ == '__main__':
    main()
