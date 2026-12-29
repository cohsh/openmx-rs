"""The two regions of Set_Orbitals_Grid, which divide the grid points of an atom or of a pair of atoms."""
from source_text import matches
from unit_connection import common_macros, verify_constants

# Line of the pragma: private. The compound declares an i of its own, which shadows the private one.
REGIONS = {62: 'OMPID,Nthrds,Nprocs,Nc,GNc,GRc,Cxyz,x,y,z,dx,dy,dz,i,j',
           454: 'OMPID,Nthrds,Nprocs,Nog,Nc,GNc,GRc,x,y,z,j'}


def restore(unit):
    unit.expect(REGIONS)
    for line, private in REGIONS.items():
        region = unit.region(line, 'Set_Orbitals_Grid', private=private)
        assert region.inside[0] == 'Chi0', (line, region.inside)
        region.holds('free(AF as *mut ::core::ffi::c_void);')
        region.join('Original OpenMP private environment; join precedes the caller continuation.',
                    join='synchronous libgomp GOMP_parallel return')
    unit.define('pub const Supported_MaxL: ::core::ffi::c_int = 4;', gap='\n')
    matches(r'let mut (?:SH|dSHt|dSHp):\s*\[\[::core::ffi::c_double; 2\]; 9\]\s*=\s*\[\[0\.; 2\]; 9\];', unit.text, 6)
    for name in ('SH', 'dSHt', 'dSHp'):
        unit.extent(name, 9, '(Supported_MaxL * 2 + 1)', 2)
    verify_constants(unit.text, common_macros(unit.header, 'Supported_MaxL'), dict(Supported_MaxL=12))
    return dict(array_macro_uses=6,
                private_initialization='Existing C2Rust placeholders; every used private value is assigned before use.')
