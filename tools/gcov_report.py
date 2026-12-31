"""Replay paired runs with a separately instrumented OpenMX build and inspect GNU gcov records."""
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import re
import shutil
import subprocess

import regression as reg


# GCC 8 leaves the functions that it outlines for OpenMP regions out of the gcov report. Without OpenMP
# every statement stays in its function. The runs that count must still reproduce the reference.
INSTRUMENTED = ('--coverage', '-fprofile-abs-path', '-fno-openmp')


def parse(stream):
    """Read gcov -b -c. Each branch number identifies one outgoing edge at a source line."""
    required, hits = set(), set()
    line = None
    for raw in stream:
        item = None
        fields = raw.split(':', 2)
        if len(fields) == 3 and fields[1].strip().isdecimal():
            line = int(fields[1])
            count = fields[0].strip().removesuffix('*')
            if not line or count == '-':
                continue
            if count not in ('#####', '=====') and not count.isdecimal():
                raise ValueError(f'Invalid coverage count at line {line}')
            item, hit = ('line', line), count.isdecimal() and int(count) > 0
        elif raw.startswith('branch '):
            match = re.fullmatch(r'branch\s+(\d+)\s+(?:never executed|taken\s+(\d+))(?:\s+\([^)]+\))?', raw.strip())
            if not match or not line:
                raise ValueError('Expected a branch count and source location')
            item, hit = ('branch', line, int(match[1])), int(match[2] or 0) > 0
        elif raw.startswith('function '):
            match = re.match(r'function (\S+) called (\d+)\b', raw)
            if not match:
                raise ValueError('Expected a function name and call count')
            item, hit = ('function', match[1]), int(match[2]) > 0
        if item is not None:
            if item in required:
                raise ValueError(f'Repeated gcov item {item}')
            required.add(item)
            if hit:
                hits.add(item)
    if not any(key[0] == 'line' for key in required):
        raise ValueError('Missing executable source lines')
    return required, hits


def require_no_teams(notes):
    """The counted objects must hold no OpenMP construct, whatever the makefile or a wrapper added."""
    table = subprocess.check_output(['nm', '-u', '-A', '-P', *(note.with_suffix('.o') for note in notes)], text=True)
    teams = sorted(set(re.findall(r'^(.*?):\s*GOMP_\w+\s+U\b', table, re.M)))
    if teams:
        raise ValueError(f'OpenMP constructs remain in {", ".join(Path(name).name for name in teams)}')


def reports(source, folder, counters=None, objects=None):
    """Use the same notes for the static inventory and every isolated case.

    The notes are beside the objects, in the source directory unless another one compiled them."""
    folder.mkdir(mode=0o700)
    objects = objects or source
    notes = sorted(objects.glob('*.gcno'))
    if not notes:
        raise ValueError('No coverage notes')
    for note in notes:
        (folder / note.name).symlink_to(note)
    if counters is None:
        require_no_teams(notes)
    else:
        data = counters / objects.relative_to('/')
        filenames = {note.name for note in notes}
        samples = sorted(data.glob('*.gcda'))
        if not samples:
            raise ValueError('No counters from the instrumented run')
        for sample in samples:
            if sample.is_symlink() or sample.with_suffix('.gcno').name not in filenames:
                raise ValueError('Unexpected coverage file')
            (folder / sample.name).symlink_to(sample)
    with (folder / 'gcov.log').open('xb') as log:
        reg.execute(['gcov', '-b', '-c', '-p', *(p.name for p in notes)], cwd=folder,
                    env=reg.single_worker_environment(folder), stdout=log, stderr=subprocess.STDOUT)
    result = {}
    pins, _ = reg.input_index()
    for report in sorted(folder.glob('*.c.gcov')):
        with report.open(encoding='utf-8', errors='replace') as stream:
            prefix, sep, path = next(stream, '').strip().partition('Source:')
            if not sep or prefix.strip().replace(' ', '') != '-:0:':
                raise ValueError(f'Missing source header in {report.name}')
            path = Path(path)
            if not path.is_relative_to(source):
                continue
            name = 'source/' + path.relative_to(source).as_posix()
            if name not in pins or reg.file_sha(path) != pins[name] or name in result:
                raise ValueError(f'Unexpected coverage origin for {name}')
            result[name] = parse(stream)
    if not result:
        raise ValueError('No C units in the coverage report')
    return result


