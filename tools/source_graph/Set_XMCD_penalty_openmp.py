"""The region of Set_XMCD_penalty, whose workers share the four diagnostic sums Partial_XMCD_Penalty."""
import re

from Set_CoreHoleMatrix_openmp import adaptation, region_of_pairs, restore_names

LIMITATIONS = [
    'Original C283 reduces uninitialized Partial_XMCD_Penalty[3], and C285 prints Total_XMCD_Penalty[3]. Retain original '
    '0/2/3 indices and the existing Rust placeholder; the placeholder is not a value defined by original C.',
    'Each worker still initializes Partial[0..2] before its own loop. Even with separate critical groups, a later '
    'initialization can overwrite another worker contribution and the addition order can vary. These diagnostics are not '
    'the physical H_XMCD matrix comparison.']


def restore(unit):
    shared = 'Partial_XMCD_Penalty'
    region, facts = region_of_pairs(unit, 133, 11461, 275, 143, writes=[shared])
    assert shared not in region.shared
    adaptations = []
    for assignment, lines in (('=', [149, 150, 151]), (r'\+=', [224, 225, 226])):
        region.serialize(r'\s*'.join(rf'{shared}\s*\[{index} as ::core::ffi::c_int as usize\]\s*{assignment}[^;]*;'
                                     for index in range(3)))
        adaptations.append(adaptation(
            unit, lines, 'Implicit-shared array: preserve this three-statement group at its original position for every '
                         'worker, adding only unnamed critical synchronization.'))
    assert len(re.findall(shared, region.body)) == 6
    region.share(shared)
    region.join(**facts, shared_raw_view=shared, adaptations=adaptations)
    assert re.findall(r'MPI_Allreduce\(&Partial_XMCD_Penalty\[(\d)\]', unit.original) == ['0', '2', '3']
    assert not re.search(r'Partial_XMCD_Penalty\[3\]\s*(?:=|\+=)', unit.original)
    assert 'let mut Partial_XMCD_Penalty: [::core::ffi::c_double; 4] = [0.; 4];' in unit.text
    unit.define('pub const measure_time: ::core::ffi::c_int = 0;')  # the original never uses it
    unit.measure_time()
    notes = restore_names(unit, dict(YOUSO10=({'operate': 1}, 3)), {'fp1': 1},
                          'DFT.c:387,420 mode=0 and DFT.c:581 mode=1.')
    unit.kept(SEEK_SET=1)
    assert 'let mut penalty_value: ::core::ffi::c_double = 0.5f64 / 27.2114f64;' in unit.text
    unit.constants['penalty_value'] = dict(original_expression='0.5/27.2114', retained=True)
    return dict(notes, original_limitations=LIMITATIONS)
