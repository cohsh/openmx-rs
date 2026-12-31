"""Compare the first real OpenMP entry in two separately linked OpenMX programs."""
from collections import Counter
from itertools import product, zip_longest
import json
from pathlib import Path
import re
import shlex
import shutil
import subprocess

import regression


# The observer supplies the vector totals in END and the first record after the real call.
# Stress and Total_Energy count doubles only. Their other END fields describe teams and operations.
PROFILES = {
    'Force': ((b'D', b'F', b'I'), b'RETURNED_FORCE'),
    'Stress': ((b'D',), b'RETURNED_STRESS'),
    'Total_Energy': ((b'D',), b'ECE_after'),
    'truncation': ((b'I', b'D'), b'RETURNED_TRUNCATION'),
}
DEFAULT_NAMES = tuple(PROFILES)
OVERLAP = 'Set_OLP_Kin'
# The original shares the index i of these loops among the workers of one region: the line of the
# pragma and the first line of each loop. The connectors record the same loops, SHARED_I in
# Stress_openmp.py and scope 30781 in Total_Energy_openmp.py, and the port runs each of them one
# worker at a time. The control makes the same change to the original C and nothing else.
SHARED_LOOPS = {'Stress': {729: (750,), 1132: (1157, 1163, 1265)}, 'Total_Energy': {1891: (1916,)}}
CONTROL = 'upstream-synchronized'
NAMES = (*DEFAULT_NAMES, OVERLAP)
WORDS = {b'D': re.compile(rb'(?![7f]ff)[0-9a-f]{16}'), b'F': re.compile(rb'(?![7f]f[89a-f])[0-9a-f]{8}'),
         b'I': re.compile(rb'-?[0-9]+')}

# Field counts exclude the tag. Text and variable-length records are checked separately.
NUMERIC = {
    OVERLAP: dict(PROFILE=5, PAIR=6, END=2),
    'Force': dict(PROFILE=7, FLAGS=9, WORKER=16, TEAM=5, FORCE_ATOM=2, PROJECTOR_BLOCK=4, INPUT=0, ATOM=5,
                  COPIED_GRIDS=2, FORCE3_ATOM=2, STATIC=4, FOLDED_ATOM=1, FOLD=3, FOLD_RANGE=4, SEND=4,
                  RECEIVE=4, IRECEIVE=4, RETURNED_FORCE=0, COVERAGE=7, END=3),
    'Stress': dict(PROFILE=9, FLAGS=9, WORKER=15, TEAM=5, STRESS3_ATOM=2, STATIC=4, CUTOFF=2, PARTIAL=1,
                   FINE=2, XC_CALL=3, ALLREDUCE=1, SERIAL_BASE_FOLD=1, FOLD=1, SEND=3, RECEIVE=3, ATOM=4,
                   RETURNED_STRESS=0, END=4),
    'Total_Energy': dict(PROFILE=9, FLAGS=12, WORKER=10, JOIN=5, PARTIAL=1, FINE=2, EH0_GRID=2, FOLD=2,
                         XC_CALL=3, ALLREDUCE=1, BCAST=2, ATOM=3, PAIR=3, END=5),
    'truncation': dict(PROFILE=5, WORKER=8, FRAME=2, ATOM=3, RMI=2, OVERLAP=2, ESTIMATE=3,
                       RETURNED_TRUNCATION=7, GRID_PARTITIONS=5, COVERAGE=2, END=2),
}
PAYLOADS = {
    'Force': {b'D': b'Gxyz17 Gxyz41 DS_NL Gxyz1 dVHart_Grid_B Vxc_Grid_B Density_Grid_B CDM EDM H0 OLP '
                     b'RefVxc_Grid_B RefVxc_Grid dVHart_Grid Vxc_Grid Density_Grid dChi0 Vpot_grid master_Gxyz17 '
                     b'folded_Gxyz41 dEx_threads dEy_threads dEz_threads send receive'.split(),
              b'F': b'DS_VNA send receive'.split(),
              b'I': b'OneD2h_AN OneD2q_AN FNAN0 F_Snd_Num_WK F_Rcv_Num_WK send receive'.split()},
    'Stress': {b'D': b'dChi0 Vpot_grid dxyz my_sum_threads My_Stress_threads My_sumr My_sumr_xyz mpi_send '
                      b'mpi_receive Gxyz1 DM EDM dVHart_Grid_B Density_Grid_B Vxc_Grid_B Stress_Tensor Gxyz41 '
                      b'send receive'.split(),
               b'F': b'send receive'.split(), b'I': b'send receive'.split()},
    'Total_Energy': {b'D': b'Gxyz17 Gxyz41 thread_energy My_sumr ascending_sumr My_sumr_xyz dv_EH0 GridX_EH0 '
                            b'GridY_EH0 GridZ_EH0 Arho_EH0 Wt_EH0 ascending_thread_sum mpi_send mpi_receive '
                            b'mpi_broadcast ECE_before Stress_before Density_Grid_B dVHart_Grid_B ECE_after '
                            b'Stress_after dipole_moment EH0_scaling Vxc_Grid_B RefVxc_Grid_B'.split()},
    'truncation': {b'D': b'Dis Cell_Gxyz'.split(),
                   b'I': b'natn ncn RMI1 RMI2 NumOLG GListTAtoms1 GListTAtoms2 MGridListAtom send receive '
                         b'send-index receive-index M2G GridN_Atom GridListAtom CellListAtom Min_Grid_Index '
                         b'Max_Grid_Index'.split()},
}
EXTENTS = {b'ECE_before': 20, b'ECE_after': 20, b'Stress_before': 9, b'Stress_after': 9, b'Stress_Tensor': 9,
           b'Gxyz1': 3, b'Gxyz17': 3, b'Gxyz41': 3, b'Cell_Gxyz': 3, b'FNAN0': 1, b'dipole_moment': 3,
           b'Min_Grid_Index': 3, b'Max_Grid_Index': 3}


