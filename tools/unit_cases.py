"""Compare the function-level cases of the unit driver between the original objects and the Rust library."""
from concurrent.futures import ThreadPoolExecutor
import json
import re
import shlex
import shutil
import subprocess

import gcov_report
import regression


# The file with main and the wrappers, and one file for each further group of cases.
DRIVERS = tuple(f'tests/Port_unit_{name}.c' for name in ('harness', 'numeric', 'tran', 'eigen', 'kpoints'))
# The unchanged original file with an entry to its private function. It takes the place of the original object.
PRIVATE = ('Gauss_Legendre', 'tests/Port_unit_harness_Gauss_Legendre1.c')
# Original units that the driver calls and that the makefile target of the program leaves out, each with the functions
# that take the names under which the Rust library exports them.
UNBUILT = {'Set_Initial_DM': (), 'TRAN_Calc_SurfGreen_Sanvito': ('TRAN_Calc_SurfGreen_Sanvito',)}
# The calls that the driver observes or replaces at link time. Its header describes each of them.
WRAPPED = ('malloc', 'calloc', 'free', 'gettimeofday', 'omp_get_wtime', 'dggevx_', 'MPI_Group_free', 'MPI_Comm_free',
           'MPI_Barrier', 'MPI_Allreduce', 'Cfree_blacs_system_handle', 'exit', 'MPI_Abort', 'mpi_abort_',
           'PrintMemory', 'port_PrintMemory')
# The Rust library exports its clock reader under this name in the probe configuration.
RUST_ONLY = ('-Wl,--defsym=dtime=reference_dtime',)
# One process with one rank per case: the name and the arguments after the directory.
CASES = (
    ('lu',), ('lu-singular',), ('relu',), ('relu-singular',), ('inverse0',), ('inverse0-singular',), ('inverse2',),
    ('inverse2-singular',), ('inverse-lu',), ('zinverse-ozaki',), ('zinverse-ozaki-singular',), ('smoothing',),
    ('angular',), ('nonlocal-basis',), ('dr-radialf',), ('gauss',), ('zero-cfrac',),
    *(('zero-cfrac2', str(n)) for n in (-1, 0, 1, 2, 3, 5, 8, 16, 50)), ('zero-cfrac2', '3', 'fail'),
    ('tran-print',), ('tran-print-grid',), ('leak',), ('leak-uninit',), ('leak-calloc-fail',), ('leak-malloc-fail',),
    ('leak-ranks',), ('dtime',), ('map-global',), ('cluster-onedhs',), ('cluster-worlds',),
    ('cluster-worlds2-invalid',), ('cluster-worlds3-invalid',), ('cluster-distributed',),
    ('cluster-distributed', 'partial-first'), ('cluster-distributed', 'no-memory-file'), ('common',),
    ('common-singular',), ('asbessel-unsupported',), ('tridiagonal',),
    *(('tridiagonal-invalid', str(k)) for k in range(3)), ('input-stringv',), ('multidimarray',),
    ('multidimarray-unsupported',), ('neutral-atom',), ('small',), ('elpa1-squares',), ('elpa1-products',),
    # Port_unit_numeric.c
    ('xc-lda',), ('xc-pbe',), ('radial-tables',), ('uniform-mesh',), ('damping',), ('spherical-coordinates',),
    ('spherical-bessel',), ('spherical-bessel-negative',), ('spherical-bessel-order',), ('gaunt',),
    ('fractional-coordinates',), ('find-cgrids',), ('orbitals',), ('orbital-derivatives',), ('contracted-orbitals',),
    ('contracted-derivatives',),
    # Port_unit_tran.c
    ('tran-surface-green',), ('tran-sanvito',), ('tran-path',), ('tran-path-invalid', 'bias'),
    ('tran-path-invalid', 'poles'), ('tran-channels',), ('tran-channels-invalid',), ('tran-leads',), ('tran-central',),
    ('tran-electrode-grid',), ('tran-distribute',), ('tran-distribute-invalid',), ('tran-regions',),
    ('tran-check-input',), ('tran-check-input-invalid',), ('tran-green',), ('tran-tables',),
    ('tran-ngrid-invalid', '2'), ('tran-ngrid-invalid', '3'),
    # Port_unit_eigen.c
    ('dst-wrappers',), *(('dst-refused', str(k)) for k in range(9)), ('dsteqr-unconverged',), ('eigen-lapack',),
    ('eigen-lapack-d',), ('eigen-lapack2',), ('eigen-lapack3',), *(('eigen-refused', str(k)) for k in range(4)),
    ('eigen-band',), ('eigen-band-refused',), ('eigen-prehh',), ('eigen-phh',),
    # Port_unit_kpoints.c
    *(('kpt-lattice', name) for name in ('cubic', 'tetragonal', 'orthorhombic', 'hexagonal', 'monoclinic', 'triclinic')),
    ('kpt-crystals',), ('kpt-spins',), ('kpt-cells',), ('kpt-criteria',), ('kpt-steps', 'lattices'),
    ('kpt-steps', 'crystals'), ('kpt-bravais',), ('kpt-operators',), ('kpt-atoms',), ('kpt-mesh',), ('kpt-special',),
)
# The last line of a complete stream: the end of the driver, the printed call of a routine that ends the
# process, or the results that the driver prints when zero_cfrac2 itself ends the process.
END = re.compile(rb'(?:done [a-z0-9-]+|(?:exit|MPI_Abort(?:\(MPI_COMM_WORLD\))?) -?[0-9]+, MPI (?:not )?finalized'
                 rb'| Rp\[[0-9]+\] [^\n]*)\n')


