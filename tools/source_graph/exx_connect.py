"""Connect the generated exact_exchange original-name units.

Program units (the exx library, its OpenMX interface and Calc_OLPexp) join the
original program crate with the steps of unit_connection.py, as those of
connect_program.py do; that one is not run because it rewrites the shared
program connection record. The four standalone programs (ker_cp_decomp,
ker_cp_decomp2, ker_cp_decomp3, lebedev_euler_xyz) get module linkage in
runtime/exact_exchange as the reference_tests connector does.

Recorded group adaptations of the generated text:
- `__FILE__` expands to the bare original file name, as the original makefile
  compiles every unit from source/ (`$(CC) -c <unit>.c`); the frontend saw the
  absolute reference path.
- exx.c names a local and the parameters of its accessors `self`, which Rust
  cannot bind (`r#self` is invalid). The local is spelled `Port_self`, and
  receivers() makes the parameters raw-pointer receivers named self.
- exx_log.c defines the only C-variadic functions of the reference; stable
  Rust cannot define them. variadic_entries() writes their entries.
- unreachable_tail() restores the end of EXX_Index_Cmp_OP, which the frontend
  omits after an exhaustive if/else of returns.
- NULL at its one lebedev_euler_xyz use.

Development step only: no numerical acceptance. Runs inside the allocation.
"""
from pathlib import Path
import json
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from source_text import block_end
from exx_identifiers import CONSTANT_BRANCHES, INTERFACE, header_constants, path_arrays, restore_constants, restore_interface
from exx_units import PROGRAM_UNITS, STANDALONE_UNITS
from unit_connection import (FOREIGN_FUNCTION, NULL_DEFINITION, PRIVATE, PROGRAM, STORAGE, Crate, arguments,
                             connect_functions, connect_native, first_owner, generated_units, original_source, owners_in,
                             parsed, program_files, program_functions, provided_functions, restore_bindings, sha,
                             typed_nodes, typed_tree, write_connection)

# Active EXX_ERROR/EXX_WARN/assert sites (each expands __FILE__ once), without
# the one in the tail that unreachable_tail() restores.
FILE_SITES = {'exx': 1, 'exx_index': 0, 'exx_vector': 1, 'exx_log': 1, 'exx_debug': 2,
              'exx_file_eri': 3, 'exx_file_overlap': 5, 'exx_rhox': 7, 'exx_xc': 0,
              'exx_interface_openmx': 6, 'Calc_OLPexp': 0}


def bare_file_names(name, text, reference):
    absolute = str(reference / 'source' / (name + '.c'))
    pattern = 'b"' + absolute + '\\0"'
    count = text.count(pattern)
    assert count == FILE_SITES[name], (name, count, FILE_SITES[name])
    return text.replace(pattern, 'b"' + name + '.c\\0"'), count


def restore_exx(row, source, parser):
    """The restoration of port_input.py, with `self` as Port_self."""
    generated = Path(row['generated_path'])
    typed = typed_tree(row)
    node_map = typed_nodes(typed)
    prior = json.loads((generated.parents[2] / 'original-bindings.json').read_bytes())
    # Rust cannot bind the C keyword spelling `self`; the restoration's C-side
    # metadata names those declarations Port_self (local of EXX_New and the
    # accessor parameters), and every other binding keeps its C spelling.
    renamed = 0
    for key, node in node_map.items():
        if key[0] == 'decl' and node.get('name') == 'self' and node.get('source') == str(source):
            node['name'] = 'Port_self'
            renamed += 1
    for function in prior['functions']:
        for binding in function['bindings']:
            if binding['original']['name'] == 'self':
                binding['original']['name'] = 'Port_self'
    assert renamed >= 23, renamed  # the EXX_New local and 22 parameters
    data = generated.read_text()
    # The frontend's declaration map names this binding `self_0`; its printer
    # emitted `r#self`. Give the restoration the mapped spelling.
    assert data.count('r#self') == 116 and 'Port_self' not in data and 'self_0' not in data
    # Kept beside the generated text as evidence; never inside the crates.
    work = generated.parent / 'exx.port-restored.rs'
    work.write_text(data.replace('r#self', 'self_0'))
    details = restore_bindings(lambda path: parsed(parser, path)[0], work, source, prior['functions'], node_map,
                               typed['events'], typed['scopes'])
    assert not details['unrestored'], details['unrestored']
    text = work.read_text()
    return text, dict(details=details, generated_sha256=sha(data.encode()), restored_path=str(work),
                      renamed_C_declarations=renamed,
                      keyword_spelling=dict(original='self', Rust='Port_self (local of EXX_New); '
                                            'parameters become raw-pointer receivers by hand adaptation'))


