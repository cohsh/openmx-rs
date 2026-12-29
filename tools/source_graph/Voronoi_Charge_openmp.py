"""The region of Voronoi_Charge, whose workers share the angles S_coordinate of a grid point."""
from source_text import matches, replaced
from Set_CoreHoleMatrix_openmp import adaptation, restore_names


def restore(unit):
    unit.expect([69])
    region = unit.region(69, 'Voronoi_Charge', 10349, writes=['S_coordinate'])
    assert 'S_coordinate' in region.shared
    # The call that writes the angles, and the four stores behind it, the last two of which read them.
    angles = r'xyz2spherical\([^;]*;(?:\s*\*\(\*VC\.offset\([^;]*;){3}[^;]*S_coordinate\[2 as ::core::ffi::c_int as usize\]\s*;'
    assert matches(angles, region.body)[0][0].count('*(*VC.offset(') == 4
    region.serialize(angles)
    region.share('S_coordinate')
    region.text = replaced(region.text, '&raw mut *S_coordinate as *mut ::core::ffi::c_double',
                           'S_coordinate.cast::<::core::ffi::c_double>()')
    region.join(private_inside_original_scope=[], iteration=region.stride(), shared_raw_view='S_coordinate',
                adaptations=[adaptation(
                    unit, [160, 162, 163, 164, 165],
                    'Keep shared S_coordinate storage/name and original call/store order; serialize xyz2spherical through '
                    'the four following VC stores.')])
    return restore_names(unit, dict(YOUSO10=({'file_VC': 1}, 3), fp_bsize=({'buf': 1}, 3)), {'fp_VC': 1},
                         'openmx.c:722 Voronoi_Charge_flag.', buffers=(1, 'fp_VC', 'buf'))
