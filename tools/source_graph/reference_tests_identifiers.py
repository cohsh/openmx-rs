"""Keep the original test/benchmark programs' declarations and source branches.

The existing original-name frontend emits the numerical, MPI, OpenMP and I/O
bodies. This module only supplies (a) declaration-only headers for functions
that the original callers use without a prototype, (b) translation copies with
opaque markers that keep constant/dead original statements reachable for the
frontend, and (c) the restoration of those markers and of original macro,
handle and literal names in the connected Rust. Markers have no
implementation and none remains in the product.
"""
from pathlib import Path
import re

import openmp_regions
from openmp_regions import BARRIER, in_place
from source_text import function_names, original_tokens
from identifier_audit import C_LEXICAL, rust_tokens, strip_c
from unit_connection import (MPI_HANDLES, adapted_frontend, restore_array_macros, restore_mpi_handles, restore_timeval2,
                             sha, unused_constants)


SOURCE_SHA256 = {
    'Bench_MatMul': '4802a680724bdae0d8a5ed22afe28e5ac9dd7ef63e11dcaeb334d329ff457c90',
    'Mio_tester': 'cf19f23bcd4b0baab4435596b0409a0d9a716918bd317b10943bb7c258b7d256',
    'Mio_tester2': '3d614be694fd9ffa901e90caabfc471eb6d64cb0ba99ff1f5dccd03cfa885d46',
    'Timetool': '2c9a4794bfbb4502652b9d42b2db1d68508d741bbef66306c4ce65529f96d911',
    'io_tester': '081b6e59f5e315ec484811ac6248fdf4fb25e53db17bdb63ef6a25bf503df6b8',
    'mpi_multi_world': 'f2bf5de47f14dd2cb14181155df83c13066df2cc7c1a775bdfa13c7f546aee14',
    'mpi_multi_world2': 'ec1fca33ee74f77e3fe1bd1fb7dc2c42ec62fc6b7ab58f4eb725baa4a7da66e0',
    'mpi_non_blocking': 'caf236d4e222af5d6e2f909c0afa02b84635dd5e9b064e9ca61fe30e7a3ef84e',
    'rmmpi': 'c5d45efcaca3675ca602cc73677ba259c46c2b1548c59905a7fb424089761bd4',
    'test_cp': '40b0ed9fb0103186ceeb3ca9fa14cf12aedbe93465f68134f2da45bd653031f0',
    'test_mpi': 'd419046d7c66a9cee408bc37bcfd4777bc333e44bf21977011fb1088d2b0a9e7',
    'test_mpi2': '3246519a1ba1baadd6d43d4c3761d5dd724a6d98367be94c6e12c7a288c125a1',
    'test_mpi3': '1e11595f8676e6eaa2fa3a997c7ee0456139f6d1adbd21bfc4bd5f4ef79d79d6',
    'test_mpi4': 'aba529992dc372124667500fc4930d70d838b1f61f613702316a9ae019e30131',
    'test_openmp': '0b78e41dde946f8d26627031bb5181a01368b2833f41aff7fb48c4c5ac616e29',
    'test_openmp2': '6dae5da981ca15a00be270dd9c431fc80be840c46f6264bd133aff98cdb03e35',
    'test_openmp3': '8613e2d2628764555c7e8ce125419076deaef930da367693c21ba713b90c2406',
    'test_pdgemm': '4883088ed1dd3620f7141681ba05f51bfd8db0636e10c189807b42214fd5e4af',
    'test_pdgemm2': '87f000c860a1bd9a26c209525f5800d3fb644d109a6c4914fabdba4629f4e3dd',
    'elpa_col': '6070fd6c528c5f02afab537981f8dc88f9c78735910729d3cf266c6dbcb91294',
    'elpa_noncol': '8effb0fd890d43c92fc8702277a807fc274805e4101fedf92bf8496f309c4182',
}
UNITS = tuple(SOURCE_SHA256)
OPENMP_UNITS = ('test_openmp', 'test_openmp2', 'test_openmp3')
# The original sources that GCC 13 rejects with the original flags because a
# static prototype follows the non-static openmx_common.h declaration of dtime.
UNBUILDABLE_STATIC_DTIME = ('test_mpi2', 'test_mpi3', 'test_mpi4')

