"""The six regions of Set_ProExpn_VNA, one of them a loop that asks for a team only for a large basis, and the timing."""
from openmp_regions import CLOCK, in_place
from source_text import substituted

FLUSHES = {216: 'Bessel_Pro00,Bessel_Pro01', 894: 'DS_VNA', 1328: 'HVNA', 2064: 'HVNA2', 2786: 'HVNA3'}
# Line of the pragma: function, scope, and line of the flush. The atoms of the clocks belong to more than one worker.
REGIONS = {196: ('Set_ProExpn', 33909, 216), 251: ('Set_ProExpn', 24975, 894), 1216: ('Set_ProExpn', 24986, 1328),
           1454: ('Set_VNA2', 18505, 2064), 2174: ('Set_VNA3', 11495, 2786)}
CLOCKS = (251, 1454, 2174)
LOOP = 'parallel for private(m, n, sum, L ,L1, GL, Mul1, ene, L2 ,tmp0, L3) default(shared) if(Spe_Total_NO[Cwan] > 8)'
TIMES = ['time1', 'time2', 'time3']


def restore(unit):
    unit.expect([*REGIONS, 1102], {1102: LOOP, **{line: f'flush({names})' for line, names in FLUSHES.items()}})
    retained = [536, 560, 628, 787]
    unit.restore_timing([
        ('Set_ProExpn_VNA', 56, 'after', r'time3 = Set_VNA3\(CGlobals::HVNA3\);'),
        ('Set_ProExpn', 158, 'before', r"L = 0 as ::core::ffi::c_int;\s*(?='port_c_scope_24963:)"),
        ('Set_ProExpn', 505, 'before', 30625), ('Set_ProExpn', 639, 'after', 28758),
        ('Set_ProExpn', 908, 'after', r'MPI_Barrier\(CGlobals::mpi_comm_level1\);'),
        ('Set_ProExpn', (1203, 1214), 'before', 24986), ('Set_ProExpn', (1332, 1337), 'after', 24986)], retained=retained)
    # The committed Rust has an empty line behind this loop, and one before that.
    unit.text = in_place(unit.text, 30625, lambda block: block + '\n')
    unit.text = in_place(unit.text, 28758, lambda block: '\n' + block)
    for line, (function, scope, flush) in REGIONS.items():
        region = unit.region(line, function, scope, private='i,Normk,tmp10' if line == 196 else '',
                             writes=TIMES * (line == 251))
        if line in CLOCKS:
            region.serialize(CLOCK)
        region.finish(flush)
        region.join(private=region.private or 'Original declarations inside the compound',
                    flush=FLUSHES[flush], clock_critical=line in CLOCKS)
    region = unit.region(1102, 'Set_ProExpn', 26386)
    region.text = unit.divided(region.text, 1102, grouped=True)
    region.join(condition='*CGlobals::Spe_Total_NO.offset(Cwan as isize) > 8', original_body=26390,
                default='shared', iteration='GCC/libgomp default static, chunk size 0',
                implicit_barrier='GOMP_loop_end and GOMP_parallel return')
    # Only worker 0 writes these shared clocks; the caller reads them behind the join.
    unit.cells('Set_ProExpn', TIMES, ': ::core::ffi::c_double = 0.;', ' = ::core::cell::UnsafeCell::new(0.0f64);')
    unit.text = substituted(r'\((\*time[123]\.get\(\))\)(?= \+?= )', r'\1', unit.text, 6)
    unit.handles(MPI_INT=2, extra=unit.vna_type(2))
    unit.null({'PrintMemory': 14}, {})
    unit.extent('SphB', 300, 'GL_Mesh')
    unit.extent('SphBp', 300, 'GL_Mesh')
    unit.extent('tsb', 40, '(asize_lmax + 10)')
    sized = unit.header_arrays('GL_Mesh')['GL_Mesh']
    unit.measure_time()
    return dict(retained_timing_lines=retained,
                restored_timing_lines=[row['original_line'] for row in unit.timing if row['original_line'] not in retained],
                restored_array_macros=dict(GL_Mesh=['SphB', 'SphBp', *sized], asize_lmax=['tsb']),
                diagnostic_shared='time1/time2/time3 retain single-writer OMPID==0 via same-name UnsafeCell',
                clock_critical_lines=[793, 1970, 2692], unchanged_clock_lines=[1155, 1317])