def record(name, kind, fields, number):
    """Reject wrong probe tags and malformed payloads even if both links print the same bytes."""
    if kind in WORDS:
        if (len(fields) < 2 or fields[0] not in PAYLOADS[name].get(kind, ())
                or not fields[1].isdigit() or int(fields[1]) != len(fields) - 2
                or EXTENTS.get(fields[0], len(fields) - 2) != len(fields) - 2
                or not all(map(WORDS[kind].fullmatch, fields[2:]))):
            raise ValueError(f'Invalid array at line {number}')
        return fields[0]
    width = NUMERIC[name].get(kind.decode('ascii'))
    if width is not None:
        valid = len(fields) == width and all(map(WORDS[b'I'].fullmatch, fields))
    elif name == 'Force' and kind == b'MEMORY':
        # PrintMemory labels contain spaces.
        valid = len(fields) >= 2 and fields[0].isdigit() and any(fields[1:])
    elif name == 'Stress' and kind == b'REDUCTION_ORDER':
        valid = fields == [b'worker-ascending']
    elif name == 'Stress' and kind == b'MERGE_ORDER':
        valid = len(fields) >= 3 and all(map(bytes.isdigit, fields))
    elif name == 'truncation' and kind == b'COMM':
        valid = fields in ([b'A2B'], [b'B2C'], [b'B2D'])
    elif name == 'Total_Energy' and kind == b'FORCES':
        valid = fields in ([b'before'], [b'fine_fold'], [b'after'])
    else:
        valid = False
    if not valid:
        raise ValueError(f'Invalid {name} record at line {number}: {kind!r}')
    return kind


def synchronized(name, text):
    """Put each loop over the shared index of the original unit into one named critical section."""
    rows = text.split(b'\n')
    loops = []
    for region, lines in SHARED_LOOPS[name].items():
        private = re.fullmatch(rb'#pragma omp parallel shared\([^()]*\) private\(([^()]*)\)\s*', rows[region - 1])
        if not private or b'i' in [item.strip() for item in private[1].split(b',')]:
            raise ValueError(f'Expected a region sharing i at line {region} of {name}.c')
        loops.extend(lines)
    for line in sorted(loops, reverse=True):
        if not re.match(rb'[ \t]*for ?\(i=0; i<', rows[line - 1]):
            raise ValueError(f'Expected a loop over i at line {line} of {name}.c')
        rows.insert(line - 1, b'#pragma omp critical(port_shared_i)')
    return b'\n'.join(rows)


def control_source(name, source, folder):
    """Copy the compiled original tree, synchronize one unit and remove its object."""
    copy = Path(shutil.copytree(source, folder / 'synchronized'))
    unit = copy / f'{name}.c'
    unit.write_bytes(synchronized(name, unit.read_bytes()))
    regression.artifact(copy, f'{name}.o').unlink()
    return copy


