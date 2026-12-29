"""Build and compare independent OpenMX and Rust executables with the same observers."""
from concurrent.futures import ThreadPoolExecutor
import argparse
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys

TOOLS = Path(__file__).resolve().parent
sys.path[:0] = [str(TOOLS), str(TOOLS / 'source_graph')]
from command_archive import file_sha, require_assertions, sha
from compare_scf import check_tolerances, compare, finite_double, tolerance_options
from site_environment import (PACKAGE, cargo, fresh_directory, input_index, reference, require_step, setting,
                              single_worker_environment, upstream_bytes, verify_sources)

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
    target = folder / 'target'
    for directory, name, features in packages:
        cargo('rustc', '--manifest-path', PACKAGE / 'runtime' / directory / 'Cargo.toml', '--target-dir', target,
              '--lib', '--crate-type', 'staticlib', *features, env=env)
        candidates.append(target / 'debug' / f'lib{name}.a')
    results = {}
    for source in candidates:
        work = folder / source.stem
        work.mkdir(mode=0o700)
        observation = run_probe(compiler, [driver, source], work, env)
        data = observation.read_bytes()
        # Count driver records only. Both implementations also print diagnostic messages.
        counts = [sum(row.startswith(prefix) for row in data.splitlines())
                  for prefix in (b'I input_', b'S input_', b'F input_')]
        if (not data.startswith(b'CASE input_open 1\n') or counts != [46, 6, 13]
                or not data.endswith(b'I input_open_nested 13 0\nEND Port_inputtools\n')):
            raise ValueError(f'Incomplete input reader run for {source.name}')
        results[source.name] = file_sha(observation)
    print(json.dumps(results, sort_keys=True))
    if len(set(results.values())) != 1:
        raise ValueError('Input reader observations differ')


def compile_observers(cc, source, folder, env):
    link = []
    for label, symbol in OBSERVERS.items():
        obj = folder / f'{label}.o'
        execute([*shlex.split(cc), '-fcommon', '-fPIC', '-I.', '-Ielpa-2018.05.001', '-c',
                 PACKAGE / 'tests' / f'methane_{label}_observer.c', '-o', obj], env=env, cwd=source)
        # Cargo places the observers after the Rust archive. Pull in the real
        # function even when its only reference comes from a later wrapper.
        link.extend([str(obj), f'-Wl,--wrap={symbol}', f'-Wl,--undefined={symbol}'])
    return link


def build(output, cc, fc, libs):
    """Use the original make target unchanged, with the observer objects appended to LIB."""
    original = reference()
    verify_sources(original)
    folder = fresh_directory(output)
    source = folder / 'source'
    shutil.copytree(original / 'source', source)
    env = single_worker_environment(folder)
    link = compile_observers(cc, source, folder, env)
    # -B also relinks when the distribution includes a previously built executable.
    execute(['make', '-f', 'makefile', '-B', 'openmx', f'CC={cc} -I./elpa-2018.05.001',
             f'FC={fc} -I./elpa-2018.05.001', 'LIB=' + shlex.join(link) + ' ' + libs],
            cwd=source, env=env)
    (source / 'openmx').rename(folder / 'upstream')
    target = folder / 'target'
    env.update(CARGO_PROFILE_RELEASE_LTO='off', CARGO_PROFILE_RELEASE_CODEGEN_UNITS='256')
    cargo('rustc', '--release', '--target-dir', target, '--features', 'source-program',
          '--bin', 'openmx', '--', *[f'-Clink-arg={arg}' for arg in link], env=env)
    shutil.copy2(target / 'release' / 'openmx', folder / 'rust')
    settings = ('MPICC', 'OPENMX_SOURCE_LIB_DIRS', 'OPENMX_SOURCE_NUMERICAL_LIBS', 'RUSTFLAGS',
                'CARGO_PROFILE_RELEASE_LTO', 'CARGO_PROFILE_RELEASE_CODEGEN_UNITS', 'CARGO_PROFILE_RELEASE_OPT_LEVEL')
    receipt = dict(cc=cc, fc=fc, libs=libs, rust_settings={key: env.get(key) for key in settings},
                   observer_objects={key: file_sha(folder / f'{key}.o') for key in OBSERVERS},
                   binaries={name: file_sha(folder / name) for name in ('upstream', 'rust')})
    (folder / 'build.json').write_text(json.dumps(receipt, indent=2) + '\n')


