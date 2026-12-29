"""The OpenMP regions of the library variants (openmp_regions.py), with the tables of their built counterparts where these
have the same region. REGIONS as in Divide_Conquer_openmp.py."""
import Divide_Conquer_openmp
from Divide_Conquer_openmp import restore_remaining
from openmp_regions import in_place, without_white_space
from source_text import tokens_pattern
from Unfolding_Bands_openmp import shared_inner_loop, team_size

SOLVER = Divide_Conquer_openmp.REGIONS[636]  # DC_Col, as EGFM_Col
REGIONS = {
    'Band_DFT_Col_NEGF': dict.fromkeys((798, 875, 951, 1020, 1071, 1228, 1509, 2004, 2063, 2111, 2256, 2352), {}),
    'Cluster_DFT_OptOrb': {**dict.fromkeys((376, 460, 508, 1111, 1698, 1763, 1802, 2008, 2289, 2745, 2992), {}),
                           713: dict(undivided='Every worker runs the complete j1 loop (C722).',
                                     races=[dict(
                                         lines=(736, 739), names=['C'],
                                         begin=tokens_pattern('*(*(*C.offset(spin as isize)).offset(j1 as isize))')
                                               + r'[^;]*=\s*sum0;',
                                         end=r'=\s*sum3;',
                                         reason='All workers write the same four shared elements. Serialize only the '
                                                'stores and keep the original order of summation on each worker.')])},
    'Embedded_GFM': {626: dict(SOLVER, races=[dict(SOLVER['races'][0], lines=(1061, 1062))]), 1080: {}, 1258: {}},
    'OutData_Binary': {2574: dict(ends=(2786,))},
    'TRAN_Band_Col': dict.fromkeys((758, 835, 911, 980, 1031, 1188, 1457, 1879, 1938, 1986, 2131, 2227), {}),
    'Unfolding_Bands.c': {398: team_size(400), 961: {}, 1003: {}, 1089: {}, 1218: {}, 1876: team_size(1878), 2385: {},
                          2414: {}, 2453: {}, 2519: shared_inner_loop(2522, 2525), 2560: {}, 2713: {}}}


def restore(unit):
    record = restore_remaining(unit, REGIONS[unit.name], 'none in the original; the observer of the comparison calls it.')
    if unit.name == 'Cluster_DFT_OptOrb':
        # Use the C loop's identity: the unpack loop at C820 has the very same bounds.
        pack, = unit.statements_at('ForLoop {', [808])
        assert 'OneD_Mat1[k]=C[spin][i][j];' in without_white_space(unit.source(pack))
        reason = 'Only the broadcast root needs to pack C. Other spin worlds may never have written it.'
        guard = f'// C808-814: {reason}\nif myid0 == *Comm_World_StartID1.offset(spin as isize) {{\n'
        unit.text = in_place(unit.text, pack, lambda block: guard + block + '\n}')
        record['spin_pack'] = dict(original_scope=pack, original_lines=[808, 814], reason=reason)
    return record