def check_control(name, source, copy, env):
    """After the build, only the synchronized object differs, and it enters a named critical section."""
    changed = [str(path.relative_to(source)) for path in sorted(source.rglob('*.o'))
               if regression.file_sha(path) != regression.file_sha(regression.artifact(copy, path.relative_to(source)))]
    table = subprocess.check_output(['nm', '-u', '-P', copy / f'{name}.o'], env=env, text=True)
    if changed != [f'{name}.o'] or not re.search(r'^GOMP_critical_name_start\b', table, re.M):
        raise ValueError(f'Expected the synchronized build to change only {name}.o')


def link_probe(name, source, cc, folder, env, rust):
    """Link only the wrappers actually defined by the selected C or Rust observer build."""
    if name not in NAMES:
        raise ValueError('Unknown team probe')
    obj = folder / ('probe-rust.o' if rust else 'probe-upstream.o')
    flags = ['-DPORT_RUST'] if rust else []
    required = {name, 'GOMP_parallel', 'malloc', 'free'}
    if name == OVERLAP:
        flags.append('-UNDEBUG')  # The clock and argument checks use C assertions.
        required = {name, 'rand', 'GOMP_critical_start', 'port_dtime' if rust else 'dtime'}
    driver = regression.PACKAGE / 'tests' / f'Port_{name}.c'
    regression.execute([*shlex.split(cc), '-fPIC', '-fopenmp', *flags, f'-I{source}', '-c', driver, '-o', obj],
                       cwd=folder, env=env)
    table = subprocess.check_output(['nm', '-g', '--defined-only', '-P', obj], cwd=folder, env=env, text=True)
    wrapped = {symbol for symbol in re.findall(r'^__wrap_(\w+)\s+T\s', table, re.M)
               if rust or not symbol.startswith('port_')}
    if not required <= wrapped:
        raise ValueError(f'Incomplete wrapper inventory for {name}')
    link = [str(obj)]
    for symbol in sorted(wrapped):
        link.extend([f'-Wl,--wrap={symbol}', f'-Wl,--undefined={symbol}'])
    return link


def validate_threads(names, threads):
    if not threads or len(set(threads)) != len(threads) or not set(threads) <= {1, 2, 4}:
        raise ValueError('Expected distinct supported team sizes')
    # The original per-atom clock update can race across neighboring pairs.
    if OVERLAP in names and set(threads) != {1}:
        raise ValueError('Set_OLP_Kin requires --threads 1 for the unmodified reference')


def matched_rows(original, candidate, *, overlap_workers=None):
    """Keep the two overlap clock counters for separate checks against the observed pair count."""
    for number, (left, right) in enumerate(zip_longest(original, candidate), 1):
        if left is None or right is None:
            raise ValueError(f'Unequal snapshot lengths at line {number}')
        if not left.endswith(b'\n') or not right.endswith(b'\n'):
            raise ValueError(f'Invalid snapshot termination at line {number}')
        if overlap_workers is not None and number == 2:
            overlap_workers.extend([left[:-1], right[:-1]])
            continue
        if left != right:
            for field, (a, b) in enumerate(zip_longest(left.split(), right.split())):
                if a != b:
                    raise ValueError(f'Line {number} field {field}: reference {a!r}, candidate {b!r}')
            raise ValueError(f'Line {number} formatting differs')
        yield number, left[:-1]


def checked_profile(fields, threads):
    profile = list(map(int, fields))
    if profile[:3] != [1, 0, threads] or profile[3] != profile[4] or profile[3] < 1:
        raise ValueError('Unexpected rank, team or atom count')
    return profile


