"""The seven regions and the timing of Band_DFT_NonCol_Optical, and the steps that the two Cluster units of the optical
conductivity share."""
import re

from openmp_regions import RUST_LOOP, c_spelling
from source_text import matches, scope_block, tokens_pattern
from unit_connection import sha

# Line of the pragma: function, scope, and the serial loop around it whose variable the workers read (name, scope).
REGIONS = {line: ('Band_DFT_NonCol_Optical', scope, None) for line, scope in (
    (908, 20372), (953, 20376), (1028, 19290), (1071, 19294), (1231, 18115), (1671, 13515), (1709, 13516))}
TIMING = [('Band_DFT_NonCol_Optical', 1973, 'before', r'dtime\(&raw mut TEtime\);')]
CALLS = ('printf', 'fprintf', 'fflush', 'dtime', 'fopen', 'fclose', 'PrintMemory', 'MPI_Comm_size', 'MPI_Comm_rank',
         'MPI_Barrier', 'MPI_Bcast', 'MPI_Allreduce', 'MPI_Isend', 'MPI_Recv', 'MPI_Wait', 'Eigen_PHH', 'Eigen_PReHH',
         'Eigen_lapack', 'EigenBand_lapack', 'BroadCast_ComplexMatrix', 'BroadCast_ReMatrix', 'Calc_NabraMatrixElements',
         'Calc_band_optical_col_1', 'Calc_band_optical_noncol_1', 'Calc_optical_col_2', 'Calc_optical_noncol_2')


def restore(unit):
    return restore_optical(unit, REGIONS, TIMING, ['Band_DFT_NonCol_Optical', 'get_LCAO_Coef'])


def restore_optical(unit, regions, timing, functions, repeated=None, reached='Original DFT CDDF dispatch.'):
    """The regions, the names of the constants, and the timing. repeated is the line of a region whose workers all do the
    same loop, reached says who calls the unit."""
    unit.expect(regions)
    for line, (function, scope, outer) in regions.items():
        region = unit.region(line, function, scope)
        iteration, adaptation = repeat(region) if line == repeated else (region.stride(), None)
        region.join(iteration=iteration, serial_outer_index=outer and outer_index(region, *outer),
                    shared_race_adaptation=adaptation,
                    join='Synchronous GOMP_parallel return before the original continuation.')
    both = unit.name != 'Band_DFT_NonCol_Optical'  # a function for collinear spins and one for the others
    unit.arrays(dict(fp_bsize=({'buf': 2 if both else 1}, 5 if both else 3),
                     YOUSO10=({'file_EV': 2 if both else 1}, 7 if both else 3)))
    if both:
        unit.name_angular()
    unit.handles('MPI_INT', 'MPI_DOUBLE', 'MPI_MAX', 'MPI_PROD')
    unit.common('PI', 'eV2Hartree', 'Threshold_OLP_Eigen', 'Host_ID', 'Shift_K_Point')
    assert not re.search(r'\bsetvbuf\b|\b_IOFBF\b', unit.original), unit.name
    unit.null({}, {})
    unit.constants['NULL']['comment_only_PrintMemory'] = True
    unit.restore_timing(timing, condition='measure_time != 0 as ::core::ffi::c_int', zero='0.0')
    unit.measure_time(restored_uses=len(unit.timing))
    return dict(retained_calls=unit.calls(*CALLS), functions=unit.functions(*functions), entry_reachability=reached,
                private_initialization='Existing C2Rust placeholders; original private bindings are assigned before use.')


def outer_index(region, name, scope):
    """The record of the variable of the serial loop around a region. The region does not write it."""
    span = region.unit.statement(scope, 'ForLoop {')['span']
    assert span['begin_line'] < region.line < span['end_line'] and region.unit.loop(scope)[0] == name, (scope, span)
    assert name not in region.private, (region.line, name)
    start, end = scope_block(region.unit.text, scope)
    assert start < region.start and region.end < end, (region.line, scope)
    return dict(name=name, original_scope=scope, span=span, implicit_shared=name not in region.shared,
                access='Read-only in every worker; updated by the original serial outer loop after join.')


def repeat(region):
    """The region whose workers all do the whole loop over j1, and store the same four elements at the same time: keep the
    work, one worker at a time stores. Returns the loop and the record."""
    unit = region.unit
    scope, = unit.statements_at('ForLoop {', [675])
    variable, first, relation, last, step = unit.loop(scope)
    start, end = scope_block(region.body, scope)
    head = RUST_LOOP.search(region.body[start:end])
    assert (head[1], c_spelling(head[2]), head[4], c_spelling(head[5])) == (variable, first, relation, last), head[0]
    region.holds(f'{variable} += {step};')
    row = '*(*(*C.offset(spin as isize)).offset(j1 as isize))'
    stores = tokens_pattern(' '.join(f'{row}.offset((i1 + {k} as ::core::ffi::c_int) as isize) = sum{k};' for k in range(4)))
    stored = matches(stores, region.body)[0][0]
    region.serialize(stores, note='// Original C689-C692: every worker repeats these same stores.\n'
                                  '// Keep that work distribution and synchronize only the four stores.\n')
    return f'{variable}={first}; {variable}{relation}{last}; {variable}+={step}', dict(
        original_lines=[689, 692], original_stores=4,
        original_store_statements=sorted(unit.statements_at('Expr(', [689, 690, 691, 692])),
        original_store_sha256=sha(stored.encode()),
        boundary='Only the four C stores are critical; every worker keeps the complete original j1 loop and its '
                 'arithmetic.',
        original_c='Unmodified multiworker C has duplicate write/write races; compare separately from C_sync with only '
                   'the four stores protected.')
