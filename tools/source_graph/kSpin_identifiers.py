"""Restore the kSpin family's original macro names after the common connection.

The original-name frontend emits every original function, binding, scope and
numerical expression. It expands some macro uses; this module names them again
at their actual active use sites and checks every count against the pinned
original under the same build condition (with or without -DSIGMAEK):
MPI constants, the PRINTFF macro, NULL comparisons, asize10 extents and the
Inputtools array extents; Tools_BandCalc defines all Tools_BandCalc.h macros.
Frontend artifacts are undone without changing processing: the K&R
function-pointer call in kSpin's main (now the C ABI call of the stored
pointer), the -DSIGMAEK `mode=(int(*)())X` casts and the missing for-body
scope of func_Brent. The four empty SigmaEK functions get one link section
each, so optimized rustc keeps their C function-address identity.
"""
import hashlib
import re

from source_text import (block_end, finish_declaration, matches, original_tokens, position, replacements, substituted,
                         tokens_pattern)
from identifier_audit import rust_tokens
from unit_connection import (MPI_HANDLES, NULL_DEFINITION, PRINTFF_RULES, check_macros, definition_pattern, dropped_scope,
                             restore_array_macros, restore_mpi_handles, restore_scope, typed_nodes, unused_constants)


# The constants of Tools_BandCalc.h.
HEADER_MACROS = {'PI': '3.1415926535897932384626', 'kB': '0.00008617251324000000', 'BohrR': '0.529177249',
                 'eV2Hartree': '27.2113845', 'asize10': '10', 'Shift_K_Point': '0.0', 'measure_time': '0'}


def restore_mpi(text, tokens, constants):
    text, definitions, uses = restore_mpi_handles(text, tokens, ['MPI_COMM_WORLD', 'MPI_DOUBLE', 'MPI_INT'])
    constants.update({macro: dict(original_uses=count, restored_uses=count, external_symbol=MPI_HANDLES[macro][0])
                      for macro, count in uses.items() if count})
    return text + ''.join('\n' + definition + '\n' for definition in definitions)


def restore_printff(text, tokens, constants, original, nodes):
    """Name each expanded `do { printf(...); fflush(stdout); } while (0)` again.

    Only compound statements whose frontend span starts at an original
    `PRINTFF` token are macro bodies; explicit `{ printf(...); fflush(stdout); }`
    blocks of the original source keep their own scope labels.
    """
    expected = tokens.count('PRINTFF')
    if not expected:
        assert 'PRINTFF' not in text
        return text
    edits, scopes, explicit = [], [], 0
    for label in re.finditer(r"'port_c_scope_(\d+):\s*\{", text):
        closing = block_end(text, label.end() - 1)
        body = text[label.end():closing - 1].strip()
        if not body.startswith('printf('):
            continue
        span = nodes['stmt', int(label[1])]['span']
        if not original.startswith('PRINTFF(', position(original, span)):
            explicit += 1
            continue
        assert span['end_line'] == 0, span
        call_end = block_end(body, body.index('('))
        if not re.fullmatch(r';\s*fflush\(CGlobals::stdout\);', body[call_end:]):
            continue
        arguments = body[len('printf('):call_end - 1].strip()
        end = closing
        after = re.match(r'\s*;', text[end:])
        if after:
            end += after.end()
        edits.append((label.start(), end, text[label.start():end], 'PRINTFF!(' + arguments + ');'))
        scopes.append(int(label[1]))
    assert len(edits) == expected, ('PRINTFF', len(edits), expected)
    text = replacements(text, edits)
    first = re.search(r'(?m)^extern "C" \{', text)
    text = text[:first.start()] + PRINTFF_RULES + text[first.start():]
    assert len(re.findall(r'\bPRINTFF!\(', text)) == expected
    constants['PRINTFF'] = dict(
        original_uses=expected, restored_uses=len(edits), explicit_original_blocks_kept=explicit,
        definition='printf(__VA_ARGS__); fflush(stdout); in one block, as the original do-while(0)',
        macro_body_scopes=sorted(scopes))
    return text


