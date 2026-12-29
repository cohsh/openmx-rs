"""The region of NBO_Krylov, whose workers share csize2 and FermiF, which no clause names."""
from Divide_Conquer_openmp import restore_remaining

REGIONS = {449: dict(views=['FermiF', 'csize2'], races=[
    dict(lines=(580, 603), names=['csize2'],
         begin=r'if \*Msize2\.offset\(Mc_AN as isize\) < \*Msize3\.offset\(Mc_AN as isize\) \{\s*csize2 = ', end=601,
         reason='csize2 is declared outside the region and is not private, so it is implicitly shared. Serialize the '
                'original store and the four allocation loops that read it.'),
    dict(lines=(908, 911), names=['FermiF'],
         begin=r'if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int \{\s*FermiF = [^;]*;\s*\} else \{\s*'
               r'FermiF = [^;]*;\s*\}\s*\*\(\*\(\*\(\*\(\*CDMn0[^;]*;',
         reason='FermiF is declared outside the region and is not private, so it is implicitly shared. Serialize the '
                'original store and the CDMn0 update that reads it.'),
    dict(lines=(937, 955), names=['csize2'], begin=937, end=r'free\(OLP0n as \*mut ::core::ffi::c_void\);',
         reason='The four original free loops read the implicitly shared csize2. Serialize them with their pointer frees at '
                'the original position.')])}


def restore(unit):
    return restore_remaining(unit, REGIONS, 'DFT.c:1801 Calc_NAO_Krylov when NBO_switch==2 and Solver==8.')
