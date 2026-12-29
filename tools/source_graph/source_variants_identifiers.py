"""What the frontend gets for the library variants that it cannot translate as they are, and what it leaves out.

Three of them do not compile with the headers of the reference, two call a function that no header declares, which the
frontend refuses, and in five it would leave out statements that never run.
Each gets a header that only declares and a translation copy. The copy keeps every original line and line number: only
the callee in the lines of BOUNDARIES, the name in the #include line of INCLUDES and the line of HIDDEN differ, or that of
SHARED_LOOPS when a C compiler takes the copy. The fixed reference is never edited.
"""
from pathlib import Path
import re

from source_scope_correspondence import verify
from source_text import block_end, function_span, matches, replaced, replacements, scope_block, substituted, tokens_pattern
from unit_connection import (adapted_frontend, constant_uses, restore_loop_destinations, restore_scope, sha, typed_tree,
                             verify_constants)

# The calls that the reference can neither compile nor link. The copy names a Rust-only boundary instead, with the original
# arguments; source_variants_connect.py writes the boundary, which reports the reason and exits.
# {boundary: (unit, callee, lines of the calls, reason)}
BOUNDARIES = {
    'Port_FermiFunc_three_arguments': (
        'Cluster_DFT_OptOrb', 'FermiFunc', (894, 936, 978, 1098, 1104, 1181),
        'Cluster_DFT_OptOrb.c calls FermiFunc with three arguments (lines 894, 936, 978, 1098, 1104, 1181); the reference '
        'declares five (openmx_common.h:4196) and cannot compile this call'),
    'Port_Save_DOS_Col_unresolved': (
        'Embedded_GFM', 'Save_DOS_Col', (1354,),
        'Embedded_GFM.c calls Save_DOS_Col (line 1354), which no reference object defines externally; the original object '
        'cannot be linked'),
    'Port_Band_DFT_Col_TRAN_Band_arguments': (
        'TRAN_Band', 'Band_DFT_Col', (107,),
        'TRAN_Band.c calls Band_DFT_Col with 43 arguments (line 107); the reference declares 44'),
    'Port_Band_DFT_NonCol_TRAN_Band_arguments': (
        'TRAN_Band', 'Band_DFT_NonCol', (134,),
        'TRAN_Band.c calls Band_DFT_NonCol with 50 arguments (line 134); the reference declares 47'),
    'Port_Get_OneD_HS_Col_TRAN_Band_arguments': (
        'TRAN_Band', 'Get_OneD_HS_Col', (214, 598),
        'TRAN_Band.c calls Get_OneD_HS_Col with 9 arguments (lines 214, 598); the reference declares 8'),
}

# The #include line that reads the header of DECLARATIONS in place of the one that it names. That header includes the
# original one, which it changes (Unfolding_Bands) or needs (dcomplex and MPI_Comm).
INCLUDES = {'Unfolding_Bands.c': (30, 'openmx_common.h'), 'TRAN_Band': (20, 'tran_prototypes.h'),
            'TRAN_Calc_SurfGreen_Sanvito': (24, 'lapack_prototypes.h')}

# The frontend leaves out the branches of a condition that is 0, and every statement after an exit that no condition
# guards. The copy has a marker, which nothing implements, at the #define of the constant or at the exit, and
# restore_hidden() puts the original name back at every place of the marker. {unit: (original name, line)}
HIDDEN = {'Band_DFT_Col_NEGF': ('measure_time', 23), 'Cluster_DFT_OptOrb': ('measure_time', 22),
          'Embedded_GFM': ('measure_time', 22), 'TRAN_Band_Col': ('measure_time', 23),
          'TRAN_Input_std_Atoms0': ('exit', 476)}
MARKERS = {'measure_time': (r'(?<=^#define  measure_time) +0$', ' Port_measure_time()', 'int Port_measure_time(void);\n'),
           'exit': (r'\bexit(?=\()', 'Port_exit', 'void Port_exit(int Port_status);\n')}

# An inner loop of a region of the original, whose variable all workers share. In the port one worker at a time runs it
# (source_variants_openmp.py), and in the copy that a C compiler takes too: the line, and what stands before the loop.
SHARED_LOOPS = {'Unfolding_Bands.c': (2522, r'(?<=^        )(?=for \(j1=1; j1<=2\*n; j1\+\+\)\{$)', '_Pragma("omp critical") ')}

