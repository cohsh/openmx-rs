"""Generate Rust units from the original again and compare them with the files of this checkout, byte by byte.

    regenerate.py --list
    regenerate.py --verify-inputs
    regenerate.py OUTPUT NAME... [--write] [--workers N]

NAME is all, a group (program, postprocess, dos, jx, analysis, kSpin, standalone_tools, abc_col, reference_tests,
exact_exchange, source_variants) or a unit. A unit of the program is connected alone, beside the committed other
units; a unit of another group is connected with all the units that its connector asks for.

port_input.py and the connectors do the work. This file alone says which units belong together, in which order, with
which options, and where their files are. It runs in a step of the scheduler, where the generation tools are
(generator_toolchain/README.md). OUTPUT is a fresh directory in a private work area outside the checkout. raw/ holds what port_input.py wrote, connected/ what the
connectors wrote (the units as runtime/..., with connection.json and the log), diff/ every difference, and
summary.json one row for every file.

The exit code is 0 when every file is the one of the checkout. With --write the files that differ are copied into the
checkout instead: this is how a changed connector or restoration changes the product. Then run it again without --write.
"""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from threading import Lock
import argparse
import difflib
import json
import os
import resource
import tempfile
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from site_environment import (input_index, new_output_directory, reference, require_generation, runs, verify_sources)
from command_archive import file_sha, require_assertions
from source_text import align_scope_ids
from unit_connection import PACKAGE, PROGRAM, rustfmt, sha
import abc_col_connect
import analysis_connect
import connect_jx
import exx_connect
import kSpin_connect
import reference_tests_identifiers
import source_variants_connect
import standalone_tools_connect

IMPLICIT_INT = ('frac2xyz', 'unit2xyz', 'BentNT', 'pdb2pao', 'OpticalConductivityMain')  # main() without a type
FUNCTIONS, GLOBALS = '--namespace-functions', '--namespace-globals'
# The targets of connect_utilities.py: the units of one executable, in the order in which they own its globals.
UTILITIES = {
    'postprocess': [(('read_scfout', 'analysis_example', 'bin2txt', 'cube2xsf'), ()), (('frac2xyz',), (FUNCTIONS,)),
                    (('unit2xyz',), (FUNCTIONS,)), (('md2axsf',), ()), (('bandgnu13',), ()),
                    (('gcube2oned',), (FUNCTIONS,)), (('add_gcube', 'diff_gcube', 'iprod_gcube'), (FUNCTIONS,)),
                    (('diff_geo',), (FUNCTIONS, GLOBALS)),
                    (('spectra', 'intensity_map', 'tp', 'zero_fermi'), (FUNCTIONS,)),
                    (('expao', 'mpao', 'gen_defile'), (FUNCTIONS,)), (('pdb2pao',), (FUNCTIONS, GLOBALS))],
    'dos': [(('DosMain', 'Tetrahedron_Blochl'), ()), (('cohp',), (FUNCTIONS,)),
            (('OpticalConductivityMain',), (FUNCTIONS, GLOBALS))],
}


class Target:
    """The units that one call of a connector joins."""

    def __init__(self, group, name, units, connector, *options, formatted=False, headers=()):
        self.group, self.name = group, name
        self.units = units  # {folder below raw/<group>/<target>: (file of the repository, options of port_input.py)}
        self.connector, self.options = connector, options
        self.formatted = formatted  # the connector runs rustfmt itself
        self.headers = dict(headers)  # header -> Rust file written directly by this connector

    def folder(self, output, kind):
        return output / kind / self.group / self.name

    def frontend_options(self, key):
        return ('--serial-openmp', *self.units[key][1])

    def generation_path(self, key, output=Path()):
        return self.folder(output, 'raw') / key / 'generation.json'

    def frontend_log(self, key, output=Path()):
        folder = self.generation_path(key, output).parent
        return folder.with_name(folder.name + '.log')

    def connect_log(self, output=Path()):
        return self.folder(output, 'connected') / 'connect.log'

    def products(self):
        """One mapping per frontend request or header-derived file, in connector order."""
        for key, unit in self.units.items():
            yield key, source_of(unit), unit[0]
        for source, path in self.headers.items():
            yield Path(path).stem, source, path

    def names(self):
        return {Path(path).stem for _, _, path in self.products()}


def units(folder, names, *options):
    """The units of a crate folder, for Target: {raw folder: (file, options of port_input.py)}."""
    return {name: (f'{folder}/{name}.rs', ('--implicit-int', *options) if name in IMPLICIT_INT else options)
            for name in names}