# Declarations copied verbatim from the original source/lapack_prototypes.h.
LAPACK_PROTOTYPES = {
    'dgemm_': ('int dgemm_(char *transa, char *transb, int *m, int *n, int *k, \n'
               '           double *alpha, double *a, int *lda,\n'
               '\t   double *b, int *ldb, double *beta, double *c__,\n'
               '\t   int *ldc);'),
    'pdgemm_': ('void pdgemm_( char *TRANSA, char *TRANSB,\n'
                '              int * M, int * N, int * K,\n'
                '              double * ALPHA,\n'
                '              double * A, int * IA, int * JA, int * DESCA,\n'
                '              double * B, int * IB, int * JB, int * DESCB,\n'
                '              double * BETA,\n'
                '              double * C, int * IC, int * JC, int * DESCC );'),
    'numroc_': 'int numroc_( int *n, int *nb, int *iproc, int *isrcproc, int *nprocs);',
    'Csys2blacs_handle': 'int Csys2blacs_handle(MPI_Comm comm);',
    'Cblacs_gridinit': 'int Cblacs_gridinit( int* context, char * order, int np_row, int np_col); ',
    'descinit_': ('void descinit_( int *desc, int *m, int *n, int *mb, int *nb, int *irsrc, int *icsrc,\n'
                  '                int *ictxt, int *lld, int *info);'),
    'Cfree_blacs_system_handle': 'void Cfree_blacs_system_handle(int ISysCtxt);',
    'Cblacs_gridexit': 'void Cblacs_gridexit( int context);',
}
# BLACS C interface definitions for the three routines that have no
# declaration anywhere in the original OpenMX tree.
BLACS_DEFINITIONS = {
    'Cblacs_pinfo': 'void Cblacs_pinfo(int *mypnum, int *nprocs);',
    'Cblacs_get': 'void Cblacs_get(int ConTxt, int what, int *val);',
    'Cblacs_gridinfo': 'void Cblacs_gridinfo(int ConTxt, int *nprow, int *npcol, int *myrow, int *mycol);',
}
IMPLICIT_CALLS = {
    'Bench_MatMul': ('dgemm_',),
    'test_pdgemm': ('Cblacs_pinfo', 'Cblacs_get', 'Cblacs_gridinit', 'Cblacs_gridinfo',
                    'numroc_', 'descinit_', 'pdgemm_', 'Cblacs_gridexit'),
    'test_pdgemm2': ('Csys2blacs_handle', 'Cblacs_gridinit', 'Cfree_blacs_system_handle',
                     'Cblacs_gridexit', 'numroc_', 'descinit_', 'pdgemm_'),
}
# Callers of gettimeofday without <sys/time.h>; the system header supplies the
# original library declaration.
IMPLICIT_GETTIMEOFDAY = ('test_mpi2', 'test_mpi3', 'test_mpi4', 'mpi_non_blocking')
MARKER_CONSTANT = 'Port_reference_tests_constant'
MARKER_EXIT = 'Port_reference_tests_exit'