# The headers. A boundary has the types of the arguments that the original passes.
DECLARATIONS = {
    # openmx_common.h:4003 declares the built Unfolding_Bands, whose parameters differ from those of this definition.
    'Unfolding_Bands.c': '''\
#define Unfolding_Bands Port_openmx_common_Unfolding_Bands
#include "openmx_common.h"
#undef Unfolding_Bands
''',
    'Cluster_DFT_OptOrb': 'double Port_FermiFunc_three_arguments(double Port_x, int Port_spin, int Port_orb);\n',
    # Undeclared in the original: the call has the implicit result int.
    'Embedded_GFM': 'int Port_Save_DOS_Col_unresolved(double ******Port_Residues, double ****Port_OLP0, double ***Port_EVal, '
                    'int *Port_Msize);\n',
    # No header of the reference declares zggevx_ (line 505): the types of its 29 arguments, and the implicit result int.
    'TRAN_Calc_SurfGreen_Sanvito': '''\
#include "lapack_prototypes.h"
int zggevx_(char *, char *, char *, char *, int *, dcomplex *, int *, dcomplex *, int *, dcomplex *, dcomplex *,
            dcomplex *, int *, dcomplex *, int *, int *, int *, double *, double *, double *, double *, double *, double *,
            dcomplex *, int *, double *, int *, void *, int *);
''',
    # 14 objects that no header of the reference declares, by the types of their uses; the boundaries; and the BLACS and
    # ScaLAPACK functions, which the original calls without a declaration, as lapack_prototypes.h declares them.
    'TRAN_Band': '''\
#include "tran_prototypes.h"
extern dcomplex **H_Band_Col;
extern dcomplex **S_Band;
extern double *koSU;
extern double *koSL;
extern dcomplex **SU_Band;
extern dcomplex **SL_Band;
extern double *ReVk;
extern double *ImVk;
extern double *ReRhoAtomk;
extern double *ImRhoAtomk;
extern double ***ReRhok;
extern double ***ImRhok;
extern double **Residual_ReRhok;
extern double **Residual_ImRhok;
double Port_Band_DFT_Col_TRAN_Band_arguments(
    int Port_a0, int Port_a1, int Port_a2, int Port_a3, int Port_a4, double *****Port_a5, double *****Port_a6,
    double ****Port_a7, double *****Port_a8, double *****Port_a9, double *Port_a10, double *Port_a11, int *Port_a12,
    int *Port_a13, double *Port_a14, double *Port_a15, double ***Port_a16, double *Port_a17, double *Port_a18,
    double *Port_a19, double *Port_a20, dcomplex **Port_a21, dcomplex *Port_a22, dcomplex *Port_a23, dcomplex *Port_a24,
    int ***Port_a25, int *Port_a26, int **Port_a27, double *Port_a28, double *Port_a29, double *Port_a30, int Port_a31,
    int *Port_a32, int *Port_a33, int *Port_a34, int *Port_a35, MPI_Comm *Port_a36, int Port_a37, int *Port_a38,
    int *Port_a39, int *Port_a40, int *Port_a41, MPI_Comm *Port_a42);
double Port_Band_DFT_NonCol_TRAN_Band_arguments(
    int Port_a0, int Port_a1, int Port_a2, int Port_a3, int Port_a4, double *****Port_a5, double *****Port_a6,
    double ****Port_a7, double *****Port_a8, double *****Port_a9, double *Port_a10, double *Port_a11, int *Port_a12,
    int *Port_a13, double *Port_a14, double *Port_a15, double ***Port_a16, double *Port_a17, double *Port_a18,
    dcomplex *Port_a19, dcomplex *Port_a20, dcomplex *Port_a21, dcomplex *Port_a22, dcomplex *Port_a23,
    dcomplex *Port_a24, dcomplex **Port_a25, dcomplex *Port_a26, dcomplex *Port_a27, dcomplex *Port_a28,
    dcomplex *Port_a29, dcomplex *Port_a30, dcomplex *Port_a31, int ***Port_a32, int *Port_a33, int **Port_a34,
    double *Port_a35, double *Port_a36, double *Port_a37, int Port_a38, int *Port_a39, int *Port_a40, int *Port_a41,
    int *Port_a42, MPI_Comm *Port_a43, int Port_a44, int *Port_a45, int *Port_a46, int *Port_a47, int *Port_a48,
    MPI_Comm *Port_a49);
int Port_Get_OneD_HS_Col_TRAN_Band_arguments(int Port_a0, double ****Port_a1, double *Port_a2, double *Port_a3,
    int *Port_a4, int *Port_a5, int *Port_a6, int *Port_a7, int *Port_a8);
int numroc_( int *n, int *nb, int *iproc, int *isrcproc, int *nprocs);
int Csys2blacs_handle(MPI_Comm comm);
int Cblacs_gridinit( int* context, char * order, int np_row, int np_col);
void descinit_( int *desc, int *m, int *n, int *mb, int *nb, int *irsrc, int *icsrc,
                int *ictxt, int *lld, int *info);
void Cfree_blacs_system_handle(int ISysCtxt);
void Cblacs_gridexit( int context);
''',
}
UNDECLARED = re.findall(r'(?m)^extern .*\b(\w+);$', DECLARATIONS['TRAN_Band'])
UNITS = (*DECLARATIONS, *(name for name in HIDDEN if name not in DECLARATIONS))