RECEIVER = re.compile(r'#\[no_mangle\]\npub unsafe extern "C" fn (\w+)\(\s*mut Port_self: \*(const|mut) EXX_t,?')


def receivers(text):
    """C parameters named `self` become by-value raw-pointer receivers.

    `self` cannot be a Rust function argument (also not as r#self). An
    extern "C" method with a raw-pointer receiver keeps the spelling and the
    C calling convention (first argument), and `#[no_mangle]` keeps the C
    symbol; this follows runtime/python/pyopenmx_api.rs. Bodies are unchanged
    apart from the receiver name and the trait path of receiver calls.
    """
    found = list(RECEIVER.finditer(text))
    names = [m[1] for m in found]
    assert len(names) == 22 and len(set(names)) == 22, names
    kinds = {m[1]: m[2] for m in found}
    pieces, signatures, cursor = [], {'const': [], 'mut': []}, 0
    methods = {'const': [], 'mut': []}
    for m in found:
        end = block_end(text, text.index('{', m.start()))
        item = text[m.start():end]
        pieces.append(text[cursor:m.start()])
        cursor = end
        head, body = item.split('{', 1)
        head = head.replace('#[no_mangle]\npub unsafe extern "C" fn', 'unsafe extern "C" fn', 1)
        head = re.sub(r'mut Port_self: \*(?:const|mut) EXX_t,?', 'self,', head, count=1)
        # Declarations without bodies take no binding patterns (`mut`).
        signatures[m[2]].append(re.sub(r'\bmut (\w+):', r'\1:', head.rstrip()) + ';')
        for other in names:
            body = re.sub(r'\b' + other + r'\(Port_self\)',
                          ('Port_EXX_self' if kinds[other] == 'const' else 'Port_EXX_mut_self')
                          + '::' + other + '(self)', body)
        body = re.sub(r'\bPort_self\b', 'self', body)
        methods[m[2]].append('#[no_mangle]\n' + head + '{' + body)
    pieces.append(text[cursor:])
    text = ''.join(pieces)
    assert not RECEIVER.search(text) and len(re.findall(r'\bPort_self: \*', text)) == 1  # EXX_New's local
    block = ('\n// `self` cannot be a Rust function argument (nor r#self). Raw-pointer receivers keep the\n'
             '// original spelling and the C calling convention; #[no_mangle] keeps each C symbol.\n'
             'pub trait Port_EXX_self: Sized {\n' + '\n'.join(signatures['const']) + '\n}\n'
             'impl Port_EXX_self for *const EXX_t {\n' + '\n'.join(methods['const']) + '\n}\n'
             'pub trait Port_EXX_mut_self: Sized {\n' + '\n'.join(signatures['mut']) + '\n}\n'
             'impl Port_EXX_mut_self for *mut EXX_t {\n' + '\n'.join(methods['mut']) + '\n}\n')
    assert text.count(STORAGE) == 1
    text = text.replace(STORAGE, block + STORAGE)
    return text, dict(receiver_functions=names, const_receivers=len(methods['const']),
                      mut_receivers=len(methods['mut']), local='EXX_New keeps the C local self as Port_self')