def utilities(folder, names, options, generation=(), name=None):
    """One executable of connect_utilities.py, below runtime/."""
    return Target(folder.split('/')[0], name or names[0], units('runtime/' + folder, names, *generation),
                  'connect_utilities.py', '--crate', folder, '--units', *names, *options)


def targets():
    """Every target. The connectors that keep the list of their units are asked for it."""
    # The order of the recorded connection: the first unit that defines a global owns it.
    order = Path(__file__).with_name('program-order.txt').read_text().splitlines()
    if len(set(order)) != len(order) or not order:
        raise ValueError('invalid program order')
    PAO = 'DFT_DATA19/PAO'
    return [
        Target('program', 'program', units(PROGRAM, order),
               'connect_program.py'),
        Target('program', 'openmx_api', units(PROGRAM, ['openmx_api', 'example_openmx_api']),
               'connect_program.py', '--existing-program'),
        *(utilities(group, names, options) for group, rows in UTILITIES.items() for names, options in rows),
        utilities('postprocess/' + PAO, ['mpao'], [FUNCTIONS], ['--source-directory', PAO], 'PAO-mpao'),
        Target('postprocess', 'cif2omx', {**units('runtime/postprocess', ['cif2omx'], '--define', 'CIF2OPENMX_MAIN'),
                                          **units('runtime/postprocess', ['example_cif2omx'])},
               'cif2omx_identifiers.py', formatted=True),
        Target('jx', 'jx', units(connect_jx.FOLDER, connect_jx.UNITS), 'connect_jx.py',
               formatted=True, headers=connect_jx.HEADERS),
        Target('analysis', 'analysis', units('runtime/analysis', analysis_connect.UNITS), 'analysis_connect.py',
               formatted=True),
        Target('standalone_tools', 'standalone_tools',
               units('runtime/standalone_tools', standalone_tools_connect.UNITS), 'standalone_tools_connect.py',
               formatted=True),
        Target('abc_col', 'abc_col', units('runtime/abc_col', abc_col_connect.UNITS), 'abc_col_connect.py',
               formatted=True),
        Target('reference_tests', 'reference_tests',
               units('runtime/reference_tests', reference_tests_identifiers.UNITS), 'reference_tests_connect.py'),
        Target('kSpin', 'kSpin', kSpin_connect.generation_units(units), 'kSpin_connect.py', formatted=True),
        Target('exact_exchange', 'exact_exchange', {**units(PROGRAM, exx_connect.PROGRAM_UNITS),
                                                    **units('runtime/exact_exchange', exx_connect.STANDALONE_UNITS)},
               'exx_connect.py'),
        Target('source_variants', 'source_variants',
               {**units(PROGRAM, source_variants_connect.PROGRAM_UNITS),
                **units('runtime/kSpin', source_variants_connect.KSPIN_UNITS)},
               'source_variants_connect.py', formatted=True)]


def chosen(names):
    """The targets with these names."""
    everything = targets()
    names = {kSpin_connect.SHARED.get(name, name) for name in names}
    unknown = names - {'all'}.union(*({target.group} | target.names() for target in everything))
    if unknown:
        raise SystemExit(f'no group or unit has the name {", ".join(sorted(unknown))}')
    found = []
    for target in everything:
        if names & {'all', target.group}:
            found.append(target)
        elif target.group == 'program':
            part = {key: unit for key, unit in target.units.items() if key in names}
            if part:
                found.append(Target(target.group, target.name, part, target.connector, '--existing-program'))
        elif names & target.names():
            found.append(target)
    return found


def source_of(unit):
    path, flags = unit
    root = flags[flags.index('--source-directory') + 1] if '--source-directory' in flags else 'source'
    return f'{root}/{Path(path).stem}.c'


def destination(name):
    path = PACKAGE / name
    if (not name.startswith('runtime/') or path.suffix != '.rs' or path != path.resolve(strict=True)
            or not path.is_relative_to(PACKAGE) or not path.is_file()):
        raise ValueError(f'invalid translation destination {name}')
    return path


def product_plan(selected):
    """Verify the order, source mapping and ownership of every requested product."""
    _, pairs = input_index()
    owners = {}
    for target in selected:
        if not Path(__file__).with_name(target.connector).is_file():
            raise ValueError(f'unknown connector {target.connector}')
        for key, source, path in target.products():
            if source in target.headers and (not source.endswith('.h') or key in target.units or path in owners):
                raise ValueError(f'invalid header product for {key}')
            if ((source, path) not in pairs or '..' in Path(key).parts or Path(key).is_absolute()
                    or owners.setdefault(path, target) is not target):
                raise ValueError(f'invalid source or duplicate destination for {key}')
            yield target, key, source, path


