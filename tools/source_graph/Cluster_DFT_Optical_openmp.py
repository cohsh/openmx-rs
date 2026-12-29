"""The eight regions and the timing of Cluster_DFT_Optical, which the program of the original never calls."""
from Band_DFT_NonCol_Optical_openmp import restore_optical

COLLINEAR, NON_COLLINEAR = 'Cluster_collinear_Optical', 'Cluster_non_collinear_Optical'
# Line of the pragma: function, scope, and the serial loop around it whose variable the workers read (name, scope).
REGIONS = {
    376: (COLLINEAR, 20654, ('i1', 20565)), 448: (COLLINEAR, 20148, ('i1', 16897)),
    496: (COLLINEAR, 19753, ('i1', 16900)), 666: (COLLINEAR, 18628, ('i1', 16917)),
    1263: (NON_COLLINEAR, 15749, ('i1', 15659)), 1328: (NON_COLLINEAR, 15270, ('j1', 12555)),
    1367: (NON_COLLINEAR, 14793, ('j1', 12556)), 1573: (NON_COLLINEAR, 13599, ('j1', 12574))}
FIRST_TIME = r'firsttime = 0 as ::core::ffi::c_int;'
BROADCAST = r'bcast_flag = 0 as ::core::ffi::c_int;'
# Lines of the folded branches: function, lines, and the place (Unit.restore_timing).
TIMING = [
    (COLLINEAR, 264, 'after', FIRST_TIME), (COLLINEAR, 340, 'begin', 20558), (COLLINEAR, 403, 'end', 20558),
    (COLLINEAR, 432, 'before', 16896), (COLLINEAR, (616, 623), 'before', BROADCAST),
    (COLLINEAR, (639, 649), 'after', 16913),
    (COLLINEAR, 724, 'after', r'BroadCast_ReMatrix\(\s*\*MPI_CommWD1\.offset\(myworld1 as isize\),\s*'
                              r'\*C\.offset\(spin as isize\)[^;]*?\);'),
    (COLLINEAR, 734, 'before', r'nstep = '), (COLLINEAR, 848, 'before', r'let mut range_Ha:'),
    (COLLINEAR, 942, 'end', 17238), (COLLINEAR, 949, 'before', r'Calc_optical_col_2\('),
    (NON_COLLINEAR, 1157, 'after', FIRST_TIME), (NON_COLLINEAR, 1226, 'begin', 15651),
    (NON_COLLINEAR, 1290, 'end', 15651), (NON_COLLINEAR, 1304, 'before', r'Hamiltonian_Cluster_NC\('),
    (NON_COLLINEAR, (1508, 1516), 'before', BROADCAST), (NON_COLLINEAR, (1539, 1549), 'after', 12569),
    (NON_COLLINEAR, 1618, 'after', r'BroadCast_ComplexMatrix\(\s*CGlobals::mpi_comm_level1,\s*C,[^;]*?\);'),
    (NON_COLLINEAR, 1629, 'begin', 12857), (NON_COLLINEAR, 1658, 'before', r'let mut range_Ha:'),
    (NON_COLLINEAR, 1733, 'end', 12857), (NON_COLLINEAR, 1740, 'before', r'Calc_optical_noncol_2\(')]


def restore(unit):
    return restore_optical(unit, REGIONS, TIMING, [unit.name, COLLINEAR, NON_COLLINEAR], repeated=666,
                           reached='Separate legacy API; DFT CDDF dispatch uses Cluster_DFT_Optical_ScaLAPACK.')
