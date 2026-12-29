"""Reader-only restorations and checks of the active C names, including all FREAD arguments."""
import re
from types import SimpleNamespace

from source_text import block_end, function_names, matches, original_tokens, replaced, replacements
from identifier_audit import C_DIRECTIVE, C_TYPE_WORDS, RustScan, c_macros, c_parse, rust_tokens, strip_c
from unit_connection import EXPORTED_STATIC, constant_uses, restore_mpi_handles, verify_array_macros, verify_constants


ARRAYS = dict(MAX_LINE_SIZE=256, fp_bsize=1048576)
NUMERIC = dict(ARRAYS, SCFOUT_VERSION=3, LATEST_VERSION=3)


def numeric_names(text, original, expanded_arrays=None):
    """Check both the intermediate expansion and the final macro against the same C uses."""
    uses = constant_uses(original, NUMERIC)
    assert uses == dict(MAX_LINE_SIZE=2, fp_bsize=4, SCFOUT_VERSION=1, LATEST_VERSION=2), uses
    arrays = expanded_arrays or verify_array_macros(text, original, ARRAYS)
    expected = uses.copy()
    for name, row in arrays.items():
        expected[name] += row['restored_declarations']  # Rust initializer lengths
    if expanded_arrays:
        expected['MAX_LINE_SIZE'] += 1  # expansion repeats the count in the dATA loop
    verify_constants(text, NUMERIC, expected)
    preserved = {
        'fp_bsize_setvbuf': len(matches(r'\bsetvbuf\s*\([^;]*?\bfp_bsize\s+as\s+size_t\s*,?\s*\)', text, 2)),
        'SCFOUT_VERSION_check': len(matches(r'\bCGlobals::version\s*!=\s*SCFOUT_VERSION\b', text))}
    return dict(original_macro_values=NUMERIC, original_c_use_sites=uses, preserved_named_uses=preserved)


# Define inside Input, where conversionSwitch binds to the same local as in the C expansion.
FREAD = r'''macro_rules! FREAD {
    ($POINTER:expr, $SIZE:expr, $NUMBER:expr, $FILE_POINTER:expr $(,)?) => {{
        fread(
            $POINTER as *mut ::core::ffi::c_void,
            $SIZE,
            $NUMBER as size_t,
            $FILE_POINTER,
        );
        if conversionSwitch != 0 {
            let mut dATA: ::core::ffi::c_int = 0;
            while dATA < $NUMBER {
                let out = ($POINTER).offset(dATA as isize) as *mut ::core::ffi::c_char;
                let mut bYTE: ::core::ffi::c_int = 0;
                while (bYTE as usize) < $SIZE / 2 {
                    let tmp = *out.offset(bYTE as isize);
                    *out.offset(bYTE as isize) = *out.offset(($SIZE - bYTE as usize - 1) as isize);
                    *out.offset(($SIZE - bYTE as usize - 1) as isize) = tmp;
                    bYTE += 1;
                }
                dATA += 1;
            }
        }
    }};
}'''


def fold_fread(text, original):
    """Collapse only the do blocks of the pinned macro. Keep the frontend's typed pointer and extents."""
    edits = []
    calls = matches(r"'port_c_scope_\d+:\s*\{\s*fread\(", text, original_tokens(original).count('FREAD'))
    for call in calls:
        end = block_end(text, text.index('{', call.start()))
        before = text[call.start():end]
        stop = block_end(text, call.end()-1)
        args = text[call.end():stop-1]
        pointer, size, count = matches(
            r'(?s:\A\s*(.+?)\s+as\s+\*mut\s+::core::ffi::c_void\s*,\s*'
            r'(::core::mem::size_of::<.*?>\s*\(\s*\))\s+as\s+size_t\s*,\s*'
            r'(.+?)\s+as\s+size_t\s*,\s*fp\s*,?\s*\Z)', args)[0].groups()
        if count.startswith('(') and block_end(count, 0) == len(count):
            count = count[1:-1]
        for word in ('conversionSwitch', 'dATA', 'bYTE', 'tmp'):
            assert word in before, (word, pointer)
        edits.append((call.start(), end, before, f'FREAD!({pointer}, {size}, {count}, fp,);'))
    assert len(edits) == 25
    start = edits[0][0]
    return replacements(text, [(start, start, '', FREAD+'\n'), *edits])


