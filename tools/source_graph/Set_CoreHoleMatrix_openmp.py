"""The region and the timing of Set_CoreHoleMatrix, and the steps that Set_XMCD_penalty and Voronoi_Charge share."""
import re

from openmp_regions import CLOCK
from source_text import matches

CALLS = ('dtime', 'printf', 'fprintf', 'fflush', 'fopen', 'fclose', 'fseek', 'fread', 'sprintf', 'malloc', 'free',
         'MPI_Comm_size', 'MPI_Comm_rank', 'MPI_Barrier', 'MPI_Bcast', 'MPI_Allreduce', 'MPI_Isend', 'MPI_Recv', 'MPI_Wait',
         'xyz2spherical', 'Get_Grid_XYZ', 'Fuzzy_Weight', 'dampingF')
MPI_BARRIER = r'MPI_Barrier\(CGlobals::mpi_comm_level1\);'


def restore(unit):
    region, facts = region_of_pairs(unit, 489, 11462, 614, 502)
    matches(r'time_per_atom\[Gc_AN\]\s*\+=', unit.original, 2)
    region.serialize(CLOCK)
    region.join(**facts, shared_raw_view=None, adaptations=[adaptation(
        unit, [600], 'Neighbor pairs of one atom can belong to different workers; serialize only the original '
                     'time_per_atom addition. The serial C419 addition remains unchanged.')])
    unit.restore_timing([(None, 179, 'after', MPI_BARRIER, 0, 3), (None, 473, 'before', MPI_BARRIER, 1, 3, ''),
                         (None, 485, 'after', MPI_BARRIER, 1, 3),
                         (None, (626, 631), 'after', r'free\(OneD2h_AN as \*mut ::core::ffi::c_void\);')],
                        condition='measure_time != 0 as ::core::ffi::c_int')
    unit.measure_time()
    return restore_names(unit, {}, {}, 'DFT.c:246 core_hole_state_flag initialization.')


def region_of_pairs(unit, line, scope, barrier, declarations, **facts):
    """The one region of a unit whose workers divide the pairs of neighbors, with a barrier and a flush at its end. Its
    compound declares what is private, down to the line declarations. Returns the region and notes of its record."""
    unit.expect([line], {barrier: 'barrier', barrier + 1: 'flush(HNL,iHNL)'})
    region = unit.region(line, unit.name, scope, private='', **facts)
    names = []
    for text in unit.active.split('\n')[line + 1:declarations]:
        declared = re.fullmatch(r'\s*(?:int|double|dcomplex)\s+([^;]+);\s*', text)
        names += [name.strip().lstrip('*') for name in declared[1].split(',')] if declared else []
    assert region.inside == names, (unit.name, region.inside, names)
    assert {'OMPID', 'Nthrds', 'Nloop', 'Mc_AN', 'Gc_AN', 'Stime_atom', 'Etime_atom'} <= set(names)
    assert region.loops == [('Nloop', 'OMPID*OneD_Nloop/Nthrds', '<', '(OMPID+1)*OneD_Nloop/Nthrds')], region.loops
    region.holds('Nloop += 1;')
    region.finish(barrier, barrier + 1)
    return region, dict(private_inside_original_scope=names,
                        iteration='Nloop=OMPID*OneD_Nloop/Nthrds; Nloop<(OMPID+1)*OneD_Nloop/Nthrds; Nloop++')


def adaptation(unit, lines, reason):
    """The record of a change to the statements at these lines."""
    statements = [dict(original_statement=scope, source_span=unit.statement(scope)['span'])
                  for scope in unit.statements_at('Expr(', lines)]
    return dict(statements=statements, reason=reason)


def restore_names(unit, arrays, null, consumer, buffers=(0, '', '')):
    """The names of the constants, and the record of what stays as it is."""
    unit.arrays(arrays)
    unit.common('Host_ID', 'PI', 'BohrR')
    unit.handles('MPI_INT', 'MPI_DOUBLE', 'MPI_SUM')
    unit.null({}, null)
    flushed = any(directive.kind == 'flush' for directive in unit.directives.values())
    return dict(retained_calls=unit.calls(*CALLS), inactive_xt3=unit.buffered_output(*buffers), consumers=consumer,
                synchronization=('Original explicit barrier, flush(HNL,iHNL), then synchronous parallel join.' if flushed
                                 else 'Original synchronous parallel join.'))
