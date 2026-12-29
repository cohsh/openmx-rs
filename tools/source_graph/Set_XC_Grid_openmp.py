"""The four regions of Set_XC_Grid. Two of them compute the gradients by finite differences, which is switched off."""
from openmp_regions import FLUSH, at_end
from source_text import replaced

# Line of the pragma: scope, line of the flush and what it lists.
REGIONS = {163: (17434, 280, 'dDen_Grid'), 438: (10309, 745, 'dEXC_dGD'), 759: (13116, 869, 'Vxc0,Vxc1,Vxc2,Vxc3'),
           1036: (10513, 1083, 'Vxc0,Vxc1,Vxc2,Vxc3')}


def restore(unit):
    unit.expect(REGIONS, {flush: f'flush({names})' for _, flush, names in REGIONS.values()})
    for line, (scope, flush, names) in REGIONS.items():
        potential = line == 438  # its workers give the shared Ex and Ec to XC_CA_LSDA, and flush only for a GGA
        region = unit.region(line, 'Set_XC_Grid', scope, writes=['Ex', 'Ec'] * potential)
        if potential:
            region.serialize(r'XC_CA_LSDA\([\s\S]*?\n\s*\);')
            region.text = at_end(region.text, 'if XC_switch == 4 {', FLUSH, '}')
        else:
            region.finish(flush)
        region.join(flush=names)
    unit.cells('Set_XC_Grid', ('Ex', 'Ec'), ': [::core::ffi::c_double; 2] = [0.; 2];',
               ' = ::core::cell::UnsafeCell::new([0.0f64; 2]);')
    for name in ('Ex', 'Ec'):
        unit.text = replaced(unit.text, f'&raw mut *{name}.get() as *mut ::core::ffi::c_double',
                             f'{name}.get().cast::<::core::ffi::c_double>()')
    unit.null({}, {'dDen_Grid': 1, 'dEXC_dGD': 1})
    return dict(dormant_original_regions=[17434, 13116],
                shared_adaptation='Original Ex/Ec bindings; only XC_CA_LSDA call serialized')
