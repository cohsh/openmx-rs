// Original source: source/exx_step1.c.
// /*----------------------------------------------------------------------
//  exx_step1.c
// ----------------------------------------------------------------------*/
//
// The fixed reference lacks LIBERI. Both hand-ported steps use the same
// external ABI and the active logging macros from exx_log.h below.
// Without it EXX_Step1 is a weak symbol for an explicit failing boundary.
#![allow(clippy::missing_safety_doc)]
#[cfg(feature = "liberi")]
extern "C" {
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn clock() -> clock_t;
    #[link_name = "port_MPI_Barrier"]
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn EXX_nbmax(self_0: *const EXX_t) -> ::core::ffi::c_int;
    fn EXX_atom_v(self_0: *const EXX_t) -> *const ::core::ffi::c_double;
    fn EXX_atom_nb(self_0: *const EXX_t) -> *const ::core::ffi::c_int;
    fn EXX_pvec(self_0: *const EXX_t) -> *const ::core::ffi::c_double;
    fn EXX_Number_of_OP_Shells(self_0: *const EXX_t) -> ::core::ffi::c_int;
    fn EXX_Number_of_OP(self_0: *const EXX_t) -> ::core::ffi::c_int;
    fn EXX_Array_OP_Atom1(self_0: *const EXX_t) -> *const ::core::ffi::c_int;
    fn EXX_Array_OP_Atom2(self_0: *const EXX_t) -> *const ::core::ffi::c_int;
    fn EXX_Array_OP_Cell(self_0: *const EXX_t) -> *const ::core::ffi::c_int;
    fn EXX_CacheDir(self_0: *const EXX_t) -> *const ::core::ffi::c_char;
    fn EXX_Log_Print(fmt: *const ::core::ffi::c_char, ...);
    fn EXX_Log_Message(message: *const ::core::ffi::c_char);
    fn EXX_Log_Trace_Integer(key: *const ::core::ffi::c_char, val: ::core::ffi::c_int);
    fn EXX_Log_Trace_Double(key: *const ::core::ffi::c_char, val: ::core::ffi::c_double);
    fn EXX_Vector_Distance(
        v: *const ::core::ffi::c_double,
        w: *const ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn EXX_Vector_F2C(
        v_c: *mut ::core::ffi::c_double,
        v: *const ::core::ffi::c_double,
        pvec: *const ::core::ffi::c_double,
    );
    fn EXX_Vector_F2C_Offsite(
        v_c: *mut ::core::ffi::c_double,
        v: *const ::core::ffi::c_double,
        pvec: *const ::core::ffi::c_double,
        icell: ::core::ffi::c_int,
        nshell: ::core::ffi::c_int,
    );
    fn EXX_Vector_C2S(
        v: *const ::core::ffi::c_double,
        r: *mut ::core::ffi::c_double,
        theta: *mut ::core::ffi::c_double,
        phi: *mut ::core::ffi::c_double,
    );
    fn EXX_Vector_PAO_Overlap(
        rc1: ::core::ffi::c_double,
        rc2: ::core::ffi::c_double,
        d: ::core::ffi::c_double,
        pair_rc: *mut ::core::ffi::c_double,
        pair_cx: *mut ::core::ffi::c_double,
    );
    fn EXX_File_Overlap_Write(
        ndglf: ::core::ffi::c_int,
        nop_local: ::core::ffi::c_int,
        nbmax: ::core::ffi::c_int,
        jmax: ::core::ffi::c_int,
        buf: *mut *mut ::core::ffi::c_double,
        path: *const ::core::ffi::c_char,
    );
}
pub type size_t = usize;
pub type __clock_t = ::core::ffi::c_long;
pub type clock_t = __clock_t;
pub type EXX_t = EXX_Struct;
pub type MPI_Comm = *mut ompi_communicator_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ompi_status_public_t {
    pub MPI_SOURCE: ::core::ffi::c_int,
    pub MPI_TAG: ::core::ffi::c_int,
    pub MPI_ERROR: ::core::ffi::c_int,
    pub _cancelled: ::core::ffi::c_int,
    pub _ucount: size_t,
}
pub type MPI_Status = ompi_status_public_t;
pub const EXX_PATHLEN: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const CLOCKS_PER_SEC: __clock_t = 1000000 as __clock_t;

/// The external bindings supply the types shared by both steps.
#[cfg(feature = "liberi")]
pub(super) mod Port_LIBERI {
    include!(env!("PORT_LIBERI_BINDINGS"));
}
#[cfg(feature = "liberi")]
use super::exx_log::NULL;
#[cfg(feature = "liberi")]
use Port_LIBERI::*;

// EXX_ERROR uses the calling C unit's __FILE__ and __LINE__.
#[cfg(feature = "liberi")]
const PORT_EXX_FILE: &[u8] = b"exx_step1.c\0";
#[cfg(feature = "liberi")]
macro_rules! EXX_ERROR {
    ($msg:expr, $line:expr) => {
        $crate::src::exx_log::EXX_Error($msg.as_ptr().cast(), PORT_EXX_FILE.as_ptr().cast(), $line)
    };
}
#[cfg(feature = "liberi")]
macro_rules! EXX_LOG_MESSAGE {
    ($message:expr) => {
        EXX_Log_Message($message)
    };
}
#[cfg(feature = "liberi")]
macro_rules! EXX_LOG_TRACE_INTEGER {
    ($key:expr, $val:expr) => {
        EXX_Log_Trace_Integer($key, $val)
    };
}
#[cfg(feature = "liberi")]
macro_rules! EXX_LOG_TRACE_DOUBLE {
    ($key:expr, $val:expr) => {
        EXX_Log_Trace_Double($key, $val)
    };
}
#[cfg(feature = "liberi")]
pub(super) use {EXX_ERROR, EXX_LOG_MESSAGE, EXX_LOG_TRACE_DOUBLE, EXX_LOG_TRACE_INTEGER};

#[cfg(feature = "liberi")]
#[no_mangle]
pub unsafe extern "C" fn EXX_Step1(
    mut exx: *mut EXX_t,
    mut natom: ::core::ffi::c_int,
    mut atom_sp: *mut ::core::ffi::c_int,
    mut nspec: ::core::ffi::c_int,
    mut spec_nb: *mut ::core::ffi::c_int,
    mut spec_rc: *mut ::core::ffi::c_double,
    mut spec_l: *mut *mut ::core::ffi::c_int,
    mut spec_m: *mut *mut ::core::ffi::c_int,
    mut spec_mul: *mut *mut ::core::ffi::c_int,
    mut spec_fr: *mut *mut *mut *mut ::core::ffi::c_double,
    mut spec_xr: *mut *mut ::core::ffi::c_double,
    mut spec_nmesh: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut iatom1: ::core::ffi::c_int = 0;
    let mut iatom2: ::core::ffi::c_int = 0;
    let mut icell: ::core::ffi::c_int = 0;
    let mut ispec1: ::core::ffi::c_int = 0;
    let mut ispec2: ::core::ffi::c_int = 0;
    let mut ib1: ::core::ffi::c_int = 0;
    let mut ib2: ::core::ffi::c_int = 0;
    let mut iop: ::core::ffi::c_int = 0;
    let mut nb1: ::core::ffi::c_int = 0;
    let mut nb2: ::core::ffi::c_int = 0;
    let mut nbmax: ::core::ffi::c_int = 0;
    let mut nshell: ::core::ffi::c_int = 0;
    let mut nop: ::core::ffi::c_int = 0;
    let mut nop_n: ::core::ffi::c_int = 0;
    let mut nop_m: ::core::ffi::c_int = 0;
    let mut nop_local: ::core::ffi::c_int = 0;
    let mut iop0: ::core::ffi::c_int = 0;
    let mut npp_local: ::core::ffi::c_int = 0;
    let mut lmax: ::core::ffi::c_int = 0;
    let mut lmax_gl: ::core::ffi::c_int = 0;
    let mut ngrid: ::core::ffi::c_int = 0;
    let mut ngl: ::core::ffi::c_int = 0;
    let mut ndglf: ::core::ffi::c_int = 0;
    let mut ndalp: ::core::ffi::c_int = 0;
    let mut jmax_gl: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut c1: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c2: [::core::ffi::c_double; 3] = [0.; 3];
    let mut rc1: ::core::ffi::c_double = 0.;
    let mut rc2: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    let mut rc12: ::core::ffi::c_double = 0.;
    let mut cx12: ::core::ffi::c_double = 0.;
    let mut c12: [::core::ffi::c_double; 3] = [0.; 3];
    let mut ar1: ::core::ffi::c_double = 0.;
    let mut at1: ::core::ffi::c_double = 0.;
    let mut ap1: ::core::ffi::c_double = 0.;
    let mut ar2: ::core::ffi::c_double = 0.;
    let mut at2: ::core::ffi::c_double = 0.;
    let mut ap2: ::core::ffi::c_double = 0.;
    let mut op_atom1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut op_atom2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut op_cell: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut atom_nb: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut fk: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut gam: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut alp1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut alp2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ovlp: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ovlF: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut glf: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut fr: *const ::core::ffi::c_double = ::core::ptr::null::<::core::ffi::c_double>();
    let mut xr: *const ::core::ffi::c_double = ::core::ptr::null::<::core::ffi::c_double>();
    let mut pvec: *const ::core::ffi::c_double = ::core::ptr::null::<::core::ffi::c_double>();
    let mut atom_v: *const ::core::ffi::c_double = ::core::ptr::null::<::core::ffi::c_double>();
    // C leaves the members other than sbttype and rmax indeterminate.
    let mut info: ERI_Init_Misc = ::core::mem::zeroed();
    let mut solver: *mut ERI_t = ::core::ptr::null_mut::<ERI_t>();
    let mut clk1: clock_t = 0;
    let mut clk2: clock_t = 0;
    let mut nstep: ::core::ffi::c_int = 0;
    let mut et: ::core::ffi::c_double = 0.;
    let mut nq_full: ::core::ffi::c_int = 0;
    let mut nq_sig: ::core::ffi::c_int = 0;
    let mut path_cache: [::core::ffi::c_char; EXX_PATHLEN as usize] = [0; EXX_PATHLEN as usize];
    let mut myrank: ::core::ffi::c_int = 0;
    let mut nproc: ::core::ffi::c_int = 0;
    let mut comm: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpistat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    comm = CGlobals::g_exx_mpicomm;
    MPI_Comm_rank(comm, &raw mut myrank);
    MPI_Comm_size(comm, &raw mut nproc);
    op_atom1 = EXX_Array_OP_Atom1(exx);
    op_atom2 = EXX_Array_OP_Atom2(exx);
    op_cell = EXX_Array_OP_Cell(exx);
    atom_nb = EXX_atom_nb(exx);
    pvec = EXX_pvec(exx);
    atom_v = EXX_atom_v(exx);
    nbmax = EXX_nbmax(exx);
    nshell = EXX_Number_of_OP_Shells(exx);
    nop = EXX_Number_of_OP(exx);
    nop_n = nop / nproc;
    nop_m = nop - nop_n * nproc;
    EXX_LOG_TRACE_INTEGER!(b"NOP\0" as *const u8 as *const ::core::ffi::c_char, nop);
    EXX_LOG_TRACE_INTEGER!(b"NOP_N\0" as *const u8 as *const ::core::ffi::c_char, nop_n);
    EXX_LOG_TRACE_INTEGER!(b"NOP_M\0" as *const u8 as *const ::core::ffi::c_char, nop_m);
    sprintf(
        &raw mut path_cache as *mut ::core::ffi::c_char,
        b"%s/exxovlp.dat\0" as *const u8 as *const ::core::ffi::c_char,
        EXX_CacheDir(exx),
    );
    MPI_Barrier(comm);
    nop_local = if myrank < nop_m {
        nop_n + 1 as ::core::ffi::c_int
    } else {
        nop_n
    };
    iop0 = 0 as ::core::ffi::c_int;
    {
        i = 0 as ::core::ffi::c_int;
        while i < myrank {
            {
                iop0 += if i < nop_m {
                    nop_n + 1 as ::core::ffi::c_int
                } else {
                    nop_n
                };
            }
            i += 1;
        }
    }
    EXX_LOG_TRACE_INTEGER!(b"IOP0\0" as *const u8 as *const ::core::ffi::c_char, iop0);
    EXX_LOG_TRACE_INTEGER!(b"NOP_N\0" as *const u8 as *const ::core::ffi::c_char, nop_n);
    EXX_LOG_TRACE_INTEGER!(b"NOP_M\0" as *const u8 as *const ::core::ffi::c_char, nop_m);
    EXX_LOG_TRACE_INTEGER!(
        b"NOP_LOCAL\0" as *const u8 as *const ::core::ffi::c_char,
        nop_local
    );
    /*----- initialize LIBERI -----*/
    lmax = CGlobals::g_exx_liberi_lmax;
    lmax_gl = (CGlobals::g_exx_liberi_lmax + 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    ngrid = CGlobals::g_exx_liberi_ngrid;
    ngl = CGlobals::g_exx_liberi_ngl;
    info.sbttype = ERI_SBT_LINEAR;
    info.rmax = 80.0;
    solver = ERI_Init(lmax, lmax_gl, ngrid, ngl, ERI_SH_REAL, &raw const info);
    if NULL.cast::<ERI_t>() == solver {
        EXX_ERROR!(b"failed to initialize LIBERI\0", 119);
    }
    {
        i = 0 as ::core::ffi::c_int;
        while i < natom {
            {
                EXX_Vector_F2C(
                    &raw mut c1 as *mut ::core::ffi::c_double,
                    atom_v.offset((3 as ::core::ffi::c_int * i) as isize)
                        as *const ::core::ffi::c_double,
                    pvec,
                );
                EXX_Log_Print(
                    b"  atom %2d : ( %10.4f, %10.4f, %10.4f)\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    i,
                    c1[0 as ::core::ffi::c_int as usize],
                    c1[1 as ::core::ffi::c_int as usize],
                    c1[2 as ::core::ffi::c_int as usize],
                );
            }
            i += 1;
        }
    }
    EXX_Log_Print(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    jmax_gl = lmax_gl * lmax_gl;
    npp_local = 0 as ::core::ffi::c_int;
    {
        i = 0 as ::core::ffi::c_int;
        while i < nop_local {
            {
                iop = iop0 + i;
                nb1 = *atom_nb.offset(*op_atom1.offset(iop as isize) as isize);
                nb2 = *atom_nb.offset(*op_atom2.offset(iop as isize) as isize);
                npp_local += nb1 * nb2;
            }
            i += 1;
        }
    }
    ndglf = (ERI_Size_of_GLF(solver) / ::core::mem::size_of::<::core::ffi::c_double>())
        as ::core::ffi::c_int;
    ndalp = (ERI_Size_of_Alpha(solver) / ::core::mem::size_of::<::core::ffi::c_double>())
        as ::core::ffi::c_int;
    fk = malloc(ERI_Size_of_Orbital(solver)) as *mut ::core::ffi::c_double;
    gam = malloc(ERI_Size_of_Gamma(solver)) as *mut ::core::ffi::c_double;
    alp1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(ndalp as size_t)
            .wrapping_mul(nbmax as size_t),
    ) as *mut ::core::ffi::c_double;
    alp2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(ndalp as size_t)
            .wrapping_mul(nbmax as size_t),
    ) as *mut ::core::ffi::c_double;
    ovlp = malloc(ERI_Size_of_Overlap(solver)) as *mut ::core::ffi::c_double;
    ovlF = malloc(ERI_Size_of_Overlap(solver)) as *mut ::core::ffi::c_double;
    glf = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(nop_local as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    {
        i = 0 as ::core::ffi::c_int;
        while i < nop_local {
            {
                *glf.offset(i as isize) = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(ndglf as size_t)
                        .wrapping_mul(nbmax as size_t)
                        .wrapping_mul(nbmax as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    clk1 = clock();
    nstep = 0 as ::core::ffi::c_int;
    {
        i = 0 as ::core::ffi::c_int;
        while i < nop_local {
            {
                iop = iop0 + i;
                iatom1 = *op_atom1.offset(iop as isize);
                iatom2 = *op_atom2.offset(iop as isize);
                icell = *op_cell.offset(iop as isize);
                /* atom 1 */
                EXX_Vector_F2C(
                    &raw mut c1 as *mut ::core::ffi::c_double,
                    atom_v.offset((3 as ::core::ffi::c_int * iatom1) as isize)
                        as *const ::core::ffi::c_double,
                    pvec,
                );
                ispec1 = *atom_sp.offset(iatom1 as isize);
                rc1 = *spec_rc.offset(ispec1 as isize);
                nb1 = *spec_nb.offset(ispec1 as isize);
                /* atom 2 */
                EXX_Vector_F2C_Offsite(
                    &raw mut c2 as *mut ::core::ffi::c_double,
                    atom_v.offset((3 as ::core::ffi::c_int * iatom2) as isize)
                        as *const ::core::ffi::c_double,
                    pvec,
                    icell,
                    nshell,
                );
                ispec2 = *atom_sp.offset(iatom2 as isize);
                rc2 = *spec_rc.offset(ispec2 as isize);
                nb2 = *spec_nb.offset(ispec2 as isize);
                d = EXX_Vector_Distance(
                    &raw mut c1 as *mut ::core::ffi::c_double as *const ::core::ffi::c_double,
                    &raw mut c2 as *mut ::core::ffi::c_double as *const ::core::ffi::c_double,
                );
                EXX_Vector_PAO_Overlap(rc1, rc2, d, &raw mut rc12, &raw mut cx12);
                c12[0 as ::core::ffi::c_int as usize] = cx12 * c1[0 as ::core::ffi::c_int as usize]
                    + (1.0f64 - cx12) * c2[0 as ::core::ffi::c_int as usize];
                c12[1 as ::core::ffi::c_int as usize] = cx12 * c1[1 as ::core::ffi::c_int as usize]
                    + (1.0f64 - cx12) * c2[1 as ::core::ffi::c_int as usize];
                c12[2 as ::core::ffi::c_int as usize] = cx12 * c1[2 as ::core::ffi::c_int as usize]
                    + (1.0f64 - cx12) * c2[2 as ::core::ffi::c_int as usize];
                /* translation */
                c1[0 as ::core::ffi::c_int as usize] -= c12[0 as ::core::ffi::c_int as usize];
                c1[1 as ::core::ffi::c_int as usize] -= c12[1 as ::core::ffi::c_int as usize];
                c1[2 as ::core::ffi::c_int as usize] -= c12[2 as ::core::ffi::c_int as usize];
                c2[0 as ::core::ffi::c_int as usize] -= c12[0 as ::core::ffi::c_int as usize];
                c2[1 as ::core::ffi::c_int as usize] -= c12[1 as ::core::ffi::c_int as usize];
                c2[2 as ::core::ffi::c_int as usize] -= c12[2 as ::core::ffi::c_int as usize];
                /* cartesian -> spherical */
                EXX_Vector_C2S(
                    &raw mut c1 as *mut ::core::ffi::c_double as *const ::core::ffi::c_double,
                    &raw mut ar1,
                    &raw mut at1,
                    &raw mut ap1,
                );
                EXX_Vector_C2S(
                    &raw mut c2 as *mut ::core::ffi::c_double as *const ::core::ffi::c_double,
                    &raw mut ar2,
                    &raw mut at2,
                    &raw mut ap2,
                );
                /* pre-calculate alpha terms */
                {
                    ib1 = 0 as ::core::ffi::c_int;
                    while ib1 < nb1 {
                        {
                            l = *(*spec_l.offset(ispec1 as isize)).offset(ib1 as isize);
                            mul = *(*spec_mul.offset(ispec1 as isize)).offset(ib1 as isize);
                            m = *(*spec_m.offset(ispec1 as isize)).offset(ib1 as isize);
                            fr = *(*(*spec_fr.offset(ispec1 as isize)).offset(l as isize))
                                .offset(mul as isize);
                            xr = *spec_xr.offset(ispec1 as isize);
                            ngrid = *spec_nmesh.offset(ispec1 as isize);
                            ERI_Transform_Orbital(solver, fk, fr, xr, ngrid, l);
                            ERI_LL_Gamma(solver, gam, NULL.cast(), fk, ar1);
                            ERI_LL_Alpha(
                                solver,
                                alp1.offset((ndalp * ib1) as isize),
                                gam,
                                at1,
                                ap1,
                                l,
                                m,
                            );
                        }
                        ib1 += 1;
                    }
                }
                {
                    ib2 = 0 as ::core::ffi::c_int;
                    while ib2 < nb2 {
                        {
                            l = *(*spec_l.offset(ispec2 as isize)).offset(ib2 as isize);
                            mul = *(*spec_mul.offset(ispec2 as isize)).offset(ib2 as isize);
                            m = *(*spec_m.offset(ispec2 as isize)).offset(ib2 as isize);
                            fr = *(*(*spec_fr.offset(ispec2 as isize)).offset(l as isize))
                                .offset(mul as isize);
                            xr = *spec_xr.offset(ispec2 as isize);
                            ngrid = *spec_nmesh.offset(ispec2 as isize);
                            ERI_Transform_Orbital(solver, fk, fr, xr, ngrid, l);
                            ERI_LL_Gamma(solver, gam, NULL.cast(), fk, ar2);
                            ERI_LL_Alpha(
                                solver,
                                alp2.offset((ndalp * ib2) as isize),
                                gam,
                                at2,
                                ap2,
                                l,
                                m,
                            );
                        }
                        ib2 += 1;
                    }
                }
                {
                    ib1 = 0 as ::core::ffi::c_int;
                    while ib1 < nb1 {
                        {
                            {
                                ib2 = 0 as ::core::ffi::c_int;
                                while ib2 < nb2 {
                                    {
                                        ERI_LL_Overlap(
                                            solver,
                                            ovlp,
                                            alp1.offset((ndalp * ib1) as isize),
                                            alp2.offset((ndalp * ib2) as isize),
                                        );
                                        ERI_Transform_Overlap(solver, ovlF, ovlp);
                                        ERI_GL_Interpolate(
                                            solver,
                                            (*glf.offset(i as isize))
                                                .offset(((ib1 * nbmax + ib2) * ndglf) as isize),
                                            ovlF,
                                        );
                                        nstep += 1;
                                    }
                                    ib2 += 1;
                                }
                            }
                        }
                        ib1 += 1;
                    }
                }
            }
            i += 1;
        }
    }
    clk2 = clock();
    MPI_Barrier(comm);
    /* save data */
    EXX_File_Overlap_Write(
        ndglf,
        nop_local,
        nbmax,
        jmax_gl,
        glf,
        &raw mut path_cache as *mut ::core::ffi::c_char as *const ::core::ffi::c_char,
    );
    MPI_Barrier(comm);
    free(fk as *mut ::core::ffi::c_void);
    free(gam as *mut ::core::ffi::c_void);
    free(alp1 as *mut ::core::ffi::c_void);
    free(alp2 as *mut ::core::ffi::c_void);
    free(ovlp as *mut ::core::ffi::c_void);
    free(ovlF as *mut ::core::ffi::c_void);
    {
        i = 0 as ::core::ffi::c_int;
        while i < nop_local {
            {
                free(*glf.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(glf as *mut ::core::ffi::c_void);
    ERI_Free(solver);
    et = (clk2 - clk1) as ::core::ffi::c_double / CLOCKS_PER_SEC as ::core::ffi::c_double;
    EXX_LOG_MESSAGE!(b"REPORT OF STEP1:\0" as *const u8 as *const ::core::ffi::c_char);
    EXX_LOG_TRACE_INTEGER!(b"NPROC\0" as *const u8 as *const ::core::ffi::c_char, nproc);
    EXX_LOG_TRACE_DOUBLE!(b"TIME \0" as *const u8 as *const ::core::ffi::c_char, et);
    EXX_LOG_TRACE_DOUBLE!(
        b"AVG_TIME\0" as *const u8 as *const ::core::ffi::c_char,
        et / nstep as ::core::ffi::c_double
    );
    return 0 as ::core::ffi::c_int;
}

/// Rust-only explicit boundary when no LIBERI is linked: the reference cannot
/// build exx_step1.c, so no computation or success is reported. EXX_Step1 is
/// its weak alias; a strong definition (test double) takes precedence.
#[cfg(not(feature = "liberi"))]
unsafe extern "C" fn Port_EXX_Step1_without_LIBERI() -> ::core::ffi::c_int {
    crate::port_boundary::Port_unported(
        "EXX_Step1 needs LIBERI (eri.h), which the reference version does not contain",
    )
}
#[cfg(not(feature = "liberi"))]
::core::arch::global_asm!(
    ".weak EXX_Step1",
    ".type EXX_Step1, @function",
    ".set EXX_Step1, {0}",
    sym Port_EXX_Step1_without_LIBERI,
);

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::MPI_Comm;
    unsafe extern "C" {
        pub(super) static mut g_exx_mpicomm: MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut g_exx_liberi_lmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut g_exx_liberi_ngrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut g_exx_liberi_ngl: ::core::ffi::c_int;
    }
}

#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct EXX_Struct {
    _private: [u8; 0],
}
