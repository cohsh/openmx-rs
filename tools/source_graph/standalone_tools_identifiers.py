"""Keep the standalone variant tools' original declarations, macros and branches.

Numerical and I/O bodies are emitted by the existing original-name frontend
(port_input.py). This module only (1) prepares pinned translation copies or
declaration headers whose differences from the fixed original are recorded,
and (2) restores original macro names at their actual use sites in the
generated Rust. It never edits the fixed original source.
"""
from pathlib import Path
import re

from source_text import function_span, original_tokens, tokens_pattern
from identifier_audit import rust_tokens, strip_c
from unit_connection import (MIN_RULES, NULL_DEFINITION, adapted_frontend, add_definitions, dropped_scope,
                             restore_array_macros, restore_scope, restore_timeval2, sha, unused_constants)


SOURCE_SHA256 = {
    '1d_periodic_well': 'b246144a05633c448d2252d540b4d604f05176f9db7f82c735369fc72ed36ace',
    'check_lead': '33e08848043fc4897cc2e7636150401f850a181567b090e92aba89bbc203db66',
    'BentNT': 'f10d697f1ba08e2d888dbb3592df36ab3ff5b94622a3d07692e1e3c57a5197b8',
    'chi_symmetry': 'f3f3445a6e570beb99d5a87968538fcb5848f6464c4ddd19f498c60bb0b2701d',
    'rot': '2b3729e33873acade28fd651634a0be5fc73d7ae92d97abfa3a8b7ddc8bb148a',
    'find_Emin': '2a2c4e66d3bade900d24b7ce6ecc9d40482e104a0167b63f75cd7ce99dc43a1f',
    'find_Emin0': 'cd49ba8ac8edc39ab6995184f478307d07de3c6c686df883fedfedf7fbd23b05',
    'find_Emin2': 'a79dd5e92168ffa733459dcb4ad83f9c0a1e832b8ddc61d9e0793788f86f8c16',
    'find_Emin_withS': '1e002e391b43dae9023b12ef7637ca83869db9000f931f7aff6f91470e6467b0',
    'dc': '90b0c4debda03d9764aae33fac98189e45e94f02f1ccffebd26f6d322a7ecdc5',
    'TRAN_Read': 'a09d5c9c26fdf67cf3573b05086e5076635a3d95ebda4f4bd072d0799d973c0c',
}
OPENMX_COMMON_SHA256 = '3c45348475e112a7342dc18563e1360374f6881cebeac4e1e0c90369d3737c4d'

# check_lead.c:527 reads DFT_DATA_PATH, which no part of its translation unit
# declares, so the original target does not compile. The only declaration in
# the fixed tree is source/openmx_common.h:24 (YOUSO10) and :2833. Both the C
# comparison build and the Rust generation take exactly those two lines; no
# original code assigns the array in this executable, so it stays all zero.
CHECK_LEAD_DECLARATIONS = ('#define YOUSO10     500\n'
                           'char DFT_DATA_PATH[YOUSO10];\n')
OPENMX_COMMON_LINES = {24: '#define YOUSO10     500        /* length of a file name                           */',
                       2833: 'char DFT_DATA_PATH[YOUSO10];'}

# dc.c calls zgemm_/dgetrf_/dgetri_, qsort and omp_get_wtime without any
# declaration (implicit int in the original GNU C build; dc.c includes neither
# <stdlib.h> nor <omp.h>). The frontend needs their parameter types and emits
# no declaration for an unprototyped implicit function; the declarations keep
# the implicit int return (also for omp_get_wtime, whose library value is a
# double: the original dtime converts the int return register, an original
# defect that only feeds the unprinted measure_time timers) and take the
# parameter names of source/lapack_prototypes.h and of the glibc <stdlib.h>
# qsort. They are placed on the dcomplex typedef line so that every later source
# position is unchanged.
DC_TYPEDEF = 'typedef struct { double r,i; } dcomplex;'
DC_DECLARATIONS = (
    ' int zgemm_(char* TRANSA, char* TRANSB, int * M, int * N,int *K, dcomplex *alpha,'
    ' dcomplex *A, int *LDA, dcomplex *B, int*LDB, dcomplex *beta, dcomplex *C, int *LDC);'
    ' int dgetrf_(int *M, int *N,double *A, int *LDA, int *IPIV, int *INFO);'
    ' int dgetri_( int *N, double *A, int *LDA, int *IPIV, double *WORK, int *LWORK, int *INFO);'
    ' int qsort(void *__base, size_t __nmemb, size_t __size, int (*__compar)(const void *, const void *));'
    ' int omp_get_wtime(void);'
    ' int Port_dc_measure_time_marker(void);')