VA_ENTRY = '''#[unsafe(naked)]
#[no_mangle]
pub unsafe extern "C" fn {name}(fmt: *const ::core::ffi::c_char) {{
    // C-variadic entry: GCC's va_start prologue (x86-64 SysV register save area,
    // first stack argument), then the original body in {body}.
    ::core::arch::naked_asm!(
        "push rbp",
        "mov rbp, rsp",
        "sub rsp, 192",
        "mov [rsp], rdi",
        "mov [rsp+8], rsi",
        "mov [rsp+16], rdx",
        "mov [rsp+24], rcx",
        "mov [rsp+32], r8",
        "mov [rsp+40], r9",
        "test al, al",
        "je 2f",
        "movaps [rsp+48], xmm0",
        "movaps [rsp+64], xmm1",
        "movaps [rsp+80], xmm2",
        "movaps [rsp+96], xmm3",
        "movaps [rsp+112], xmm4",
        "movaps [rsp+128], xmm5",
        "movaps [rsp+144], xmm6",
        "movaps [rsp+160], xmm7",
        "2:",
        "lea rax, [rbp+16]",
        "mov [rsp+176], rax",
        "mov rsi, rsp",
        "call {{body}}",
        "leave",
        "ret",
        body = sym {body},
    )
}}
'''
VA_SUPPORT = '''
/// Rust-only: register save area that the C-variadic entries pass on (six GP
/// registers, eight XMM registers, address of the first stack argument).
#[repr(C)]
pub struct Port_va_frame {
    Port_gp: [u64; 6],
    Port_fp: [[u64; 2]; 8],
    Port_overflow: *mut ::core::ffi::c_void,
}
/// Rust-only `va_start(argp, fmt)` for one named pointer argument (x86-64 SysV).
unsafe fn Port_va_start(Port_ap: *mut __va_list_tag, Port_frame: *mut Port_va_frame) {
    (*Port_ap).gp_offset = 8;
    (*Port_ap).fp_offset = 48;
    (*Port_ap).overflow_arg_area = (*Port_frame).Port_overflow;
    (*Port_ap).reg_save_area = Port_frame as *mut ::core::ffi::c_void;
}
/// Rust-only C-variadic call view of the original EXX_Log_Print symbol.
mod Port_variadic {
    extern "C" {
        pub fn EXX_Log_Print(fmt: *const ::core::ffi::c_char, ...);
    }
}
'''


def variadic_entries(text):
    """Stable Rust cannot define C-variadic functions (c_variadic is unstable).

    Each original variadic function keeps its name and C symbol as a naked
    entry with the original named parameter; it performs the compiler's
    va_start register save and continues in Port_<name>, which holds the
    original body (locals myrank/argp, the rank test, vfprintf, fflush).
    va_end is a no-op on x86-64 SysV, as GCC's __builtin_va_end.
    """
    records = []
    for name in ('EXX_Log_StdOut', 'EXX_Log_StdErr', 'EXX_Log_Print'):
        start = text.index('#[no_mangle]\npub unsafe extern "C" fn ' + name
                           + '(mut fmt: *const ::core::ffi::c_char, mut args: ...) {')
        end = block_end(text, text.index('{', start))
        item = text[start:end]
        body = item.split('{', 1)[1]
        assert body.count('argp = args.clone();') == 1 and body.count('argp.as_va_list()') == 1, name
        body = body.replace('let mut argp: ::core::ffi::VaListImpl;',
                            'let mut argp: va_list = [__va_list_tag {\n'
                            '        gp_offset: 0,\n        fp_offset: 0,\n'
                            '        overflow_arg_area: ::core::ptr::null_mut(),\n'
                            '        reg_save_area: ::core::ptr::null_mut(),\n    }];')
        body = body.replace('argp = args.clone();', 'Port_va_start(argp.as_mut_ptr(), Port_frame);')
        body = body.replace('argp.as_va_list()', 'argp.as_mut_ptr()')
        continuation = ('unsafe extern "C" fn Port_' + name + '(mut fmt: *const ::core::ffi::c_char, '
                        'Port_frame: *mut Port_va_frame) {' + body)
        entry = VA_ENTRY.format(name=name, body='Port_' + name)
        text = text[:start] + entry + continuation + text[end:]
        records.append(name)
    calls = len(re.findall(r'(?<![:\w])EXX_Log_Print\(', text)) - 1
    text = re.sub(r'(?<![:\w])EXX_Log_Print\((?!fmt: \*const ::core::ffi::c_char\) \{)',
                  'Port_variadic::EXX_Log_Print(', text)
    assert calls == 5, calls
    old = '__arg: ::core::ffi::VaList,'
    assert text.count(old) == 1
    text = text.replace(old, '__arg: *mut __va_list_tag,')
    assert text.count(STORAGE) == 1
    text = text.replace(STORAGE, VA_SUPPORT + STORAGE)
    return text, dict(entries=records, internal_calls=calls,
                      va_list='x86-64 SysV __va_list_tag[1]; vfprintf takes its pointer as in C')


