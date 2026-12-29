"""The two regions of DIIS_Mixing_Rhok_Normal, whose workers have contiguous intervals of the k points."""


def restore(unit):
    scopes = {454: 18171, 530: 17503}
    unit.expect(scopes)
    for line, scope in scopes.items():
        region = unit.region(line, scope=scope, private='')
        assert region.inside == ['OMPID', 'Nthrds', 'k'], (line, region.inside)
        region.holds('k = CGlobals::My_NumGridB_CB * OMPID / Nthrds;', 'k += 1;', count=3)
        region.holds('MPI_', 'dtime(', count=0)
        region.join(private=region.inside,
                    iteration='k = My_NumGridB_CB*OMPID/Nthrds; k < My_NumGridB_CB*(OMPID+1)/Nthrds; k++',
                    join='Synchronous GOMP_parallel return before the next pSCF_iter.',
                    arithmetic='The original compound, local declarations and all three spin branches are unchanged.')
    unit.handles(MPI_DOUBLE=2, MPI_SUM=2)
    unit.null(dict(PrintMemory=6, Get_Value_inReal2D=1), {'strstr(': 8})
    unit.unused_min()
    unit.kept({'maxima_step': '10000000.0', 'measure_time': 0}, maxima_step=6, measure_time=22)
    return dict(functions=unit.functions('DIIS_Mixing_Rhok', 'DIIS_Mixing_Rhok_Normal', 'DIIS_Mixing_Rhok_NEGF',
                                         'Inverse', 'Inverse2', 'Complex_Inverse'),
                preserved_timing=unit.preserved_timing([213, 249, 274, 287, 312, 323, 341, 381, 438, 596, 800, 950, 1013,
                                                        1038, 1051, 1076, 1086, 1104, 1180, 1235, 1325, 1502]),
                direct_callee_changes=[],
                serial_paths='NEGF and all three inverse routines retain their original complete bodies.')