# The frontend folds the constant-false `if (measure_time){...}` statements of
# DC_col/DC_noncol away. A declaration-only marker keeps both original branches;
# the connector restores measure_time and removes the marker before compilation.
MEASURE_TIME_MARKER = 'Port_dc_measure_time_marker'


def prepare_frontend(name, data, folder, reference):
    """Return declaration flags and an optional pinned translation copy."""
    assert sha(data) == SOURCE_SHA256[name], name
    active = source = data.decode()
    declarations = None
    if name == 'check_lead':
        assert source.count('DFT_DATA_PATH') == 1 and 'YOUSO10' not in source
        assert re.search(r'(?m)^  sprintf\(DirPAO,"%s/PAO/",DFT_DATA_PATH\);$', source)
        common = (reference / 'source/openmx_common.h').read_bytes()
        assert sha(common) == OPENMX_COMMON_SHA256
        lines = common.decode().splitlines()
        assert {n: lines[n - 1] for n in OPENMX_COMMON_LINES} == OPENMX_COMMON_LINES
        declarations = CHECK_LEAD_DECLARATIONS
        correspondence = dict(
            original_defect='check_lead.c:527 uses DFT_DATA_PATH without a declaration; the fixed target fails '
                            'to compile (gcc 13.3: error: DFT_DATA_PATH undeclared).',
            declaration_source='source/openmx_common.h:24 (YOUSO10) and :2833 (char DFT_DATA_PATH[YOUSO10];)',
            value='zero-initialized: no original code of this executable assigns it',
            same_declaration_in_C_comparison_build=True, numerical_body_edits=0)
    elif name == 'dc':
        assert source.count(DC_TYPEDEF) == 1
        assert source.splitlines()[21] == DC_TYPEDEF
        assert '#include <stdlib.h>' not in source
        assert '<omp.h>' not in source
        for function in ('zgemm_', 'dgetrf_', 'dgetri_', 'qsort', 'omp_get_wtime'):
            assert not re.search(r'\b(?:void|int)\s+' + function + r'\s*\(', source), function
        active = source.replace(DC_TYPEDEF, DC_TYPEDEF + DC_DECLARATIONS, 1)
        active, markers = re.subn(r'\bif \(measure_time\)\{', 'if (' + MEASURE_TIME_MARKER + '()){', active)
        assert markers == 2
        correspondence = dict(
            implicit_functions=['zgemm_', 'dgetrf_', 'dgetri_', 'qsort', 'omp_get_wtime'],
            original_implicit_return_type='int',
            parameter_names='source/lapack_prototypes.h; glibc <stdlib.h> for qsort',
            placement='dc.c line 22 (dcomplex typedef), same line',
            other_implicit_declarations='malloc, realloc, free, exit, memcpy and strcasecmp are library builtins '
                                        'with their library types in both GCC and the frontend',
            constant_false_conditions='measure_time', branches=markers, marker=MEASURE_TIME_MARKER,
            markers_have_no_implementation=True, restoration_required_before_compilation=True,
            numerical_body_edits=0)
    else:
        correspondence = dict(translation_copy=False)
    return adapted_frontend(name, data, folder, correspondence, declarations, active.encode())


C_INT = '::core::ffi::c_int'
C_CHAR = '::core::ffi::c_char'
DC_UNUSED = {'print_data': '0', 'AU2Debye': '2.54174776', 'AU2Mucm': '5721.52891433',
             'conductivity_unit': '4599847.9907856912', 'MIN_VAL': '1.0e-12'}


# find_Emin_withS.c:81-95, the statements after main's exit(0) that the frontend
# drops; spelled as the frontend spells the same statements elsewhere in the unit.
WITHS_TAIL = (
    '    Emin = find_Emin(n, a, s);\n'
    '    printf(\n'
    '        b"Emin=%18.15f\\n\\0" as *const u8 as *const ::core::ffi::c_char,\n'
    '        Emin,\n'
    '    );\n'
    '    i = 0 as ::core::ffi::c_int;\n'
    '    while i < n + 3 as ::core::ffi::c_int {\n'
    '        free(*a.offset(i as isize) as *mut ::core::ffi::c_void);\n'
    '        i += 1;\n'
    '    }\n'
    '    free(a as *mut ::core::ffi::c_void);\n'
    '    i = 0 as ::core::ffi::c_int;\n'
    '    while i < n + 3 as ::core::ffi::c_int {\n'
    '        free(*s.offset(i as isize) as *mut ::core::ffi::c_void);\n'
    '        i += 1;\n'
    '    }\n'
    '    free(s as *mut ::core::ffi::c_void);\n'
    '    return 0;\n')


