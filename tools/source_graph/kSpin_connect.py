"""Connect the original kSpin-family source units into their two Rust targets.

The original makefile builds kSpin.c, BandDispersion.c, FermiLoop.c, GridCalc.c
and MulPOnly.c with -DSIGMAEK into the kSpin executable (kSpin.o BD.o FL.o GC.o
MO.o), and the last four again without SIGMAEK into their own executables,
which link SigmaEK.o instead. Connect each object with its own typed tree,
then recover the original conditional compilation in one file per C source.
Each Cargo package links one original link-set family, so the
duplicate external symbols of SigmaEK.o and BD.o/FL.o/GC.o/MO.o never share a
crate. Header globals keep one C symbol owner per target: read_scfout.h in the
reused reader, Tools_BandCalc.h in Tools_BandCalc. No original OpenMX object is
linked; MPI and LAPACK/BLAS are external libraries.
"""
from pathlib import Path
from textwrap import indent
import json
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from kSpin_coverage import OBJECTS
from kSpin_identifiers import restore
from identifier_audit import Original, Registry, audit_file, cpp_active, shared_macros, strip_c
from source_text import (block_end, braces, function_span, line_offsets, matches, place, replaced, replacements,
                         substituted, tokens)
from unit_connection import (EXPORTED_STATIC, NULL_DEFINITION, PACKAGE, Crate, arguments, generated_text,
                             generated_units, generation_record, notice, original_source, reused_readers, rustfmt, sha,
                             typed_tree, write_connection)

FOLDER = 'runtime/kSpin'
# Use the original object recipes. Global ownership is fixed before joining any unit.
SHARED = {'Inputtools_kSpin': 'Inputtools'}
PLAIN = tuple(Path(source).stem for obj, (source, variant) in OBJECTS.items()
              if variant == 'plain' and obj not in SHARED)
SIGMAEK = {Path(source).stem: obj + '.o' for obj, (source, variant) in OBJECTS.items() if variant == 'SIGMAEK'}

# Each active #ifndef SIGMAEK: C directive line -> inclusive lines of the accepted plain object.
# Its hash is checked before using these coordinates. Adjacent C regions remain distinct. In particular the
# last FermiLoop region starts at the attribute of func_Newton, not the closing brace of main.
REGIONS = {
    'BandDispersion': {89: 310, 102: 313, 110: (314, 346), 126: (348, 357), 190: (542, 547),
                       196: 554, 543: 1465, 1135: 3329, 1143: (3330, 3348)},
    'FermiLoop': {123: 386, 149: (393, 423), 189: (427, 436), 286: 558, 306: (593, 624),
                  346: (627, 632), 355: 639, 632: 1382, 681: 1426, 934: 1911, 2545: 6056,
                  2593: 6111, 2607: (6114, 6213)},
    'GridCalc': {111: 357, 130: (365, 397), 154: (401, 410), 226: 508, 244: (523, 556),
                 268: (559, 564), 276: 571, 592: 1414, 1044: 3239, 1065: 3273},
    'MulPOnly': {91: 307, 110: (314, 344), 134: (348, 357), 166: (381, 412), 191: (415, 420),
                 199: 427, 887: 2532, 908: 2553},
}
PLAIN_CFG, SIGMA_CFG = '#[cfg(not(SIGMAEK))]', '#[cfg(SIGMAEK)]'
DEFINITION = 'Port_SIGMAEK_definition'
SCOPES = {'BandDispersion': 234, 'FermiLoop': 446, 'GridCalc': 242, 'MulPOnly': 191}


def condition(name, variant):
    if variant == 'SIGMAEK':
        return f', compiled with -DSIGMAEK (original object {SIGMAEK[name]})'
    return ', compiled without -DSIGMAEK'


def notice_line(name, variant=None):
    build = condition(name, variant) if variant else f' ({name}.o without -DSIGMAEK, {SIGMAEK[name]} with -DSIGMAEK)'
    return notice(f'source/{name}.c', '', condition=build).splitlines()[0]