def combine(static, cases):
    """Describe coverage for review. No outcome changes SOURCES.tsv."""
    from port2rust_pin import core

    if not static or not cases:
        raise ValueError('Expected source units and comparison cases')
    for label, passed, report in cases:
        if report is None and not passed:
            continue
        if report is None or not core.case_coverage(static, report)['complete']:
            raise ValueError(f'Inconsistent source set in {label}')
    rows = {}
    for name, (required, baseline) in static.items():
        if baseline:
            raise ValueError(f'Stale baseline counters for {name}')
        runs = []
        for label, passed, report in cases:
            if report is not None and report[name][0] != required:
                raise ValueError(f'Different static items in {label} for {name}')
            runs.append((label, passed, report[name][1] if report is not None else ()))
        result = core.execution_coverage(required, runs)
        missing = required - result['covered']
        counts = {}
        for category in ('line', 'branch', 'function'):
            counts[category] = dict(total=sum(item[0] == category for item in required),
                                    hit=sum(item[0] == category for item in result['covered']))
        rows[name] = dict(**counts, complete=result['complete'], failed=sorted(result['failed']),
                          missing=sorted(missing), failed_only=sorted(result['failed_only']),
                          unexpected=sorted(result['unexpected']))
    return rows


def write_units(folder, source, static, rows, counts, noun, *, objects=None, workers=1):
    """Combine the report of every replayed case into coverage.json. No outcome changes SOURCES.tsv."""
    def read(row):
        data = counts(row)
        report = None
        if data.is_dir() and any(data.rglob('*.gcda')):
            report = reports(source, data.parent / 'report', data, objects)
        return row['case'], 'error' not in row, report

    with ThreadPoolExecutor(min(workers, len(rows))) as pool:
        units = combine(static, list(pool.map(read, rows)))
    (folder / 'coverage.json').write_text(json.dumps(units, sort_keys=True) + '\n')
    print(f'{len(units)} {noun} measured, {sum(row["complete"] for row in units.values())} with all items reached')


def replay_batch(work, folder, source, static, requests, replay, noun, *, objects=None, workers=1):
    """Replay every request under work. Combine the counters of all replays in folder, also after a failed replay."""
    from port2rust_pin import core

    requests = list(requests)
    try:
        reg.batch_results(work, requests, replay, workers=min(workers, len(requests)))
    finally:
        rows = [json.loads(line) for line in (work / 'results.jsonl').read_bytes().splitlines()]
        if not core.case_coverage((key for key, _ in requests), (row['case'] for row in rows))['complete']:
            raise ValueError('Missing coverage replays')
        write_units(folder, source, static, rows, lambda row: work / str(row['case']) / 'counts', noun,
                    objects=objects, workers=workers)


def counted(summary, row):
    """A case counts by its own comparison, unless a check of the whole batch failed."""
    return 'error' not in row and (summary['passed'] or bool(summary['failed']))


def replayed(batches):
    """Label every saved case by batch and case. Return the requests to replay and the labels left out."""
    requests, skipped = [], []
    for index, (batch, config, summary, rows) in enumerate(batches, 1):
        for row in rows:
            label = f'{index}-{row["case"]}'
            if counted(summary, row):
                requests.append((label, (batch, config, row)))
            else:
                skipped.append(label)
    if not requests:
        raise ValueError('No compared case to replay')
    return requests, skipped