def generation_plan(selected):
    """Only C inputs go through port_input.py and produce a raw generation record."""
    for target, key, source, _ in product_plan(selected):
        if source not in target.headers:
            yield target, key


def install(changes):
    """Validate the entire requested change set before replacing any generated file."""
    for name, (file, row) in changes.items():
        if (file_sha(destination(name)) != row['committed_sha256'] or file.is_symlink()
                or file_sha(file) != row['sha256']):
            raise ValueError(f'file changed during generation: {name}')
    for name, (file, row) in changes.items():
        dest = destination(name)
        with tempfile.NamedTemporaryFile(dir=dest.parent, prefix='.regenerate-', delete=False) as tmp:
            staged = Path(tmp.name)
            try:
                tmp.write(file.read_bytes())
                tmp.flush()
                if file_sha(staged) != row['sha256'] or file_sha(dest) != row['committed_sha256']:
                    raise ValueError(f'file changed before replacement: {name}')
                staged.replace(dest)
            finally:
                staged.unlink(missing_ok=True)


class Run:
    def __init__(self, output):
        self.output, self.reference, self.runs = output, reference(), runs()

    def tool(self, log, name, *arguments):
        """One tool of this folder, its output in a log."""
        command = [sys.executable, '-IB', PACKAGE / 'tools/source_graph' / name, '--reference', self.reference,
                   '--runs', self.runs, *arguments]
        log.parent.mkdir(parents=True, exist_ok=True)
        with log.open('wb') as stream:
            code = subprocess.run(list(map(str, command)), stdout=stream, stderr=subprocess.STDOUT).returncode
        if code:
            last = ' | '.join(log.read_text(errors='replace').splitlines()[-3:])
            raise RuntimeError(f'{name} ended with {code}, see {log}: {last}')

    def generate(self, target, key):
        folder = target.generation_path(key, self.output).parent
        self.tool(target.frontend_log(key, self.output), 'port_input.py', '--output', folder,
                  *target.frontend_options(key), Path(target.units[key][0]).stem)

    def generate_and_connect(self, pool, selected, work):
        """Run each connector in the worker that finishes its last frontend request."""
        # Count both kSpin variants even when they supply the same Rust file.
        remaining = {target: len(target.units) for target in selected}
        lock = Lock()

        def process(request):
            target, key = request
            self.generate(target, key)
            with lock:
                remaining[target] -= 1
                if remaining[target]:
                    return None
            return target, self.connect(target)

        results = dict(pair for pair in pool.map(process, work) if pair is not None)
        return [results[target] for target in selected]

    def connect(self, target):
        """The files that the connector makes, by their path in the repository, or the reason why it failed."""
        log = target.connect_log(self.output)
        folder = log.parent
        try:
            records = [target.generation_path(key, self.output) for key in target.units]
            self.tool(log, target.connector, '--generation', *records, '--output', folder, *target.options)
            made = {str(file.relative_to(folder)): file for file in sorted((folder / 'runtime').rglob('*.rs'))}
            requested = {path for _, _, path in target.products()}
            if set(made) - requested or any(p != p.resolve(strict=True) for p in made.values()):
                raise RuntimeError(f'unexpected output from {target.connector}')
            missing = requested - set(made)
            if missing:
                raise RuntimeError(f'{target.connector} did not write {", ".join(sorted(missing))}')
            if not target.formatted:
                rustfmt(*made.values())
            return made
        except (RuntimeError, subprocess.CalledProcessError) as error:
            return str(error)

    def compare(self, target, made, changes):
        """Compare each output once, retaining both rows for shared kSpin products."""
        for key, source, path in target.products():
            row = dict(group=target.group, target=target.name, unit=key)
            if source in target.headers:
                row['header'] = source
            else:
                generated = target.generation_path(key, self.output)
                unit, = json.loads(generated.read_bytes())['units']
                row.update(options=list(target.units[key][1]), generation=unit['status'],
                           error=unit.get('error'), raw_sha256=unit.get('generated_sha256'),
                           raw_before_scopes_sha256=unit.get('generated_before_sha256'))
            if path in made:
                file = made.pop(path)
                row.update(compared(self.output, path, file))
                if not row['same']:
                    changes[path] = (file, row)
            yield row


