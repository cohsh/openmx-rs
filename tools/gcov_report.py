"""Replay paired runs with a separately instrumented OpenMX build and inspect GNU gcov records."""
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import re
import shutil
import subprocess

import regression as reg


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


def reports(source, folder, counters=None):
    """Use the same notes for the static inventory and every isolated case."""
    folder.mkdir(mode=0o700)
    notes = sorted(source.glob('*.gcno'))
    if not notes:
        raise ValueError('No coverage notes')
    for note in notes:
        (folder / note.name).symlink_to(note)
    if counters is not None:
        data = counters / source.relative_to('/')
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


def include_outlining_status(source, units):
    """Some gcov versions omit functions that the OpenMP compiler outlines."""
    for name, row in units.items():
        path = source / Path(name).relative_to('source')
        if re.search(rb'(?m)^[ \t]*#[ \t]*pragma\s+omp\s+parallel\b', path.read_bytes()):
            # Even the presence of an outlined function cannot establish that
            # all regions were recorded. Demand a separate review of the teams.
            row['openmp_review'] = True
            row['complete'] = False


def coverage(output, pair, batches, workers):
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
    reg.make_upstream(source, program, build['cc'] + ' --coverage -fprofile-abs-path', build['fc'],
                      build['libs'], link, env)
    static = reports(source, folder / 'static')
    expected = dict(upstream=digests[0], rust=digests[1], sources=build['sources'], ranks=1, threads=1,
                    data=reg.data_digests(data))
    requests = []
    for index, batch in enumerate(batches, 1):
        batch = reg.private_directory(batch)
        config = reg.checked_record(batch, 'configuration.json', expected)
        rows = [json.loads(line) for line in reg.artifact(batch, 'results.jsonl').read_bytes().splitlines()]
        summary = json.loads(reg.artifact(batch, 'summary.json').read_bytes())
        if (type(summary['passed']) is not bool or any(type(row['case']) is not int for row in rows)
                or not core.case_coverage(range(1, summary['count'] + 1), (r['case'] for r in rows))['complete']):
            raise ValueError('Incomplete case list')
        for row in rows:
            requests.append((f'{index}-{row["case"]}', (batch, config, summary['passed'], row)))
    (folder / 'configuration.json').write_text(json.dumps(dict(
        sources=build['sources'], upstream=digests[0], rust=digests[1], port2rust_sha256=PIN,
        instrumented=reg.file_sha(program), gcov=reg.file_sha(Path(__file__))), indent=2) + '\n')

    def replay(row, request):
        batch, config, passed, saved = request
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
        files = reg.observe(program, case / 'observed', name, content, counters=counters,
                            optimization=config['optimization'])
        for filename in files:
            if filename.endswith('.snapshot') and files[filename] != saved.get('upstream_files', {}).get(filename):
                raise ValueError(f'Instrumented {filename} differs from the numerical reference')
        if not passed or 'error' in saved:
            raise ValueError('Original batch failed')
        runs = [reg.private_directory(old / side) for side in ('upstream', 'rust')]
        for run in runs:
            if reg.file_sha(reg.artifact(run, name)) != row['input_sha256']:
                raise ValueError('Different input in the saved pair')
        digests = [{k: reg.file_sha(reg.artifact(run, k)) for k in files} for run in runs]
        if digests[0] != saved['upstream_files']:
            raise ValueError('Original observations changed after the comparison')
        reg.compare_calculation(row, runs, *digests, config['atol'], config['rtol'], config['steps'],
                                optimization=config['optimization'])
        if any(saved.get(k) != v for k, v in row.items() if k != 'case'):
            raise ValueError('Saved numerical summary differs from replay')

    try:
        reg.batch_results(folder, requests, replay, workers=min(workers, len(requests)))
    finally:
        def read(row):
            case = folder / row['case']
            counts = case / 'counts'
            report = reports(source, case / 'report', counts) if counts.is_dir() and any(counts.rglob('*.gcda')) else None
            return row['case'], 'error' not in row, report

        rows = [json.loads(line) for line in (folder / 'results.jsonl').read_bytes().splitlines()]
        if not core.case_coverage((key for key, _ in requests), (row['case'] for row in rows))['complete']:
            raise ValueError('Missing coverage replays')
        with ThreadPoolExecutor(min(workers, len(rows))) as pool:
            units = combine(static, list(pool.map(read, rows)))
        include_outlining_status(source, units)
        (folder / 'coverage.json').write_text(json.dumps(units, sort_keys=True) + '\n')
        print(f'{len(units)} units measured, {sum(r["complete"] for r in units.values())} with all items reached')