class Edits:
    def __init__(self):
        self.counts = {}

    def sub(self, text, label, pattern, replacement, count, span=None):
        if span is None:
            text, n = re.subn(pattern, replacement, text)
        else:
            a, b = span
            part, n = re.subn(pattern, replacement, text[a:b])
            text = text[:a] + part + text[b:]
        assert n == count, (label, n, count)
        self.counts[label] = self.counts.get(label, 0) + n
        return text


def local_macro(text, function, rules):
    """Define a function-like macro at the start of its original function body.

    The original #define sits between that function's declarator and body and
    names the function's own parameters (a/gc and n1); a local macro_rules!
    resolves them at the same place.
    """
    body = text.index('{', function_span(text, function)[0]) + 1
    return text[:body] + '\n' + rules + text[body:]


def restore(name, text, original, unrestored=()):
    """Restore original macro names at their actual use sites; return the record."""
    assert sha(original.encode()) == SOURCE_SHA256[name]
    tokens = original_tokens(original)
    edits = Edits()
    record = dict(original_sha256=SOURCE_SHA256[name], helper_sha256=sha(Path(__file__).read_bytes()))
    expected = {}
    null_uses = tokens.count('NULL')
    if name == 'dc':
        null_uses -= 1   # gettimeofday(&timev, NULL) of the uncompilable #ifdef noomp branch
    null_cast = lambda kind: 'NULL.cast::<' + kind + '>()'
    if null_uses:
        assert text.count(NULL_DEFINITION) == 1
    if name == 'TRAN_Read':
        text = edits.sub(text, 'fopen_NULL', r'\bif fp\.is_null\(\) \{', 'if fp == ' + null_cast('FILE') + ' {', 2)
        text = edits.sub(text, 'fgets_NULL',
                         r'while !(fgets\(&raw mut buf as \*mut ::core::ffi::c_char, LEN, fp\))\.is_null\(\) \{',
                         r'while \1 != NULL.cast::<::core::ffi::c_char>() {', 2)
        text, arrays = restore_array_macros(text, original, {'LEN': 256})
        record['arrays'] = arrays
        a_body = '*a.offset((n1 * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int) as isize)'
        text = edits.sub(text, 'a_ref_double', tokens_pattern(a_body + ' = x1;'), 'a_ref!(i, j) = x1;', 1,
                         function_span(text, 'TRAN_Read_double'))
        span = function_span(text, 'TRAN_Read_dcomplex')
        text = edits.sub(text, 'a_ref_dcomplex', tokens_pattern('(' + a_body + ').r = x1;'), 'a_ref!(i, j).r = x1;', 1, span)
        span = function_span(text, 'TRAN_Read_dcomplex')
        text = edits.sub(text, 'a_ref_dcomplex', tokens_pattern('(' + a_body + ').i = x2;'), 'a_ref!(i, j).i = x2;', 1, span)
        span = function_span(text, 'TRAN_FRead2_binary_double')
        text = edits.sub(text, 'gc_ref', tokens_pattern('*gc.offset((n1 * j + i) as isize) ='), 'gc_ref!(i, j) =', 1, span)
        a_rules = ('macro_rules! a_ref {\n    ($i:expr, $j:expr) => {\n'
                   '        *a.offset((n1 * ($j - 1 as ::core::ffi::c_int) + $i - 1 as ::core::ffi::c_int) as isize)\n'
                   '    };\n}\n')
        gc_rules = ('macro_rules! gc_ref {\n    ($i:expr, $j:expr) => {\n'
                    '        *gc.offset((n1 * $j + $i) as isize)\n    };\n}\n')
        text = local_macro(text, 'TRAN_Read_double', a_rules)
        text = local_macro(text, 'TRAN_Read_dcomplex', a_rules)
        text = local_macro(text, 'TRAN_FRead2_binary_double', gc_rules)
        record['function_like_macros'] = dict(
            a_ref=dict(original_definitions=2, uses=3, functions=['TRAN_Read_double', 'TRAN_Read_dcomplex']),
            gc_ref=dict(original_definitions=1, uses=1, functions=['TRAN_FRead2_binary_double']),
            placement='macro_rules! at the start of the body of the function whose declarator precedes the #define')
        expected.update(LEN=1 + 2 * 2 + 4, a_ref=2 + 3, gc_ref=1 + 1)
    elif name == 'chi_symmetry':
        text = edits.sub(text, 'out_list_NULL', r'(\*out_list = )::core::ptr::null_mut::<(\*mut ::core::ffi::c_int)>\(\);',
                         r'\1NULL.cast::<\2>();', 1)
        expected.update(DIM=2)
    elif name == 'check_lead':
        text = edits.sub(text, 'fopen_fp2_NULL', r'\bif !fp2\.is_null\(\) \{', 'if fp2 != ' + null_cast('FILE') + ' {', 1)
        text = edits.sub(text, 'fopen_fp_NULL',
                         r'(fp = fopen\(\s*(?:\*argv\.offset\(1 as ::core::ffi::c_int as isize\)|'
                         r'&raw mut FN_PAO as \*mut ::core::ffi::c_char),\s*b"r\\0" as \*const u8 as '
                         r'\*const ::core::ffi::c_char,?\s*\) as \*mut FILE;\s*if )!fp\.is_null\(\)',
                         r'\1fp != NULL.cast::<FILE>()', 2)
        text = edits.sub(text, 'fgets_NULL',
                         r'if !(fgets\(&raw mut command0 as \*mut ::core::ffi::c_char, asize10, fp\))\s*\.is_null\(\)',
                         r'if \1 != NULL.cast::<::core::ffi::c_char>()', 1)
        text = edits.sub(text, 'strstr_NULL', r'!(sp[0-5])\.is_null\(\)', r'\1 != NULL.cast::<::core::ffi::c_char>()', 6)
        array_source, decayed = re.subn(r'\b(char\s+(?:Species|str1|str2|name[1-4]))\s*\[\s*asize10\s*\]', r'\1[]',
                                        original)
        assert decayed == 14, decayed
        text = edits.sub(text, 'command0_3_asize10',
                         r'(let mut command0: \[::core::ffi::c_char; )300(\] = \[0; )300(\];)',
                         r'\1(3 * asize10) as usize\2(3 * asize10) as usize\3', 1)
        text, arrays = restore_array_macros(text, array_source, {'asize10': 100})
        # The declaration taken from source/openmx_common.h keeps its YOUSO10 extent.
        text = edits.sub(text, 'DFT_DATA_PATH_YOUSO10',
                         r'(pub static mut DFT_DATA_PATH: \[::core::ffi::c_char; )500(\] = \[0; )500(\];)',
                         r'\1super::YOUSO10 as usize\2super::YOUSO10 as usize\3', 1)
        text = add_definitions(text, ['pub const YOUSO10: ::core::ffi::c_int = 500 as ::core::ffi::c_int;'],
                               'pub const asize10:')
        assert rust_tokens(text).count('YOUSO10') == 3 and rust_tokens(text).count('DFT_DATA_PATH') == 2
        record['arrays'] = dict(arrays, command0='3*asize10 in its type and initializer',
                                C_array_parameter_extent_decay=decayed,
                                DFT_DATA_PATH='openmx_common.h declaration with its YOUSO10 extent')
        expected.update(asize10=1 + 11 + 2 + 7 + 4, BohrR=31, print_std=7)
    elif name == 'BentNT':
        text, arrays = restore_array_macros(text, original, {'asize1': 200000})
        text = edits.sub(text, 'xyz_asize2',
                         r'(let mut xyz: \[\[::core::ffi::c_double; 4\]; )10000(\] = \[\[0\.; 4\]; )10000(\];)',
                         r'\1asize2 as usize\2asize2 as usize\3', 1)
        text = add_definitions(text, ['pub const asize2: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;'],
                               'pub const asize1:')
        record['arrays'] = dict(arrays, xyz='asize2 in the outer extent of its type and initializer')
        expected.update(PI=3, asize1=1 + 6 * 2 + 1, asize2=1 + 2)
    elif name == '1d_periodic_well':
        text = add_definitions(text, unused_constants(text, original, {'print_data': '0'}), 'pub const PI:')
        record['unused_original_definitions'] = ['print_data']
        expected.update(PI=15, print_data=1)
    elif name == 'rot':
        expected.update(PI=4)
    elif name == 'dc':
        marker = MEASURE_TIME_MARKER
        text = edits.sub(text, 'marker_declaration', r'\n\s*fn ' + marker + r'\(\) -> ::core::ffi::c_int;', '', 1)
        text = edits.sub(text, 'measure_time_branches', r'\b' + marker + r'\(\) != 0\b', 'measure_time != 0', 2)
        assert marker not in text
        assert not re.search(r'\bpub const measure_time\b', text)
        text = add_definitions(text, ['pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;'],
                               'pub const PI:')
        text = edits.sub(text, 'fopen_NULL', r'\bif !fp_dc\.is_null\(\) \{', 'if fp_dc != ' + null_cast('FILE') + ' {', 3)
        text = edits.sub(text, 'pointer_arguments_NULL',
                         r'\bif p2\.is_null\(\) \|\| m2\.is_null\(\) \|\| q2\.is_null\(\) \{',
                         'if p2 == NULL.cast::<::core::ffi::c_int>() || m2 == NULL.cast::<::core::ffi::c_int>() '
                         '|| q2 == NULL.cast::<::core::ffi::c_int>() {', 1)
        text = edits.sub(text, 'list_assignment_NULL',
                         r'(?m)^(\s*(?:list_pm|list_new) = )::core::ptr::null_mut::<(\*mut ::core::ffi::c_int)>\(\);',
                         r'\1NULL.cast::<\2>();', 2)
        text = edits.sub(text, 'reduced_NULL', r'\bif reduced\.is_null\(\) \{',
                         'if reduced == NULL.cast::<::core::ffi::c_int>() {', 1)
        text = edits.sub(text, 'entry_initializer_NULL',
                         r'(let mut entry: \*mut ::core::ffi::c_int = )::core::ptr::null_mut::<::core::ffi::c_int>\(\);',
                         r'\1NULL.cast::<::core::ffi::c_int>();', 1)
        text = edits.sub(text, 'out_list_NULL', r'(\*out_list = )::core::ptr::null_mut::<(\*mut ::core::ffi::c_int)>\(\);',
                         r'\1NULL.cast::<\2>();', 4)
        text = edits.sub(text, 'list_0_NULL', r'(\*fresh\d+ = )::core::ptr::null_mut::<::core::ffi::c_int>\(\);',
                         r'\1NULL.cast::<::core::ffi::c_int>();', 1)
        text = edits.sub(text, 'list_initializer_NULL',
                         r'(let mut (?:ns_list|st_list|list): \*mut \*mut ::core::ffi::c_int =\s*)'
                         r'::core::ptr::null_mut::<(\*mut ::core::ffi::c_int)>\(\);',
                         r'\1NULL.cast::<\2>();', 4)
        text = edits.sub(text, 'fname_dc_2D_YOUSO10',
                         r'(let mut fname_dc: \[\[::core::ffi::c_char; )500(\]; 2\] = \[\[0; )500(\]; 2\];)',
                         r'\1YOUSO10 as usize\2YOUSO10 as usize\3', 1)
        text = edits.sub(text, 'fname_dc_row_casts_YOUSO10',
                         r'(&raw mut fname_dc as \*mut \[::core::ffi::c_char; )500\]', r'\1YOUSO10 as usize]', 4)
        text, arrays = restore_array_macros(text, original, {'YOUSO10': 500, 'fp_bsize': 2097152})
        record['arrays'] = dict(arrays, fname_dc_2D='YOUSO10 in the inner extent of the save_dc_col '
                                                    'fname_dc[2][YOUSO10] type, initializer and its 4 row casts')
        definitions = unused_constants(text, original, DC_UNUSED)
        text = add_definitions(text, definitions + [MIN_RULES.rstrip('\n')], 'pub const PI:')
        record['unused_original_definitions'] = [*DC_UNUSED, 'MIN']
        text = restore_timeval2(text, original)
        record['unused_original_struct'] = 'timeval2'
        scope = dropped_scope(unrestored, 'remove_one_and_get_pmq', 'v')
        text = restore_scope(text, 'remove_one_and_get_pmq',
                             r'while read_pos < p \{(?=\s*let mut v: ::core::ffi::c_int = \*entry_q'
                             r'\.offset\(read_pos as isize\);)', scope, step='read_pos += 1;')
        record['restored_scope'] = dict(function='remove_one_and_get_pmq', binding='v', original_scope=scope,
                                        operation='original for-body braces around the declaration of v; the '
                                                  'frontend already expressed the continue as the else branch')
        expected.update(measure_time=3, PI=15, kB=3, eV2Hartree=16, Host_ID=8, YOUSO10=1 + 4 * 2 + 2 + 4,
                        fp_bsize=1 + 2 * 2 + 2, print_data=1, AU2Debye=1, AU2Mucm=1, conductivity_unit=1,
                        MIN_VAL=1 + 2, MIN=1)
    elif name in ('find_Emin', 'find_Emin2'):
        # The original power method reads be[n+1] and v1[n+1], one element past
        # their (n+1)-element allocations, in every call. An inbounds Rust offset
        # and load let LLVM treat that iteration as unreachable (the release
        # binary crashes); the same address is read with non-inbounds arithmetic
        # and a volatile load, so the bytes after the allocation (glibc: the
        # following chunk's size field) are read exactly as the original does.
        span = function_span(text, 'find_Emin')
        text = edits.sub(text, 'one_past_end_reads',
                         tokens_pattern('*be.offset((i + 1 as ::core::ffi::c_int) as isize)'
                                        ' * *v1.offset((i + 1 as ::core::ffi::c_int) as isize)'),
                         '::core::ptr::read_volatile(be.wrapping_offset((i + 1 as ::core::ffi::c_int) as isize))'
                         ' * ::core::ptr::read_volatile(v1.wrapping_offset((i + 1 as ::core::ffi::c_int) as isize))',
                         1, span)
        record['original_out_of_bounds'] = dict(
            function='find_Emin', reads=['be[n+1]', 'v1[n+1]'], allocation_elements='n+1',
            adaptation='wrapping_offset + read_volatile at the original read (same address, same order)')
    elif name == 'find_Emin_withS':
        text = edits.sub(text, 'unreachable_tail_after_exit', r'(exit\(0 as ::core::ffi::c_int\);)(\s*\}\s*)$',
                         lambda m: m[1] + '\n' + WITHS_TAIL + m[2], 1, function_span(text, 'main'))
        text = edits.sub(text, 'unreachable_code_allowance', r'(?m)^(pub unsafe fn main\(\) -> ::core::ffi::c_int \{)',
                         '#[allow(unreachable_code)]\n' + r'\1', 1)
        record['restored_unreachable_statements'] = dict(
            function='main', original_lines='find_Emin_withS.c:81-95 (after exit(0) at line 57)',
            statements=['Emin = find_Emin(n,a,s);', 'printf("Emin=%18.15f\\n",Emin);',
                        'for (i=0; i<(n+3); i++) free(a[i]); free(a);', 'for (i=0; i<(n+3); i++) free(s[i]); free(s);'],
            closing='return 0 for the closing brace of main (C99), as the frontend writes for a reachable end',
            reason='the frontend drops every statement after the diverging exit(0); restored verbatim in place with '
                   '#[allow(unreachable_code)], as the exact-exchange group restored EXX_Index_Cmp_OP')
    else:
        assert name == 'find_Emin0'
    if name == 'chi_symmetry':
        # main stores full_idx[3] into a malloc(3*sizeof(int)) block (glibc usable size 24).
        span = function_span(text, 'main')
        text = edits.sub(text, 'one_past_end_store',
                         r'\*full_idx\.offset\(3 as ::core::ffi::c_int as isize\) = 0 as ::core::ffi::c_int;',
                         '::core::ptr::write_volatile(full_idx.wrapping_offset(3 as ::core::ffi::c_int as isize), '
                         '0 as ::core::ffi::c_int);', 1, span)
        record['original_out_of_bounds'] = dict(
            function='main', stores=['full_idx[3]'], allocation_elements='p=3',
            adaptation='wrapping_offset + write_volatile at the original store (same address)')
    record['edits'] = edits.counts
    if null_uses:
        assert rust_tokens(text).count('NULL') == null_uses + 1, (name, rust_tokens(text).count('NULL'), null_uses)
    record['NULL'] = dict(original_uses=null_uses, restored=null_uses)
    macros = re.findall(r'(?m)^[ \t]*#[ \t]*define[ \t]+(\w+)(\(?)', strip_c(original))
    checked = {}
    rust = rust_tokens(text)
    for macro, function_like in macros:
        assert macro in expected, (name, macro)
        assert rust.count(macro) == expected[macro], (name, macro, rust.count(macro), expected[macro])
        checked[macro] = dict(original_uses=tokens.count(macro), Rust_tokens=rust.count(macro),
                              function_like=bool(function_like))
    assert set(expected) == {m for m, _ in macros}, (name, set(expected), macros)
    record['macro_correspondence'] = checked
    return text, record
