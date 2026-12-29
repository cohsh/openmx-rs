"""The regions and the timing of Divide_Conquer, and the steps that Krylov, NBO_Krylov, Cluster_DFT_ON2, Band_DFT_NonCol_GB,
Unfolding_Bands, Generate_Wannier and the library variants share.

A region keeps the private bindings and the distribution of the original by hand. A shared local that it writes keeps its
storage, through a raw view of the same name. A data race of the original stays at its place: only the statements of the
race run one worker at a time, here as in the C program that the comparison synchronizes (C_sync).
"""
import re

from openmp_regions import calls_of, critical, without_white_space
from source_text import matches, scope_block
from unit_connection import sha

TIMING = 'Original constant measure_time=0 branch; never executed. Its shared time accumulators would race if enabled.'
# Each pragma line maps to additional region metadata. `views` lists shared locals written by the region,
# and `dead_views` lists writes confined to unreachable branches. `races` supplies the arguments to serialize().
# `ends` locates the final barrier and flush. `undivided` explains why each worker runs the full loops.
REGIONS = {
    636: dict(views=['Etime_atom', 'time1', 'time2', 'time3'], dead_views=dict(time1=TIMING, time2=TIMING, time3=TIMING),
              races=[dict(
                  lines=(1063, 1064), names=['Etime_atom'],
                  begin=r'dtime\(&raw mut Etime_atom\);\s*\*CGlobals::time_per_atom\.offset\(Gc_AN as isize\)\s*\+=\s*'
                        r'Etime_atom - Stime_atom;',
                  reason='Etime_atom is in the original shared clause; every worker writes and reads it for its own atom. '
                         'Serialize the original two timing statements; time_per_atom[Gc_AN] is owned by one worker.')]),
    1082: {}, 1260: {},
    1645: dict(views=['Nthrds0'], races=[dict(
        lines=(1647, 1647), names=['Nthrds0'], begin=r'Nthrds0 = omp_get_num_threads\(\);',
        reason='Every worker stores the team size into shared Nthrds0. Serialize the single original store.')]),
    2171: {}, 2729: {}, 2786: {}, 2843: {},
    2927: dict(
        races=[dict(
            lines=(2992, 2992), names=['time_per_atom'],
            begin=r'\*CGlobals::time_per_atom\.offset\(Gc_AN as isize\)\s*\+=\s*Etime_atom - Stime_atom;',
            reason='Original defect: the brace commented "#pragma omp parallel" at C2989 closes the Mc_AN loop, so '
                   'C2991-2992 run once per worker after it. A worker without Mc_AN iterations reads its never-assigned '
                   'private Gc_AN and Stime_atom (indeterminate in C; the zero-initialized copies here make every such '
                   'worker store into time_per_atom[0]). Serialize the single original store at its original position.')],
        unassigned_private_reads=[dict(
            lines=(2991, 2992), names=['Gc_AN', 'Stime_atom'],
            reason='Original defect: read after the Mc_AN loop; assigned only inside it (C2938, C2940). Index 0 of '
                   'time_per_atom is never initialized (Allocate_Arrays.c:183) nor read '
                   '(Set_Allocate_Atom2CPU.c:122-126).')])}
CALLS = ('printf', 'fprintf', 'fflush', 'dtime', 'fopen', 'fclose', 'malloc', 'free', 'MPI_Comm_size', 'MPI_Comm_rank',
         'MPI_Barrier', 'MPI_Bcast', 'MPI_Allreduce', 'MPI_Isend', 'MPI_Recv', 'MPI_Wait', 'Eigen_lapack', 'Eigen_PHH',
         'EigenBand_lapack', 'BroadCast_ComplexMatrix', 'omp_get_thread_num', 'omp_get_num_threads', 'omp_get_num_procs')


def restore(unit):
    return restore_remaining(
        unit, REGIONS, 'DFT.c:759/930 Solver 5 "scf" and DFT.c:1958/1961 "dos".',
        anchors=[('DC_Col', 135, 'after', r'dtime\(&raw mut TStime\);'),
                 ('DC_Col', 1359, 'before', r'free\(Snd_H_Size as \*mut ::core::ffi::c_void\);')],
        beside=[774, 805, 829, 978, 1005, 1031, 1080, 1133, 1142, 1230, 1239, 1348])


