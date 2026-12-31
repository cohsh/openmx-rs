"""Replay paired runs with a separately instrumented OpenMX build and inspect GNU gcov records."""
from itertools import count
import json
from pathlib import Path
from queue import Empty, SimpleQueue
import re
import shutil
import subprocess

import regression as reg


# The options that the instrumented build adds to those of the compared build.
INSTRUMENTED = ('--coverage', '-fprofile-abs-path')


def parse(stream):
    """Read gcov -b -c. Return all items, the reached ones and the lines of which the run left a part.

    Each branch number identifies one outgoing edge at a source line. gcov marks a reached line with an asterisk if it
    holds a part that never ran, for example the statement behind a condition that was never true.
    For the functions that several units include from one Fortran template, gcov prints the sum of their lines and then,
    between lines of hyphens, every function with its name. The items of these functions replace those of the sum.
    """
    required, hits, partial = set(), set(), set()
    line, function = None, ()
    for raw in stream:
        if raw.rstrip() == '------------------':
            raw = next(stream, '')
            name = re.fullmatch(r'(\S+):\n', raw)
            function = name.groups() if name else ()
            if name:
                continue
        item = None
        fields = raw.split(':', 2)
        if len(fields) == 3 and fields[1].strip().isdecimal():
            line = int(fields[1])
            count = fields[0].strip().removesuffix('*')
            if not line or count == '-':
                continue
            if count not in ('#####', '=====') and not count.isdecimal():
                raise ValueError(f'Invalid coverage count at line {line}')
            item, hit = ('line', line, *function), count.isdecimal() and int(count) > 0
            if function:
                for items in required, hits, partial:
                    items.discard(('line', line))
            if hit and '*' in fields[0]:
                partial.add(item)
        elif raw.startswith('branch '):
            match = re.fullmatch(r'branch\s+(\d+)\s+(?:never executed|taken\s+(\d+))(?:\s+\([^)]+\))?', raw.strip())
            if not match or not line:
                raise ValueError('Expected a branch count and source location')
            item, hit = ('branch', line, int(match[1]), *function), int(match[2] or 0) > 0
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
    return required, hits, partial


def show_regions(note):
    """Let gcov report the functions that GCC outlines for OpenMP regions.

    The notes of an object mark these functions as artificial, and gcov leaves such functions out. The mark is the
    word after the name of a function, which ends with one to four zero bytes.
    """
    data = note.read_bytes()
    shown, count = re.subn(rb'(\._omp_fn\.\d+\0{1,4})[\0\1](?=\0{3})', rb'\1\0', data)
    if count != data.count(b'._omp_fn.'):
        raise ValueError(f'Unexpected record of an OpenMP region in {note.name}')
    if shown != data:
        note.write_bytes(shown)


def instrumented_compilers(*compilers):
    """Commands that also write the notes and the counters for gcov."""
    return [' '.join((compiler, *INSTRUMENTED)) for compiler in compilers]


def reports(source, folder, counters=None):
    """Use the same notes, which lie beside the objects, for the static inventory and every isolated case."""
    folder.mkdir(mode=0o700)
    notes = sorted(source.glob('*.gcno'))
    if not notes:
        raise ValueError('No coverage notes')
    for note in notes:
        (folder / note.name).symlink_to(note)
    if counters is None:
        for note in notes:
            show_regions(note)
    else:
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
    for report in sorted(folder.glob('*.gcov')):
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
        raise ValueError('No upstream units in the coverage report')
    return result


def identity(items):
    """The digest by which separate records show that they count the same items of a unit."""
    return reg.sha(json.dumps(sorted(items)).encode())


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
    for name, (required, baseline, _) in static.items():
        if baseline:
            raise ValueError(f'Stale baseline counters for {name}')
        partial = lines = {item for item in required if item[0] == 'line'}
        runs = []
        for label, passed, report in cases:
            if report is not None and report[name][0] != required:
                raise ValueError(f'Different static items in {label} for {name}')
            runs.append((label, passed, report[name][1] if report is not None else ()))
            if passed:
                partial = partial & (report[name][2] | lines - report[name][1])
        result = core.execution_coverage(required, runs)
        missing = required - result['covered']
        counts = {}
        for category in ('line', 'branch', 'function'):
            counts[category] = dict(total=sum(item[0] == category for item in required),
                                    hit=sum(item[0] == category for item in result['covered']))
        rows[name] = dict(items=identity(required), **counts, complete=result['complete'], failed=sorted(result['failed']),
                          missing=sorted(missing), partial=sorted(partial & result['covered']),
                          failed_only=sorted(result['failed_only']),
                          unexpected=sorted(result['unexpected']))
    return rows


def merge(first, second, output):
    """Add the counters of two directories with the tool of GCC."""
    reg.execute(['gcov-tool', 'merge', '-o', output, first, second])


class Counters:
    """Add the counters of separate runs, so that gcov reads one set for any number of runs."""

    def __init__(self, folder):
        folder.mkdir(mode=0o700)
        self.folder, self.numbers = folder, count(1)
        self.sums = {True: SimpleQueue(), False: SimpleQueue()}

    def add(self, run, matched=True):
        """Take over the directory of one run. Several threads can do this at once, each with a partial sum."""
        sums = self.sums[matched]
        if not any(run.rglob('*.gcda')):
            if matched:
                raise ValueError('No counters from the instrumented run')
            return
        try:
            partial = sums.get_nowait()
        except Empty:
            sums.put(run)
            return
        output = self.folder / str(next(self.numbers))
        merge(partial, run, output)
        shutil.rmtree(partial)
        shutil.rmtree(run)
        sums.put(output)

    def total(self, matched=True):
        """The sum of all matched or of all failed runs, if there is one."""
        sums = self.sums[matched]
        while sums.qsize() > 1:
            self.add(sums.get(), matched)
        return None if sums.empty() else sums.get()


