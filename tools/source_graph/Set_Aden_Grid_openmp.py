"""The region of Set_Aden_Grid, whose workers take the grid points of an atom in turn."""
from openmp_regions import CLOCK
from source_text import matches


def restore(unit):
    unit.expect([162])
    region = unit.region(162, 'Set_Aden_Grid', 13820, private='OMPID,Nthrds,Nc,GNc,GRc,Cxyz,dx,dy,dz,r,x')
    region.holds('Nc = OMPID;', 'Nc += Nthrds;')
    region.holds('dtime(', 'time_per_atom', count=0)
    region.join('Original private bindings; the original compound and stride remain intact.',
                iteration='Nc = OMPID; Nc < GridN_Atom[Gc_AN]; Nc += Nthrds', join='synchronous libgomp GOMP_parallel return')
    unit.handles(MPI_DOUBLE=8, gap='\n')
    unit.null(dict(PrintMemory=10), {})
    matches(CLOCK, unit.text)
    return dict(preserved_serial_clock_line=198,
                diagnostics='All ten original PrintMemory calls and their firsttime/PCC conditions remain unchanged.')
