"""The ten parallel loops of Band_DFT_kpath_LNO, and its entry, which stops for noncollinear spins."""
from Band_DFT_kpath_openmp import restore_bands
from source_text import function_span

# Line of the pragma: scope.
REGIONS = {351: 14894, 428: 12688, 441: 12689, 490: 12690, 537: 12691,
           998: 21197, 1069: 19624, 1082: 19625, 1111: 19626, 1139: 19627}


def restore(unit):
    record = restore_bands(unit, REGIONS, memory=2, eigen=2)
    start, end = function_span(unit.text, 'Band_DFT_kpath_LNO')
    entry = unit.text[start:end]
    assert 'The calculation of band dispersion with LNOs is not supported.' in entry
    assert entry.count('MPI_Finalize();') == entry.count('exit(0 as ::core::ffi::c_int);') == 1
    assert 'Band_DFT_kpath_NonCol(' not in entry
    return dict(record, lno_noncol_entry='Original diagnostic, MPI_Finalize, exit(0); retained private NonCol body is '
                                         'not dispatched.')
