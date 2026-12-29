"""What is particular to the six abc_col programs: the declarations that their originals leave out, and the statements
and macros that the frontend would drop or write out.

prepare_frontend() gives port_input.py a translation copy, in which every original token keeps its line and column.
restore() puts the original names back into the connected text. The original files stay as they are.
"""
from collections import Counter
import re

from source_text import original_tokens, replacements, tokens, tokens_pattern
from identifier_audit import C_DIRECTIVE, c_macros, rust_tokens, strip_c
from unit_connection import (MIN_RULES, RUST_KEYWORDS, adapted_frontend, add_definitions, check_macros, dropped_scope,
                             restore_array_macros, restore_mpi_handles, restore_scope, restore_timeval2, unused_constants)

# Implicit functions of the originals (C89: int f()), with the types of the arguments that they pass. zgemm_ is one in
# every program, the MPI functions where mpi.h is not included (v1 to v4). The product keeps these declarations.
TYPEDEF = 'typedef struct { double r,i; } dcomplex;'
ZGEMM = ('int zgemm_(char *, char *, int *, int *, int *, dcomplex *, dcomplex *, int *, '
         'dcomplex *, int *, dcomplex *, dcomplex *, int *);')
MPI = 'int MPI_Init(int *, char ***); int MPI_Finalize(void);'

# Markers of the translation copy: declared, never defined, and gone again before the text is compiled. The frontend
# drops every statement after an exit(0) that is followed by more of its block, and folds constant conditions.
EXIT, NEVER, TIMED = ('Port_abc_col_' + name + '_marker' for name in ('exit', 'if0', 'measure_time'))
# By marker: its declaration, how the frontend writes its use, and the original statement or condition in Rust.
MARKERS = {EXIT: ('void ' + EXIT + '(int);', r'\(\s*0 as ::core::ffi::c_int,?\s*\);', 'exit(0 as ::core::ffi::c_int);'),
           NEVER: ('int ' + NEVER + '(void);', r'\(\) != 0\b', '0 as ::core::ffi::c_int != 0'),
           TIMED: ('int ' + TIMED + '(void);', r'\(\) != 0\b', 'measure_time != 0')}

UNUSED = {'print_data': '0', 'kB': '0.00008617251324000000', 'MIN_VAL': '1.0e-12'}
AREF_RULES = ('macro_rules! Aref {\n'
              '    ($i:expr, $j:expr, $k:expr) => {\n'
              '        $i * CGlobals::MatDim * CGlobals::MatDim + $k * CGlobals::MatDim + $j\n'
              '    };\n'
              '}\n')
# The six uses of NULL in v5 and v6: how the frontend writes them, the original use, and how often it is there.
NULL_USES = ((r'\bif !fp\.is_null\(\) \{', 'if fp != NULL.cast::<FILE>() {', 4),
             (r'(\*out_list = )::core::ptr::null_mut::<(\*mut ::core::ffi::c_int)>\(\);', r'\1NULL.cast::<\2>();', 1),
             (r'(de = readdir\(dp\);\s*)if de\.is_null\(\) \{', r'\1if !(de != NULL.cast::<dirent>()) {', 1))
# while((de = readdir(dp)) != NULL) of remove_files_in_dir, after that.
READDIR_LOOP = r'loop \{\s*de = readdir\(dp\);\s*if !\(de != NULL\.cast::<dirent>\(\)\) \{\s*break;\s*\}'


def marked(source):
    """The C source with its markers, and how often each is used."""
    found = list(tokens(source))
    names = [token for _, token in found]
    exits = [found[k][0] for k in range(len(found) - 5)
             if names[k:k + 5] == ['exit', '(', '0', ')', ';'] and names[k + 5] != '}']
    source = replacements(source, [(at, at + len('exit(0);'), 'exit(0);', EXIT + '(0);') for at in exits])
    source, never = re.subn(r'\bif \(0\)', 'if (' + NEVER + '())', source)
    source, timed = re.subn(r'\bif \(measure_time\)', 'if (' + TIMED + '())', source)
    return source, {EXIT: len(exits), NEVER: never, TIMED: timed}


def prepare_frontend(name, data, folder):
    """The translation copy: the markers, and the missing declarations at the end of the line of the type they need."""
    source = data.decode()
    copy, uses = marked(source)
    declared = ' '.join([ZGEMM, *([] if '#include "mpi.h"' in source else [MPI]),
                         *(MARKERS[marker][0] for marker, count in uses.items() if count)])
    line = '\n' + TYPEDEF + '\n'
    assert copy.count(line) == 1, name
    copy = copy.replace(line, '\n' + TYPEDEF + ' ' + declared + '\n')
    correspondence = dict(declarations=declared, markers=uses, restoration_required_before_compilation=any(uses.values()))
    return adapted_frontend(name, data, folder, correspondence, None, copy.encode())


def restore_markers(text, original):
    _, uses = marked(original)
    for marker, (_, written, rust) in MARKERS.items():
        text, found = re.subn(r'\b' + marker + written, rust, text)
        text, declared = re.subn(r'\n[ \t]*fn ' + marker + r'\([^()]*\)(?: -> ::core::ffi::c_int)?;', '', text)
        assert (found, declared) == (uses[marker], uses[marker] > 0), (marker, found, declared)
    assert 'Port_abc_col_' not in text
    return text, uses