def prepare_frontend(name, data, folder, hide=True):
    """The header and the translation copy of one of UNITS; with SHARED_LOOPS in place of HIDDEN, the copy is for a C compiler."""
    lines, declarations, flags = data.decode().split('\n'), DECLARATIONS.get(name, ''), {}
    called = {marker: (callee, numbers) for marker, (unit, callee, numbers, _) in BOUNDARIES.items() if unit == name}
    for marker, (callee, numbers) in called.items():
        call = re.compile(r'\b' + callee + r'\(')
        assert tuple(i for i, line in enumerate(lines, 1) if call.search(line)) == numbers, (marker, numbers)
        for number in numbers:
            lines[number - 1], count = call.subn(marker + '(', lines[number - 1])
            assert count == 1, (marker, number)
    if name in INCLUDES:
        number, header = INCLUDES[name]
        assert lines[number - 1] == f'#include "{header}"', (name, number)
        lines[number - 1] = f'#include "Port_{name}_declarations.h"'
        flags = dict(flags=[])  # the copy reads the header itself
    if hide and name in HIDDEN:
        hidden, number = HIDDEN[name]
        original, marker, declaration = MARKERS[hidden]
        lines[number - 1] = substituted(original, marker, lines[number - 1])
        declarations += declaration
    elif not hide and name in SHARED_LOOPS:
        number, place, marker = SHARED_LOOPS[name]
        lines[number - 1] = substituted(place, marker, lines[number - 1])
    active = '\n'.join(lines).encode()
    correspondence = dict(boundaries=called, include=INCLUDES.get(name), hidden=HIDDEN.get(name),
                          translation_copy_sha256=sha(active))
    return adapted_frontend(name, data, folder, correspondence, declarations, active) | flags


def restore_hidden(name, text, original):
    """Give the statements that a marker of HIDDEN kept their original name back."""
    hidden, _ = HIDDEN[name]
    text = substituted(rf'^\s*fn Port_{hidden}\([^;]*;\n', '', text)
    if hidden == 'exit':
        # The statements after it stay, as those of EXX_Index_Cmp_OP (exx_connect.py).
        text = replaced(text, 'Port_exit(', 'exit(')
        return substituted(r'^(?=pub unsafe extern "C" fn TRAN_Input_std_Atoms\()', '#[allow(unreachable_code)]\n', text)
    values = {hidden: 0}
    uses = constant_uses(original, values)
    text = replaced(text, 'Port_measure_time()', hidden, uses[hidden])
    text = substituted(r'^(pub const Host_ID: .*\n)',
                       r'\1\npub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;\n', text)
    verify_constants(text, values, uses)
    return text


