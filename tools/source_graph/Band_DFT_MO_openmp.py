"""The eight regions of Band_DFT_MO: five parallel loops and three compounds that divide a loop by the worker."""
import re

from openmp_regions import critical, in_place
from source_text import substituted

WORKER = 'OMPID,Nthrds,Nprocs,'
# Line of the pragma: scope, shared, private, and the iterations of the loop that the workers divide.
REGIONS = {
    382: (20903, 'spin,n,myid,is1,ie1,S,H,C', 'i1,j1,l', 'j1=is1[myid]..ie1[myid]'),
    424: (20904, 'spin,n,is1,ie1,myid,S,H,C', 'i1,j1,l', 'i1=1..n'),
    517: (20914, 'spin,n,is1,ie1,myid,S,H,C', 'i1,j1,l,sum,sumi', 'j1=is1[myid]..ie1[myid]'),
    1259: (11848, 'n,S,koS', 'i1,j1', 'i1=1..n'),
    1288: (11850, 'C,S,H,n,is1,ie1,myid', WORKER + 'i1,j1,l', 'i1=1+OMPID; i1<=2*n; i1+=Nthrds'),
    1327: (11851, 'C,S,H,n,is1,ie1,myid', WORKER + 'i1,j1,l,jj1,jj2', 'j1=is1[myid]+OMPID; j1<=ie1[myid]; j1+=Nthrds'),
    1393: (11853, 'n,C,H', '', 'i1=1..2*n'),
    1434: (11858, 'C,S,H,n,is2,ie2,myid', WORKER + 'i1,j1,l,l1', 'j1=is2[myid]+OMPID; j1<=ie2[myid]; j1+=Nthrds')}


def restore(unit):
    unit.expect(REGIONS)
    for line, (scope, shared, private, iteration) in REGIONS.items():
        only_loop = line == 1393  # no private clause: i1 is private as the loop's own variable, and j1 shared
        region = unit.region(line, 'Band_DFT_MO_Col' if line < 1259 else 'Band_DFT_MO_NonCol', scope, private=private,
                             shared=shared, implicit=['i1'] * only_loop, writes=['j1'] * only_loop)
        divided = region.directive.kind == 'parallel for'
        if divided:
            variable, first, _, last, _ = unit.loop(scope)
            loop = f'{variable}={first}..{last}'
            region.text = unit.divided(region.text, line)
        else:
            loop = region.stride()
        assert loop == iteration, (line, loop)
        if only_loop:
            inner, = unit.statements_at('ForLoop {', [1396])
            assert inner == 14521 and unit.statement(inner)['span']['end_line'] == 1399
            region.text = in_place(region.text, inner, lambda block: critical(substituted(r'\bj1\b', '*j1', block, 7)))
            region.views = dict(j1='j1')
        region.join(
            opening='// The original C1393 pragma leaves j1 shared. Keep its storage\n'
                    '// and protect only the complete C1396-C1399 inner loop.\n',
            declared_private=region.private, implicit_private=[variable] if divided else [],
            implicit_shared=['j1'] * only_loop, private_bindings=[row['name'] for row in region.declarations],
            iteration=iteration,
            schedule=('Original default static; chunk 0 with GOMP_loop_end implicit barrier' if divided
                      else 'Original manually striped worker loop; body unchanged'),
            join='Synchronous GOMP_parallel return before original serial continuation',
            shared_race_adaptation=dict(
                original_shared_variable='j1', implicit_private=['i1'], protected_scope=inner, original_lines=[1396, 1399],
                boundary='Only the complete original inner j1 loop is critical; the outer i1 work sharing and join are '
                         'retained.',
                storage='A same-name raw view of the original outer j1 storage; no private j1 replacement.',
                original_c='Unmodified multiworker C has a shared j1 data race; compare separately from C_sync with only '
                           'this loop protected.') if only_loop else None)
    unit.arrays(dict(YOUSO10=({'file_EV': 2}, 5), fp_bsize=({'buf': 2}, 5)))
    unit.name_angular()
    unit.common('PI', 'Threshold_OLP_Eigen', 'Host_ID')
    unit.null({}, dict(fp1=1, fp_EV=2))
    assert not re.search(r'^\s*#define\b|\b(?:measure_time|time_per_atom|MPI_INT|MPI_DOUBLE|MPI_SUM)\b', unit.original, re.M)
    return dict(retained_calls=unit.calls('printf', 'fprintf', 'sprintf', 'fflush', 'dtime', 'fopen', 'fclose',
                                          'Get_OneD_HS_Col', 'Eigen_PHH', 'BroadCast_ComplexMatrix', 'MPI_Comm_size',
                                          'MPI_Comm_rank', 'MPI_Barrier'),
                xt3=dict(unit.buffered_output(2, 'fp_EV', 'buf'),
                         condition='Original #ifdef xt3 inside both successful fopen branches; outside the generated '
                                   'Linux profile.'),
                private_initialization='Existing C2Rust placeholders; each used private is assigned before use.',
                mpi_constants='No MPI datatype or operation macros occur in the original body; MPI_Comm/Status/Request '
                              'names and real communication callees are retained.')