def observe(executable, folder, name, content):
    folder.mkdir(mode=0o700)
    (folder / name).write_bytes(content)
    env = single_worker_environment(folder)
    env.pop('OPENMX_INPUT_STOP', None)
    for label in OBSERVERS:
        env[f'OPENMX_{label.upper()}_SNAPSHOT'] = str(folder / f'{label}.snapshot')
    with (folder / 'run.log').open('xb') as log:
        execute([executable, name, '-nt', '1'], cwd=folder, env=env, stdout=log, stderr=subprocess.STDOUT)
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
    return file_sha(snapshot)


def run(output, upstream, rust, inputs, atol, rtol, steps, workers=1):
    """Run trusted inputs that use ../DFT_DATA19 and write into their current directory."""
    check_tolerances(atol, rtol)
    if not inputs or workers < 1:
        raise ValueError('Specify at least one input and a positive worker count')
    if workers > 1:
        require_step()
    workers = min(workers, len(inputs))
    binaries = [path.resolve(strict=True) for path in (upstream, rust)]
    digests = [file_sha(path) for path in binaries]
    if len(set(digests)) != 2 or steps < 1:
        raise ValueError('Use distinct binaries and a positive expected MD step count')
    for binary, label, digest in zip(binaries, ('upstream', 'rust'), digests):
        receipt = binary.parent / 'build.json'
        if receipt.exists() and json.loads(receipt.read_bytes()).get('binaries', {}).get(label) != digest:
            raise ValueError(f'{label} differs from the build record')
    data = reference() / 'DFT_DATA19'
    if not all((data / name).is_dir() and any((data / name).iterdir()) for name in ('VPS', 'PAO')):
        raise ValueError('Expected the VPS and PAO directories in the reference database')
    folder = fresh_directory(output)
    report = dict(upstream=digests[0], rust=digests[1], atol=atol, rtol=rtol, steps=steps,
                  ranks=1, threads=1, case_workers=workers, comparator=file_sha(TOOLS / 'compare_scf.py'),
                  data={str(p.relative_to(data)): file_sha(p) for p in sorted(data.rglob('*')) if p.is_file()})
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
            observed = [observe(binary, dest, path.name, content)
                        for binary, dest in zip(binaries, runs)]
            if observed[0] != observed[1]:
                raise ValueError('Input snapshots differ')
            row['snapshot_sha256'] = observed[0]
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


def main():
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
    compile_pair = commands.add_parser('build', help='build an observed pair outside the source trees')
    compile_pair.set_defaults(action=build)
    compile_pair.add_argument('output', type=Path)
    for option in ('cc', 'fc', 'libs'):
        compile_pair.add_argument('--' + option, required=True)
    batch = commands.add_parser('run', help='compare a batch of single-rank, single-thread cases')
    batch.set_defaults(action=run)
    batch.add_argument('output', type=Path)
    batch.add_argument('--upstream', type=Path, required=True)
    batch.add_argument('--rust', type=Path, required=True)
    batch.add_argument('--steps', type=int, required=True, help='expected MD steps for each input')
    batch.add_argument('--workers', type=int, default=1, help='independent cases to run at once in an allocation')
    batch.add_argument('inputs', nargs='+', type=Path)
    tolerance_options(batch)
    options = vars(parser.parse_args())
    try:
        options.pop('action')(**options)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.error(str(error))


if __name__ == '__main__':
    main()
