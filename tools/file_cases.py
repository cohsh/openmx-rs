"""Compare every file that OpenMX and the Rust program write for whole inputs, byte for byte."""
import json
import os
from pathlib import Path
import re
import shlex
import shutil
from time import perf_counter

from compare_scf import rank_files
import gcov_report
from input_cases import COMMANDS, keywords
import regression
import unit_cases


# The observers of the input and of every SCF step write these streams beside the files of the program.
SNAPSHOTS = ('input.snapshot', 'scf.snapshot')
SETTINGS = dict(OPENMX_INPUT_SNAPSHOT=SNAPSHOTS[0], OPENMX_SCF_SNAPSHOT=SNAPSHOTS[1])
# A run finds a copy of this script as ./openmx. The program itself lies one directory up.
RUNNER = regression.PACKAGE / 'tests/Port_run.sh'
# An input can give the command line of the programs itself. There, INPUT stands for its name.
ARGUMENTS = re.compile(r'^[ \t]*Port\.Arguments\b(.*)$', re.M | re.I)
# An infinity or NaN in a stream of the observers, which print the bits of every number.
NOT_FINITE = re.compile(rb' [7f]ff[0-9a-f]{13}\n')


def command_line(name, content):
    """The arguments of both programs: those that the input gives, or its name and one thread."""
    given = ARGUMENTS.search(content.decode('latin-1'))
    return [name if word == 'INPUT' else word for word in shlex.split(given[1] if given else 'INPUT -nt 1')]


def compared_runs(batch):
    """Every matched case of an earlier output of `files`, with the directory of the files of the original."""
    rows = [json.loads(line) for line in regression.artifact(batch, 'results.jsonl').read_bytes().splitlines()]
    return [(row, regression.private_directory(batch / str(row['case']) / 'upstream/files'))
            for row in rows if 'error' not in row]


def earlier_files(runs, content):
    """Find what an input continues from in earlier runs: its restart directory and the files of its two leads."""
    values = keywords(content)
    names = [f'{values.get("scf.restart.filename", values.get("system.name"))}_rst',
             values.get('negf.filename.hks.l'), values.get('negf.filename.hks.r')]
    found = {}
    for name in filter(None, dict.fromkeys(names)):
        sources = [run / name for run in runs if (run / name).exists()]
        if len(sources) > 1:
            raise ValueError(f'Several earlier runs wrote {name}')
        for source in sources:
            for path in [source] if source.is_file() else sorted(source.rglob('*')):
                if path.is_file():
                    found[path.relative_to(source.parent).as_posix()] = path
    if not found:
        raise ValueError('No earlier run wrote a file that this input reads')
    return found


def beside(path):
    """The files that an input finds in its directory: those in the directory with the name of the input.

    A link stands for a file that cannot be opened, so it must not lead to one.
    """
    folder = path.with_suffix('')
    files = {found.relative_to(folder).as_posix(): found for found in sorted(folder.rglob('*'))
             if found.is_symlink() or found.is_file()}
    if any(found.is_symlink() and found.exists() for found in files.values()):
        raise ValueError(f'Expected no link to a file beside {path.name}')
    return files


def blocked(output, batch, names=()):
    """Write copies of compared inputs that each cannot open one file of their run, neither to read nor to write it.

    The files that a run found beside its input stay as this run left them, and so do its commands and observations.
    """
    batch = regression.private_directory(batch)
    runs = [(row, run) for row, run in compared_runs(batch) if not names or row['input'] in names]
    if not runs or not {*names} <= {row['input'] for row, _ in runs}:
        raise ValueError('Name matched inputs of the batch')
    folder = regression.fresh_directory(output, batch)
    for row, run in runs:
        found = {name: run / name for name in row.get('found', ())}
        for path in map(Path, row['observation']['files']):
            if path.parts[0] != 'files' or path.parts[1] in (row['input'], COMMANDS) or path.name.startswith(SNAPSHOTS):
                continue
            case = '-'.join((Path(row['input']).stem, *path.parts[1:]))
            while (folder / case).exists():
                case += '-'
            regression.place_files(folder, {f'{case}.dat': regression.artifact(run, row['input'])})
            regression.place_files(folder / case, {**found, path.relative_to('files').as_posix(): None})