def restore_remaining(unit, regions, entry, anchors=(), beside=(), inactive=None, commented=None):
    """The regions, the timing (anchors and beside of Unit.restore_timing) and the names of the constants. entry says who
    calls the unit; inactive and commented are the pragmas that the build leaves out, with the reason, by line."""
    inactive, commented = inactive or {}, commented or {}
    ends = {line: unit.directives[line].text for facts in regions.values() for line in facts.get('ends', ())}
    unit.expect(regions, ends, dict.fromkeys([*inactive, *commented], 'parallel'))
    if anchors or beside:
        unit.restore_timing(anchors, beside, condition='measure_time != 0 as ::core::ffi::c_int')
    for line in sorted(regions, reverse=True):  # so that the recorded offsets in front of a region stay
        restore_region(unit, line, **regions[line])
    unit.handles('MPI_INT', 'MPI_DOUBLE', 'MPI_SUM', 'MPI_PROD', 'MPI_MAX', 'MPI_MIN')
    unit.arrays()
    unit.null(argument='NULL.cast::<{}>()')
    if unit.timing:
        unit.measure_time(restored_branches=len(unit.timing))
    return dict(
        active_regions=len(regions), inactive_regions=inactive, commented_regions=commented, call_counts=call_counts(unit),
        call_count_note='Differences between original_active and before_lowering are pre-existing constant-condition '
                        'branches folded by the frontend (for example debug/printout flags); this lowering removes none.',
        entry=entry,
        private_initialization=
        'Copies of the original C2Rust declarations, which the frontend zero-initializes; the original private copies are '
        'indeterminate at region entry. Known reads of a never-assigned private copy are original defects listed per '
        'region in unassigned_private_reads (DC_NonCol C2991-2992). GCC 13 -O2 -Wmaybe-uninitialized over every outlined '
        'function of the seven units reports that read and two false positives (Krylov_Col C1260 LoS, allocated and freed '
        'under one condition; Krylov_Col C1389 Gc_AN, assigned by a spin loop that always runs). This is not a proof that '
        'no other read before assignment exists.',
        preprocessor='Active source evaluated with the original -Dnosse and without xt3/kcomp; #if 0 blocks excluded.')


def restore_region(unit, line, views=(), races=(), implicit_private=(), dead_views=None, unassigned_private_reads=(),
                   ends=(), undivided=''):
    """One region of REGIONS."""
    region = unit.region(line, implicit=implicit_private, writes=views)
    adaptations = [serialize(region, **race) for race in races]
    region.share(*views)
    if region.directive.kind == 'parallel for':
        variable, first, relation, last, _ = unit.loop(region.scope)
        region.text = unit.divided(region.text, line, grouped=True)
        iteration = f'{variable}={first}; {variable}{relation}{last}; {variable}++'
        schedule = 'Original default static schedule; GOMP_loop_end implicit barrier before the join.'
    elif 'OMPID' in region.private:
        steps = {f'{variable}+={step}' for variable, step in
                 re.findall(r'(\w+) \+= (Nthrds|numprocs \* Nthrds);', region.body)}
        blocks = [] if steps else re.findall(r'\b\w+\s*=(?!=)[^;]*\bOMPID\b[^;]*(?=;)', unit.source(region.scope))
        assert bool(steps or blocks) != bool(undivided), (unit.name, line)
        iteration = ', '.join(sorted(steps)).replace(' * ', '*') or '; '.join(map(without_white_space, blocks)) or 'none'
        schedule = ('Original manual OMPID start and Nthrds stride; body unchanged.' if steps else
                    'Original manual block of every worker; body unchanged.' if blocks else undivided)
    else:
        assert 'omp_get_num_threads' in region.body, (unit.name, line)
        iteration, schedule = 'none', 'Original team-size query; every worker executes the compound.'
    if ends:
        region.finish(*ends)
    region.join(f'Original C{line} private bindings; the join precedes the original continuation.',
                opening=f'// Original shared locals written by C{line}: same-name raw views of their storage.\n',
                implicit_private=list(implicit_private), private_declarations=region.declarations,
                shared_raw_views=list(views), dead_code_views=dead_views or {},
                unassigned_private_reads=list(unassigned_private_reads), iteration=iteration, schedule=schedule,
                shared_race_adaptations=adaptations,
                join='Synchronous GOMP_parallel return before the original serial continuation.')


def serialize(region, lines, names, reason, begin, end=None):
    """One worker at a time runs the statements at these lines of the original, which race on the shared names. begin and
    end are what the statements begin and end with: a pattern of the Rust text, or the line of a C loop."""
    places, statements = [], [dict(original_lines=list(lines))]
    for place in filter(None, (begin, end)):
        if isinstance(place, str):
            places.append(matches(place, region.text)[0].span())
        else:
            scope, = region.unit.statements_at('ForLoop {', [place])
            places.append(scope_block(region.text, scope))
            if end is None:
                span = region.unit.statement(scope)['span']
                assert (span['begin_line'], span['end_line']) == lines, (region.line, span)
                statements = [dict(original_scope=scope, source_span=span)]
    start, stop = places[0][0], places[-1][1]
    guarded = region.text[start:stop]
    region.text = region.text[:start] + critical(
        guarded, f'// Original C{lines[0]}-C{lines[1]} race on shared {",".join(names)}: only these original statements are '
                 'serialized.\n') + region.text[stop:]
    return dict(original_lines=list(lines), shared=names, statements=statements, original_sha256=sha(guarded.encode()),
                reason=reason)


def call_counts(unit):
    """How often these functions are called in the original, and in the Rust text before and after: only the restored
    timing branches add calls."""
    counts = {}
    for function in CALLS:
        original, before, after = (calls_of(function, text) for text in (unit.active, unit.generated, unit.text))
        timing = sum(calls_of(function, unit.source(row['original_if'])) for row in unit.timing)
        assert after == before + timing, (unit.name, function, before, timing, after)
        assert not function.startswith('omp_') or original == after, (unit.name, function, original, after)
        if original or after:
            counts[function] = dict(original_active=original, before_lowering=before, restored_timing=timing,
                                    after_lowering=after)
    return counts