def restore_null(name, text, tokens, constants):
    """Name the original NULL comparisons lowered to is_null()."""
    uses = tokens.count('NULL')
    if name == 'Inputtools_kSpin':
        # Keep the accepted Inputtools connection (array macros only).
        constants['NULL'] = dict(original_uses=uses, restored_uses=0,
                                 policy='identical to the accepted source/Inputtools.c connection')
        return text
    if name == 'Tools_BandCalc':
        assert uses == 1 and len(re.findall(r'\bNULL\b', text)) == 2
        assert 'gettimeofday(&raw mut timev, NULL);' in text
        constants['NULL'] = dict(original_uses=1, preserved_uses=1)
        return text
    function_pointer = 1 if name == 'kSpin' else 0
    if function_pointer:
        # exec[0] of `kSpin exec[]={NULL, ...}` is the null function pointer None.
        assert re.search(r'let mut exec: \[kSpin; 7\] = \[\s*None,', text)
    expected = uses - function_pointer
    text, count = re.subn(r'\bif !fp\.is_null\(\) \{', 'if fp != NULL.cast::<FILE>() {', text)
    assert count == expected, (name, 'NULL', count, expected)
    if count and not re.search(r'\bpub const NULL\b', text):
        text += '\n' + NULL_DEFINITION + '\n'
    defined = 1 if re.search(r'\bpub const NULL\b', text) else 0
    assert len(re.findall(r'\bNULL\b', text)) == count + defined
    constants['NULL'] = dict(original_uses=uses, restored_uses=count,
                             null_function_pointer_initializer=function_pointer)
    return text


def restore_asize10(name, text, tokens, constants):
    uses = tokens.count('asize10')
    if not uses:
        return text
    malloc = (r'(\(::core::mem::size_of::<::core::ffi::c_char>\(\) as size_t\)\s*'
              r'\.wrapping_mul\()10( as size_t\))')
    text, mallocs = re.subn(malloc, r'\1asize10\2', text)
    arrays = decayed = 0
    if name == 'GetOrbital':
        declaration = (r'\blet mut SpeAtom: \[::core::ffi::c_char; 10\] = \[0; 10\];')
        text, arrays = re.subn(declaration, 'let mut SpeAtom: [::core::ffi::c_char; asize10 as usize] = '
                               '[0; asize10 as usize];', text)
        # SEQ(char str1[asize10], char str2[asize10]) parameters decay to char*.
        decayed = 4
        assert re.search(r'fn SEQ\(\s*mut str1: \*mut ::core::ffi::c_char,\s*'
                         r'mut str2: \*mut ::core::ffi::c_char,?\s*\)', text)
    assert mallocs + arrays + decayed == uses, (name, 'asize10', mallocs, arrays, decayed, uses)
    assert re.search(r'\bpub const asize10: ::core::ffi::c_int = 10 as ::core::ffi::c_int;', text)
    assert len(re.findall(r'\basize10\b', text)) == mallocs + 2 * arrays + 1
    constants['asize10'] = dict(original_uses=uses, malloc_extents=mallocs,
                                array_declarations=arrays,
                                C_array_parameter_extent_decay=decayed)
    return text


def restore_header_definitions(text, header, constants):
    """Tools_BandCalc owns Tools_BandCalc.h, including its unused macros."""
    defined = lambda macro: len(re.findall(definition_pattern(macro, HEADER_MACROS[macro]), text))
    added = [macro for macro in HEADER_MACROS if not defined(macro)]
    check_macros(header, HEADER_MACROS)
    text += ''.join('\n' + line + '\n' for line in unused_constants(text, header, {m: HEADER_MACROS[m] for m in added}))
    assert all(defined(macro) == 1 for macro in HEADER_MACROS)
    constants['Tools_BandCalc.h'] = dict(definitions=HEADER_MACROS, added_unused_definitions=added)
    return text


def restore_kSpin_call(text):
    """`(*exec[Calc_Type])();` calls the stored C-ABI pointer, not a Rust-ABI cast."""
    pattern = (r'::core::mem::transmute::<_, fn\(\) -> ::core::ffi::c_int>\(\s*Some\(\s*'
               r'(\(\*\(&raw mut exec as \*mut kSpin\)\.offset\(Calc_Type as isize\)\)\s*'
               r'\.expect\("non-null function pointer"\)),?\s*\)\s*'
               r'\.expect\("non-null function pointer"\),?\s*\)\(\);')
    text, count = re.subn(pattern, r'\1();', text)
    assert count == 1
    return text, dict(original='(*exec[Calc_Type])();', function_pointer_type='kSpin',
                      call_ABI='C, the stored unsafe extern "C" fn() -> c_int')


