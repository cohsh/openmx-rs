"""The regions of Set_Density_Grid: the size of the team, the atoms with three loops that the team divides, and the
diagonalization of a non-collinear density in the partitions B and D."""
from openmp_regions import CLOCK, RUST_LOOP
from source_text import replaced, scope_block

ATOMIC = 'std::sync::atomic::'
# The pragma of a partition, B or D: what the team shares, and the grid point.
PARTITION = 'parallel shared({}) private(OMPID,Nthrds,{},Re11,Re22,Re12,Im12,Nup,Ndown,theta,phi) default(none)'


def restore(unit):
    unit.expect([316, 325, 1281, 1312], {
        409: 'for', 508: 'for', 564: 'for', 605: 'flush(Tmp_Den_Grid)',
        1281: PARTITION.format('Density_Grid_B0,My_NumGridB_AB', 'BN'), 1304: 'flush(Density_Grid_B)',
        1312: PARTITION.format('Density_Grid_D,My_NumGridD', 'DN'), 1335: 'flush(Density_Grid_D)'})
    loops = []
    for line, scope in ((409, 12622), (508, 12623), (564, 12532)):
        assert unit.construct(line) == scope, line
        variable, *_, step = unit.loop(scope)
        start, end = scope_block(unit.text, scope)
        head = RUST_LOOP.search(unit.text[start:end])
        loops.append(dict(kind='for', original_pragma_line=line, original_scope=scope, variable=variable,
                          increment=int(step), initial=head[2], end=head[5], implicit_barrier='GOMP_loop_end'))
        unit.text = unit.divided(unit.text, line, grouped=True)
    for line, function, scope, flush in ((325, 'Set_Density_Grid', 9726, 605),
                                         (1281, 'diagonalize_nc_density', 16067, 1304),
                                         (1312, 'diagonalize_nc_density', 16068, 1335)):
        region = unit.region(line, function, scope)
        if line == 325:
            region.serialize(CLOCK, note='// The reference clock-only update races between workers.\n')
        region.finish(flush)
        region.join(kind='parallel', flush=True, join='GOMP_parallel return')
    # Every worker of the first region stores the same size of the team; the caller reads it behind the join.
    region = unit.region(316, 'Set_Density_Grid', 9724, writes=['gNthrds'])
    region.text = replaced(region.text, 'gNthrds = omp_get_num_threads();',
                           f'gNthrds.store(omp_get_num_threads(), {ATOMIC}Ordering::Relaxed);')
    region.join()
    unit.text = replaced(unit.text, 'let mut gNthrds: ::core::ffi::c_int = 0;',
                         '// Preserve all equal team-size writes without the original C data race.\n'
                         f'let gNthrds = {ATOMIC}AtomicI32::new(0);')
    unit.text = replaced(unit.text, '.wrapping_mul(gNthrds as size_t)',
                         f'.wrapping_mul(gNthrds.load({ATOMIC}Ordering::Relaxed) as size_t)')
    unit.kept(measure_time=2)
    return dict(loops=loops, team_size_scope=region.scope,
                race_adaptations=dict(gNthrds='AtomicI32 equal-value stores and post-join load',
                                      time_per_atom='Original per-worker addition inside unnamed GOMP critical'),
                default_schedule='GCC/libgomp static, chunk size 0')
