"""Compare stand-alone OpenMX programs with their Rust counterparts on the same files, arguments and answers."""
from concurrent.futures import ThreadPoolExecutor
from importlib import import_module
import json
import re
import shlex
import shutil
import subprocess
from typing import NamedTuple

import gcov_report
import regression
import unit_cases


class Case(NamedTuple):
    program: str
    label: str
    files: dict[str, bytes]         # input files, written before the start
    arguments: tuple[str, ...] = ()
    answers: bytes = b''            # standard input
    status: int = 0                 # exit status of the original
    products: tuple[str, ...] = ()  # every file that the original writes
    entry: bool = False             # run the test entry in place of the main function


class Program(NamedTuple):
    feature: str
    units: tuple[str, ...]          # the original objects of the executable
    cases: str = ''                 # module with the cases of a program that reads input
    entry: str = ''                 # test entry with __wrap_main for functions that main does not reach
    times: bytes = rb'(?!)'         # printed times, each in the first group
    private: tuple[str, ...] = ()   # functions of the first unit that nothing calls, each with a case of the entry


# The rows of the band solvers end with two times, and the program with the elapsed time.
JX_TIMES = (rb'(?m)^(?: Elapsed time = |(?: *-?\d+){2,5}(?: +-?\d+\.\d{12}){2} )'
            rb'( *-?\d{1,3}\.\d{5,6}(?: +-?\d{1,3}\.\d{5})?)(?: \(s\))?$')
PROGRAMS = {
    'DosMain': Program('source-dos', ('DosMain', 'Inputtools', 'malloc_multidimarray', 'Tetrahedron_Blochl'),
                       'dos_cases', 'Port_DosMain'),
    'cohp': Program('source-dos', ('cohp', 'Inputtools', 'Tetrahedron_Blochl'), 'dos_cases'),
    'OpticalConductivityMain': Program(
        'source-dos', ('OpticalConductivityMain', 'Inputtools', 'malloc_multidimarray'), 'dos_cases'),
    'jx': Program('source-jx', ('Inputtools', 'read_scfout', 'jx_quicksort', 'jx_LNO', 'jx_config', 'jx_tools',
                                'jx_cluster', 'jx_band_psum', 'jx_band_indiv', 'jx'), 'jx_cases', 'Port_jx', JX_TIMES),
    'chi_symmetry': Program('source-standalone-tools', ('chi_symmetry',)),
    **{name: Program('source-standalone-tools,openmx-standalone-tools/port-test-probes', (name,),
                     entry='Port_standalone_tools_helpers', private=('rnd',)) for name in ('find_Emin', 'find_Emin2')},
}


def private_names(name):
    """The names of private functions in the test configuration of the Rust programs."""
    unit = PROGRAMS[name].units[0]
    return {function: f'port_test_{unit}_{function}' for function in PROGRAMS[name].private}


def cases(names):
    """A program without input runs once, and its entry once per private function. The others have a module of cases."""
    for module in dict.fromkeys(PROGRAMS[name].cases for name in names):
        if module:
            yield from (case for case in import_module(module).cases() if case.program in names)
        else:
            for name in names:
                if not PROGRAMS[name].cases:
                    yield Case(name, 'default', {})
                    yield from (Case(name, function, {}, (function,), entry=True) for function in PROGRAMS[name].private)


def check_cases(requests, names):
    labels = [(case.program, case.label) for case in requests]
    if len(set(labels)) != len(labels) or {case.program for case in requests} != set(names):
        raise ValueError('Expected cases with distinct labels for every selected program')
    for case in requests:
        if case.entry and not PROGRAMS[case.program].entry:
            raise ValueError(f'{case.program} has no test entry')
        if set(case.files) & set(case.products) or not (case.products or case.status or case.answers or case.entry
                                                        or not PROGRAMS[case.program].cases):
            raise ValueError(f'Name what the original writes for {case.program} {case.label}')


def entry_flags(driver, objects):
    """Link the test entry in place of main. Name each function that it calls, so that a library provides them all."""
    called = subprocess.check_output(['nm', '-u', '-P', driver], text=True)
    provided = subprocess.check_output(['nm', '--defined-only', '-P', *objects], text=True)
    names = {line.split()[0] for line in called.splitlines()} & {
        line.split()[0] for line in provided.splitlines() if line.strip() and not line.endswith(':')}
    return [str(driver), '-Wl,--wrap=main', *(f'-Wl,--undefined={name}' for name in sorted(names))]


def compile_drivers(names, compiler, source, folder, env):
    drivers = {}
    for name in names:
        entry = PROGRAMS[name].entry
        if not entry:
            continue
        drivers[name] = folder / f'{name}-entry.o'
        # The driver of several programs takes its program from macros.
        shared = [f'-DPORT_UNIT_{name}', f'-DPORT_STANDALONE_UNIT={name}', f'-D{entry}=__wrap_main']
        # Cargo links position-independent executables.
        regression.execute([*compiler, '-fPIC', *(shared if PROGRAMS[name].private else ()), f'-I{source}',
                            f'-I{source}/elpa-2018.05.001', '-c', regression.PACKAGE / f'tests/{entry}.c', '-o',
                            drivers[name]], cwd=folder, env=env)
    return drivers


