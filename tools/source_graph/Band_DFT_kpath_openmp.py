"""The ten parallel loops of Band_DFT_kpath; those of Band_DFT_kpath_LNO are the same at other lines."""
# Of each loop: shared, private, first and last value of i1.
LOOPS = [('n,S,M1', 'i1,j1', 'n'), ('n,S', 'Ctmp1,Ctmp2,i1,j1', 'n'), ('n,H,S,C', 'i1,j1,l', 'n'),
         ('n,H,S,C', 'i1,j1,l', 'n'), ('n,C,H', 'i1,j1', 'n'),
         ('n,S,M1', 'i1,j1', 'n'), ('n,S', 'Ctmp1,Ctmp2,i1,j1', 'n'), ('n,H,S,C', 'i1,j1,l', '2*n'),
         ('n,H,S,C', 'i1,j1,l', 'n'), ('n,H,C', 'i1,j1', '2*n')]
# Line of the pragma: scope.
REGIONS = {308: 19225, 370: 18751, 384: 16887, 433: 16888, 480: 16889,
           936: 14149, 1007: 12562, 1020: 12563, 1049: 12564, 1077: 12565}


def restore(unit):
    return dict(restore_bands(unit, REGIONS, memory=1, eigen=3), lno_noncol_entry=None)


def restore_bands(unit, regions, memory, eigen):
    """Restore the loops of both functions. memory and eigen are the uses of NULL in PrintMemory and of
    Threshold_OLP_Eigen."""
    unit.expect(regions)
    for index, ((line, scope), (shared, private, last)) in enumerate(zip(regions.items(), LOOPS, strict=True)):
        region = unit.region(line, 'Band_DFT_kpath_Col' if index < 5 else 'Band_DFT_kpath_NonCol', scope,
                             private=private, shared=shared)
        assert unit.loop(scope) == ('i1', '1', '<=', last, '1'), (line, unit.loop(scope))
        region.text = unit.divided(region.text, line)
        region.join(iteration='i1=1..' + last + ' inclusive',
                    schedule='Original default static; GOMP_loop_static_start/next with chunk 0',
                    join='GOMP_loop_end implicit barrier and synchronous GOMP_parallel return')
    unit.arrays(dict(YOUSO10=({'file_Band': 2}, 5), fp_bsize=({'buf': 2}, 5)))
    unit.handles(MPI_INT=2, MPI_DOUBLE=2)
    unit.null(dict(PrintMemory=memory), dict(fp_Band=2))
    unit.common(Host_ID=6, Threshold_OLP_Eigen=eigen)
    assert '#define' not in unit.original and 'measure_time' not in unit.original
    return dict(diagnostics=unit.calls('printf', 'fprintf', 'fflush', 'dtime'),
                private_initialization='Existing C2Rust placeholders; each used private value is assigned before use.',
                xt3=dict(unit.buffered_output(2, 'fp_Band', 'buf'),
                         condition='Original #ifdef xt3 inside the two fopen-failure branches; outside the generated '
                                   'Linux profile.'))