def files(output, pair, inputs, workers=1, ranks=1, launcher='', after=(), coverage=False, stops=False,
          start_within=None, discard=False, memory=0):
    """Run both programs of a pair on every input. Trusted inputs use ../DFT_DATA19 and write below their directory.

    A run finds the files in the directory with the name of its input, and its own program through ./openmx. Both
    programs read the same clock, and every byte of new memory is `memory` (tests/Port_repeatable.c). With `stops`,
    OpenMX may also end without a finished calculation, for example because it refuses the input. An input can select an
    alternative source unit if the pair holds these units. With `coverage` the original is the one of the pair that
    counts its lines.
    """
    from port2rust_pin import PIN
    from variant_probes import selected

    if not inputs or workers < 1 or ranks < 1:
        raise ValueError('Specify at least one input and positive worker and rank counts')
    regression.ranked([], ranks, launcher)
    if workers > 1 or coverage:
        regression.require_step()
    contents = [path.read_bytes() for path in inputs]
    variants = [selected(content) for content in contents]
    pair, build, binaries, digests, data = regression.recorded_pair(
        pair, ['variants'] if any(variants) else [None, 'variants'])
    programs = dict(zip(('upstream', 'rust'), binaries))
    if coverage:
        programs['upstream'], source = gcov_report.instrumented(pair, build)
    after = [regression.private_directory(batch) for batch in after]
    earlier = [run for batch in after for _, run in compared_runs(batch)]
    found = [beside(path) for path in inputs]
    given = [{**(earlier_files(earlier, content) if after else {}), **files, path.name: content}
             for path, content, files in zip(inputs, contents, found)]
    if any('openmx' in files for files in given):
        raise ValueError('A run already has a file named openmx')
    folder = regression.fresh_directory(output, pair, *after)
    runner = folder / 'openmx'
    shutil.copyfile(RUNNER, runner)
    runner.chmod(0o700)
    settings = dict(SETTINGS, PORT_REPEATABLE=str(memory))
    env = regression.single_worker_environment(folder) | settings
    env['PATH'] = os.pathsep.join((COMMANDS, env['PATH']))
    if ranks > 1:
        env['PORT_RANKS'] = '1'
    streams = [f'stdout.{rank}.txt' if ranks > 1 else 'stdout.txt' for rank in range(ranks)]
    (folder / 'configuration.json').write_text(json.dumps(dict(
        sources=build['sources'], port2rust_sha256=PIN, upstream=regression.file_sha(programs['upstream']),
        rust=digests[1], probe=build.get('probe'), coverage=coverage, ranks=ranks, threads=1, launcher=launcher,
        data=regression.data_digests(data), settings=settings, stops=stops,
        runner=regression.file_sha(regression.TOOLS / 'file_cases.py'),
        after=[regression.file_sha(batch / 'results.jsonl') for batch in after]), indent=2) + '\n')

    counters = gcov_report.Counters(folder / 'counts') if coverage else None

    def observe(program, row, run, env):
        command = regression.ranked(['./openmx', *row['arguments']], ranks, launcher)
        result = unit_cases.observe(command, run, env, given[row['case'] - 1],
                                    links={'DFT_DATA19': data, 'program': program, 'files/openmx': runner})
        if ranks > 1:
            # The launcher itself writes here.
            del result['files']['stdout.txt'], result['files']['stderr.txt']
        return result

    def check(row, content):
        variant = variants[row['case'] - 1]

        def ended(run, observation):
            status = observation['status']
            if not all((run / stream).is_file() for stream in streams):
                raise ValueError(f'Not every rank started. The launcher ended with status {status}')
            output = (run / streams[0]).read_bytes()
            # The processes of the run and those that they started.
            statuses = {status, *(int(line.split()[0]) for path in run.glob('ends*.txt')
                                  for line in path.read_bytes().splitlines())}
            snapshots = [path for name in SNAPSHOTS for path in rank_files(run / 'files' / name, ranks)]
            if not statuses.isdisjoint(regression.OBSERVER_FAILURES):
                raise ValueError('An observer could not record the original')
            if any(NOT_FINITE.search(path.read_bytes()) for path in snapshots if path.is_file()):
                raise ValueError('The original computed a number that is not finite')
            if variant:
                row['entries'] = output.count(f'ENTER {variant} '.encode())
            # A run may hold several calculations. The last one tells how it ended.
            if statuses == {0} and output.rfind(regression.NORMAL_END) > output.rfind(regression.START):
                if not all(path.is_file() for path in snapshots):
                    raise ValueError('The observers recorded nothing')
                if variant and not row['entries']:
                    raise ValueError(f'The original never entered {variant}')
                return
            # A signal gives a status of at least 128.
            if not stops or not 0 <= min(statuses) <= max(statuses) < 128 or not output.strip():
                raise ValueError(f'Incomplete original run with exit status {status}')
            # The last message usually tells why.
            row['stopped'] = next(filter(None, reversed(output.decode('latin-1').split('\n'))))

        name = inputs[row['case'] - 1].name
        row.update(input=name, input_sha256=regression.sha(content), arguments=command_line(name, content),
                   found=[*found[row['case'] - 1]])
        start = perf_counter()
        unit_cases.compare_case(row, folder, lambda side, run, env: observe(programs[side], row, run, env), ended,
                                env | ({'PORT_SOURCE_VARIANT': variant} if variant else {}), counters)
        row['seconds'] = round(perf_counter() - start, 1)
        # The digests describe both runs, so one copy of equal files is enough, or none if no later run reads them.
        for side in ('rust', 'upstream')[:1 + discard]:
            shutil.rmtree(folder / str(row['case']) / side)

    try:
        regression.batch_results(folder, enumerate(contents, 1), check, workers=min(workers, len(inputs)),
                                 start_within=start_within)
    finally:
        if coverage:
            unit_cases.count_lines(folder, source, counters)