def keep_SigmaEK_addresses(text):
    """Keep the four empty SigmaEK functions at distinct addresses.

    C gives distinct functions distinct addresses, and the original separate
    executables store one of them in mode and compare it with FermiLoop in
    EigenValue_Problem. Optimized rustc merges identical #[no_mangle] bodies
    into aliases; one link section per function (GCC -ffunction-sections
    naming) keeps every original symbol a separate function. Bodies unchanged.
    """
    names = ('BandDispersion', 'GridCalc', 'FermiLoop', 'MulPOnly')
    for function in names:
        definition = '#[no_mangle]\npub unsafe extern "C" fn ' + function + '() {}'
        assert text.count(definition) == 1, function
        text = text.replace(definition, '#[no_mangle]\n#[link_section = ".text.' + function + '"]\n'
                            'pub unsafe extern "C" fn ' + function + '() {}')
    return text, dict(functions=list(names), sections=['.text.' + function for function in names],
                      reason='C function-address identity used by mode==FermiLoop; optimized rustc '
                             'otherwise aliases the identical empty bodies.')


def guard_band_dispersion(text):
    """Keep the old kSpin variant's input diagnostics and its original path indices.

    After input_close, every rank knows the full range i=1..Band_Nkpath (C:185).
    S_knum and numK have num_procs entries (152, 213). Reject the invalid range
    before allocating line_Nk or starting any of the broadcasts.
    """
    checks = (
        ('line_Nk =', 'CGlobals::Band_Nkpath <= 0',
         'Band_Dispersion.c:160-183,620: Band_Nkpath <= 0 leaves Count_data unset and skips .AMulPBand creation'),
        ('line_Nk =', 'CGlobals::Band_Nkpath >= num_procs',
         'Band_Dispersion.c:240-242: path i reaches num_procs and indexes S_knum[i] and numK[i] out of bounds'),
        ('fseek(fp1,', 'fp1.is_null()',
         'Band_Dispersion.c:623-624: cannot reopen .AMulPBand for fseek'),
    )
    for before, condition, reason in checks:
        guard = f'if {condition} {{ crate::port_boundary::Port_unported("{reason}"); }}\n'
        text = substituted(r'\b' + tokens_pattern(before), guard + r'\g<0>', text)
    return text, {condition: reason for _, condition, reason in checks}


def band_dispersion_buffers(text):
    """Define the old variant's unset coordinates and evaluate receive pointers only on rank zero."""
    # C:190, 221-265. The first broadcasts select S_knum[i], so they need not fill the row on every rank.
    row, = matches(r'\blet\s+(fresh\d+)\s*' + tokens_pattern('= &raw mut *k_xyz.offset(j as isize);'), text)
    start = row.end()
    end = finish_declaration(text, start)
    allocation = text[start:end]
    assert re.match(r'\s*' + tokens_pattern(f'*{row[1]} = malloc('), allocation)
    extent = '(size_Tknum + 1 as ::core::ffi::c_int) as size_t'
    sized = substituted(tokens_pattern(extent), 'Port_points', allocation)
    initialized = (f'\nlet Port_points = {extent};' + sized +
                   f'\nif !(*{row[1]}).is_null() {{ (*{row[1]}).write_bytes(0, Port_points); }}')
    text = replacements(text, [(start, end, allocation, initialized)])

    # C:363-389, 500-502. Keep the sends, counts, displacements and collective order intact.
    text = substituted(tokens_pattern('let mut recvCount:'), r'let mut Port_dummy = 0.0f64;\n\g<0>', text)
    for target in ('*MulP_Band.offset(j1 as isize)', '*(*Orb2MulP_Band.offset(j1 as isize)).offset(i1 as isize)'):
        pointer = tokens_pattern(target + ' as *mut ::core::ffi::c_void')
        text = substituted(pointer + r'(?=\s*,\s*recvCount\b)', r'Port_recvbuf(myrank, &mut Port_dummy, || { \g<0> })', text)
    return text + '''
// MPI_Gatherv ignores recvbuf off root. Only root has initialized the pointer slots.
fn Port_recvbuf(
    Port_rank: ::core::ffi::c_int,
    Port_dummy: &mut f64,
    Port_root: impl FnOnce() -> *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    if Port_rank == 0 {
        Port_root()
    } else {
        ::core::ptr::from_mut(Port_dummy).cast()
    }
}
'''


