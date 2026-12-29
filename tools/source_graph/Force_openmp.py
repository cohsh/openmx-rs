"""The fifteen regions of Force, whose workers divide the atoms by hand, but for one loop over grid points in Force3."""
from openmp_regions import BARRIER, MPI_CALL, in_place, master
from source_text import replaced

# Line of the pragma: function and scope.
REGIONS = {717: ('Force', 10594), 924: ('Force', 10604), 1517: ('Force', 10620), 4018: ('Force_HNL', 66408),
           4588: ('Force_HNL', 66690), 5018: ('Force4B', 107310), 5233: ('Force4B', 114481), 5440: ('Force4B', 107320),
           5847: ('Force4B', 107657), 11773: ('Force_CoreHole', 11632), 12339: ('Force_CoreHole', 11920)}
TEAM_SIZES = {4545: ('Force_HNL', 66681), 5806: ('Force4B', 107648), 12296: ('Force_CoreHole', 11911)}
ATOMIC = '::core::sync::atomic::'


def restore(unit):
    unit.expect([*REGIONS, *TEAM_SIZES, 2230],
                {**dict.fromkeys(TEAM_SIZES, 'parallel shared(Nthrds0)'), 2230: 'parallel', 2263: 'barrier', 2267: 'for',
                 2809: 'master'}, omitted={2900: 'master', 2962: 'parallel'})
    for line, (function, scope) in REGIONS.items():
        region = unit.region(line, function, scope)
        calls = MPI_CALL.findall(region.body)
        assert calls == ['MPI_Finalize'] * (line == 924), (line, calls)
        region.join(retained_mpi_failure_calls=calls,
                    iteration='Original manual OMPID/Nthrds bounds; no added work-sharing or reduction.')
    # Every worker stores the same team size in the shared Nthrds0: keep each store, as an atomic one.
    for line, (function, scope) in TEAM_SIZES.items():
        region = unit.region(line, function, scope, writes=['Nthrds0'])
        region.only_team_size()
        region.text = replaced(region.text, 'Nthrds0 = omp_get_num_threads();',
                               f'let Nthrds0 = {ATOMIC}AtomicI32::from_ptr(Port_Nthrds0);\n'
                               f'Nthrds0.store(omp_get_num_threads(), {ATOMIC}Ordering::Relaxed);')
        region.views['Port_Nthrds0'] = 'Nthrds0'
        region.join(shared_adaptation='All original equal-value Nthrds0 stores are atomic; host reads follow parallel '
                                      'join.')
    # The master of Force3 has no barrier behind it; the next atom starts with one.
    divided, first = unit.construct(2267), unit.construct(2809)
    assert (divided, first) == (118429, 118433)
    unit.text = unit.divided(in_place(unit.text, first, master), 2267)
    region = unit.region(2230, 'Force3', 118269)
    region.text = replaced(region.text, 'dtime(&raw mut last_time);', BARRIER + '\ndtime(&raw mut last_time);')
    region.join(worksharing_scope=divided, master_scope=first,
                private='Original declarations inside parallel compound, including work_dObs and per-worker scratch.',
                explicit_barrier_line=2263, schedule='default static',
                master='Original thread zero only, without an added barrier.',
                join='Original omp-for implicit barrier and parallel join.')
    unit.handles(MPI_DOUBLE=14, MPI_INT=24)
    unit.null({'PrintMemory': 5}, {})
    return dict(active_parallel_regions=len(unit.regions),
                original_alternate_profile='f3omp Force3 at C2962 remains outside this generated profile.',
                compile_time_disabled_master_line=2900, direct_callee_changes=[])