def compare_overlap(original, candidate):
    """Check the first overlap and kinetic matrices in local atom and neighbor order."""
    from port2rust_pin import core

    workers, owners, widths = [], [], {}
    lines = matched_rows(original, candidate, overlap_workers=workers)
    profile = end = None
    pairs = elements = neighbor = 0
    for number, line in lines:
        if end is not None:
            raise ValueError('Trailing overlap records')
        if number == 3:
            if line != f'CLOCK {profile[3]} {profile[3]}'.encode():
                raise ValueError('Invalid overlap clocks')
            continue
        kind, *fields = line.split(b' ')
        if kind.decode('ascii') not in NUMERIC[OVERLAP] or (kind == b'PROFILE') != (number == 1):
            raise ValueError(f'Unexpected overlap record at line {number}')
        record(OVERLAP, kind, fields, number)
        if kind == b'PROFILE':
            profile = checked_profile(fields, 1)
            continue
        if kind == b'END':
            end = list(map(int, fields))
            continue
        local, atom, index, other, rows, columns = map(int, fields)
        if index == 0:
            if atom != other:
                raise ValueError('Expected a self pair first')
            owners.append(atom)
            neighbor = 0
        if (not owners or local != len(owners) or atom != owners[-1] or index != neighbor
                or not 1 <= other <= profile[3] or min(rows, columns) < 1
                or widths.setdefault(atom, rows) != rows or widths.setdefault(other, columns) != columns):
            raise ValueError(f'Invalid overlap pair at line {number}')
        neighbor += 1
        pairs += 1
        elements += rows * columns
        for label, components in (('OLP', 4), ('H0', 4), ('OLP_L', 3)):
            for component in range(components):
                prefix = f'{label} {component} '.encode()
                for row in range(rows):
                    position, vector = next(lines, (None, b''))
                    if (not vector.startswith(prefix)
                            or not regression.real_vector(vector[len(prefix):], str(row).encode(), columns)):
                        raise ValueError(f'Invalid {label} vector at line {position}')
    if (not profile or len(owners) != profile[3] or not core.case_coverage(range(1, len(owners)+1), owners)['complete']
            or end != [pairs, 11*elements]):
        raise ValueError('Incomplete overlap observations')
    # Both implementations call rnd once per element. Only Rust locks each clock addition.
    if workers != [f'WORKER 0 {elements} {locks}'.encode() for locks in (0, pairs)]:
        raise ValueError('Invalid overlap random or critical section counts')
    return dict(profile=profile, end=end, workers=1, elements=elements, clock_locks=[0, pairs])


