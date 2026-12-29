"""The three regions of Set_dOrbitals_Grid, which divide the grid points of an atom or of a pair of atoms."""
import re

from openmp_regions import CLOCK
from source_text import matches

POINTS, PAIR = 'OMPID,Nthrds,Nprocs,Nc,GNc,GRc,Cxyz,x,y,z,i,j', 'OMPID,Nthrds,Nprocs,Nog,Nc,GNc,GRc,x,y,z,j'
# Line of the pragma: function, scope, scope of its loop, loop variable, number of points, private.
REGIONS = {62: ('Set_dOrbitals_Grid', 10234, 10264, 'Nc', 'GridN_Atom[Gc_AN]', POINTS),
           141: ('Set_dOrbitals_Grid', 9708, 9716, 'Nog', 'NumOLG[Mc_AN][h_AN]', PAIR),
           244: ('Set_dOrbitals_Grid_xyz', 10718, 10748, 'Nc', 'GridN_Atom[Gc_AN]', POINTS)}


def restore(unit):
    unit.expect(REGIONS)
    for line, (function, scope, loop, index, extent, private) in REGIONS.items():
        region = unit.region(line, function, scope, private=private)
        assert region.inside == ['dChi', 'Cxyz0'] + ['i', 'j'] * (index == 'Nc'), (line, region.inside)
        region.holds(f"'port_c_scope_{loop}: {{", index + ' += 1;', 'free(dChi as *mut ::core::ffi::c_void);')
        region.holds('dtime(', 'time_per_atom', count=0)
        region.join('Original private bindings precede the compound and its local shadows.', original_loop_scope=loop,
                    implicit_shared_arguments=['xyz'] * function.endswith('_xyz'),
                    iteration=f'{index} = OMPID*{extent}/Nthrds; {index} < (OMPID+1)*{extent}/Nthrds; {index}++',
                    scratch='Original dChi pointer plus four List_YOUSO[7] rows; allocated and freed by the same worker.',
                    join='Synchronous GOMP_parallel return before caller clock/neighbor/atom continuation.')
    assert not re.search(r'\b(?:measure_time|NULL|MPI_DOUBLE|MPI_SUM)\b|^\s*#define\b', unit.original, re.M)
    assert unit.calls('dtime') == {'dtime': 8}
    matches(CLOCK, unit.text, 2)
    return dict(constants='No source macro definitions or active NULL/MPI datatype constants; original literal dimensions 4 and List_YOUSO[7] remain unchanged.',
                diagnostics='All eight dtime calls and both serial time_per_atom additions remain in their original positions.',
                functions=unit.functions('Set_dOrbitals_Grid', 'Set_dOrbitals_Grid_xyz'),
                private_initialization='Existing C2Rust placeholders; every used private value is assigned before use.',
                direct_callee_changes=[])
