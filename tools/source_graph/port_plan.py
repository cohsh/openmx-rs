"""List units by state or inspect one exact upstream path without running the translator."""
import argparse
from collections import defaultdict
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import regenerate
from command_archive import require_assertions
from site_environment import SOURCES
from source_text import place, tokens
from unit_connection import EXPORTED_FUNCTION, EXPORTED_STATIC, FOREIGN_FUNCTION
from update_progress import STATES, read_inventory


def regeneration(upstream, paths):
    """Report the full scope of the generator's selectors, including other files with the same stem."""
    selectors = sorted({Path(path).stem for _, _, _, path in regenerate.product_plan(regenerate.targets())
                        if path in paths})
    requests = []
    if selectors:
        for target, key, source, path in regenerate.product_plan(regenerate.chosen(selectors)):
            request = dict(group=target.group, target=target.name, connector=target.connector,
                           unit=key, input=source, output=path, from_header=source in target.headers,
                           connector_options=list(target.options), connect_log=target.connect_log().as_posix())
            if not request['from_header']:
                request.update(frontend_options=list(target.frontend_options(key)),
                               frontend_log=target.frontend_log(key).as_posix(),
                               generation_record=target.generation_path(key).as_posix())
            requests.append(request)
    return dict(selectors=selectors, requests=requests,
                additional_inputs=sorted({row['input'] for row in requests} - {upstream}))


def references(text, imports):
    """First direct call site of each imported name and uses of generated global storage."""
    calls, storage = {}, set()
    previous = word = ''
    start = 0
    for offset, lexeme in tokens(text):
        if lexeme == '(' and word in imports and previous not in ('fn', '.') and word not in calls:
            calls[word] = place(text, start)[0]
        if previous == 'CGlobals' and word == '::':
            storage.add(lexeme)
        previous, word, start = word, lexeme, offset
    return calls, storage


def symbols(path):
    text = regenerate.destination(path).read_text()
    return text, set(EXPORTED_FUNCTION.findall(text)), set(FOREIGN_FUNCTION.findall(text))


def dependencies(selected, paths):
    """Match declarations and actual uses to candidate providers in mapped Rust files."""
    focus = {path: symbols(path) for path in sorted(selected)}
    uses = {path: references(text, imports) for path, (text, _, imports) in focus.items()}
    result = {path: dict(callers={}, callees={}, shared_globals={}, overlapping_exports={}) for path in focus}
    for path in sorted(paths):
        text, exports, imports = focus[path] if path in focus else symbols(path)
        statics = set(EXPORTED_STATIC.findall(text))
        for name, row in result.items():
            if name == path:
                continue
            _, functions, _ = focus[name]
            calls, storage = uses[name]
            if shared := storage & statics:
                row['shared_globals'][path] = sorted(shared)
            if overlap := functions & exports:
                row['overlapping_exports'][path] = sorted(overlap)
            if used := calls.keys() & exports:
                row['callees'][path] = {key: calls[key] for key in sorted(used)}
            if possible := functions & imports:
                callers, _ = references(text, possible)
                if callers:
                    row['callers'][path] = callers
    return result


def describe(inventory, upstream):
    rows = inventory[upstream]
    paths = {row['local_file'] for row in rows}
    inputs = defaultdict(set)
    for source, entries in inventory.items():
        for entry in entries:
            inputs[entry['local_file']].add(source)
    rust = {name for name in inputs if name.endswith('.rs')}
    return dict(upstream_file=upstream, upstream_sha256=rows[0]['upstream_sha256'],
                upstream_lines=int(rows[0]['upstream_lines']), port_status=rows[0]['port_status'],
                local_files=sorted(paths),
                shared_inputs={path: sorted(inputs[path] - {upstream}) for path in sorted(paths)
                               if len(inputs[path]) > 1},
                regeneration=regeneration(upstream, paths),
                scope='Selectors can expand to other inputs. Review all requests before regenerating. '
                      'Dependencies are name matches in mapped Rust files. Line numbers give the first direct '
                      'call to a declared function. Linkage, conditional builds, indirect calls and runtime '
                      'reachability require separate checks.',
                dependency_candidates=dependencies(paths & rust, rust))


def main(argv=None):
    require_assertions()
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument('--status', choices=STATES, help='list matching upstream units once each as TSV')
    action.add_argument('upstream', nargs='?', help='exact SOURCES.tsv path, e.g. source/DFT.c, for a JSON report')
    args = parser.parse_args(argv)
    with SOURCES.open(encoding='utf-8', newline='') as stream:
        inventory = read_inventory(stream)
    if args.status:
        print('upstream_file\tupstream_lines\tport_status\tlocal_files')
        for name, rows in inventory.items():
            if rows[0]['port_status'] == args.status:
                print(name, rows[0]['upstream_lines'], args.status,
                      ','.join(sorted({row['local_file'] for row in rows})), sep='\t')
    elif args.upstream not in inventory:
        parser.error('use an exact upstream_file path from SOURCES.tsv')
    else:
        print(json.dumps(describe(inventory, args.upstream), indent=2))


if __name__ == '__main__':
    main()