def generation_units(units):
    """Two distinct frontend inputs may supply the same Rust path. Keep both raw directories."""
    return {**units(FOLDER, PLAIN),
            **{'SIGMAEK/' + name: row for name, row in units(FOLDER, SIGMAEK, '--define', 'SIGMAEK').items()}}


def accepted_objects():
    """Check the two translated objects before merging conditional regions."""
    return json.loads(Path(__file__).with_name('kSpin-objects.json').read_bytes())


def conditional(text, cfg):
    """A whole statement sequence under the original condition, with its old indentation inside the block."""
    margin = ' ' * (len(text) - len(text.lstrip(' ')))
    return margin + cfg + '\n' + margin + '{\n' + indent(text, '    ') + margin + '}\n'


def merge(name, plain, sigma, original, header):
    """Restore the original definition header, the declaration that controls mode and the active C regions."""
    source = strip_c(original)
    active = cpp_active(source, {})[0].split('\n')
    offsets = line_offsets(plain)
    edits, regions = [], []

    def span(text, found):
        return [place(text, found.start())[0], place(text, found.end() - 1)[0]]

    def change(start, end, after):
        edits.append((start, end, plain[start:end], after))

    head, = matches(r'^#ifdef SIGMAEK\n[\s\S]*?^#endif', source)
    declarations, = matches(r'^#ifdef SIGMAEK\n[\s\S]*?^#endif', header)
    for c, before, after in ((head[0], 'int ' + name + '()', 'int main('),
                             (declarations[0], 'int ' + name + '();', 'void ' + name + '();')):
        yes, no = c.split('#else')
        assert before in yes and after in no, name
    mode, = matches(r'^[ \t]*mode\s*=\s*\(int\(\*\)\(\)\)' + name + ';', source)
    regions.append(dict(source='Tools_BandCalc.h', lines=span(header, declarations), role='declaration'))
    regions.append(dict(source=name + '.c', lines=span(source, head), role='definition'))
    regions.append(dict(source=name + '.c', lines=span(source, mode), role='mode', alternative=True))

    change(0, plain.index('\n'), notice_line(name))
    declaration, = matches(r'^    fn ' + name + r'\(\);', plain)
    change(declaration.start(), declaration.start(), '    ' + PLAIN_CFG + '\n')
    start, end = function_span(plain, 'main')
    signature, = matches(r'^#\[no_mangle\]\npub unsafe extern "C" fn ' + name + r'\(\) -> ::core::ffi::c_int', sigma)
    change(start, start, DEFINITION + '! {\n' + SIGMA_CFG + '\n' + signature[0] + ';\n' + PLAIN_CFG + '\n')
    change(end, end, '\n}')
    assignment = r'^    CGlobals::mode = [^;]+;\n'
    left, = matches(assignment, plain)
    right, = matches(assignment, sigma)
    change(*left.span(), conditional(left[0], PLAIN_CFG) + conditional(right[0], SIGMA_CFG))

    for found in re.finditer(r'^#ifndef SIGMAEK\n[\s\S]*?^#endif', source, re.M):
        first, last = span(source, found)
        if not any(line.strip() for line in active[first:last - 1]):
            continue  # GridCalc.c:602-604 inside #if 0
        lines = REGIONS[name][first]
        a, b = (lines, lines) if isinstance(lines, int) else lines
        begin, stop = offsets[a - 1], offsets[b]
        part = plain[begin:stop]
        if part.startswith('#[no_mangle]'):
            assert name == 'FermiLoop' and 'fn func_Newton(' in part
            result = PLAIN_CFG + '\n' + part
        else:
            assert start < begin < stop < end and not re.search(r'\blet\b', part)
            result = conditional(part, PLAIN_CFG)
        alternative = '#else' in found[0]
        if alternative:
            flag, = matches(r'^#else\s+(fo_inp|fo_wf)\s*=\s*1;', found[0])
            other, = matches(r'^    ' + flag[1] + r' = 1 as ::core::ffi::c_int;\n', sigma)
            result += conditional(other[0], SIGMA_CFG)
        change(begin, stop, result)
        regions.append(dict(source=name + '.c', lines=[first, last], role='ifndef', alternative=alternative))
    assert [r['lines'][0] for r in regions[3:]] == list(REGIONS[name]), name
    return replacements(plain, edits), regions