def write_units(folder, source, static, counters, failed, noun):
    """Write the lines that the matched cases and only the failed cases reached. No outcome changes SOURCES.tsv."""
    def read(matched):
        total = counters.total(matched)
        return None if total is None else reports(source, counters.folder / f'report-{matched}', total)

    matched = read(True)
    cases = [] if matched is None else [('matched', True, matched)]
    # The sum of the failed runs stands beside the first of them.
    cases += [(label, False, None if number else read(False)) for number, label in enumerate(failed)]
    units = combine(static, cases)
    (folder / 'coverage.json').write_text(json.dumps(units, sort_keys=True) + '\n')
    print(f'{len(units)} {noun} measured, {sum(row["complete"] for row in units.values())} with all items reached')


def unreached(records):
    """The items of each unit that no matched case of these coverage records reached, and the lines that ran in part."""
    from port2rust_pin import core

    units = {}
    for path in records:
        for name, unit in json.loads(path.read_bytes()).items():
            units.setdefault(name, []).append(
                (str(path), unit['items'], *(set(map(tuple, unit[key])) for key in ('missing', 'partial'))))
    result = {}
    for name, found in units.items():
        if len({items for _, items, *_ in found}) > 1:
            raise ValueError(f'The records count different items of {name}')
        first = found[0][2]
        runs = [(path, True, first - missing) for path, _, missing, _ in found]
        left = set(core.execution_coverage(first, runs)['unreached'])
        in_part = set.intersection(*(missing | partial for *_, missing, partial in found)) - left
        if len(found) > 1:
            # Each record may lack another part of a line. Together they ran it whole if every branch was taken in one.
            in_part &= {('line', item[1], *item[3:]) for item in left if item[0] == 'branch'}
        result[name] = left, in_part
    return result


def spans(numbers):
    """Write sorted numbers as single numbers and ranges."""
    runs = []
    for n in numbers:
        if runs and runs[-1][1] == n - 1:
            runs[-1][1] = n
        else:
            runs.append([n, n])
    return ', '.join(str(a) if a == b else f'{a}-{b}' for a, b in runs)


def remaining(records, units=()):
    """Rank the units without a recorded comparison by the lines that these coverage records leave unreached.

    The columns are the number of these lines, of the lines that ran only in part and of the upstream lines, the sum of
    the latter so far and both kinds of line numbers. For named units, print these lines of the original instead.
    """
    from update_progress import read_inventory

    # A line of a template counts while one of the functions that include it has not reached it.
    left = {name: [sorted({item[1] for item in items if item[0] == 'line'}) for items in found]
            for name, found in unreached(records).items()}
    if units:
        for name in units:
            text = reg.upstream_bytes(reg.reference(), name).decode('latin-1').splitlines()
            whole, part = left[name]
            print(f'{name}: {len(whole)} lines, {len(part)} in part')
            for n in sorted({*whole, *part}):
                print(f'{n:6}{" " if n in whole else "*"} {text[n - 1]}')
        return
    with (reg.PACKAGE / 'SOURCES.tsv').open(encoding='utf-8', newline='') as stream:
        inventory = read_inventory(stream)
    ranked = sorted((*map(len, left[name]), -int(rows[0]['upstream_lines']), name) for name, rows in inventory.items()
                    if name in left and rows[0]['port_status'] != 'differential_verified')
    total = 0
    for count, parts, size, name in ranked:
        total -= size
        whole, part = map(spans, left[name])
        print(f'{count:6} {parts:6} {-size:6} {total:7} {name} {whole}{" * " * bool(part)}{part}')


def replay_batch(work, folder, source, static, requests, replay, noun, *, workers=1):
    """Replay every request under work. Combine the counters of all replays in folder, also after a failed replay."""
    from port2rust_pin import core

    requests = list(requests)
    counters = Counters(work / 'sums')

    def measured(row, request):
        matched = False
        try:
            replay(row, request)
            matched = True
        finally:
            counters.add(work / str(row['case']) / 'counts', matched)

    try:
        reg.batch_results(work, requests, measured, workers=min(workers, len(requests)))
    finally:
        rows = [json.loads(line) for line in (work / 'results.jsonl').read_bytes().splitlines()]
        if not core.case_coverage((key for key, _ in requests), (row['case'] for row in rows))['complete']:
            raise ValueError('Missing coverage replays')
        write_units(folder, source, static, counters, [row['case'] for row in rows if 'error' in row], noun)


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


def instrumented(pair, build):
    """The original that `build --coverage` added to a pair, and the source tree of its objects."""
    program = reg.artifact(pair, 'instrumented')
    if reg.file_sha(program) != build['binaries'].get('instrumented'):
        raise ValueError('The instrumented original differs from the build record')
    return program, pair / 'coverage/source'


def coverage(output, pair, batches, workers, launcher=''):
    """Measure which original operations the recorded comparisons actually exercised."""
    from port2rust_pin import PIN, core

    reg.require_step()
    if workers < 1 or not batches:
        raise ValueError('Expected a positive worker count and at least one batch')
    pair, build, _, digests, data = reg.recorded_pair(pair)
    program, source = instrumented(pair, build)
    folder = reg.fresh_directory(output, pair, *batches)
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
        files = reg.observe(program, case / 'observed', name, content, counters=counters,
                            optimization=config['optimization'], ranks=config['ranks'], launcher=launcher)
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
