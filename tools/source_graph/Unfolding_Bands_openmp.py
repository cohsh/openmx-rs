"""The regions of Unfolding_Bands."""
from Divide_Conquer_openmp import restore_remaining


def team_size(line):
    """A region whose workers all store the size of the team in the shared Nthrds at the line."""
    return dict(views=['Nthrds'], races=[dict(
        lines=(line, line), names=['Nthrds'], begin=r'Nthrds = omp_get_num_threads\(\);',
        reason='Every worker stores the team size into shared Nthrds. Serialize the single original store.')])


def shared_inner_loop(first, last):
    """A parallel for over i1 without a private clause, with a shared j1 loop at these lines."""
    return dict(implicit_private=['i1'], views=['j1'], races=[dict(
        lines=(first, last), names=['j1'], begin=first,
        reason='The original pragma has no private clause; j1 is declared outside the construct and therefore shared. Keep '
               'the outer i1 work sharing and serialize only the complete inner j1 loop.')])


REGIONS = {
    359: team_size(361), 760: {}, 802: {}, 888: {}, 1013: {}, 1608: team_size(1610), 1974: {}, 2003: {}, 2042: {},
    2108: shared_inner_loop(2111, 2114),
    2149: {}, 2295: {}}


def restore(unit):
    return restore_remaining(unit, REGIONS, 'DFT.c:2548/2551 unfolding after SCF for Solver 2/3.')
