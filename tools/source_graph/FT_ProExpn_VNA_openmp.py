"""The region of FT_ProExpn_VNA, and the steps that FT_ProductPAO shares: a Fourier transform by the mesh of k."""


def restore(unit):
    return restore_transform(unit, 157, 11359, {232: 'flush(Spe_VNA_Bessel)'}, ['RGL'])


def restore_transform(unit, line, scope, last, meshes):
    """The one region (its pragma, its scope and the flush at its end) and the names that size the arrays; meshes are the
    local arrays of the radial mesh."""
    unit.expect([line], last)
    (flush, text), = last.items()
    region = unit.region(line, unit.name, scope)
    region.holds('kj = OMPID;', 'kj += Nthrds;')
    region.finish(flush)
    region.join(iteration='kj = OMPID; kj < GL_Mesh; kj += Nthrds', explicit_flush=text,
                join='synchronous GOMP_parallel return')
    unit.define('pub const YOUSO10: ::core::ffi::c_int = 500;')
    unit.handles(MPI_DOUBLE=1, gap='\n')
    for array in meshes:
        unit.extent(array, 302, '(GL_Mesh + 2)')
    unit.arrays(dict(YOUSO10=({'fileFT': 1}, 3)))
    unit.null({}, {'fp': 2}, compared='{}.cast::<::core::ffi::c_void>() {} NULL')
    return dict(restored_array_macros=dict(GL_Mesh=meshes, YOUSO10=['fileFT']),
                restored_global_array_macros=unit.header_arrays('GL_Mesh', 'YOUSO10'))
