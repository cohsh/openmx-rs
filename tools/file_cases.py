"""Compare every file that OpenMX and the Rust program write for whole inputs, byte for byte."""
import json
from pathlib import Path
import shutil
from time import perf_counter

import gcov_report
from input_cases import keywords
import regression
import unit_cases


# Both programs read the same clock and get cleared memory from tests/Port_repeatable.c. The observers of the input and
# of every SCF step write their streams beside the files of the program.
SETTINGS = dict(PORT_REPEATABLE='1', OPENMX_INPUT_SNAPSHOT='input.snapshot', OPENMX_SCF_SNAPSHOT='scf.snapshot')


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
    """The files that an input finds in its directory: those in the directory with the name of the input."""
    folder = path.with_suffix('')
    return {found.relative_to(folder).as_posix(): found for found in sorted(folder.rglob('*'))
            if found.is_symlink() or found.is_file()}


def blocked(output, batch, names=()):
    """Write copies of compared inputs that each cannot open one file of their run, neither to read nor to write it.

    Beside the input, a link into a directory that does not exist takes the place of that file.
    """
    batch = regression.private_directory(batch)
    runs = [(row, run) for row, run in compared_runs(batch) if not names or row['input'] in names]
    if not runs or not {*names} <= {row['input'] for row, _ in runs}:
        raise ValueError('Name matched inputs of the batch')
    folder = regression.fresh_directory(output, batch)
    for row, run in runs:
        content = regression.artifact(run, row['input']).read_bytes()
        for path in map(Path, row['observation']['files']):
            if path.parts[0] == 'files' and path.name not in (row['input'], *SETTINGS.values()):
                place = folder / '-'.join((Path(row['input']).stem, *path.parts[1:]))
                link = place / path.relative_to('files')
                link.parent.mkdir(mode=0o700, parents=True)
                link.symlink_to('absent/file')
                (folder / f'{place.name}.dat').write_bytes(content)


def files(output, pair, inputs, workers=1, ranks=1, launcher='', after=(), coverage=False, stops=False,
          start_within=None, discard=False):
    """Run both programs of a pair on every input. Trusted inputs use ../DFT_DATA19 and write below their directory.

    A run finds the files in the directory with the name of its input. With `stops`, OpenMX may also end a calculation
    early itself, for example because it refuses the input. An input can select an alternative source unit if the pair
    holds these units. With `coverage` the original is the one of the pair that counts its lines.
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
    given = [{**(earlier_files(earlier, content) if after else {}), **beside(path), path.name: content}
             for path, content in zip(inputs, contents)]
    folder = regression.fresh_directory(output, pair, *after)
    env = regression.single_worker_environment(folder) | SETTINGS
    (folder / 'configuration.json').write_text(json.dumps(dict(
        sources=build['sources'], port2rust_sha256=PIN, upstream=regression.file_sha(programs['upstream']),
        rust=digests[1], probe=build.get('probe'), coverage=coverage, ranks=ranks, threads=1, launcher=launcher,
        data=regression.data_digests(data), settings=SETTINGS, stops=stops,
        runner=regression.file_sha(regression.TOOLS / 'file_cases.py'),
        after=[regression.file_sha(batch / 'results.jsonl') for batch in after]), indent=2) + '\n')

    counters = gcov_report.Counters(folder / 'counts') if coverage else None

    def observe(program, row, run, env):
        name = row['input']
        command = regression.ranked([program, name, '-nt', '1'], ranks, launcher)
        result = unit_cases.observe(command, run, env, given[row['case'] - 1], links=dict(DFT_DATA19=data))
        if ranks > 1:
            # A launcher may mix the output of its ranks.
            del result['files']['stdout.txt'], result['files']['stderr.txt']
        return result

    def check(row, content):
        variant = variants[row['case'] - 1]

        def ended(run, observation):
            status, output = observation['status'], (run / 'stdout.txt').read_bytes()
            if variant:
                row['entries'] = output.count(f'ENTER {variant} '.encode())
            if status == 0 and regression.NORMAL_END in output:
                return
            # A signal gives a negative status, or one of at least 128 through a launcher.
            if not stops or not 0 <= status < 128:
                raise ValueError(f'Incomplete original run with exit status {status}')
            row['stopped'] = True

        row.update(input=inputs[row['case'] - 1].name, input_sha256=regression.sha(content))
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
