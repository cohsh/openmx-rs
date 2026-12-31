"""Compare every file that OpenMX and the Rust program write for whole inputs, byte for byte."""
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import shutil
from time import perf_counter

import gcov_report
import regression
import unit_cases


# Both programs read the same clock and get cleared memory from tests/Port_repeatable.c. The observers of the input and
# of every SCF step write their streams beside the files of the program.
SETTINGS = dict(PORT_REPEATABLE='1', OPENMX_INPUT_SNAPSHOT='input.snapshot', OPENMX_SCF_SNAPSHOT='scf.snapshot')


def keywords(content):
    """The value of every keyword of an input. OpenMX ignores the case and uses the first line of a keyword."""
    found = {}
    for line in content.decode('latin-1').splitlines():
        words = line.split()
        if len(words) > 1 and words[0][0] not in '#<':
            found.setdefault(words[0].lower(), words[1])
    return found


def compared_runs(batch):
    """The files of the original in every matched case of an earlier output of this command."""
    rows = [json.loads(line) for line in regression.artifact(batch, 'results.jsonl').read_bytes().splitlines()]
    return [regression.private_directory(batch / str(row['case']) / 'upstream/files') for row in rows if 'error' not in row]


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


def files(output, pair, inputs, workers=1, ranks=1, launcher='', after=(), coverage=False):
    """Run both programs of a pair on every input. Trusted inputs use ../DFT_DATA19 and write below their directory."""
    from port2rust_pin import PIN

    if not inputs or workers < 1 or ranks < 1:
        raise ValueError('Specify at least one input and positive worker and rank counts')
    regression.ranked([], ranks, launcher)
    if workers > 1 or coverage:
        regression.require_step()
    pair, build, binaries, digests, data = regression.recorded_pair(pair)
    after = [regression.private_directory(batch) for batch in after]
    earlier = [run for batch in after for run in compared_runs(batch)]
    contents = [path.read_bytes() for path in inputs]
    given = [{path.name: content, **(earlier_files(earlier, content) if after else {})}
             for path, content in zip(inputs, contents)]
    folder = regression.fresh_directory(output, pair, *after)
    env = regression.single_worker_environment(folder) | SETTINGS
    (folder / 'configuration.json').write_text(json.dumps(dict(
        sources=build['sources'], port2rust_sha256=PIN, upstream=digests[0], rust=digests[1], ranks=ranks, threads=1,
        launcher=launcher, data=regression.data_digests(data), settings=SETTINGS,
        runner=regression.file_sha(regression.TOOLS / 'file_cases.py'),
        after=[regression.file_sha(batch / 'results.jsonl') for batch in after]), indent=2) + '\n')

    def observe(program, row, run, env):
        name = row['input']
        command = regression.ranked([program, name, '-nt', '1'], ranks, launcher)
        result = unit_cases.observe(command, run, env, given[row['case'] - 1], links=dict(DFT_DATA19=data))
        if ranks > 1:
            # A launcher may mix the output of its ranks.
            del result['files']['stdout.txt'], result['files']['stderr.txt']
        return result

    def ended(run, observation):
        if observation['status'] != 0 or regression.NORMAL_END not in (run / 'stdout.txt').read_bytes():
            raise ValueError(f'Incomplete original run with exit status {observation["status"]}')

    def check(row, content):
        row.update(input=inputs[row['case'] - 1].name, input_sha256=regression.sha(content))
        start = perf_counter()
        programs = dict(zip(('upstream', 'rust'), binaries))
        unit_cases.compare_case(row, folder, lambda side, run: observe(programs[side], row, run, env), ended)
        row['seconds'] = round(perf_counter() - start, 1)
        # The digests describe both runs, so one copy of the files is enough.
        shutil.rmtree(folder / str(row['case']) / 'rust')

    with ThreadPoolExecutor(1) as pool:
        if coverage:
            work = folder / 'coverage'
            work.mkdir(mode=0o700)
            instrumented = pool.submit(gcov_report.instrumented, work, build, regression.single_worker_environment(work))
        try:
            regression.batch_results(folder, enumerate(contents, 1), check, workers=min(workers, len(inputs)))
        finally:
            if coverage:
                source, program = instrumented.result()

                def replay(row, run, env):
                    observation = observe(program, row, run, env)
                    shutil.rmtree(run / 'files')
                    return observation

                unit_cases.count_lines(folder, source, env, replay, workers)