def rust_index(argument):
    """An argument of Aref as the frontend writes it: a number, a local, or a local plus No[spin]."""
    if argument.isdigit():
        return argument + ' as ::core::ffi::c_int'
    local, plus = re.fullmatch(r'([A-Za-z_]\w*)(\+No\[spin\])?', argument).groups()
    return local + ' + CGlobals::No[spin as usize]' if plus else local


def restore_aref(text, original):
    """Name the uses of Aref(i,j,k) again, which the frontend writes out, in the order of the original."""
    at, uses = 0, re.findall(r'\bAref\(([^()]*)\)', C_DIRECTIVE.sub(' ', strip_c(original)))
    for use in uses:
        i, j, k = (rust_index(argument.strip()) for argument in use.split(','))
        factors = ('(' + index + ')' if '+' in index else index for index in (i, k, j))
        written = '({} * CGlobals::MatDim * CGlobals::MatDim + {} * CGlobals::MatDim + {})'.format(*factors)
        found = re.compile(tokens_pattern(written) + r'(?=\s*as isize)').search(text, at)
        assert found, use
        at = found.start()
        text = text[:at] + f'Aref!({i}, {j}, {k})' + text[found.end():]
    return text, uses


def called(tokens, no_call, no_call_after):
    """How often each name stands before an opening parenthesis, without these names and those after these tokens."""
    return Counter(name for last, name, bracket in zip(['', *tokens], tokens, tokens[1:])
                   if bracket == '(' and re.match(r'(?!__)[A-Za-z_]', name) and name not in no_call
                   and last not in no_call_after)


def compare_calls(text, c_tokens):
    """Every function is called as often in Rust as in the active branches of the C source. Returns the number of calls."""
    # Aref and MIN are macros of Rust too; the frontend writes out S_ISREG and S_ISLNK of the C library.
    original = called(c_tokens, {'if', 'for', 'while', 'switch', 'return', 'sizeof', 'S_ISREG', 'S_ISLNK', 'Aref', 'MIN'},
                      {'void', 'int', 'double', 'dcomplex', 'char', 'long', 'float', 'DIR', 'FILE', '*'})
    rust = called(rust_tokens(text), {*RUST_KEYWORDS, 'Some'}, {'fn', '.', '::'})
    assert original == rust, (original - rust, rust - original)
    return sum(original.values())


def restore(name, text, original, unrestored):
    """The connected text with the original names at every original use, and the record."""
    c_tokens, macros = original_tokens(original, {}), c_macros(strip_c(original))
    text, markers = restore_markers(text, original)
    record = dict(markers=markers)
    definitions = unused_constants(text, original, {macro: UNUSED[macro] for macro in UNUSED if macro in macros})
    arrays, parameters, handles = {}, 0, ()
    if name in ('abc_col-v5', 'abc_col-v6'):
        for written, rust, count in NULL_USES:
            text, found = re.subn(written, rust, text)
            assert found == count, (written, found)
        scope = dropped_scope(unrestored, 'remove_files_in_dir', 'n', 'st')
        text = restore_scope(text, 'remove_files_in_dir', READDIR_LOOP, scope,
                             ('port_remove_files_in_dir_while', 'continue', 2))
        text, record['Aref'] = restore_aref(text, original)
        text, handle, _ = restore_mpi_handles(text, c_tokens, ['MPI_COMM_WORLD'])
        check_macros(original, {'measure_time': 1})
        definitions = [MIN_RULES.rstrip(), AREF_RULES.rstrip(), *definitions,
                       'pub const measure_time: ::core::ffi::c_int = 1 as ::core::ffi::c_int;', *handle]
        text = restore_timeval2(text, original)
        # The parameter `char filename[YOUSO10]` of three functions is a pointer, in their definitions and declarations.
        source, parameters = re.subn(r'(\(\s*char\s+filename)\s*\[\s*YOUSO10\s*\]', r'\1[]', original)
        text, arrays = restore_array_macros(text, source, {'YOUSO10': 500, 'fp_bsize': 2097152})
        record.update(arrays=arrays, array_parameters=parameters)
        handles = ('NULL', 'MPI_COMM_WORLD')
    text = add_definitions(text, definitions, 'pub const PI:')

    # Each macro is defined once, and its name is at every original use, also in the text of other macros. The Rust
    # declaration of an array names its size twice, for the type and for the value; that of a parameter does not.
    found, expected = Counter(rust_tokens(text)), Counter(c_tokens)
    expected.update(token for rows in macros.values() for _, body in rows for token in body)
    expected.update({macro: row['restored_declarations'] for macro, row in arrays.items()})
    expected['YOUSO10'] -= parameters
    for macro in (*macros, *handles):
        assert found[macro] == expected[macro] + 1, (name, macro, found[macro], expected[macro])
    return text, dict(record, macros=sorted(macros), calls=compare_calls(text, c_tokens))