def unreachable_tail(text, original_text):
    """Restore the statements after EXX_Index_Cmp_OP's exhaustive if/else.

    The frontend drops them because every branch returns; the original keeps
    the diagnostic, abort and return 0 (never reached).
    """
    line = original_text.splitlines().index('  fprintf(stderr, "***ERROR: %s (%d)\\n", __FILE__, __LINE__);') + 1
    start = text.index('pub unsafe extern "C" fn EXX_Index_Cmp_OP(')
    end = block_end(text, text.index('{', start))
    item = text[start:end]
    assert item.endswith('    };\n}')
    tail = ('    fprintf(\n        CGlobals::stderr,\n'
            '        b"***ERROR: %s (%d)\\n\\0" as *const u8 as *const ::core::ffi::c_char,\n'
            '        b"exx_index.c\\0" as *const u8 as *const ::core::ffi::c_char,\n'
            '        ' + str(line) + ' as ::core::ffi::c_int,\n    );\n'
            '    abort();\n    return 0 as ::core::ffi::c_int;\n}')
    item = item[:-1] + tail
    text = text[:start] + item + text[end:]
    text = text.replace('#[no_mangle]\npub unsafe extern "C" fn EXX_Index_Cmp_OP(',
                        '#[no_mangle]\n#[allow(unreachable_code)]\npub unsafe extern "C" fn EXX_Index_Cmp_OP(', 1)
    return text, dict(function='EXX_Index_Cmp_OP', original_line=line,
                      statements=['fprintf(stderr, ...)', 'abort()', 'return 0'])


def connect_program_unit(crate, name, row, reference, owners, header, macros):
    source, restored = original_source(row, reference), None
    original_text = source.read_text()
    if name == 'exx':
        # port_input.py stopped before its binding restoration because the
        # frontend emitted `r#self`, which is not a Rust identifier. Run the
        # same restoration here on that text, spelling the C keyword
        # binding `self` as `Port_self`; receivers() below then turns the
        # parameters into raw-pointer receivers named self.
        assert row['status'] == 'generation-failed' and 'cannot parse string into token stream' in row['error']
        restored, row['exx_restoration'] = restore_exx(row, source, crate.binding_parser)
    text, held, record = crate.join(row, original_text, first_owner(owners, 'program/' + name + '.rs'), restored,
                                    blank=False)
    text = connect_native(text, name)
    text, file_sites = bare_file_names(name, text, reference)
    adaptation = None
    if name == 'exx':
        text, adaptation = receivers(text)
    if name == 'exx_log':
        text, adaptation = variadic_entries(text)
        # glibc's assert passes __PRETTY_FUNCTION__; GCC (the original build
        # compiler) spells it in C as the plain name, clang (the frontend) with
        # the full signature. Keep the original build's diagnostic.
        old = ('pub const __ASSERT_FUNCTION: [::core::ffi::c_char; 24] = unsafe {\n'
               '    ::core::mem::transmute::<[u8; 24], [::core::ffi::c_char; 24]>(*b"void EXX_Log_Open(void)\\0")\n};')
        assert text.count(old) == 1
        text = text.replace(old, 'pub const __ASSERT_FUNCTION: [::core::ffi::c_char; 13] = unsafe {\n'
                            '    ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"EXX_Log_Open\\0")\n};')
        adaptation['assert_function'] = 'EXX_Log_Open (GCC __PRETTY_FUNCTION__ in C)'
    if name == 'exx_index':
        text, adaptation = unreachable_tail(text, original_text)
    if name == INTERFACE:
        # `MPI_Comm g_exx_mpicomm = MPI_COMM_NULL;` takes the address of an
        # extern static, which needs no unsafe block (unused_unsafe).
        text, count = re.subn(r'(pub static mut g_exx_mpicomm: MPI_Comm =)\s*unsafe\s*\{\s*'
                              r'(&raw const ompi_mpi_comm_null\b[^{};]*?)\s*\};', r'\1 \2;', text)
        assert count == 1
        text = restore_interface(text, (source.parent/'exx_def_openmx.h').read_text(), source.with_suffix('.h').read_text())
        adaptation = dict(g_exx_mpicomm_initializer='MPI_COMM_NULL address without an unsafe block',
                          interface_headers=['exx_def_openmx.h', source.with_suffix('.h').name])
    text, arrays = path_arrays(text, original_text, header, macros)
    if arrays:
        record['EXX_PATHLEN'] = arrays
    return text, dict(record, adaptation=adaptation, shared_globals=held['shared'], bare_FILE_sites=file_sites)