def prepare_frontend(name, data, folder):
    """Return declaration-only flags and an optional pinned translation copy."""
    assert name in SOURCE_SHA256 and sha(data) == SOURCE_SHA256[name], name
    source = data.decode()
    declarations, active, correspondence = [], source, {}
    if name in IMPLICIT_CALLS:
        if name == 'test_pdgemm2':
            declarations.append('#include <mpi.h>')
        for function in IMPLICIT_CALLS[name]:
            # The original caller has no prototype in scope.
            assert re.search(r'\b' + function + r'\s*\(', source)
            assert not re.search(r'\b(?:void|int)\s+' + function + r'\s*\(', source), function
            declarations.append(LAPACK_PROTOTYPES.get(function) or BLACS_DEFINITIONS[function])
        correspondence['legacy_implicit_call_declarations'] = dict(
            functions=list(IMPLICIT_CALLS[name]),
            lapack_prototypes_h_verbatim=[f for f in IMPLICIT_CALLS[name] if f in LAPACK_PROTOTYPES],
            blacs_definitions=[f for f in IMPLICIT_CALLS[name] if f in BLACS_DEFINITIONS],
            original_caller_unchanged=True,
            boundary='External BLAS/BLACS/PBLAS ABI only; no numerical body is added.')
    if name in IMPLICIT_GETTIMEOFDAY:
        assert 'gettimeofday(&timev, NULL);' in source and '<sys/time.h>' not in source
        declarations.append('#include <sys/time.h>')
        correspondence['legacy_implicit_gettimeofday'] = dict(
            header='<sys/time.h>', original_caller_unchanged=True)
    if name in UNBUILDABLE_STATIC_DTIME:
        before = 'static void dtime(double *t);'
        assert active.count(before) == 1
        assert re.search(r'(?m)^void dtime\(double \*t\)\s*$', active)
        active = active.replace(before, 'void dtime(double *t);')
        correspondence['unbuildable_original_static_prototype'] = dict(
            line=13, original=before, translation='void dtime(double *t);',
            reason='GCC 13.3 with the original flags rejects the static prototype after the '
                   'non-static openmx_common.h declaration; only the storage-class token is dropped. '
                   'The C comparison oracle is compiled from the same one-token copy.')
    if name == 'test_cp':
        declarations.append('int ' + MARKER_CONSTANT + '(int Port_value);')
        active, ones = re.subn(r'\bif \(1\)\{', 'if (' + MARKER_CONSTANT + '(1)){', active)
        active, zeros = re.subn(r'\bif \(0\)\{', 'if (' + MARKER_CONSTANT + '(0)){', active)
        assert (ones, zeros) == (1, 1)
        correspondence['constant_branches'] = dict(if_1=ones, if_0=zeros, marker=MARKER_CONSTANT,
                                                   restoration_required_before_compilation=True)
    if name == 'test_mpi':
        declarations.append('void ' + MARKER_EXIT + '(int Port_status);')
        before = '  MPI_Finalize();\n  exit(0);\n\n\n\n  return 3;\n'
        assert active.count(before) == 1
        active = active.replace(before, before.replace('exit(0);', MARKER_EXIT + '(0);'))
        correspondence['statement_after_exit'] = dict(original='exit(0); return 3;', marker=MARKER_EXIT,
                                                      restoration_required_before_compilation=True)
    if name == 'test_pdgemm2':
        declarations.append('int ' + MARKER_CONSTANT + '(int Port_value);')
        before = '  Cblacs_gridexit( ictxt );\n  MPI_Finalize();\n  return 0;\n\n\n  int rA'
        assert active.count(before) == 1
        active = active.replace(before, before.replace('return 0;', 'if (' + MARKER_CONSTANT + '(1)) return 0;'))
        correspondence['statements_after_return'] = dict(original_line=36, marker=MARKER_CONSTANT,
                                                         restoration_required_before_compilation=True)
    return adapted_frontend(name, data, folder, correspondence, '\n'.join(declarations), active.encode())


# Original macros that no active original expression uses; their definitions
# are retained as named constants with the original values.
UNUSED_MACROS = {
    **dict.fromkeys(('test_mpi', 'test_openmp'), {'asize1': '10', 'asize2': '8', 'asize3': '4'}),
    **dict.fromkeys(('elpa_col', 'elpa_noncol'),
                    {'print_data': '0', 'eV2Hartree': '27.2113845', 'kB': '0.00008617251324000000'}),
}
TIMEVAL2_UNITS = ('Bench_MatMul', 'Mio_tester', 'Mio_tester2', 'io_tester',
                  'test_openmp', 'test_openmp2', 'test_openmp3')