def restore(name, variant, text, original, header, details, typed):
    defines = {'SIGMAEK': '1'} if variant == 'SIGMAEK' else {}
    tokens = original_tokens(original, defines)
    constants, specific = {}, {}
    text = restore_mpi(text, tokens, constants)
    nodes = typed_nodes(typed)
    text = restore_printff(text, tokens, constants, original, nodes)
    text = restore_null(name, text, tokens, constants)
    text = restore_asize10(name, text, tokens, constants)
    if name == 'Inputtools_kSpin':
        text, arrays = restore_array_macros(
            text, original, {'MAXNEST': 14, 'BUFSIZE': 4096, 'SIZE_LOGICAL_DEFAULT': 10})
        constants['arrays'] = arrays
    if name == 'Tools_BandCalc':
        text = restore_header_definitions(text, header, constants)
    if name == 'FermiLoop':
        # The body of the for of func_Brent; both of its breaks end that loop.
        scope = dropped_scope(details['unrestored'], 'func_Brent', 's', 't', 'tmp', 'u')
        text = restore_scope(text, 'func_Brent', r'while i < loopMAX \{', scope, ('port_func_Brent_for', 'break', 2))
        specific['func_Brent_scope'] = scope
    else:
        assert not details['unrestored'], (name, details['unrestored'])
    if name == 'kSpin':
        text, specific['function_pointer_call'] = restore_kSpin_call(text)
        assert 'transmute' not in text
    if name == 'Band_Dispersion':
        text, specific['undefined_access_guards'] = guard_band_dispersion(text)
        text = band_dispersion_buffers(text)
        specific['k_xyz_initialization'] = 'Zero each allocated row before the local writes and the original broadcasts.'
        specific['MPI_Gatherv_recvbuf'] = 'Read MulP_Band and Orb2MulP_Band on root only. Other ranks pass a local double.'
    if name == 'SigmaEK':
        text, specific['distinct_function_addresses'] = keep_SigmaEK_addresses(text)
    if variant == 'SIGMAEK' and name != 'kSpin':
        # `mode=(int(*)())BandDispersion;` stores the function itself here.
        text, count = re.subn(r'\bCGlobals::mode = Some\(' + name + r'\) as kSpin;',
                              'CGlobals::mode = Some(' + name
                              + ' as unsafe extern "C" fn() -> ::core::ffi::c_int);', text)
        assert count == 1, (name, 'mode')
        specific['mode_function_pointer'] = dict(original='mode=(int(*)())' + name + ';',
                                                 explicit_cast='unsafe extern "C" fn() -> c_int')
    # Header constants the frontend already keeps at every active use.
    counts = rust_tokens(text)
    kept = {}
    for macro in ('PI', 'BohrR', 'eV2Hartree', 'Shift_K_Point', 'measure_time', 'kB'):
        uses = tokens.count(macro)
        defined = len(re.findall(r'\bpub const ' + macro + r':', text))
        assert defined <= 1 and counts.count(macro) == uses + defined, (name, macro, uses, counts.count(macro))
        assert defined or not uses
        if uses:
            kept[macro] = uses
    constants['preserved_header_constants'] = kept
    # F77_NAME pastes the external LAPACK symbol name; no Rust token remains.
    if 'F77_NAME' in tokens:
        constants['F77_NAME'] = dict(original_uses=tokens.count('F77_NAME'),
                                     external_symbols=sorted(set(re.findall(r'\b(dstevx_)\(', text))))
    return text, dict(original_sha256=hashlib.sha256(original.encode()).hexdigest(),
                      build_condition=variant, frontend_defines=sorted(defines),
                      constants=constants, source_specific=specific,
                      numerical_body_edits=0)