def guard_mapr(text, original):
    """Check the three cell coordinates before MapR adds 10. AddR's late error arm has no defined execution."""
    lines = original.split('\n')
    assert '_MapR[i+10][j+10][k+10]' in lines[51] and 'MapR(a,b,c)' in lines[3169]
    assert all('*21)' in lines[n - 1] for n in (3263, 3265, 3267))
    start, end = function_span(text, 'MapR')
    opening = text.index('{', start, end) + 1
    assert re.match(tokens_pattern('return *(*(*CGlobals::_MapR.offset('), text[opening:end].lstrip())
    reason = 'Unfolding_Bands.c.c:52 MapR index outside [-10, 10] before the AddR check at line 3191'
    guard = f'''
    // C3263-3268 allocate 21 entries per axis. Check before adding the offset.
    let Port_range = -10..=10;
    if !Port_range.contains(&i) || !Port_range.contains(&j) || !Port_range.contains(&k) {{
        crate::port_boundary::Port_unported(
            "{reason}",
        );
    }}'''

    start, end = function_span(text, 'AddR')
    add = text[start:end]
    assert re.match(tokens_pattern('if MapR(a, b, c) =='), add.split('{', 1)[1].lstrip())
    limit = '10 as ::core::ffi::c_int'
    condition = ' || '.join(f'{v} > {limit} || {v} < -({limit})' for v in 'abc')
    late, = matches(r'\s*' + tokens_pattern('if ' + condition + ' {'), add)
    stop = block_end(add, late.end() - 1)
    # Only remove the undefined arm. The row frees and final free at C3201-3202 stay in place.
    first, second, final = matches(tokens_pattern('free(tmpRlist as *mut ::core::ffi::c_void);'), add, 3)
    row, valid = matches(tokens_pattern('free(*tmpRlist.offset(i as isize) as *mut ::core::ffi::c_void);'), add, 2)
    assert late.end() < first.start() < row.start() < second.start() < stop < valid.start() < final.start()
    text = replacements(text, [(opening, opening, '', guard),
                               (start + late.start(), start + stop, add[late.start():stop], '')])
    return text, dict(original_lines=[[52, 52], [3170, 3170], [3191, 3198], [3263, 3268]], reason=reason)


def lost_loop_bodies(row):
    """{body: loop} of the C loops whose body has no block in the generated text, although it declares variables."""
    lost = {scope for proof in row['details']['unrestored']
            for scope in {*proof['expected_original_scope_ids']} - {*proof['actual_original_scope_ids']}}
    loops = [(node['kind_debug'], key[1]) for key, node in typed_tree(row)['nodes']
             if key[0] == 'stmt' and node['kind_debug'].startswith('ForLoop ')]
    bodies = {}
    for body in sorted(lost):
        bodies[body], = [loop for kind, loop in loops if f'body: CStmtId({body})' in kind]
    return bodies


def restore_loop_bodies(function, text, bodies):
    """Put back the braces of these loop bodies ({body: loop}) of a function. The frontend leaves them out where a break
    leaves the loop.

    The increment of the loop follows the body. Where the body ends with the break, the frontend has the increment in
    the other branch of the `if` around it.
    """
    # Match the outer while of the selected for scope, even when its body contains other loops.
    head = r'\A[\s\S]*?\bwhile\s+[^{}]+\{'
    increment = r'\b\w+ \+= 1;'
    step = re.compile(increment + r'(?=\s*(?:\}\s*)?\Z)')
    for body, loop in bodies.items():
        start, end = scope_block(text, loop)
        # The last two braces close the while and its scope. A third closes the else arm.
        last, = matches(increment + r'(\s*\})?\s*(?=\}\s*\}\Z)', text[start:end])
        exit_arm = r'\bbreak\s*;' if last[1] else None
        # rustfmt leaves deep nests in buildtabr4RN verbatim. Moving a step out of
        # an else already supplies the newline before it in restore_scope.
        spaced = ('' if exit_arm else '\n') + last[0].rstrip() + '\n'
        text = replacements(text, [(start + last.start(), start + last.end(), last[0], spaced)])
        text = restore_scope(text, loop, head, body, step=step, exit_arm=exit_arm)
    start, end = function_span(text, function)
    changed, jumps = restore_loop_destinations(text[start:end], 'port_')
    return text[:start] + changed + text[end:], jumps


def verified_scopes(function, row, path, parser):
    """The proof that every declaration of a function of the written unit is in its original scopes again."""
    generated = Path(row['generated_path'])
    copy = generated.parents[2] / (row['name'] + '.c')
    return verify(path, generated, copy, parser, function, row['utility_frontend_adaptation']['translation_copy_sha256'])
