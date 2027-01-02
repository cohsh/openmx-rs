"""List units by state or inspect exact upstream paths together without running the translator."""
import argparse
from collections import defaultdict
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import regenerate
import cluster_matrices
import stress_providers
import wannier_providers
from command_archive import require_assertions
from site_environment import SOURCES
from source_text import place, tokens
from unit_connection import EXPORTED_FUNCTION, EXPORTED_STATIC, FOREIGN_FUNCTION
from update_progress import STATES, read_inventory


def regeneration(upstreams, paths):
    """Report the full scope of the generator's selectors, including other files with the same stem."""
    paths = paths | {str(Path(path).with_name(owner + '.rs')) for path in paths
                     for owner in (cluster_matrices.provider(Path(path).stem), *stress_providers.providers(Path(path).stem))
                     if owner}
    selectors = sorted(wannier_providers.together({
        Path(path).stem for _, _, _, path in regenerate.product_plan(regenerate.targets()) if path in paths}))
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
                additional_inputs=sorted({row['input'] for row in requests} - set(upstreams)))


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


def symbols(path, wanted=None):
    """Read one file and scan for direct calls at most once across all selected providers."""
    text = regenerate.destination(path).read_text()
    imports = set(FOREIGN_FUNCTION.findall(text))
    if wanted is not None:
        imports.intersection_update(wanted)
    calls, storage = references(text, imports) if imports or wanted is None else ({}, set())
    return set(EXPORTED_FUNCTION.findall(text)), set(EXPORTED_STATIC.findall(text)), calls, storage


def dependencies(selected, paths):
    """Match declarations and actual uses to candidate providers in mapped Rust files."""
    focus = {path: symbols(path) for path in sorted(selected)}
    wanted = set().union(*(exports for exports, _, _, _ in focus.values()))
    result = {path: dict(callers={}, callees={}, shared_globals={}, overlapping_exports={}) for path in focus}
    for path in sorted(paths):
        exports, statics, incoming, _ = focus[path] if path in focus else symbols(path, wanted)
        for name, row in result.items():
            if name == path:
                continue
            functions, _, calls, storage = focus[name]
            if shared := storage & statics:
                row['shared_globals'][path] = sorted(shared)
            if overlap := functions & exports:
                row['overlapping_exports'][path] = sorted(overlap)
            if used := calls.keys() & exports:
                row['callees'][path] = {key: calls[key] for key in sorted(used)}
            if not functions.isdisjoint(incoming):
                row['callers'][path] = {key: line for key, line in incoming.items() if key in functions}
    return result


def describe(inventory, upstreams):
    """Keep per-source provenance and share the dependency scan and generation plan."""
    inputs = defaultdict(set)
    for source, entries in inventory.items():
        for entry in entries:
            inputs[entry['local_file']].add(source)
    paths, units = set(), []
    for upstream in upstreams:
        rows = inventory[upstream]
        local = sorted({row['local_file'] for row in rows})
        paths.update(local)
        units.append(dict(upstream_file=upstream, upstream_sha256=rows[0]['upstream_sha256'],
                          upstream_lines=int(rows[0]['upstream_lines']), port_status=rows[0]['port_status'],
                          local_files=local,
                          shared_inputs={path: sorted(inputs[path] - {upstream}) for path in local
                                         if len(inputs[path]) > 1}))
    rust = {name for name in inputs if name.endswith('.rs')}
    return dict(**(units[0] if len(units) == 1 else dict(units=units)),
                regeneration=regeneration(upstreams, paths),
                scope='Selectors can expand to other inputs. Review all requests before regenerating. '
                      'Dependencies are name matches in mapped Rust files. Line numbers give the first direct '
                      'call to a declared function. Linkage, conditional builds, indirect calls and runtime '
                      'reachability require separate checks.',
                dependency_candidates=dependencies(paths & rust, rust))


def main(argv=None):
    require_assertions()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--status', choices=STATES, help='list matching upstream units once each as TSV')
    parser.add_argument('upstream', nargs='*', help='exact SOURCES.tsv paths for one JSON report')
    args = parser.parse_args(argv)
    if bool(args.status) == bool(args.upstream):
        parser.error('specify either --status or one or more upstream paths')
    with SOURCES.open(encoding='utf-8', newline='') as stream:
        inventory = read_inventory(stream)
    if args.status:
        print('upstream_file\tupstream_lines\tport_status\tlocal_files')
        for name, rows in inventory.items():
            if rows[0]['port_status'] == args.status:
                print(name, rows[0]['upstream_lines'], args.status,
                      ','.join(sorted({row['local_file'] for row in rows})), sep='\t')
    else:
        names = list(dict.fromkeys(args.upstream))
        if unknown := [name for name in names if name not in inventory]:
            parser.error('unknown upstream_file in SOURCES.tsv: ' + ', '.join(unknown))
        print(json.dumps(describe(inventory, names), indent=2))


if __name__ == '__main__':
    main()