def cfg_lines(text, regions):
    """Pair C spans with the actual attribute lines after formatting, including both sides of each #else."""
    locations = iter(re.finditer(r'^ *(#\[cfg\(.*\)\])$', text, re.M))
    for region in regions:
        flags = [SIGMA_CFG, PLAIN_CFG] if region['role'] == 'definition' else [PLAIN_CFG]
        if region.get('alternative'):
            flags.append(SIGMA_CFG)
        for flag in flags:
            found = next(locations, None)
            assert found and found[1] == flag, (region, flag)
            region['plain' if flag == PLAIN_CFG else 'SIGMAEK'] = place(text, found.start())[0]
    assert next(locations, None) is None


def extract(name, text, variant):
    """Select an object by its written attributes. Preserve literal bytes, comments and the original function name."""
    assert variant in ('plain', 'SIGMAEK')
    sigma = variant == 'SIGMAEK'
    text = replaced(text, notice_line(name), notice_line(name, variant))
    declaration = f'    fn {name}();\n'
    text = replaced(text, '    ' + PLAIN_CFG + '\n' + declaration, '' if sigma else declaration)
    call, = matches('^' + re.escape(DEFINITION + '! {\n' + SIGMA_CFG + '\n') +
                    r'(#\[no_mangle\]\npub unsafe extern "C" fn \w+\(\) -> [\w:]+);\n' +
                    re.escape(PLAIN_CFG + '\n') + r'(pub unsafe fn main\([^{}]*?\) -> [\w:]+) (?=\{)', text)
    end = block_end(text, call.end())
    assert text[end:end + 2] == '\n}', name
    text = text[:call.start()] + call[1 if sigma else 2] + ' ' + text[call.end():end] + text[end + 2:]
    if name == 'FermiLoop':
        start, end = function_span(text, 'func_Newton')
        prefix = PLAIN_CFG + '\n#[no_mangle]\n'
        assert text[:start].endswith(prefix)
        text = text[:start - len(prefix)] + ('' if sigma else '#[no_mangle]\n' + text[start:end + 1]) + text[end + 1:]

    closing, edits = braces(text), []
    selected = SIGMA_CFG if sigma else PLAIN_CFG
    for block in re.finditer(r'^( +)(#\[cfg\(.*\)\])\n\1\{\n', text, re.M):
        assert block[2] in (PLAIN_CFG, SIGMA_CFG)
        end = closing[block.end() - 2]
        body = text[block.end():end - len(block[1])]
        assert text[end - len(block[1]):end + 2] == block[1] + '}\n'
        after = re.sub('^    ', '', body, flags=re.M) if block[2] == selected else ''
        edits.append((block.start(), end + 2, text[block.start():end + 2], after))
    text = replacements(text, edits)
    assert not any(word in ('SIGMAEK', 'cfg', 'cfg_attr', DEFINITION) for _, word in tokens(text)), name
    return text


def scope_ids(text):
    """Only unreferenced definitions can be renumbered, each with one original statement identity."""
    labels = {}
    for at, token in tokens(text):
        if token.startswith("'port_c_scope_"):
            assert re.fullmatch(r"'port_c_scope_\d+", token) and text.startswith(': {', at + len(token)), token
            assert token not in labels, token
            labels[token] = at
    return labels


