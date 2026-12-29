"""The two regions of DIIS_Mixing_VKSk in Mixing_V, whose workers have contiguous intervals of the k points."""
# Line of the pragma: scope, shared.
REGIONS = {414: (12545, 'spinmax,My_NumGridB_CB,Re_OptVKSk,Im_OptVKSk,tmp0,p0,Residual_ReVKSk,Residual_ImVKSk'),
           490: (11877, 'tmp0,pSCF_iter,spinmax,My_NumGridB_CB,ReVKSk,ImVKSk')}


def restore(unit):
    unit.expect(REGIONS)
    for line, (scope, shared) in REGIONS.items():
        region = unit.region(line, scope=scope, shared=shared, private='')
        assert region.inside == ['OMPID', 'Nthrds', 'k'], (line, region.inside)
        region.holds(*('let mut ' + name + ': ::core::ffi::c_int = 0;' for name in region.inside))
        region.holds('k = CGlobals::My_NumGridB_CB * OMPID / Nthrds;', 'k += 1;', count=3)
        region.holds('MPI_', 'dtime(', count=0)
        region.text = '// Original compound-local workers own disjoint contiguous k intervals.\n' + region.text
        region.join(compound_private=region.inside,
                    iteration='k = My_NumGridB_CB*OMPID/Nthrds; k < My_NumGridB_CB*(OMPID+1)/Nthrds; k++',
                    outer_history_loop='pSCF_iter remains sequential', spinmax_branches=[1, 2, 3],
                    join='synchronous libgomp parallel return before the next pSCF_iter')
    unit.handles(MPI_DOUBLE=2, MPI_SUM=2)
    unit.null(dict(PrintMemory=4), {'strstr(': 4})
    unit.unused_min()
    unit.kept({'maxima_step': '300000.0', 'measure_time': 0}, maxima_step=6, measure_time=11)
    assert unit.text.count('time1=%12.6f time2=%12.6f time3=%12.6f time4=%12.6f time5=%12.6f') == 1
    return dict(functions=unit.functions('Mixing_V', 'DIIS_Mixing_VKSk', 'Kerker_Mixing_VKSk', 'Inverse',
                                         'Complex_Inverse'),
                preserved_timing=unit.preserved_timing([179, 214, 237, 250, 273, 283, 301, 341, 398, 556, 738]),
                direct_callee_changes=[], reductions=[], race_adaptations=[],
                diagnostics='All firsttime PrintMemory calls, four nonfinite string checks, and eleven original '
                            'measure_time conditions remain in place.',
                preserved_continuation='Original BLAS/LAPACK, MPI_Allreduce, norm/weight updates, history shifts, '
                                       'real-space transforms and frees.')
