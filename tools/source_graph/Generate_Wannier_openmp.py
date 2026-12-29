"""The regions of Generate_Wannier."""
from Divide_Conquer_openmp import restore_remaining

REGIONS = {1996: {}, 2614: {}}


def restore(unit):
    return restore_remaining(unit, REGIONS, 'openmx.c:750 Wannier_Func_Calc after DFT.')