def fread_sites(original, text):
    """Compare the stream, element type, names, subscript order and extent at each call."""
    (parameters, _), = c_macros(strip_c(original))['FREAD']
    assert parameters == {'POINTER', 'SIZE', 'NUMBER', 'FILE_POINTER'}
    start = text.index('macro_rules! FREAD')
    stop = block_end(text, text.index('{', start))
    assert rust_tokens(text[start:stop], True) == rust_tokens(FREAD, True)
    source = C_DIRECTIVE.sub(' ', strip_c(original))
    calls = matches(r'\bFREAD\s*\(', source, 25)
    sites = []
    for c, rust in zip(calls, matches(r'\bFREAD!\s*\(', text, len(calls)), strict=True):
        expected = original_tokens(source[c.end():block_end(source, c.end()-1)-1])
        # sizeof(int), sizeof(char), sizeof(double) use core::ffi::c_* in Rust.
        names = [word for word in expected if word.isalnum() or '_' in word or word == '+']
        args = text[rust.end():block_end(text, rust.end()-1)-1]
        words = rust_tokens(args, literals=True)
        observed = [word for word in words if word not in
                    {'CGlobals', 'Port_Input_statics', 'offset', 'as', 'isize', 'raw', 'mut', 'core', 'ffi', 'mem'}
                    and (word.isalnum() or '_' in word or word == '+')]
        # Ignore casts and array types, retaining the actual sizeof operand.
        element = observed.index('size_of')
        shape = [w for w in observed[:element] if not w.startswith('c_') and w != '4']
        actual = [*shape, 'sizeof', observed[element+1].removeprefix('c_'),
                  *(w for w in observed[element+2:] if w != 'c_int')]
        assert names == actual, (names, actual)
        assert ('i' in names) == ('Port_Input_statics' in words), names
        sites.append(''.join(expected))
    return sites


def verify(name, text, original):
    functions = function_names(text)
    assert sorted(functions) == sorted(c_parse(original).functions), name
    c, rust = original_tokens(original, {}), rust_tokens(text)
    counts = {}
    for symbol in ('MPI_COMM_WORLD', 'NULL', '_IOFBF'):
        uses = c.count(symbol)
        if uses:
            assert rust.count(symbol) == uses+1, (name, symbol)
            counts[symbol] = uses
    if name == 'read_scfout':
        counts.update(numeric_names(text, original)['original_c_use_sites'], FREAD=fread_sites(original, text))
        assert rust.count('fread') == 3  # declaration, six-word header, macro
    return dict(original_functions=functions, named_uses=counts)


def restore(name, text, original, typed):
    """Called after the numeric constant restorations in connect_utilities."""
    from openmp_regions import Unit

    unit = Unit(name, text, original, '', typed)
    if name == 'read_scfout':
        unit.null({}, {'fp': 1, 'fp_makeinp': 1})
        unit.text = fold_fread(unit.text, original)
    text, (definition,), _ = restore_mpi_handles(unit.text, unit.tokens, ['MPI_COMM_WORLD'])
    text += '\n'+definition+'\n'
    return text, verify(name, text, original)


def declarations(header, originals, products):
    """Use the shared type projection on the actual owner and the standalone consumer."""
    import exx_headers as abi

    parsed = c_parse(header)
    names = parsed.globals - C_TYPE_WORDS - parsed.prototypes.keys()
    assert len(names) == 32 and parsed.prototypes == {'read_scfout': [['argv']], 'free_scfout': [[]]}
    objects = {name: {} for name in sorted(names)}
    functions = {name: dict(header='read_scfout.h', prototype=params) for name, (params,) in parsed.prototypes.items()}
    headers = SimpleNamespace(rows=functions, declarations=parsed.prototypes, objects=objects)
    units = {}
    for name in ('read_scfout', 'analysis_example'):
        text, original = products[name], originals[name]
        owner = name == 'read_scfout'
        assert set(EXPORTED_STATIC.findall(text)) == (names if owner else set()), name
        assert 'link_name' not in text and 'export_name' not in text
        units[name] = verify(name, text, original)
        if owner:
            # This second declaration in the .c file is not a call.
            original = replaced(original, 'void free_scfout();', '')
        scan = RustScan(text, None, None, headers.declarations, literals=True)
        # The live observer checks initialized storage. Here use only the declaration types.
        units[name]['header'] = abi.functions(name, original, scan, headers, [], [])
        abi.storage(name, scan, objects, [], [], lambda *_: None)
    assert all(row['provider'] == 'read_scfout' and row['imports'] == ['analysis_example']
               for row in objects.values())
    assert functions['read_scfout']['imports'] == {'analysis_example': ['argv']}
    assert all(row['definition'] == row['prototype'] for row in functions.values())
    checks = [abi.type_check(name, row['type']) for name, row in objects.items()]
    checks.extend(abi.type_check('&'+name, row['type']) for name, row in functions.items())
    # Do not let the C observer supply tentative definitions to the Rust link.
    declarations = [line.strip() for line in strip_c(header).splitlines() if line.strip()]
    assert len(declarations) == len(checks) and all(line.endswith(';') for line in declarations)
    imports = ''.join('extern '+line+'\n' for line in declarations)
    return dict(functions=functions, globals=objects, units=units), '\n'.join(checks), imports