def sigma_layout(name, text, accepted):
    """Undo only documented presentation differences from the -DSIGMAEK translation of the same unit."""
    unused = ['sprintf', 'MPI_Init', 'MPI_Finalize', 'read_scfout', 'free_scfout']
    if name != 'MulPOnly':
        unused.append('input_string')
    if name == 'BandDispersion':
        unused.append('dtime')
    for function in unused:
        text = substituted(r'^    fn ' + function + r'\([^;]*;\n', '', text)
    if name in ('GridCalc', 'FermiLoop'):
        unused.append('NULL')
        text = replaced(text, NULL_DEFINITION + '\n', '')
    else:
        text = replaced(text, NULL_DEFINITION, '\n' + NULL_DEFINITION)
    assert not set(unused).intersection(word for _, word in tokens(text)), name

    # Reorder complete declarations only after comparing every byte of each, including its type.
    static = r'^    unsafe extern "C" \{\n        pub\(super\) static mut \w+: [^\n]+;\n    \}\n'
    actual, expected = (re.findall(static, value, re.M) for value in (text, accepted))
    assert actual and sorted(actual) == sorted(expected), name
    text = replaced(text, ''.join(actual), ''.join(expected))
    shared, other = scope_ids(text), scope_ids(accepted)
    assert len(shared) == len(other) == SCOPES[name], name
    mapping = dict(zip(shared, other))
    text = replacements(text, [(at, at + len(label), label, mapping[label]) for label, at in shared.items()])
    return text, dict(unused=unused, scope_ids=mapping, globals=len(actual))


def check_layout(folder):
    """Only the four translated sources use the C switch. lib.rs transcribes it on the two function heads."""
    old = list((folder / 'SIGMAEK').rglob('*.rs'))
    old.extend(folder / f'{name}.rs' for name in SHARED if (folder / f'{name}.rs').exists())
    assert not old, old
    for path in folder.rglob('*.rs'):
        text = path.read_text()
        if path == folder / 'lib.rs':
            macro, = matches('macro_rules! ' + DEFINITION + r' \{', text)
            end = block_end(text, macro.end() - 1)
            flags = re.findall(r'#\[cfg\(.*?\)\]', text[macro.start():end])
            assert flags == [SIGMA_CFG, PLAIN_CFG] * 2, flags
            text = text[:macro.start()] + text[end:]
        names = {word for _, word in tokens(text)}
        if path.parent != folder or path.stem not in REGIONS:
            assert 'SIGMAEK' not in names and DEFINITION not in names, path
        if path not in (folder / 'lib.rs', folder / 'examples/Port_kSpin_helpers.rs'):
            assert 'port_kspin_link' not in names, path


def check_object(name, text, variant, expected):
    selected = extract(name, text, variant)
    layout = {}
    if variant == 'SIGMAEK':
        selected, layout = sigma_layout(name, selected, expected.decode())
    assert selected.encode() == expected, (name, variant, 'different after cfg selection')
    return layout


def verify(name, text, objects, regions):
    """Check the two unwrapped, unformatted extracts against the actual, hash-pinned inputs of the merge."""
    assert set(objects) == {'plain', 'SIGMAEK'}
    cfg_lines(text, regions)
    layout = {}
    for variant, path in objects.items():
        layout.update(check_object(name, text, variant, path.read_bytes()))
    # The extracts are byte-identical, so these are also exactly the inputs to check outside the macro.
    rustfmt('--check', *objects.values())
    return dict(regions=regions, byte_identical=True, rustfmt_checked=True, **layout)


def check_identifiers(name, data, original, registry, macros):
    """The same audit as for the ledger, including its expansion of the shared macro in both C functions."""
    path, definitions = f'{FOLDER}/{name}.rs', []
    report, _ = audit_file(path, data, ['source/' + name + '.c'], original, registry, macros, definitions)
    assert not report['violations'], report
    entries = [d.name for d in definitions if d.kind == 'fn' and d.name in ('main', name)
               and d.body == path and d.category == 'original']
    assert sorted(entries) == sorted(['main', name]), (path, entries)
    return entries


