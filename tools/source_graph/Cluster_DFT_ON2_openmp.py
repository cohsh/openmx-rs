"""The regions of Cluster_DFT_ON2. The workers of three of them add their number of operations to a shared one."""
from Divide_Conquer_openmp import restore_remaining


def counted(line, name):
    """A region whose workers add to this shared count at the line."""
    return dict(views=[name], races=[dict(
        lines=(line, line), names=[name], begin=name + r' \+= numop0;',
        reason=f'Every worker adds its private operation count into shared {name}. Serialize the single original update.')])


REGIONS = {1856: {}, 1963: counted(2034, 'numop1'), 2047: counted(2105, 'numop1'), 2161: {}, 2358: counted(2428, 'numop2'),
           2445: {}, 2523: {}, 2568: {}, 2647: {}}


def restore(unit):
    return restore_remaining(unit, REGIONS, 'DFT.c:775/945 Solver 9 "scf" and DFT.c:2076/2081 "force".')