def renumbered_scopes(old, new):
    """Count changed labels only if renumbering alone explains the complete byte difference."""
    try:
        aligned, mapping = align_scope_ids(new, old)
    except AssertionError:
        # A reference, repeated label or different scope count rules out this diagnosis.
        return 0
    return sum(a != b for a, b in mapping.items()) if aligned == old else 0


def compared(output, path, file):
    """The made file beside the one of the checkout. The difference goes to diff/."""
    old, new = destination(path).read_bytes(), file.read_bytes()
    row = dict(path=path, sha256=sha(new), committed_sha256=sha(old), same=new == old)
    if new != old:
        before, after = old.decode(), new.decode()
        lines = list(difflib.unified_diff(before.splitlines(True), after.splitlines(True),
                                          'committed/' + path, 'made/' + path))
        changed = [line for line in lines[2:] if line[0] in '+-']
        row['changed_lines'] = len(changed)
        if all("'port_c_scope_" in line for line in changed):
            count = renumbered_scopes(before, after)
            if count:
                row['renumbered_scopes'] = count
        difference = output / 'diff' / (path.replace('/', '_') + '.diff')
        difference.parent.mkdir(exist_ok=True)
        difference.write_text(''.join(lines))
        detail = f" ({row['renumbered_scopes']} renumbered scopes only)" if 'renumbered_scopes' in row else ''
        print('DIFFERENT', path, f"{len(changed)} lines{detail}", flush=True)
    return row


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    require_assertions()
    actions = parser.add_mutually_exclusive_group()
    actions.add_argument('--list', action='store_true', help='list the complete generation plan without executing it')
    actions.add_argument('--verify-inputs', action='store_true', help='check the original source hashes and plan')
    actions.add_argument('--write', action='store_true', help='install only after every requested connector succeeds')
    parser.add_argument('output', type=Path, nargs='?')
    parser.add_argument('names', nargs='*')
    parser.add_argument('--workers', type=int, default=None, help='maximum concurrent frontend and connector tasks')
    args = parser.parse_args()
    if args.list or args.verify_inputs:
        if args.output or args.names or args.workers is not None:
            parser.error('use the inspection option alone')
        if args.list:
            for target, key, source, path in list(product_plan(targets())):
                print(target.group, target.name, key, source, path, sep='\t')
        else:
            plan = list(generation_plan(targets()))
            count = verify_sources(reference())
            print(count, 'source files verified,', len(plan), 'translation requests')
        return
    if args.output is None or not args.names:
        parser.error('specify OUTPUT and at least one group or unit')
    step, selected = require_generation(), chosen(args.names)
    if args.workers is None:
        args.workers = int(os.environ.get('SLURM_CPUS_PER_TASK', len(os.sched_getaffinity(0))))
    if args.workers < 1:
        parser.error('worker count must be positive')
    work = list(generation_plan(selected))
    for target in selected:
        for _, _, path in target.products():
            destination(path)
    verify_sources(reference())
    run = Run(new_output_directory(args.output))
    size = lambda target, key: (run.reference / source_of(target.units[key])).stat().st_size
    work.sort(key=lambda item: -size(*item))
    print(len(work), 'units to generate,', args.workers, 'at a time', flush=True)
    with ThreadPoolExecutor(args.workers) as pool:
        results = run.generate_and_connect(pool, selected, work)
    print('largest process', resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss // 1024, 'MiB', flush=True)
    rows, failed, changes = [], [], {}
    for target, made in zip(selected, results):
        if isinstance(made, str):
            print('FAILED', target.group, target.name, made[:600], flush=True)
            failed.append(target.name)
            made = {}
        rows.extend(run.compare(target, made, changes))
    files = [row for row in rows if 'same' in row]
    different = [row['path'] for row in files if not row['same']]
    verify_sources(run.reference)
    writing = args.write and not failed
    if writing:
        install(changes)
    summary = dict(**step, connectors_failed=failed, files_different=different, written=writing, rows=rows)
    (run.output / 'summary.json').write_text(json.dumps(summary, indent=1) + '\n')
    for group in [*dict.fromkeys(row['group'] for row in rows), 'all']:
        same = [row['same'] for row in files if group in (row['group'], 'all')]
        print(f'{group}: {len(same)} files, {sum(same)} byte-identical, {len(same) - sum(same)} different')
    print('connectors failed:', ', '.join(failed) or 'none')
    if writing:
        print('written:', ', '.join(different) or 'none')
    sys.exit(1 if failed or different and not args.write else 0)


if __name__ == '__main__':
    main()