def compare(name, threads, upstream, rust):
    """Check one rank's two ordered streams, retaining signed zeros and every payload bit."""
    from port2rust_pin import core

    validate_threads((name,), (threads,))
    counts, records, frames, results = Counter(), Counter(), Counter(), Counter()
    workers, sites, phases = [], [], []
    profile = end = flags = coverage = None
    last = None
    header = (b'PROFILE', b'M2G' if name == 'truncation' else b'FLAGS')
    with upstream.open('rb') as original, rust.open('rb') as candidate:
        if name == OVERLAP:
            return compare_overlap(original, candidate)
        order, returned = PROFILES[name]
        for number, left in matched_rows(original, candidate):
            if end is not None:
                raise ValueError(f'Invalid snapshot termination at line {number}')
            kind, *fields = left.split(b' ')
            label = record(name, kind, fields, number)
            if number <= len(header) and label != header[number - 1]:
                raise ValueError('Missing observation header')
            if kind == b'END':
                expected = {'Force': b'COVERAGE', 'Stress': b'Gxyz41', 'Total_Energy': b'RefVxc_Grid_B',
                            'truncation': b'COVERAGE'}
                if last != expected[name]:
                    raise ValueError('Incomplete result before END')
            last = label
            records[label] += 1
            if records[returned]:
                results[label] += 1
            if kind in WORDS:
                counts[kind] += len(fields) - 2
            elif kind == b'PROFILE':
                profile = checked_profile(fields, threads)
            elif kind == b'FLAGS':
                flags = list(map(int, fields))
            elif kind == b'FRAME':
                site, call = map(int, fields)
                frames[site] += 1
                if call != frames[site] or records[returned]:
                    raise ValueError('Truncation frame sequence differs')
            elif kind in (b'TEAM', b'JOIN'):
                team, site, _, _, tail = map(int, fields)
                if team != len(sites) or (kind == b'TEAM' and tail != threads) or records[returned]:
                    raise ValueError('Unexpected team sequence')
                sites.append(site)
            elif kind == b'WORKER':
                team, worker = map(int, fields[:2])
                if not all(map(bytes.isdigit, fields)):
                    raise ValueError('Invalid worker counter')
                if name == 'truncation':
                    if not records[returned] or int(fields[2]) != frames[team]:
                        raise ValueError('Invalid frame count for truncation worker')
                elif team != len(sites) - 1 or records[returned]:
                    raise ValueError('Worker outside the active team')
                workers.append((team, worker))
            elif kind in (b'COMM', b'FORCES'):
                phases.append(fields[0])
            elif kind == b'COVERAGE':
                coverage = list(map(int, fields))
            elif kind == b'MERGE_ORDER':
                sequence = list(map(int, fields[2:]))
                if (not sites or int(fields[0]) != len(sites) - 1 or sites[-1] != 2260
                        or len(sequence) != int(fields[1]) or len(sequence) % threads
                        or any(worker != i % threads for i, worker in enumerate(sequence))):
                    raise ValueError('Incomplete worker-ascending stress reduction')
            elif kind == b'END':
                end = list(map(int, fields))
    if records[b'PROFILE'] != 1 or records[returned] != 1 or not counts[b'D'] or end is None:
        raise ValueError(f'Incomplete {name} observation')
    if name != 'truncation' and records[b'FLAGS'] != 1:
        raise ValueError('Incomplete input flags')
    totals = [counts[key] for key in order]
    atoms = profile[4]
    if name == 'truncation':
        if (set(frames) != set(range(6)) or records[b'COVERAGE'] != 1 or records[b'GRID_PARTITIONS'] != 1
                or [frames[i] for i in range(2, 6)] != [1, 2, 2 * atoms, atoms]
                or phases != [b'A2B', b'B2C', b'B2D'] or results[b'GridN_Atom'] != 1
                or any(results[tag] != atoms for tag in (b'Cell_Gxyz', b'GridListAtom', b'CellListAtom', b'MGridListAtom'))
                or any(results[tag] != 3 for tag in (b'send', b'receive', b'send-index', b'receive-index'))):
            raise ValueError('Incomplete truncation regions')
        sites = sorted(frames)
    elif name == 'Force':
        if (records[b'COVERAGE'] != 1 or coverage[0] != len(sites)
                or coverage[2:5] != [records[b'SEND'], records[b'RECEIVE'], records[b'IRECEIVE']]
                or records[b'TEAM'] != 7 + coverage[1] + 4 * atoms or records[b'INPUT'] != 1
                or any(results[tag] != atoms for tag in (b'FORCE_ATOM', b'Gxyz17', b'Gxyz41'))
                or any(results[tag] != 1 for tag in (b'FNAN0', b'F_Snd_Num_WK', b'F_Rcv_Num_WK'))):
            raise ValueError('Incomplete Force regions')
    else:
        totals.extend([len(sites), records[b'ALLREDUCE'] + records[b'BCAST']])
        if name == 'Stress':
            if (records[b'REDUCTION_ORDER'] != 1 or records[b'MERGE_ORDER'] != 1 or not records[b'TEAM']
                    or flags[-1] != 1 or results[b'Stress_Tensor'] != 1 or results[b'Gxyz41'] != atoms):
                raise ValueError('Missing ordered Stress teams')
        else:
            fine = atoms if flags[7] == 1 else 0
            if (not records[b'JOIN'] or profile[-1] != 1 or records[b'FINE'] != fine
                    or phases != [b'before'] + [b'fine_fold'] * fine + [b'after']
                    or records[b'ECE_before'] != 1 or records[b'Stress_before'] != 1
                    or results[b'Stress_after'] != 1 or results[b'RefVxc_Grid_B'] != 1
                    or records[b'Gxyz17'] != (2 + fine) * atoms or results[b'Gxyz17'] != atoms
                    or records[b'Gxyz41'] != fine * (atoms + 1) or results[b'Gxyz41'] != fine
                    or results[b'dipole_moment'] != (0 if flags[8] else 4)
                    or results[b'EH0_scaling'] != profile[7] or results[b'Vxc_Grid_B'] != (2 if profile[5] else 1)):
                raise ValueError('Missing first Total_Energy entry')
            totals.append(records[b'FOLD'] + records[b'FINE'])
        if len(end) != len(totals) + 1 or end[-1] < 0:
            raise ValueError('Missing child team count')
        totals.append(end[-1])
    if end != totals:
        raise ValueError('Inconsistent END counts')
    if not core.case_coverage(product(range(len(sites)), range(threads)), workers)['complete']:
        raise ValueError('Missing, repeated or unexpected worker')
    return dict(profile=profile, flags=flags, end=end, sites=sites, workers=len(workers))


def snapshot_prefix(name):
    # The original overlap observer identifies the unmodified C link by this basename.
    return 'C.state' if name == OVERLAP else 'team.snapshot'