def connect_standalone_unit(crate, name, row, reference):
    original = original_source(row, reference).read_bytes().decode()
    # Independent executables: original globals keep their names in this
    # program's storage namespace without a shared C symbol.
    text, held, record = crate.join(row, original, lambda static: PRIVATE, blank=False)
    text, private = connect_functions(text, row['original_functions'])
    assert '#[no_mangle]' not in text
    # These programs have no file-scope variables: drop the empty storage
    # namespace that the frontend emits.
    empty = STORAGE + '\n}\n'
    assert text.count(empty) == 1 and not held['private'], name
    text = text.replace(empty, '\n')
    constants = None
    if name in CONSTANT_BRANCHES:
        assert row['utility_frontend_adaptation']['original_source_unchanged']
        text, constants = restore_constants(name, text)
    null_uses = 0
    if name == 'lebedev_euler_xyz':
        # `if ((fp = fopen(argv[2],"r")) != NULL)`: keep the original NULL.
        text, null_uses = re.subn(r'if !fp\.is_null\(\) \{', 'if fp != NULL.cast::<FILE>() {', text)
        assert null_uses == 1
        if not re.search(r'\bpub const NULL\b', text):
            text += '\n' + NULL_DEFINITION + '\n'
        assert len(re.findall(r'\bpub const NULL\b', text)) == 1
    return text, dict(record, original_globals_with_program_storage=held['private'],
                      original_functions_without_C_export=private, restored_NULL_uses=null_uses,
                      restored_constant_branches=constants)


def main():
    args = arguments(__doc__)
    header = (args.reference/'source/exx.h').read_text()
    macros = header_constants(header)
    rows = generated_units(args.generation, PROGRAM_UNITS + STANDALONE_UNITS, failed=('exx',))
    # Owners of original globals: the existing raw source modules and program
    # units (as connect_program.py computes them), excluding this group.
    untranslated, others = program_files(PROGRAM_UNITS)
    owners = owners_in([*untranslated, *others])
    crates = dict(program=(Crate(args, PROGRAM, PROGRAM_UNITS), PROGRAM_UNITS),
                  standalone=(Crate(args, 'runtime/exact_exchange', STANDALONE_UNITS), STANDALONE_UNITS))
    records, program = {}, {}
    for kind, (crate, units) in crates.items():
        records[kind] = {}
        for name in units:
            if kind == 'program':
                text, record = connect_program_unit(crate, name, rows[name], args.reference, owners, header, macros)
                program[name] = text
            else:
                text, record = connect_standalone_unit(crate, name, rows[name], args.reference)
            crate.path(name).write_text(text)
            records[kind][name] = dict(record, generation=rows[name], rust_sha256=sha(text.encode()))
    # Every original OpenMX function these units call must have a Rust
    # provider; this group adds no failing boundary for openmx callees.
    target = program_functions(args.runs)
    unprovided = target - provided_functions([*(path.read_text() for path in others), *program.values()], PROGRAM_UNITS)
    missing = {name: found for name, text in program.items()
               if (found := [symbol for symbol in FOREIGN_FUNCTION.findall(text) if symbol in unprovided])}
    write_connection(args.output, **records, unprovided_openmx_callees=missing, numerical_acceptance=False)


if __name__ == '__main__':
    main()