def coverage(output, pair, batches, workers, launcher=''):
    """Measure which original operations the recorded comparisons actually exercised."""
    from port2rust_pin import PIN, core

    reg.require_step()
    if workers < 1 or not batches:
        raise ValueError('Expected a positive worker count and at least one batch')
    pair = reg.private_directory(pair)
    _, digests, data = reg.checked_pair(pair / 'upstream', pair / 'rust')
    build = reg.checked_record(pair, 'build.json', dict(sources=reg.source_digest(), probe=None))
    root = reg.reference()
    reg.verify_sources(root)
    folder = reg.fresh_directory(output, pair, *batches)
    env = reg.single_worker_environment(folder)
    source = shutil.copytree(root / 'source', folder / 'source')
    link = reg.compile_observers(build['cc'], source, folder, env)
    observers = {k: reg.file_sha(folder / f'{k}.o') for k in reg.OBSERVERS}
    if observers != build['observer_objects']:
        raise ValueError('Different observer build')
    program = folder / 'instrumented'
    # The Fortran units and the omp_* calls of the C units still need the OpenMP runtime.
    reg.make_upstream(source, program, ' '.join((build['cc'], *INSTRUMENTED)), build['fc'],
                      build['libs'] + ' -lgomp', link, env)
    static = reports(source, folder / 'static')
    expected = dict(upstream=digests[0], rust=digests[1], sources=build['sources'], threads=1,
                    data=reg.data_digests(data))
    recorded = []
    for batch in batches:
        batch = reg.private_directory(batch)
        config = reg.checked_record(batch, 'configuration.json', expected)
        rows = [json.loads(line) for line in reg.artifact(batch, 'results.jsonl').read_bytes().splitlines()]
        summary = json.loads(reg.artifact(batch, 'summary.json').read_bytes())
        if (type(summary['passed']) is not bool or any(type(row['case']) is not int for row in rows)
                or not core.case_coverage(range(1, summary['count'] + 1), (r['case'] for r in rows))['complete']):
            raise ValueError('Incomplete case list')
        reg.ranked([], config['ranks'], launcher)
        recorded.append((batch, config, summary, rows))
    requests, skipped = replayed(recorded)
    (folder / 'configuration.json').write_text(json.dumps(dict(
        sources=build['sources'], upstream=digests[0], rust=digests[1], port2rust_sha256=PIN,
        instrumented=reg.file_sha(program), gcov=reg.file_sha(Path(__file__)), skipped=skipped), indent=2) + '\n')

    def replay(row, request):
        batch, config, saved = request
        name = saved['input']
        if Path(name).name != name:
            raise ValueError('Unexpected input path')
        old = reg.private_directory(batch / str(saved['case']))
        content = reg.artifact(old / 'upstream', name).read_bytes()
        row.update(input=name, input_sha256=reg.sha(content))
        if row['input_sha256'] != saved['input_sha256']:
            raise ValueError('Input changed since comparison')
        case = reg.case_directory(folder, row['case'], data)
        counters = case / 'counts'
        restart = reg.private_directory(old / 'restart') if config.get('restart') else None
        files = reg.observe(program, case / 'observed', name, content, counters=counters,
                            optimization=config['optimization'], ranks=config['ranks'], launcher=launcher,
                            restart=restart)
        for filename in files:
            if filename != 'run.log' and files[filename] != saved.get('upstream_files', {}).get(filename):
                raise ValueError(f'Instrumented {filename} differs from the numerical reference')
        runs = [reg.private_directory(old / side) for side in ('upstream', 'rust')]
        for run in runs:
            if reg.file_sha(reg.artifact(run, name)) != row['input_sha256']:
                raise ValueError('Different input in the saved pair')
        digests = [{k: reg.file_sha(reg.artifact(run, k)) for k in files} for run in runs]
        if digests[0] != saved['upstream_files']:
            raise ValueError('Original observations changed after the comparison')
        reg.compare_calculation(row, runs, *digests, config['atol'], config['rtol'], config['steps'],
                                optimization=config['optimization'], ranks=config['ranks'])
        if any(saved.get(k) != v for k, v in row.items() if k != 'case'):
            raise ValueError('Saved numerical summary differs from replay')

    replay_batch(folder, folder, source, static, requests, replay, 'units', workers=workers)