def link(compiler, drivers, objects, libs, folder, env, *extra):
    """Link the same driver objects against one implementation, with the same wrapped calls."""
    folder.mkdir(mode=0o700)
    return regression.link_probe(compiler, [*drivers, *objects, *libs, *(f'-Wl,--wrap={name}' for name in WRAPPED),
                                            *extra], folder, env)


def command(probe, case):
    return [probe, case[0], '.', *case[1:]]


def observe(command, folder, env, inputs=None, answers=b''):
    """Run one case in a directory of its own. Return the exit status and every stream and written file."""
    folder.mkdir(mode=0o700)
    files = folder / 'files'
    files.mkdir(mode=0o700)
    for name, data in (inputs or {}).items():
        (files / name).write_bytes(data)
    with (folder / 'stdout.txt').open('xb') as out, (folder / 'stderr.txt').open('xb') as err:
        status = subprocess.run(command, cwd=files, env=env, input=answers, stdout=out, stderr=err).returncode
    written = {path.relative_to(folder).as_posix(): regression.file_sha(path)
               for path in sorted(folder.rglob('*')) if path.is_file() and not path.is_symlink()}
    return dict(status=status, files=written)


def compare_case(row, folder, run, check_original):
    """Run both programs of a case. A wrong end of the original is an error, also if the Rust program repeats it."""
    runs = folder / str(row['case'])
    runs.mkdir(mode=0o700)
    first, second = [run(side, runs / side) for side in ('upstream', 'rust')]
    check_original(runs / 'upstream', first)
    if first != second:
        raise ValueError('Different exit status, streams or written files')
    row['observation'] = first


def complete(folder, observation, case):
    """An exit status and equal bytes alone are no observation: require the end of the stream of this case."""
    lines = (folder / 'stdout.txt').read_bytes().splitlines(keepends=True)
    if observation['status'] != 0 or not lines or not END.fullmatch(lines[-1]):
        return False
    return not lines[-1].startswith(b'done ') or lines[-1] == f'done {case[0]}\n'.encode()


def build_original(source, program, cc, fc, libs, env):
    """Build the original program in its tree and compile the units that its makefile leaves out the same way."""
    regression.make_upstream(source, program, cc, fc, libs, [], env)
    for name, functions in UNBUILT.items():
        regression.execute([*shlex.split(regression.original_compiler(cc)), *regression.export_names(name, functions),
                            '-c', f'{name}.c'], cwd=source, env=env)


def original_objects(source):
    """Every object of the original tree except its main function and the unit that PRIVATE replaces."""
    objects = sorted(path for path in source.glob('*.o') if path.stem not in ('openmx', PRIVATE[0]))
    if not objects:
        raise ValueError('No original objects')
    return objects


def count_lines(folder, source, env, replay, workers):
    """Replay the matched cases with the instrumented original beside its tree. No outcome changes SOURCES.tsv."""
    work = source.parent
    static = gcov_report.reports(source, work / 'static')
    rows = [json.loads(line) for line in (folder / 'results.jsonl').read_bytes().splitlines()]
    compared = [row for row in rows if 'error' not in row]
    if not compared:
        raise ValueError('No compared case to replay')

    def repeat(row, saved):
        row.update((key, saved[key]) for key in saved if key not in ('case', 'observation'))
        run = work / str(row['case'])
        run.mkdir(mode=0o700)
        counted = dict(env)
        regression.count_into(counted, run / 'counts')
        if replay(row, run / 'observed', counted) != saved['observation']:
            raise ValueError('Instrumented observations differ from the compared run')

    gcov_report.replay_batch(work, folder, source, static, ((row['case'], row) for row in compared), repeat, 'units',
                             workers=workers)


