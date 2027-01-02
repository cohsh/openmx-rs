"""Compare the function-level cases of the unit driver between the original objects and the Rust library."""
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import stat
import subprocess

import gcov_report
import regression


# The file with main and the wrappers, and one file for each further group of cases.
DRIVERS = tuple(f'tests/Port_unit_{name}.c' for name in ('harness', 'numeric', 'tran', 'eigen', 'kpoints'))
# Private functions that the driver calls, nearly all because nothing else does. Both links give them the names of
# regression.export_name().
PRIVATE = {
    'SCF2File': ('Output',), 'Set_ProExpn_VNA': ('Spherical_Bessel2',),
    'Gauss_Legendre': ('Gauss_Legendre1',), 'EigenBand_lapack': ('Eigen_zheev',),
    'Eigen_lapack': ('Eigen_lapack_r', 'Eigen_HHQR'), 'Eigen_lapack2': ('Eigen_HH2', 'Eigen_lapack_d2'),
    'Eigen_PReHH': ('Eigen_Original_PReHH', 'call_dsytrd'), 'Eigen_PHH': ('Eigen_Original_PHH',),
    'TRAN_Calc_SurfGreen': ('TRAN_Calc_SurfGreen_Multiple_Inverse', 'TRAN_Calc_SurfGreen_transfer'),
    'Gaunt': ('s3j',), 'Cutoff': ('factorize',), 'Cluster_DFT_ON2': ('qsort_complex',),
    'DIIS_Mixing_Rhok': ('Complex_Inverse', 'Inverse'), 'Mixing_V': ('Complex_Inverse', 'Inverse'),
    'LNO': ('Calc_Inverse', 'myselect'), 'Poisson_ESM': ('One_dim_FFT',), 'neb': ('Steepest_Decent', 'Inverse'),
    'ADIIS_Mixing_DM': ('Inverse',), 'DIIS_Mixing_DM': ('Inverse',), 'GR_Pulay_DM': ('Inverse',), 'Mixing_H': ('Inverse',),
    'Opt_Contraction': ('Inverse',), 'SetPara_DFT': ('Inverse', 'Set_Comp2Real'), 'RestartFileDFT': ('Inverse',),
}
# Original units that the driver calls and that the makefile target of the program leaves out, each with the functions
# that take the names under which the Rust library exports them.
UNBUILT = {'Set_Initial_DM': (), 'TRAN_Calc_SurfGreen_Sanvito': ('TRAN_Calc_SurfGreen_Sanvito',),
           'Hamiltonian_NC_Hs2': ('Hamiltonian_NC_Hs2',)}
# The calls that the driver observes or replaces at link time. Its header describes each of them.
WRAPPED = ('malloc', 'calloc', 'free', 'gettimeofday', 'omp_get_wtime', 'dggevx_', 'dgeev_', 'MPI_Group_free', 'MPI_Comm_free',
           'MPI_Barrier', 'MPI_Allreduce', 'MPI_Isend', 'MPI_Recv', 'Cfree_blacs_system_handle', 'exit', 'MPI_Abort',
           'mpi_abort_', 'PrintMemory', 'port_PrintMemory')