ARRAY_MACROS = {
    'Mio_tester2': {'bsize': 1048576},
    'io_tester': {'fp_bsize': 1000000},
    'elpa_col': {'fp_bsize': 1048576},
    'elpa_noncol': {'fp_bsize': 1048576},
    'Timetool': {'MAXSTACKLIST': 50},
}
FOPEN_CHECKS = {'Mio_tester': 3, 'Mio_tester2': 1, 'io_tester': 3, 'rmmpi': 1,
                'elpa_col': 1, 'elpa_noncol': 1}
OPENMP_PRAGMAS = {
    'test_openmp': ['parallel private(i,id,is,ie,sum)'],
    'test_openmp2': ['parallel shared(k,sum) private(i,id,kp,tsum)', 'critical', 'barrier'],
    'test_openmp3': ['parallel shared(k,sum) private(i,id,kp,tsum)', 'critical', 'barrier'],
}
# Variables declared outside the parallel region that the region writes:
# explicit shared(k,sum) plus the implicitly shared Nthrds and Nprocs.
OPENMP_SHARED_WRITES = {'test_openmp': [], 'test_openmp2': ['k', 'sum', 'Nthrds', 'Nprocs'],
                        'test_openmp3': ['k', 'sum', 'Nthrds', 'Nprocs']}
MAIN_FUNCTIONS = {
    'Bench_MatMul': ['main', 'rnd', 'dtime'], 'Mio_tester': ['main', 'rnd', 'dtime'],
    'Mio_tester2': ['main', 'rnd', 'dtime'], 'io_tester': ['main', 'rnd', 'dtime'],
    'Timetool': ['fillspc', 'Timetool_printlist', 'Timetool_findname', 'Timetool_initlist', 'Timetool_times'],
    'mpi_multi_world': ['main', 'Make_Comm_Worlds'], 'mpi_multi_world2': ['main', 'Make_Comm_Worlds'],
    'mpi_non_blocking': ['main', 'dtime', 'rnd'], 'rmmpi': ['main', 'substr'],
    'test_cp': ['main', 'phi1', 'phi2'], 'test_mpi': ['main'], 'test_mpi2': ['main', 'dtime'],
    'test_mpi3': ['main', 'dtime'], 'test_mpi4': ['main', 'dtime'], 'test_openmp': ['main', 'dtime'],
    'test_openmp2': ['main', 'dtime'], 'test_openmp3': ['main', 'func1', 'dtime'],
    'test_pdgemm': ['main'], 'test_pdgemm2': ['main'],
    'elpa_col': ['main', 'set_Ss_Hs'], 'elpa_noncol': ['main', 'set_Ss2_Hs2'],
}


def subn(text, pattern, replacement, count, label):
    text, n = re.subn(pattern, replacement, text)
    assert n == count, (label, n, count)
    return text


def restore_regions(unit):
    """The region of a test_openmp program, with its critical update and its barrier, for openmp_regions.restore()."""
    pragmas = [directive.text for directive in unit.directives.values()]
    assert pragmas == OPENMP_PRAGMAS[unit.name], (unit.name, pragmas)
    lines, shared = list(unit.directives), OPENMP_SHARED_WRITES[unit.name]
    region = unit.region(lines[0], 'main', writes=shared)
    uses = rust_tokens(region.body)
    region.share(*shared, bare=True)
    record = dict(pragmas=pragmas, private=region.private, shared_writes=shared, private_copies=region.copies,
                  region_label=region.scope, shared_write_uses={variable: uses.count(variable) for variable in shared})
    if len(lines) > 1:
        region.serialize(r'\*k \+= 1;\s*kp = \*k;')
        region.text = in_place(region.text, unit.construct(lines[2]), lambda block: BARRIER + '\n' + block)
        record.update(critical='kp = ++k', barrier_before='tsum block')
    region.join(block=True)
    return record


