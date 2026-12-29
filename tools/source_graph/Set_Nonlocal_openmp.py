"""The two regions of Set_Nonlocal, which divide the pairs of neighbors, and the timing."""
from openmp_regions import CLOCK
from source_text import matches, substituted

FREE = r'^[ ]{{4}}free\({} as \*mut ::core::ffi::c_void\);'


def restore(unit):
    unit.expect([146, 1111], {778: 'flush(DS_NL)', 1235: 'barrier', 1236: 'flush(HNL,iHNL,iHNL0)'})
    unit.restore_timing([(None, 144, 'before', 11188, 0, 1, ''), (None, 782, 'after', 11188, 0, 1, ''),
                         (None, 797, 'before', r'^[ ]{4}NLH = malloc\('), (None, 1095, 'after', FREE.format('NLH')),
                         (None, 1107, 'before', 11205, 0, 1, ''),
                         (None, (1247, 1252), 'after', FREE.format('OneD2h_AN'))])
    for line, scope, last in ((146, 11188, [778]), (1111, 11205, [1235, 1236])):
        region = unit.region(line, 'Nonlocal0', scope)
        region.holds(*(f'let mut {name}:' for name in ('OMPID', 'Nthrds', 'Nloop', 'Mc_AN', 'Gc_AN')))
        # Different neighbor pairs of one atom may belong to different workers.
        region.serialize(CLOCK)
        region.finish(*last)
        region.join(private='All original local declarations remain inside their compound.',
                    iteration='Nloop = OMPID*OneD_Nloop/Nthrds; Nloop < (OMPID+1)*OneD_Nloop/Nthrds; Nloop++',
                    clock_adaptation='Original time_per_atom addition inside unnamed GOMP critical',
                    explicit_barrier=len(last) == 2, flush=unit.directives[last[-1]].clauses['flush'])
    unit.text = substituted('(?=' + FREE.format('OneD2Mc_AN') + ')', '\n', unit.text)  # an empty line behind the join
    unit.handles(MPI_INT=2, MPI_DOUBLE=2)
    unit.null({'PrintMemory': 6}, {})
    unit.measure_time()
    matches(CLOCK, unit.text, 3)
    return dict(preserved_serial_clock_line=1040)