def build_original(names, compiler, libs, source, folder, drivers, env, workers):
    """Compile every unit once with the command of the makefile. Return the executables by program and entry."""
    folder.mkdir(mode=0o700)
    units = dict.fromkeys(unit for name in names for unit in PROGRAMS[name].units)
    private = {PROGRAMS[name].units[0]: private_names(name) for name in names if PROGRAMS[name].private}

    def compile_unit(unit):
        if unit in private:
            regression.expose_private(source, unit, private[unit], compiler, env)
        else:
            regression.execute([*compiler, '-c', f'{unit}.c'], cwd=source, env=env)

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(compile_unit, units))
    binaries = {}
    for name in names:
        program = PROGRAMS[name]
        objects = [str(source / f'{unit}.o') for unit in program.units]
        for entry in (False, True)[:1 + bool(program.entry)]:
            binary = folder / (name + ('-entry' if entry else ''))
            regression.execute([*compiler, *objects, *(entry_flags(drivers[name], objects) if entry else ()),
                                *libs, '-lm', '-o', binary], cwd=folder, env=env)
            binaries[name, entry] = binary
    return binaries


def build_rust(names, source, folder, drivers, env, target_dir):
    """Build the same executables from one Cargo target. The next link of a program replaces its file.

    The link map lies in the directory of this run, so Cargo never returns an executable of an earlier run.
    """
    folder.mkdir(mode=0o700)
    binaries = {}
    with regression.cargo_target(folder, target_dir, None) as target:
        for name in names:
            program = PROGRAMS[name]
            objects = [source / f'{unit}.o' for unit in program.units]
            for entry in (False, True)[:1 + bool(program.entry)]:
                binary = folder / (name + ('-entry' if entry else ''))
                log = regression.fresh_directory(folder / f'{binary.name}-build')
                link = [f'-Wl,-Map={log / "link.map"}', *(entry_flags(drivers[name], objects) if entry else ())]
                shutil.copy2(regression.cargo_product(
                    log, target, regression.program_environment(env), name, '--release', '--features', program.feature,
                    '--bin', name, link=link), binary)
                binaries[name, entry] = binary
    return binaries


def mask_times(path, pattern):
    """Blank only the digits of a printed time. The text around it stays in the comparison."""
    data = path.read_bytes()
    masked = re.sub(pattern, lambda m: m[0].replace(m[1], b'<time>'), data)
    if masked != data:
        path.write_bytes(masked)


def observe(binary, case, folder, env):
    result = unit_cases.observe([binary, *case.arguments], folder, env, case.files, case.answers)
    for name in ('stdout.txt', 'stderr.txt'):
        mask_times(folder / name, PROGRAMS[case.program].times)
        result['files'][name] = regression.file_sha(folder / name)
    return result


def written(observation, case):
    """The input files must stay as they were. Return the names of the files that the program added."""
    names = {name.removeprefix('files/'): digest for name, digest in observation['files'].items()
             if name.startswith('files/')}
    if any(names.pop(name, None) != regression.sha(data) for name, data in case.files.items()):
        raise ValueError('The program changed an input file')
    return set(names)


def programs(output, cc, libs, names=None, workers=1, target_dir=None, coverage=False):
    """Build the selected programs from both sources and compare every case."""
    from port2rust_pin import PIN

    regression.require_step()
    names = tuple(dict.fromkeys(PROGRAMS if names is None else names))
    if workers < 1 or not names or not set(names) <= set(PROGRAMS):
        raise ValueError('Expected known programs and a positive worker count')
    requests = list(cases(names))
    check_cases(requests, names)
    original = regression.reference()
    regression.verify_sources(original)
    folder = regression.fresh_directory(output)
    env = regression.single_worker_environment(folder)
    compiler, libs = shlex.split(regression.original_compiler(cc)), shlex.split(libs)
    source = shutil.copytree(original / 'source', folder / 'source')
    drivers = compile_drivers(names, shlex.split(cc), source, folder, env)
    binaries = dict(upstream=build_original(names, compiler, libs, source, folder / 'upstream', drivers, env, workers),
                    rust=build_rust(names, source, folder / 'rust', drivers, env, target_dir))
    (folder / 'configuration.json').write_text(json.dumps(dict(
        sources=regression.source_digest(), port2rust_sha256=PIN, ranks=1, threads=1, cc=cc, libs=shlex.join(libs),
        runner=regression.file_sha(regression.TOOLS / 'program_cases.py'),
        entries={name: regression.file_sha(path) for name, path in drivers.items()},
        binaries={side: {path.name: regression.file_sha(path) for path in made.values()}
                  for side, made in binaries.items()}), indent=2) + '\n')

    def check(row, case):
        row.update(program=case.program, label=case.label)

        def ended(_, observation):
            if observation['status'] != case.status or written(observation, case) != set(case.products):
                raise ValueError(f'Unexpected end of the original with exit status {observation["status"]} '
                                 f'and files {sorted(written(observation, case))}')

        unit_cases.compare_case(row, folder, lambda side, run: observe(
            binaries[side][case.program, case.entry], case, run, env), ended)

    try:
        regression.batch_results(folder, enumerate(requests, 1), check, workers=min(workers, len(requests)))
    finally:
        if coverage:
            work = folder / 'coverage'
            work.mkdir(mode=0o700)
            counted = shutil.copytree(original / 'source', work / 'source')
            instrumented = build_original(names, [*compiler, *gcov_report.INSTRUMENTED],
                                          [*libs, '--coverage', '-lgomp'], counted, work / 'programs', drivers, env,
                                          workers)

            def replay(row, folder, counters):
                case = requests[row['case'] - 1]
                return observe(instrumented[case.program, case.entry], case, folder, counters)

            unit_cases.count_lines(folder, counted, env, replay, workers)