def main():
    args = arguments(__doc__)
    source, target = PACKAGE / FOLDER, args.output / FOLDER
    check_layout(source)
    check_layout(target)
    assert REGIONS.keys() == set(PLAIN).intersection(SIGMAEK) == SCOPES.keys()
    accepted = accepted_objects()
    original_names = Original(args.reference)
    registry = Registry(json.loads(Path(__file__).with_name('identifier-auxiliaries.json').read_bytes()))
    macros = shared_macros({FOLDER + '/lib.rs': (source / 'lib.rs').read_bytes()})
    files = {'plain': [], 'SIGMAEK': []}
    for path in args.generation:
        files[' '.join(json.loads(path.read_bytes())['frontend_defines']) or 'plain'].append(path)
    # kSpin_identifiers restores the one scope that the frontend leaves out.
    variants = {variant: generated_units(files[variant], units, gaps=('FermiLoop',))
                for variant, units in (('plain', PLAIN), ('SIGMAEK', SIGMAEK))}
    header = (args.reference / 'source/Tools_BandCalc.h').read_text()
    reused = reused_readers(**{unit: dict(original_object=obj) for obj, unit in SHARED.items()})
    owners = dict.fromkeys(reused['read_scfout']['owned_globals'], 'read_scfout')
    header_globals = [name for name in EXPORTED_STATIC.findall(generated_text(variants['plain']['Tools_BandCalc']))
                      if name not in owners]
    assert len(header_globals) == 38, len(header_globals)
    assert all(re.search(r'\b' + name + r'\b', header) for name in header_globals)
    owners.update(dict.fromkeys(header_globals, 'Tools_BandCalc'))
    # Crate's parsers need a real file for each condition. Keep them outside the product tree.
    crates = {variant: Crate(args, 'objects/' + variant, rows) for variant, rows in variants.items()}
    records, owned = {}, []
    target.mkdir(parents=True, exist_ok=True)
    for name in dict.fromkeys((*PLAIN, *SIGMAEK)):
        conditions, objects = {}, {}
        for variant, crate in crates.items():
            if name not in crate.units:
                continue
            row = crate.units[name]
            original = original_source(row, args.reference).read_bytes().decode()
            text, held, record = crate.join(
                row, original, lambda static: None if owners[static] == name else owners[static],
                condition=condition(name, variant))
            text, specific = restore(name, variant, text, original, header, row['details'], typed_tree(row))
            objects[variant] = crate.path(name)
            owned.extend(held['own'])
            conditions[variant] = dict(
                generation_record(row), **record, **crate.finish(name, text), frontend_unrestored=row['details']['unrestored'],
                shared_globals=held['shared'], owned_globals=held['own'], source_specific=specific)
            if name in REGIONS:
                assert conditions[variant]['rust_sha256'] == accepted[variant + '/' + name], (variant, name)
        record = records[name] = dict(conditions=conditions, rust_path=f'{FOLDER}/{name}.rs')
        if name in REGIONS:
            merged, regions = merge(name, objects['plain'].read_text(), objects['SIGMAEK'].read_text(), original, header)
            path = args.output / 'objects' / (name + '.rs')
            path.write_text(merged)
            rustfmt(path)
        else:
            path, = objects.values()
        data = path.read_bytes()
        if name in REGIONS:
            record['comparison'] = verify(name, data.decode(), objects, regions)
            record['original_entries'] = check_identifiers(name, data, original_names, registry, macros)
        record['rust_sha256'] = sha(data)
        path.replace(target / path.name)
    assert sorted(owned) == sorted(header_globals)
    check_layout(target)
    write_connection(
        args.output, units=records, owners=owners, reused=reused,
        targets={'openmx-kspin': 'six standalone programs, four of which link SigmaEK.o',
                 'openmx-kspin-sigmaek': 'kSpin, -DSIGMAEK on ' + ' '.join(SIGMAEK.values())},
        numerical_acceptance=False)


if __name__ == '__main__':
    main()
