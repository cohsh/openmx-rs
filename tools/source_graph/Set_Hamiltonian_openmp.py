"""The region of Calc_MatrixElements_dVH_Vxc_VNA_by_AI in Set_Hamiltonian, which divides one loop, and the timing."""


def restore(unit):
    ai, to = 'Calc_MatrixElements_dVH_Vxc_VNA_by_AI', 'Calc_MatrixElements_dVH_Vxc_VNA_by_TO'
    unit.expect([620], {620: 'parallel', 665: 'for schedule(static,1)'})  # the pragma at line 279 is a comment
    divided = unit.construct(665)
    assert divided == 13032
    unit.text = unit.divided(unit.text, 665)
    region = unit.region(620, ai, 12975)
    region.join(worksharing_scope=divided, private='Original declarations inside the compound, including AI_tmpH[4]',
                schedule=unit.directives[665].clauses['schedule'],
                implicit_barrier='GOMP_loop_end before worker scratch free; parallel join')
    barrier = r'MPI_Barrier\(CGlobals::mpi_comm_level1\);\s*(?=dtime\(&raw mut TEtime\))'
    unit.restore_timing([
        ('Set_Hamiltonian', 70, 'before', r'if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int'),
        ('Set_Hamiltonian', 177, 'before', r'if Cnt_kind == 1 as ::core::ffi::c_int'),
        ('Set_Hamiltonian', 196, 'after', r'Set_Vpot\([\s\S]*?\n\s*\);'),
        ('Set_Hamiltonian', 213, 'before', barrier, 0, 1, ''), ('Set_Hamiltonian', 215, 'after', barrier, 0, 1, ''),
        (to, 246, 'before', r'MPI_Comm_size\('),
        (to, 562, 'after', r'free\(OneD2Mc_AN as \*mut ::core::ffi::c_void\);'),
        (ai, 580, 'before', r'MPI_Comm_size\('), (ai, (611, 618), 'after', r'OneD_Nloop = Nloop;'),
        (ai, 1145, 'after', r'free\(OneD2h_AN as \*mut ::core::ffi::c_void\);')], retained=[191])
    unit.common(Host_ID=2)
    unit.kept({'measure_time': 0, 'flag_Calc_MatrixElements_dVH_Vxc_VNA': 0}, measure_time=12,
              flag_Calc_MatrixElements_dVH_Vxc_VNA=2)
    return {}