def observe(executable, directory, path, content, name, threads):
    """Only truncation runs its input prefix with the requested team size."""
    directory.mkdir(mode=0o700)
    env = regression.single_worker_environment(directory)
    prefix = str(directory / snapshot_prefix(name))
    if name == OVERLAP:
        env['OPENMX_OLP_SNAPSHOT'] = prefix
        marker = b'PORT_SET_OLP_RETURNED\n'
    elif name == 'truncation':
        env.update(OPENMX_TRUNCATION_SNAPSHOT=prefix, OMP_NUM_THREADS=str(threads))
        marker = b'PORT_TRUNCATION_RETURNED: finite entry fixture; SCF not executed\n'
    else:
        env.update(OPENMX_FORCE_ENERGY_SNAPSHOT=prefix, OPENMX_FORCE_ENERGY_WORKERS=str(threads))
        marker = f'PORT_{name.upper()}_RETURNED: finite prefix\n'.encode()
        if name == 'Stress':
            env['OPENMX_STRESS_REDUCTION_ORDER'] = 'worker-ascending'
    regression.launch(executable, directory, path.name, content, env, int(env['OMP_NUM_THREADS']))
    with (directory / 'run.log').open('rb') as log:
        if sum(line.endswith(marker) for line in log) != 1:
            raise ValueError(f'Missing or repeated {name} return in {directory.name}')
    return regression.artifact(directory, snapshot_prefix(name) + '.rank0')


def run(pair, output, inputs, name, threads, workers):
    """Compare each input at each requested worker count with its independent OpenMX run."""
    from port2rust_pin import PIN

    regression.require_step()
    if name not in NAMES or not inputs or workers < 1:
        raise ValueError('Expected a probe, inputs and a positive worker count')
    validate_threads((name,), threads)
    pair = regression.private_directory(pair)
    receipt = regression.checked_record(pair, 'build.json', {'probe': name})
    binaries, digests, data = regression.checked_pair(pair / 'upstream', pair / 'rust')
    folder = regression.fresh_directory(output)
    workers = min(workers, len(inputs) * len(threads))
    config = dict(probe=name, upstream=digests[0], rust=digests[1], threads=threads, ranks=1,
                  case_workers=workers, port2rust_sha256=PIN, comparator=regression.file_sha(Path(__file__)))
    control = None
    if name in SHARED_LOOPS:
        control = regression.artifact(pair, CONTROL)
        config['synchronized'] = regression.file_sha(control)
        if receipt.get('binaries', {}).get(CONTROL) != config['synchronized']:
            raise ValueError('The synchronized original differs from the build record')
    (folder / 'configuration.json').write_text(json.dumps(config, indent=2) + '\n')

    def check(row, case):
        path, count = case
        row.update(input=path.name, threads=count)
        if path.name in (snapshot_prefix(name) + '.rank0', 'run.log'):
            raise ValueError('Input name overlaps the team observation')
        content = path.read_bytes()
        row['input_sha256'] = regression.sha(content)
        destination = regression.case_directory(folder, row['case'], data)

        def stream(binary, label):
            return observe(binary, destination / label, path, content, name, count)

        reference = stream(binaries[0], 'upstream') if control is None else stream(control, 'synchronized')
        candidate = stream(binaries[1], 'rust')
        row.update(compare(name, count, reference, candidate))
        row['snapshot_sha256'] = regression.file_sha(reference)
        if name == OVERLAP:
            row['rust_snapshot_sha256'] = regression.file_sha(candidate)
        if control is not None:
            # One worker cannot race. Larger teams of the unmodified original share the loop index, so
            # an abnormal exit or a different stream there is an outcome. A failure to start or to
            # write its files is an error of this comparison.
            try:
                compare(name, count, stream(binaries[0], 'upstream'), candidate)
                row['original_matched'] = True
            except (ValueError, subprocess.CalledProcessError) as error:
                if count == 1:
                    raise
                row.update(original_matched=False, original_race=str(error))

    try:
        regression.batch_results(folder, enumerate(product(inputs, threads), 1), check, workers=workers)
    finally:
        if control is not None:
            rows = [json.loads(line) for line in (folder / 'results.jsonl').read_bytes().splitlines()]
            larger = [row for row in rows if row.get('threads', 1) > 1 and 'original_matched' in row]
            print(f'The unmodified original matched {sum(row["original_matched"] for row in larger)} of '
                  f'{len(larger)} completed comparisons with more than one worker')