# The Rust library exports its clock reader under this name in the probe configuration.
RUST_ONLY = ('-Wl,--defsym=dtime=reference_dtime',)
# One process with one rank per case: the name and the arguments after the directory.
CASES = (
    ('corehole',), ('corehole-controls',), ('tran-transport',),
    ('hubbard',), ('orbital-moment',), ('allocate-arrays',), ('lnao',), ('lnao-diagnostic',), ('lnao-invalid',),
    ('scf-file',), ('scf-file-release',), ('nonlocal',), ('proexpn-vna',),
    ('vna-bessel',), ('vna-bessel', 'negative'), ('vna-bessel', 'order'),
    *(('precheck', mode) for mode in ('missing', 'read-missing', 'default', 'invalid', 'NEB', 'rfC8')),
    ('voronoi',), ('timing',), ('md-output',), ('matrix-dense',), ('cluster-lno',), ('broadcast',),
    ('lu',), ('lu-singular',), ('relu',), ('relu-singular',), ('inverse0',), ('inverse0-singular',), ('inverse2',),
    ('inverse2-singular',), ('inverse-lu',), ('zinverse-ozaki',), ('zinverse-ozaki-singular',), ('smoothing',),
    ('angular',), ('nonlocal-basis',), ('dr-radialf',), ('gauss',), ('zero-cfrac',),
    *(('zero-cfrac2', str(n)) for n in (-1, 0, 1, 2, 3, 5, 8, 16, 50)), ('zero-cfrac2', '3', 'fail'),
    ('tran-print',), ('tran-print-grid',), ('leak',), ('leak-uninit',), ('leak-calloc-fail',), ('leak-malloc-fail',),
    ('leak-ranks',), ('dtime',), ('map-global',), ('cluster-onedhs',), ('cluster-worlds',),
    ('cluster-worlds2-invalid',), ('cluster-worlds3-invalid',), ('cluster-distributed',),
    ('cluster-distributed', 'partial-first'), ('cluster-distributed', 'no-memory-file'), ('cluster-spinor',), ('common',),
    ('common-singular',), ('asbessel-unsupported',), ('tridiagonal',),
    *(('tridiagonal-invalid', str(k)) for k in range(3)), ('input-stringv',), ('multidimarray',),
    ('multidimarray-unsupported',), ('neutral-atom',), ('small',), ('elpa1-squares',), ('elpa1-products',),
    # Port_unit_numeric.c
    ('xc-lda',), ('xc-pbe',), ('radial-tables',), ('uniform-mesh',), ('damping',), ('spherical-coordinates',),
    ('spherical-bessel',), ('spherical-bessel-negative',), ('spherical-bessel-order',), ('gaunt',),
    ('fractional-coordinates',), ('find-cgrids',), ('orbitals',), ('orbital-derivatives',), ('contracted-orbitals',),
    ('contracted-derivatives',), ('cell-cutoff',), ('cell-cutoff-invalid',), ('fuzzy-weight',), ('sort',),
    ('complex-inverse',), ('complex-inverse-singular',), ('private-inverse',), ('lno-inverse',), ('esm-fft',),
    ('grid-inverse',), ('neb-descent',), ('stored-names',),
    # Port_unit_tran.c
    ('tran-surface-green',), ('tran-sanvito',), ('tran-path',), ('tran-path-invalid', 'bias'),
    ('tran-path-invalid', 'poles'), ('tran-channels',), ('tran-channels-invalid',), ('tran-leads',), ('tran-central',),
    ('tran-electrode-grid',), ('tran-distribute',), ('tran-distribute-invalid',), ('tran-regions',),
    ('tran-check-input',), ('tran-check-input-invalid',), ('tran-green',), ('tran-tables',),
    ('tran-ngrid-invalid', '2'), ('tran-ngrid-invalid', '3'),
    # Port_unit_eigen.c
    ('dst-wrappers',), *(('dst-refused', str(k)) for k in range(9)), ('dsteqr-unconverged',), ('eigen-lapack',),
    ('eigen-lapack-d',), ('eigen-lapack-r',), ('eigen-hhqr',), ('eigen-lapack2',), ('eigen-hh2',), ('eigen-lapack-d2',),
    ('eigen-lapack3',), *(('eigen-refused', str(k)) for k in range(7)), ('eigen-band',), ('eigen-band-refused',),
    ('eigen-zheev',), ('eigen-prehh',), ('eigen-phh',), ('eigen-original-prehh',), ('eigen-original-phh',),
    ('eigen-dsytrd',),
    # Port_unit_kpoints.c
    *(('kpt-lattice', name) for name in ('cubic', 'tetragonal', 'orthorhombic', 'hexagonal', 'monoclinic', 'triclinic')),
    ('kpt-crystals',), ('kpt-spins',), ('kpt-cells',), ('kpt-criteria',), ('kpt-steps', 'lattices'),
    ('kpt-steps', 'crystals'), ('kpt-bravais',), ('kpt-operators',), ('kpt-atoms',), ('kpt-mesh',), ('kpt-special',),
    ('kpt-parities',),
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


def left_behind(folder, given=()):
    """What lies below a folder: the digest of every file, and the kind and mode of every other entry that was not given.

    A file is also among the others if its mode differs from the one that every program gets here.
    """
    def refuse(error):
        raise error

    files, others = {}, {}
    usual = (folder / 'stdout.txt').stat().st_mode
    for place, folders, names in os.walk(folder, onerror=refuse):
        for path in (Path(place, name) for name in (*folders, *names)):
            name, mode = path.relative_to(folder).as_posix(), path.lstat().st_mode
            if stat.S_ISREG(mode):
                files[name] = regression.file_sha(path)
            if mode != usual and name not in given:
                others[name] = f'link to {os.readlink(path)}' if stat.S_ISLNK(mode) else stat.filemode(mode)
    return dict(files=dict(sorted(files.items())), others=dict(sorted(others.items())))


def observe(command, folder, env, inputs=None, answers=b'', links=None):
    """Run one case in a directory of its own. Return the exit status, every stream and everything that it left.

    The inputs are files in that directory, as for regression.place_files(). The links lie beside it.
    """
    folder.mkdir(mode=0o700)
    files = folder / 'files'
    files.mkdir(mode=0o700)
    for name, target in (links or {}).items():
        (folder / name).symlink_to(target)
    regression.place_files(files, inputs or {})
    with (folder / 'stdout.txt').open('xb') as out, (folder / 'stderr.txt').open('xb') as err:
        status = subprocess.run(command, cwd=files, env=env, input=answers, stdout=out, stderr=err).returncode
    return dict(status=status, **left_behind(folder, {'files', *(links or ())}))


def compare_case(row, folder, run, check_original, env, counters=None):
    """Run both programs of a case at once. A wrong end of the original is an error, also if the Rust program repeats it.

    With `counters` the original is a build that counts its lines, and those of a matched case are added.
    """
    runs = folder / str(row['case'])
    runs.mkdir(mode=0o700)
    sides = dict(upstream=dict(env), rust=env)
    if counters:
        regression.count_into(sides['upstream'], runs / 'counts')
    with ThreadPoolExecutor(2) as programs:
        first, second = programs.map(lambda side: run(side, runs / side, sides[side]), sides)
    if {path.name for path in runs.iterdir()} - {*sides, 'counts'}:
        raise ValueError('A program wrote beside the directory of its run')
    check_original(runs / 'upstream', first)
    if first != second:
        raise ValueError('Different exit status, streams or written files')
    row['observation'] = first
    if counters:
        counters.add(runs / 'counts')


def complete(folder, observation, case):
    """An exit status and equal bytes alone are no observation: require the end of the stream of this case."""
    lines = (folder / 'stdout.txt').read_bytes().splitlines(keepends=True)
    if observation['status'] != 0 or not lines or not END.fullmatch(lines[-1]):
        return False
    return not lines[-1].startswith(b'done ') or lines[-1] == f'done {case[0]}\n'.encode()


def build_original(source, program, cc, fc, libs, env):
    """Build the original program in its tree. Compile the units that its makefile leaves out the same way."""
    regression.make_upstream(source, program, cc, fc, libs, [], env)
    compiler = shlex.split(regression.original_compiler(cc))
    for name, functions in UNBUILT.items():
        regression.execute([*compiler, '-c', f'{name}.c'], cwd=source, env=env)
        regression.rename_functions(source, name, {f: regression.export_name(name, f) for f in functions}, env)
    regression.expose_entries(source, PRIVATE, compiler, env)


def original_objects(source):
    """Every object of the original tree except its main function."""
    objects = sorted(path for path in source.glob('*.o') if path.stem != 'openmx')
    if not objects:
        raise ValueError('No original objects')
    return objects


def count_lines(folder, source, counters):
    """Report the original lines that the matched cases reached. No outcome changes SOURCES.tsv."""
    if all('error' in row for row in regression.read_results(folder)):
        raise ValueError('No case to count')
    static = gcov_report.reports(source, folder / 'static')
    gcov_report.write_units(folder, source, static, counters, (), 'units')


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
    drivers = []
    for path in map(regression.PACKAGE.__truediv__, DRIVERS):
        drivers.append(folder / f'{path.stem}.o')
        regression.execute([*compiler, *include, '-c', path, '-o', drivers[-1]], env=env, cwd=folder)
    flags = shlex.split(libs)
    compilers = gcov_report.instrumented_compilers(cc, fc) if coverage else (cc, fc)
    with ThreadPoolExecutor(1) as pool:
        made = pool.submit(build_original, source, folder / 'program', *compilers, libs, env)
        # The library stays in the Cargo target. Link while this build still holds the target.
        with regression.source_library(folder, target_dir, env, 'port-test-probes,source-variants',
                                       regression.ALL_FUNCTIONS) as library:
            probes = dict(rust=link(compiler, drivers, [library], flags, folder / 'rust', env, *RUST_ONLY,
                                    *regression.private_entries(library, PRIVATE)))
        made.result()
    probes['upstream'] = link(compiler, drivers, original_objects(source), [*flags, *['--coverage'] * coverage],
                              folder / 'upstream', env)
    (folder / 'configuration.json').write_text(json.dumps(dict(
        sources=regression.source_digest(), port2rust_sha256=PIN, ranks=1, threads=1, cc=cc, fc=fc, libs=libs,
        coverage=coverage,
        drivers={name: regression.file_sha(regression.PACKAGE / name) for name in DRIVERS},
        runner=regression.file_sha(regression.TOOLS / 'unit_cases.py'),
        probes={side: regression.file_sha(probe) for side, probe in probes.items()}), indent=2) + '\n')

    counters = gcov_report.Counters(folder / 'counts') if coverage else None

    def check(row, case):
        row['arguments'] = list(case)

        def ended(run, observation):
            if not complete(run, observation, case):
                raise ValueError(f'Incomplete original run with exit status {observation["status"]}')

        compare_case(row, folder, lambda side, run, env: observe(command(probes[side], case), run, env), ended, env,
                     counters)

    try:
        regression.batch_results(folder, enumerate(CASES, 1), check, workers=min(workers, len(CASES)))
    finally:
        if coverage:
            count_lines(folder, source, counters)
