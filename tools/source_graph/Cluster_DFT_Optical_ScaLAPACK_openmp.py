"""The four regions and the timing of Cluster_DFT_Optical_ScaLAPACK."""
from Band_DFT_NonCol_Optical_openmp import restore_optical

COLLINEAR, NON_COLLINEAR = 'Cluster_collinear_Optical', 'Cluster_non_collinear_Optical'
# Line of the pragma: function, scope, and the serial loop around it whose variable the workers read (name, scope).
REGIONS = {
    1215: (NON_COLLINEAR, 15793, ('i1', 15703)), 1280: (NON_COLLINEAR, 15314, ('j1', 12589)),
    1319: (NON_COLLINEAR, 14837, ('j1', 12590)), 1525: (NON_COLLINEAR, 13676, ('j1', 12607))}
FIRST_TIME = r'firsttime = 0 as ::core::ffi::c_int;'
# Lines of the folded branches: function, lines, and the place (Unit.restore_timing).
TIMING = [
    (COLLINEAR, 294, 'after', FIRST_TIME), (COLLINEAR, 375, 'begin', 20353), (COLLINEAR, 416, 'end', 20353),
    (COLLINEAR, 539, 'before', 17000),
    (COLLINEAR, (561, 568), 'after', r'pdgemm_\(\s*b"T\\0"[^;]*?b"N\\0"[^;]*?\);'),
    (COLLINEAR, (581, 591), 'before', 17017), (COLLINEAR, 652, 'after', 17020), (COLLINEAR, 663, 'before', 17024),
    (COLLINEAR, 732, 'before', r'let mut range_Ha:'), (COLLINEAR, 910, 'end', 17229),
    (COLLINEAR, 917, 'before', r'Calc_optical_col_2\('), (NON_COLLINEAR, 1109, 'after', FIRST_TIME),
    (NON_COLLINEAR, 1178, 'begin', 15695), (NON_COLLINEAR, 1242, 'end', 15695),
    (NON_COLLINEAR, 1256, 'before', r'Hamiltonian_Cluster_NC\('),
    (NON_COLLINEAR, (1460, 1468), 'before', r'bcast_flag = 0 as ::core::ffi::c_int;'),
    (NON_COLLINEAR, (1491, 1501), 'after', 12602),
    (NON_COLLINEAR, 1570, 'after', r'BroadCast_ComplexMatrix\(\s*CGlobals::mpi_comm_level1,\s*C,[^;]*?\);'),
    (NON_COLLINEAR, 1581, 'begin', 12890), (NON_COLLINEAR, 1610, 'before', r'let mut range_Ha:'),
    (NON_COLLINEAR, 1693, 'end', 12890), (NON_COLLINEAR, 1700, 'before', r'Calc_optical_noncol_2\(')]


def restore(unit):
    return restore_optical(unit, REGIONS, TIMING, [unit.name, COLLINEAR, NON_COLLINEAR])
