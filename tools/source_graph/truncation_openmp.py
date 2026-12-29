"""The six regions of truncation: the trial and the real count of the overlapping atoms, the regions of memory, and three
in UCell_Box, whose second one hands the neighbors out in rounds. The build has no timing."""
from openmp_regions import BARRIER, FLUSH
from source_text import replaced, substituted

# Line of the pragma: function and scope.
REGIONS = {3468: ('Trn_System', 66095), 3764: ('Estimate_Trn_System', 68127), 4012: ('Set_RMI', 61417),
           4599: ('UCell_Box', 47388), 5136: ('UCell_Box', 42738), 5404: ('UCell_Box', 32953)}
BOTH = BARRIER + '\n' + FLUSH + '\n'


def around(call, begin, end, index=0, count=1):
    """The timing before and after a call of truncation, the one of this index among so many."""
    pattern = r'^[ \t]*' + call + r'\([^;]*\);'
    return [('truncation', begin, 'before', pattern, index, count), ('truncation', end, 'after', pattern, index, count)]


FIRST_STEP = r'if MD_iter == 1 as ::core::ffi::c_int \{'
CHECK = FIRST_STEP + r'\s*Check_System\(\);\s*\}'
BOX = r'UCell_Box\(MD_iter, {} as ::core::ffi::c_int, CGlobals::CpyCell\);'
MPI_BARRIER = r'MPI_Barrier\(CGlobals::mpi_comm_level1\);'
TIMING = [
    ('truncation', 111, 'before', FIRST_STEP, 0, 3), ('truncation', 150, 'before', FIRST_STEP, 1, 3),
    ('truncation', (125, 134), 'before', r'if 2 as ::core::ffi::c_int <= MD_iter \{'),
    *around('CGlobals::TCpyCell = Set_Periodic', 204, 208, 0, 3), *around('Estimate_Trn_System', 218, 222, 0, 3),
    *around('Allocate_Arrays', 231, 235, 0, 3), *around('CGlobals::TCpyCell = Set_Periodic', 315, 319, 1, 3),
    *around('Estimate_Trn_System', 324, 328, 1, 3), *around('Allocate_Arrays', 333, 337, 1, 3),
    ('truncation', 247, 'before', r'if CGlobals::Wannier90_fileout == 7 as ::core::ffi::c_int'),
    ('truncation', 288, 'after', r'^[ \t]*Trn_System\([^;]*\);', 0, 3), *around('Trn_System', 342, 346, 1, 3),
    *around('Free_truncation', 302, 306), *around('Set_Inf_SndRcv', 351, 355, 0, 2), *around('Set_RMI', 360, 364, 0, 2),
    ('truncation', 401, 'before', r'^[ ]{4}\*CGlobals::FNAN.offset\(0 as ::core::ffi::c_int as isize\) = '
                                  r'0 as ::core::ffi::c_int;'),
    ('truncation', (419, 428), 'before', CHECK), ('truncation', 432, 'after', CHECK),
    ('truncation', 453, 'before', r'^[ \t]*' + BOX.format(1)), ('truncation', 456, 'after', r'^[ \t]*' + BOX.format(1)),
    ('truncation', 461, 'before', r'^[ \t]*My_Max_GridN_Atom = CGlobals::Max_GridN_Atom;', 0, 2),
    ('truncation', 480, 'before', r'^[ \t]*CGlobals::Max_NumOLG = 0 as ::core::ffi::c_int;'),
    ('truncation', 493, 'before', r'^[ \t]*' + BOX.format(2)), ('truncation', 496, 'after', r'^[ \t]*' + BOX.format(2)),
    ('truncation', 520, 'before', r'^[ \t]*' + BOX.format(0), 0, 2),
    ('truncation', 523, 'after', r'^[ \t]*' + BOX.format(0), 0, 2),
    ('truncation', 580, 'before', r'^[ \t]*size_H0 = 0 as ::core::ffi::c_int;'),
    ('truncation', (3418, 3423), 'before', r'^[ \t]*firsttime = 0 as ::core::ffi::c_int;'),
    ('UCell_Box', 4264, 'before', r'if estimate_switch <= 1 as ::core::ffi::c_int \{', 0, 2),
    ('UCell_Box', (4464, 4473), 'before', r'^[ \t]*xc = 0.0f64;'),
    ('UCell_Box', 4732, 'before', r'^[ \t]*Tmp_GridListAtom = malloc\('),
    ('UCell_Box', 4759, 'after', r'CGlobals::alloc_first\[2 as ::core::ffi::c_int as usize\] = 0 as ::core::ffi::c_int;'),
    ('UCell_Box', (4942, 4953), 'before', 32656), ('UCell_Box', (4996, 5008), 'before', MPI_BARRIER, 0, 4),
    ('UCell_Box', (5084, 5089), 'after', MPI_BARRIER, 1, 4), ('UCell_Box', (5342, 5352), 'after', MPI_BARRIER, 2, 4),
    ('UCell_Box', 5435, 'before', r'^[ \t]*firsttime = 0 as ::core::ffi::c_int;'),
    ('UCell_Box', 5447, 'before', MPI_BARRIER, 3, 4), ('UCell_Box', (5477, 5482), 'end', None)]


def restore(unit):
    unit.expect(REGIONS, {5157: 'barrier', 5259: 'barrier', 5260: 'flush(NumOLG)', 5281: 'barrier',
                          5282: 'flush(GListTAtoms1,GListTAtoms2)', 5297: 'barrier', 5298: 'flush(h_AN0)'})
    unit.restore_timing(TIMING)
    for line, (function, scope) in REGIONS.items():
        rounds = line == 5136
        region = unit.region(line, function, scope, writes=['h_AN0', 'size_GListTAtoms1'] * rounds)
        if rounds:
            # Worker 0 writes h_AN0 behind a barrier, and the next barrier publishes it before the condition reads it.
            region.text = replaced(region.text, 'h_AN = h_AN0 + OMPID;', BARRIER + '\nh_AN = h_AN0 + OMPID;')
            for test, inner in (('estimate_switch', 42823), ('h_AN', 42827)):
                region.text = substituted(rf"(?=if {test}\b[^{{}}]*\{{\s*'port_c_scope_{inner}:)", BOTH, region.text)
            region.text = substituted(r'(if OMPID == 0 as ::core::ffi::c_int\s*\{\s*h_AN0 \+= Nthrds;\s*\})',
                                      r'\1' + '\n' + BOTH, region.text)
        region.join()
    # The caller reads size_GListTAtoms1, which only worker 0 writes, behind the join.
    unit.cells('UCell_Box', ('h_AN0', 'size_GListTAtoms1'), ': ::core::ffi::c_int = 0;',
               ': ::core::cell::UnsafeCell<::core::ffi::c_int> = ::core::cell::UnsafeCell::new(0);')
    unit.handles(MPI_INT=89, MPI_DOUBLE=5, MPI_MAX=9, MPI_SUM=4,
                 extra=['pub const YOUSO10: ::core::ffi::c_int = 500;'], gap='\n')
    unit.arrays(dict(YOUSO10=({'file_TRN': 1, 'file_UCell': 1}, 6), fp_bsize=({'buf': 2}, 8)))
    unit.header_arrays('YOUSO10')
    unit.null({'PrintMemory': 100}, {'fp_TRN': 1, 'fp': 2}, compared='{}.cast::<::core::ffi::c_void>() {} NULL')
    unit.measure_time()
    return dict(shared_cells=['h_AN0', 'size_GListTAtoms1'],
                private_my_abnormal_bond='Original private writes; outer value remains unchanged')