def restore(name, text, original, typed):
    """Restore marker statements, original macro/handle/NULL names and regions. typed is the C tree of a unit with
    regions."""
    assert sha(original.encode()) == SOURCE_SHA256[name]
    tokens = original_tokens(original, {})  # active in the original GCC profile
    functions = function_names(text)
    assert functions == MAIN_FUNCTIONS[name], (name, functions)
    records = dict(original_sha256=SOURCE_SHA256[name], original_functions=functions,
                   helper_sha256=sha(Path(__file__).read_bytes()))
    # Markers that kept original constant/dead statements for the frontend.
    if name == 'test_cp':
        text = subn(text, r'\n\s*fn ' + MARKER_CONSTANT + r'\(Port_value: ::core::ffi::c_int\) -> ::core::ffi::c_int;',
                    '', 1, 'marker declaration')
        for value in ('1', '0'):
            text = subn(text, MARKER_CONSTANT + r'\(' + value + r' as ::core::ffi::c_int\) != 0',
                        value + ' as ::core::ffi::c_int != 0', 1, 'constant branch ' + value)
        records['constant_branches'] = {'if (1)': 1, 'if (0)': 1}
    if name == 'test_mpi':
        text = subn(text, r'\n\s*fn ' + MARKER_EXIT + r'\(Port_status: ::core::ffi::c_int\);',
                    '\n    fn exit(__status: ::core::ffi::c_int) -> !;', 1, 'exit declaration')
        text = subn(text, MARKER_EXIT + r'\(0 as ::core::ffi::c_int\);\s*return 3 as ::core::ffi::c_int;',
                    'exit(0 as ::core::ffi::c_int);\n    return 3 as ::core::ffi::c_int;', 1, 'exit; return 3')
        text = subn(text, r'(?m)^pub unsafe fn main\(', '#[allow(unreachable_code)]\npub unsafe fn main(', 1, 'allow')
        records['statement_after_exit'] = 'return 3 retained after exit(0)'
    if name == 'test_pdgemm2':
        text = subn(text, r'\n\s*fn ' + MARKER_CONSTANT + r'\(Port_value: ::core::ffi::c_int\) -> ::core::ffi::c_int;',
                    '', 1, 'marker declaration')
        text = subn(text, r'if ' + MARKER_CONSTANT + r'\(1 as ::core::ffi::c_int\) != 0 \{\s*return 0 as ::core::ffi::c_int;\s*\}',
                    'return 0 as ::core::ffi::c_int;', 1, 'return 0 at line 36')
        text = subn(text, r'(?m)^pub unsafe fn main\(', '#[allow(unreachable_code)]\npub unsafe fn main(', 1, 'allow')
        records['statements_after_return'] = 'original lines 39-100 retained after return 0 at line 36'
    assert 'Port_reference_tests_' not in text, name
    if name == 'rmmpi':
        # The original calls memmove/strcmp through their implicit builtin
        # declarations (memmove's size argument is unsigned long, the same
        # x86_64 ABI type as size_t); keep that declaration.
        text = subn(text, r'#!\[allow\(clippy::missing_safety_doc\)\]',
                    '#![allow(clippy::missing_safety_doc, suspicious_runtime_symbol_definitions)]', 1, 'allow')
        assert re.search(r'fn memmove\(\s*_: \*mut ::core::ffi::c_void,\s*_: \*const ::core::ffi::c_void,\s*_: ::core::ffi::c_ulong,', text)
        records['implicit_builtin_declarations'] = ['strcmp', 'memmove']
    text, definitions, uses = restore_mpi_handles(
        text, tokens, ['MPI_COMM_WORLD', 'MPI_INT', 'MPI_DOUBLE', 'MPI_MIN', 'MPI_MAX'])
    if definitions:
        text += '\n' + '\n'.join(definitions) + '\n'
    records['MPI_handles'] = {macro: dict(original_uses=count, restored_uses=count, object=MPI_HANDLES[macro][0])
                              for macro, count in uses.items() if count}
    # NULL at its original use sites.
    if name in FOPEN_CHECKS:
        variable = 'fp'
        text = subn(text, r'!' + variable + r'\.is_null\(\)', variable + ' != NULL.cast::<FILE>()',
                    FOPEN_CHECKS[name], 'fopen NULL checks')
    if name == 'rmmpi':
        text = subn(text, r'!fgets\(([\s\S]*?)\)\s*\.is_null\(\)',
                    r'fgets(\1) != NULL.cast::<::core::ffi::c_char>()', 1, 'fgets NULL check')
    if name in ('test_pdgemm', 'test_pdgemm2'):
        text = subn(text, r'time\(::core::ptr::null_mut::<time_t>\(\)\)', 'time(NULL.cast::<time_t>())', 1, 'time(NULL)')
    if name == 'test_pdgemm2':
        text = subn(text, r'MPI_Init\(\s*::core::ptr::null_mut::<::core::ffi::c_int>\(\),\s*'
                          r'::core::ptr::null_mut::<\*mut \*mut ::core::ffi::c_char>\(\),?\s*\)',
                    'MPI_Init(NULL.cast::<::core::ffi::c_int>(), NULL.cast::<*mut *mut ::core::ffi::c_char>())',
                    1, 'MPI_Init(NULL, NULL)')
    if name == 'Timetool':
        for field, kind in (('name', '::core::ffi::c_char'), ('next', '_Tlist'), ('child', '_Tlist')):
            text = subn(text, r'\(\*now\)\.' + field + r' = ::core::ptr::null_mut::<' + kind + r'>\(\);',
                        '(*now).' + field + ' = NULL.cast::<' + kind + '>();', 1, 'initlist ' + field)
        text = subn(text, r'CGlobals::stacklist\[i as usize\] = ::core::ptr::null_mut::<Tlist>\(\);',
                    'CGlobals::stacklist[i as usize] = NULL.cast::<Tlist>();', 1, 'stacklist NULL')
        text = subn(text, r'return ::core::ptr::null_mut::<Tlist>\(\);', 'return NULL.cast::<Tlist>();', 1, 'return NULL')
        text = subn(text, r'if \(\*now\)\.child\.is_null\(\) \{', 'if (*now).child == NULL.cast::<_Tlist>() {', 1, 'child == NULL')
        text = subn(text, r'static mut listtop: \*mut Tlist = ::core::ptr::null::<Tlist>\(\) as \*mut Tlist;',
                    'static mut listtop: *mut Tlist = super::NULL.cast::<Tlist>();\n'
                    'pub(super) static mut listlast: *mut Tlist = super::NULL.cast::<Tlist>();', 1, 'listtop/listlast')
        assert tokens.count('listlast') == 1 and len(re.findall(r'\blistlast\b', text)) == 1
        records['unused_static'] = 'listlast'
    original_null = tokens.count('NULL')
    rust_null = len(re.findall(r'\bNULL\b', text)) - len(re.findall(r'\bpub const NULL\b', text))
    assert rust_null == original_null, (name, rust_null, original_null)
    records['NULL_uses'] = original_null
    if name in ARRAY_MACROS:
        text, records['array_macros'] = restore_array_macros(text, original, ARRAY_MACROS[name])
    if name in ('elpa_col', 'elpa_noncol'):
        literals = []
        for literal in ('set', 'free'):
            pattern = (r'b"' + literal + r'\\0" as \*const u8 as \*const ::core::ffi::c_char as \*mut ::core::ffi::c_char')
            port = 'Port_' + literal + '_literal'
            text = subn(text, pattern, port + '.as_ptr() as *mut ::core::ffi::c_char', 2, literal + ' literal')
            literals.append('/// Rust-only storage of the original "' + literal + '" literal at its call and comparison.\n'
                            'static ' + port + ': [::core::ffi::c_char; ' + str(len(literal) + 1) + '] = ['
                            + ', '.join("b'" + c + "' as ::core::ffi::c_char" for c in literal) + ', 0];')
        # Remove comments only; string literals stay.
        code = C_LEXICAL.sub(lambda m: m[0] if m[0][0] != '/' else '\n' * m[0].count('\n'), original)
        assert code.count('mode=="set"') == 1 and code.count('mode=="free"') == 1
        assert code.count('"set"') == 2 and code.count('"free"') == 2
        text += '\n' + '\n'.join(literals) + '\n'
        records['literal_identity'] = dict(literals=['set', 'free'], sites_each=2,
            reason='The original compares the mode pointer with string literals; GCC pools identical literals of '
                   'one translation unit, so its own "set"/"free" arguments compare equal. One Rust-only static per '
                   'literal keeps that address identity at the call and comparison sites.')
    if name in UNUSED_MACROS:
        text += '\n'.join([*unused_constants(text, original, UNUSED_MACROS[name]), ''])
        records['unused_original_macros'] = list(UNUSED_MACROS[name])
    if name in TIMEVAL2_UNITS:
        text = restore_timeval2(text, original)
        records['unused_original_struct'] = 'timeval2'
    if name in OPENMP_UNITS:
        text, records['openmp'] = openmp_regions.restore(name, text, original, '', typed, restore_regions)
    # Original constant macros expanded to literals at their use sites.
    if name in ('elpa_col', 'elpa_noncol'):
        # (LATEST_VERSION)*4+3 in both endianness tests, as in read_scfout.rs.
        text = subn(text, r'(i_vec\[1 as ::core::ffi::c_int as usize\]\s*>\s*)3'
                          r'(?=\s+as\s+::core::ffi::c_int\s*\*\s*4\s+as\s+::core::ffi::c_int\s*\+\s*3\s+as\s+::core::ffi::c_int)',
                    r'\1LATEST_VERSION', tokens.count('LATEST_VERSION'), 'LATEST_VERSION uses')
    if name in ('test_pdgemm', 'test_pdgemm2'):
        # (double)(RAND_MAX) in the three random fills, as in MD_pac.rs.
        text = subn(text, r'2147483647\s+as\s+::core::ffi::c_int\s+as\s+::core::ffi::c_double',
                    'RAND_MAX as ::core::ffi::c_double', tokens.count('RAND_MAX'), 'RAND_MAX uses')
    records['macro_use_counts'] = macro_use_counts(name, text, original, tokens)
    return text, records


def macro_use_counts(name, text, original, tokens):
    """Every original object-like macro and every macro constant the frontend
    emitted keeps its name at each original active use: the Rust token count
    must equal the original uses plus its single definition, plus the repeated
    length in each restored array initializer."""
    rust = rust_tokens(text)
    defines = set(re.findall(r'(?m)^[ \t]*#[ \t]*define[ \t]+(\w+)(?![\w(])', strip_c(original)))
    emitted = set(re.findall(r'\bpub const (\w+)\s*:', text))
    counts = {}
    for macro in sorted(defines | (emitted & set(tokens))):
        definitions = len(re.findall(r'\bpub const ' + macro + r'\s*:', text))
        assert definitions == 1, (name, macro, 'definition', definitions)
        initializers = len(re.findall(r'=\s*\[[^\[\];]*;\s*(?:super::)?' + macro + r'\s+as\s+usize\s*\]', text))
        expected = tokens.count(macro) + definitions + initializers
        assert rust.count(macro) == expected, (name, macro, rust.count(macro), expected)
        counts[macro] = dict(original_uses=tokens.count(macro), rust_tokens=rust.count(macro),
                             array_initializer_lengths=initializers)
    return counts
