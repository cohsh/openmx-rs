"""The regions of Krylov."""
from Divide_Conquer_openmp import restore_remaining

CLOCKS = [f'time{number}' for number in range(2, 12)]
NEVER = ('Original measure_time==1 && OMPID==0 branch (Krylov.c:886-1244); measure_time is 0. Even if enabled, worker 0 is '
         'the only writer of the shared accumulators.')
SERIAL = 'Commented-out pragma in Krylov_Col_trd; the original block is serial.'
REGIONS = {773: dict(views=CLOCKS, dead_views=dict.fromkeys(CLOCKS, NEVER)), 1343: {}, 1530: {}, 7720: {}, 9081: {}, 9347: {}}


def restore(unit):
    return restore_remaining(
        unit, REGIONS, 'DFT.c:771/941 Solver 8 "scf" and DFT.c:1967/1970 "dos"; Krylov_Col_trd when '
                       'atomnum<=NUMPROCS_MPI_COMM_WORLD and openmp_threads_num>1.',
        inactive={8137: 'Inside the original #ifdef nosse ... #else SSE branch; the original build defines nosse, so '
                        'neither the C object nor the frontend contains it.'},
        commented={5958: SERIAL, 6536: SERIAL, 6729: SERIAL})