def instrumented_probe(source, compiler, libs, env, drivers):
    """Link the driver with the instrumented original tree, including the unit with the entry to its private function."""
    work = source.parent
    name, private = PRIVATE
    for suffix in ('.o', '.gcno'):
        regression.artifact(source, name + suffix).unlink()
    regression.execute([*compiler, *gcov_report.INSTRUMENTED, f'-I{source}', f'-I{source}/elpa-2018.05.001', '-c',
                        regression.PACKAGE / private, '-o', source / f'{name}.o'], env=env, cwd=work)
    return link(compiler, drivers, [source / f'{name}.o', *original_objects(source)],
                [*shlex.split(libs), '--coverage', '-lgomp'], work / 'link', env)


def unit_cases(output, cc, fc, libs, workers=1, target_dir=None, coverage=False):
    """Build the original once, link the driver against it and against the Rust library, and compare every case."""
    from port2rust_pin import PIN

    regression.require_step()
    if workers < 1:
        raise ValueError('Expected a positive worker count')
    original = regression.reference()
    regression.verify_sources(original)
    folder = regression.fresh_directory(output)
    env = regression.single_worker_environment(folder)
    compiler = shlex.split(cc)
    source = shutil.copytree(original / 'source', folder / 'source')
    include = [f'-I{source}', f'-I{source}/elpa-2018.05.001']
    private = folder / f'{PRIVATE[0]}.o'
    drivers = []
    for path in map(regression.PACKAGE.__truediv__, DRIVERS):
        drivers.append(folder / f'{path.stem}.o')
        regression.execute([*compiler, *include, '-c', path, '-o', drivers[-1]], env=env, cwd=folder)
    regression.execute([*compiler, *include, '-c', regression.PACKAGE / PRIVATE[1], '-o', private], env=env, cwd=folder)
    flags = shlex.split(libs)
    with ThreadPoolExecutor(2) as pool:
        builds = [pool.submit(build_original, source, folder / 'program', cc, fc, libs, env)]
        if coverage:
            # The Fortran units and the omp_* calls of the C units still need the OpenMP runtime.
            (folder / 'coverage').mkdir(mode=0o700)
            counted = shutil.copytree(original / 'source', folder / 'coverage' / 'source')
            builds.append(pool.submit(build_original, counted, folder / 'coverage' / 'program',
                                      ' '.join((cc, *gcov_report.INSTRUMENTED)), fc, libs + ' -lgomp', env))
        # The library stays in the Cargo target. Link while this build still holds the target.
        with regression.source_library(folder, target_dir, env, 'port-test-probes,source-variants') as library:
            probes = dict(rust=link(compiler, drivers, [library], flags, folder / 'rust', env, *RUST_ONLY))
        for build in builds:
            build.result()
    probes['upstream'] = link(compiler, drivers, [private, *original_objects(source)], flags, folder / 'upstream', env)
    (folder / 'configuration.json').write_text(json.dumps(dict(
        sources=regression.source_digest(), port2rust_sha256=PIN, ranks=1, threads=1, cc=cc, fc=fc, libs=libs,
        drivers={name: regression.file_sha(regression.PACKAGE / name) for name in (*DRIVERS, PRIVATE[1])},
        runner=regression.file_sha(regression.TOOLS / 'unit_cases.py'),
        probes={side: regression.file_sha(probe) for side, probe in probes.items()}), indent=2) + '\n')

    def check(row, case):
        row['arguments'] = list(case)

        def ended(run, observation):
            if not complete(run, observation, case):
                raise ValueError(f'Incomplete original run with exit status {observation["status"]}')

        compare_case(row, folder, lambda side, run: observe(command(probes[side], case), run, env), ended)

    try:
        regression.batch_results(folder, enumerate(CASES, 1), check, workers=min(workers, len(CASES)))
    finally:
        if coverage:
            probe = instrumented_probe(counted, compiler, libs, env, drivers)

            def replay(row, folder, counters):
                return observe(command(probe, row['arguments']), folder, counters)

            count_lines(folder, counted, env, replay, workers)
