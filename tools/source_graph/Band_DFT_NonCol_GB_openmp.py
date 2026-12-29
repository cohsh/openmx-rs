"""The regions and the timing of Band_DFT_NonCol_GB."""
from Divide_Conquer_openmp import restore_remaining

REGIONS = {line: {} for line in (1026, 1071, 1146, 1189, 1347, 1588, 2128, 2166, 2299, 2409)}


def restore(unit):
    return restore_remaining(unit, REGIONS, 'DFT.c:729/900 Solver 3 with GB_switch==1.',
                             anchors=[('Band_DFT_NonCol_GB', 2944, 'before', r'dtime\(&raw mut TEtime\);')])
