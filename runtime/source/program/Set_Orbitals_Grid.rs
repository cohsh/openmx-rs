// Original source: source/Set_Orbitals_Grid.c.
// /**********************************************************************
//   Set_Orbitals_Grid.c:
//
//    Set_Orbitals_Grid.c is a subroutine to calculate the value of basis
//    functions on each grid point.
//
//   Log of Set_Orbitals_Grid.c:
//
//      22/Nov/2001  Released by T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn acos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn asin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn Get_Cnt_Orbitals(
        Mc_AN: ::core::ffi::c_int,
        x: ::core::ffi::c_double,
        y: ::core::ffi::c_double,
        z: ::core::ffi::c_double,
        Chi: *mut ::core::ffi::c_double,
    );
    fn ComplexSH(
        l: ::core::ffi::c_int,
        m: ::core::ffi::c_int,
        theta: ::core::ffi::c_double,
        phi: ::core::ffi::c_double,
        SH: *mut ::core::ffi::c_double,
        dSHt: *mut ::core::ffi::c_double,
        dSHp: *mut ::core::ffi::c_double,
    );
    fn Get_Grid_XYZ(GN: ::core::ffi::c_int, xyz: *mut ::core::ffi::c_double);
    fn sgn(nu: ::core::ffi::c_double) -> ::core::ffi::c_double;
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn omp_get_num_threads() -> ::core::ffi::c_int;
    fn omp_get_thread_num() -> ::core::ffi::c_int;
    fn omp_get_num_procs() -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type Type_DS_VNA = ::core::ffi::c_float;
pub type Type_Orbs_Grid = ::core::ffi::c_float;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub type MPI_Comm = *mut ompi_communicator_t;
pub type MPI_Request = *mut ompi_request_t;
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
pub type EXX_t = EXX_Struct;
#[inline]
unsafe extern "C" fn __bswap_16(mut __bsx: __uint16_t) -> __uint16_t {
    return (__bsx as ::core::ffi::c_int >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
        as __uint16_t;
}
#[inline]
unsafe extern "C" fn __bswap_32(mut __bsx: __uint32_t) -> __uint32_t {
    return (__bsx & 0xff000000 as __uint32_t) >> 24 as ::core::ffi::c_int
        | (__bsx & 0xff0000 as __uint32_t) >> 8 as ::core::ffi::c_int
        | (__bsx & 0xff00 as __uint32_t) << 8 as ::core::ffi::c_int
        | (__bsx & 0xff as __uint32_t) << 24 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn __bswap_64(mut __bsx: __uint64_t) -> __uint64_t {
    return ((__bsx as ::core::ffi::c_ulonglong & 0xff00000000000000 as ::core::ffi::c_ulonglong)
        >> 56 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff000000000000 as ::core::ffi::c_ulonglong)
            >> 40 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff0000000000 as ::core::ffi::c_ulonglong)
            >> 24 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff00000000 as ::core::ffi::c_ulonglong)
            >> 8 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff000000 as ::core::ffi::c_ulonglong)
            << 8 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff0000 as ::core::ffi::c_ulonglong)
            << 24 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff00 as ::core::ffi::c_ulonglong)
            << 40 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff as ::core::ffi::c_ulonglong)
            << 56 as ::core::ffi::c_int) as __uint64_t;
}
#[inline]
unsafe extern "C" fn __uint16_identity(mut __x: __uint16_t) -> __uint16_t {
    return __x;
}
#[inline]
unsafe extern "C" fn __uint32_identity(mut __x: __uint32_t) -> __uint32_t {
    return __x;
}
#[inline]
unsafe extern "C" fn __uint64_identity(mut __x: __uint64_t) -> __uint64_t {
    return __x;
}
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;

pub const Supported_MaxL: ::core::ffi::c_int = 4;

#[no_mangle]
pub unsafe extern "C" fn Set_Orbitals_Grid(
    mut Cnt_kind: ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut NO0: ::core::ffi::c_int = 0;
    let mut GNc: ::core::ffi::c_int = 0;
    let mut GRc: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut Rnh: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut NO1: ::core::ffi::c_int = 0;
    let mut Nog: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_long = 0;
    let mut Nc: ::core::ffi::c_long = 0;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut dy: ::core::ffi::c_double = 0.;
    let mut dz: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    dtime(&raw mut TStime);
    'port_c_scope_9671: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_12894: {
                dtime(&raw mut Stime_atom);
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                if Cnt_kind == 0 as ::core::ffi::c_int {
                    NO0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                } else {
                    NO0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                }
                crate::port_openmp::parallel(&|| {
                    // Original OpenMP private environment; join precedes the caller continuation.
                    let mut OMPID: ::core::ffi::c_int = 0;
                    let mut Nthrds: ::core::ffi::c_int = 0;
                    let mut Nprocs: ::core::ffi::c_int = 0;
                    let mut Nc: ::core::ffi::c_long = 0;
                    let mut GNc: ::core::ffi::c_int = 0;
                    let mut GRc: ::core::ffi::c_int = 0;
                    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
                    let mut x: ::core::ffi::c_double = 0.;
                    let mut y: ::core::ffi::c_double = 0.;
                    let mut z: ::core::ffi::c_double = 0.;
                    let mut dx: ::core::ffi::c_double = 0.;
                    let mut dy: ::core::ffi::c_double = 0.;
                    let mut dz: ::core::ffi::c_double = 0.;
                    let mut i: ::core::ffi::c_int = 0;
                    let mut j: ::core::ffi::c_int = 0;
                    'port_c_scope_12899: {
                        let mut Chi0: *mut ::core::ffi::c_double =
                            ::core::ptr::null_mut::<::core::ffi::c_double>();
                        let mut Cxyz0: [::core::ffi::c_double; 4] = [0.; 4];
                        let mut RF: *mut *mut ::core::ffi::c_double =
                            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
                        let mut AF: *mut *mut ::core::ffi::c_double =
                            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
                        let mut i: ::core::ffi::c_int = 0;
                        let mut L0: ::core::ffi::c_int = 0;
                        let mut Mul0: ::core::ffi::c_int = 0;
                        let mut M0: ::core::ffi::c_int = 0;
                        let mut i1: ::core::ffi::c_int = 0;
                        let mut S_coordinate: [::core::ffi::c_double; 3] = [0.; 3];
                        let mut dum: ::core::ffi::c_double = 0.;
                        let mut dum1: ::core::ffi::c_double = 0.;
                        let mut dum2: ::core::ffi::c_double = 0.;
                        let mut dum3: ::core::ffi::c_double = 0.;
                        let mut dum4: ::core::ffi::c_double = 0.;
                        let mut a: ::core::ffi::c_double = 0.;
                        let mut b: ::core::ffi::c_double = 0.;
                        let mut c: ::core::ffi::c_double = 0.;
                        let mut d: ::core::ffi::c_double = 0.;
                        let mut siQ: ::core::ffi::c_double = 0.;
                        let mut coQ: ::core::ffi::c_double = 0.;
                        let mut siP: ::core::ffi::c_double = 0.;
                        let mut coP: ::core::ffi::c_double = 0.;
                        let mut Q: ::core::ffi::c_double = 0.;
                        let mut P: ::core::ffi::c_double = 0.;
                        let mut R: ::core::ffi::c_double = 0.;
                        let mut rm: ::core::ffi::c_double = 0.;
                        let mut df: ::core::ffi::c_double = 0.;
                        let mut sum0: ::core::ffi::c_double = 0.;
                        let mut sum1: ::core::ffi::c_double = 0.;
                        let mut SH: [[::core::ffi::c_double; 2];
                            (Supported_MaxL * 2 + 1) as usize] =
                            [[0.; 2]; (Supported_MaxL * 2 + 1) as usize];
                        let mut dSHt: [[::core::ffi::c_double; 2];
                            (Supported_MaxL * 2 + 1) as usize] =
                            [[0.; 2]; (Supported_MaxL * 2 + 1) as usize];
                        let mut dSHp: [[::core::ffi::c_double; 2];
                            (Supported_MaxL * 2 + 1) as usize] =
                            [[0.; 2]; (Supported_MaxL * 2 + 1) as usize];
                        let mut mp_min: ::core::ffi::c_int = 0;
                        let mut mp_max: ::core::ffi::c_int = 0;
                        let mut m: ::core::ffi::c_int = 0;
                        let mut po: ::core::ffi::c_int = 0;
                        let mut wan: ::core::ffi::c_int = 0;
                        let mut h1: ::core::ffi::c_double = 0.;
                        let mut h2: ::core::ffi::c_double = 0.;
                        let mut h3: ::core::ffi::c_double = 0.;
                        let mut f1: ::core::ffi::c_double = 0.;
                        let mut f2: ::core::ffi::c_double = 0.;
                        let mut f3: ::core::ffi::c_double = 0.;
                        let mut f4: ::core::ffi::c_double = 0.;
                        let mut g1: ::core::ffi::c_double = 0.;
                        let mut g2: ::core::ffi::c_double = 0.;
                        let mut x1: ::core::ffi::c_double = 0.;
                        let mut x2: ::core::ffi::c_double = 0.;
                        let mut y1: ::core::ffi::c_double = 0.;
                        let mut y2: ::core::ffi::c_double = 0.;
                        let mut y12: ::core::ffi::c_double = 0.;
                        let mut y22: ::core::ffi::c_double = 0.;
                        let mut f: ::core::ffi::c_double = 0.;
                        let mut r: ::core::ffi::c_double = 0.;
                        let mut r1: ::core::ffi::c_double = 0.;
                        let mut theta: ::core::ffi::c_double = 0.;
                        let mut phi: ::core::ffi::c_double = 0.;
                        let mut Min_r: ::core::ffi::c_double = 0.;
                        Chi0 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                        RF = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_12939: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_15818: {
                                    let fresh0 = &raw mut *RF.offset(i as isize);
                                    *fresh0 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [24 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                i += 1;
                            }
                        }
                        AF = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_12941: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_15756: {
                                    let fresh1 = &raw mut *AF.offset(i as isize);
                                    *fresh1 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (2 as ::core::ffi::c_int
                                                    * (CGlobals::List_YOUSO
                                                        [25 as ::core::ffi::c_int as usize]
                                                        + 1 as ::core::ffi::c_int)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                i += 1;
                            }
                        }
                        OMPID = omp_get_thread_num();
                        Nthrds = omp_get_num_threads();
                        Nprocs = omp_get_num_procs();
                        'port_c_scope_12945: {
                            Nc = (OMPID * *CGlobals::GridN_Atom.offset(Gc_AN as isize) / Nthrds)
                                as ::core::ffi::c_long;
                            while Nc
                                < ((OMPID + 1 as ::core::ffi::c_int)
                                    * *CGlobals::GridN_Atom.offset(Gc_AN as isize)
                                    / Nthrds)
                                    as ::core::ffi::c_long
                            {
                                'port_c_scope_13034: {
                                    GNc = *(*CGlobals::GridListAtom.offset(Mc_AN as isize))
                                        .offset(Nc as isize);
                                    GRc = *(*CGlobals::CellListAtom.offset(Mc_AN as isize))
                                        .offset(Nc as isize);
                                    Get_Grid_XYZ(GNc, &raw mut Cxyz as *mut ::core::ffi::c_double);
                                    x = Cxyz[1 as ::core::ffi::c_int as usize]
                                        + *(*CGlobals::atv.offset(GRc as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                            .offset(1 as ::core::ffi::c_int as isize);
                                    y = Cxyz[2 as ::core::ffi::c_int as usize]
                                        + *(*CGlobals::atv.offset(GRc as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                            .offset(2 as ::core::ffi::c_int as isize);
                                    z = Cxyz[3 as ::core::ffi::c_int as usize]
                                        + *(*CGlobals::atv.offset(GRc as isize))
                                            .offset(3 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                            .offset(3 as ::core::ffi::c_int as isize);
                                    if Cnt_kind == 0 as ::core::ffi::c_int {
                                        'port_c_scope_13079: {
                                            wan = Cwan;
                                            Min_r = 10e-15f64;
                                            dum = x * x + y * y;
                                            r = sqrt(dum + z * z);
                                            r1 = sqrt(dum);
                                            if Min_r <= r {
                                                'port_c_scope_15403: {
                                                    if r < fabs(z) {
                                                        dum1 = sgn(z) * 1.0f64;
                                                    } else {
                                                        dum1 = z / r;
                                                    }
                                                    theta = acos(dum1);
                                                    if Min_r <= r1 {
                                                        'port_c_scope_15419: {
                                                            if 0.0f64 <= x {
                                                                'port_c_scope_15427: {
                                                                    if r1 < fabs(y) {
                                                                        dum1 = sgn(y) * 1.0f64;
                                                                    } else {
                                                                        dum1 = y / r1;
                                                                    }
                                                                    phi = asin(dum1);
                                                                }
                                                            } else {
                                                                'port_c_scope_15428: {
                                                                    if r1 < fabs(y) {
                                                                        dum1 = sgn(y) * 1.0f64;
                                                                    } else {
                                                                        dum1 = y / r1;
                                                                    }
                                                                    phi = PI - asin(dum1);
                                                                }
                                                            }
                                                        }
                                                    } else {
                                                        'port_c_scope_15420: {
                                                            phi = 0.0f64;
                                                        }
                                                    }
                                                }
                                            } else {
                                                'port_c_scope_15404: {
                                                    theta = 0.5f64 * PI;
                                                    phi = 0.0f64;
                                                }
                                            }
                                            R = r;
                                            Q = theta;
                                            P = phi;
                                            po = 0 as ::core::ffi::c_int;
                                            mp_min = 0 as ::core::ffi::c_int;
                                            mp_max = *CGlobals::Spe_Num_Mesh_PAO
                                                .offset(wan as isize)
                                                - 1 as ::core::ffi::c_int;
                                            if *(*CGlobals::Spe_PAO_RV.offset(wan as isize)).offset(
                                                (*CGlobals::Spe_Num_Mesh_PAO.offset(wan as isize)
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ) < R
                                            {
                                                'port_c_scope_13901: {
                                                    'port_c_scope_15299: {
                                                        L0 = 0 as ::core::ffi::c_int;
                                                        while L0
                                                            <= *CGlobals::Spe_MaxL_Basis
                                                                .offset(wan as isize)
                                                        {
                                                            'port_c_scope_15307: {
                                                                'port_c_scope_15308: {
                                                                    Mul0 = 0 as ::core::ffi::c_int;
                                                                    while Mul0
                                                                    < *(*CGlobals::Spe_Num_Basis
                                                                        .offset(wan as isize))
                                                                    .offset(L0 as isize)
                                                                {
                                                                    'port_c_scope_15312: {
                                                                        *(*RF
                                                                            .offset(L0 as isize))
                                                                        .offset(Mul0 as isize) =
                                                                            0.0f64;
                                                                    }
                                                                    Mul0 += 1;
                                                                }
                                                                }
                                                            }
                                                            L0 += 1;
                                                        }
                                                    }
                                                    po = 1 as ::core::ffi::c_int;
                                                }
                                            } else if R < *(*CGlobals::Spe_PAO_RV
                                                .offset(wan as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            {
                                                'port_c_scope_13904: {
                                                    m = 4 as ::core::ffi::c_int;
                                                    rm = *(*CGlobals::Spe_PAO_RV
                                                        .offset(wan as isize))
                                                    .offset(m as isize);
                                                    h1 = *(*CGlobals::Spe_PAO_RV
                                                        .offset(wan as isize))
                                                    .offset((m - 1 as ::core::ffi::c_int) as isize)
                                                        - *(*CGlobals::Spe_PAO_RV
                                                            .offset(wan as isize))
                                                        .offset(
                                                            (m - 2 as ::core::ffi::c_int) as isize,
                                                        );
                                                    h2 = *(*CGlobals::Spe_PAO_RV
                                                        .offset(wan as isize))
                                                    .offset(m as isize)
                                                        - *(*CGlobals::Spe_PAO_RV
                                                            .offset(wan as isize))
                                                        .offset(
                                                            (m - 1 as ::core::ffi::c_int) as isize,
                                                        );
                                                    h3 = *(*CGlobals::Spe_PAO_RV
                                                        .offset(wan as isize))
                                                    .offset((m + 1 as ::core::ffi::c_int) as isize)
                                                        - *(*CGlobals::Spe_PAO_RV
                                                            .offset(wan as isize))
                                                        .offset(m as isize);
                                                    x1 = rm
                                                        - *(*CGlobals::Spe_PAO_RV
                                                            .offset(wan as isize))
                                                        .offset(
                                                            (m - 1 as ::core::ffi::c_int) as isize,
                                                        );
                                                    x2 = rm
                                                        - *(*CGlobals::Spe_PAO_RV
                                                            .offset(wan as isize))
                                                        .offset(m as isize);
                                                    y1 = x1 / h2;
                                                    y2 = x2 / h2;
                                                    y12 = y1 * y1;
                                                    y22 = y2 * y2;
                                                    dum = h1 + h2;
                                                    dum1 = h1 / h2 / dum;
                                                    dum2 = h2 / h1 / dum;
                                                    dum = h2 + h3;
                                                    dum3 = h2 / h3 / dum;
                                                    dum4 = h3 / h2 / dum;
                                                    'port_c_scope_14497: {
                                                        L0 = 0 as ::core::ffi::c_int;
                                                        while L0
                                                            <= *CGlobals::Spe_MaxL_Basis
                                                                .offset(wan as isize)
                                                        {
                                                            'port_c_scope_14501: {
                                                                'port_c_scope_14502: {
                                                                    Mul0 = 0 as ::core::ffi::c_int;
                                                                    while Mul0
                                                                    < *(*CGlobals::Spe_Num_Basis
                                                                        .offset(wan as isize))
                                                                    .offset(L0 as isize)
                                                                {
                                                                    'port_c_scope_14506: {
                                                                        f1 = *(*(*(*CGlobals::Spe_PAO_RWF.offset(wan as isize))
                                                                            .offset(L0 as isize))
                                                                            .offset(Mul0 as isize))
                                                                            .offset((m - 2 as ::core::ffi::c_int) as isize);
                                                                        f2 = *(*(*(*CGlobals::Spe_PAO_RWF.offset(wan as isize))
                                                                            .offset(L0 as isize))
                                                                            .offset(Mul0 as isize))
                                                                            .offset((m - 1 as ::core::ffi::c_int) as isize);
                                                                        f3 = *(*(*(*CGlobals::Spe_PAO_RWF
                                                                            .offset(
                                                                                wan as isize,
                                                                            ))
                                                                        .offset(L0 as isize))
                                                                        .offset(Mul0 as isize))
                                                                        .offset(m as isize);
                                                                        f4 = *(*(*(*CGlobals::Spe_PAO_RWF.offset(wan as isize))
                                                                            .offset(L0 as isize))
                                                                            .offset(Mul0 as isize))
                                                                            .offset((m + 1 as ::core::ffi::c_int) as isize);
                                                                        if m == 1 as ::core::ffi::c_int {
                                                                            'port_c_scope_14920: {
                                                                                h1 = -(h2 + h3);
                                                                                f1 = f4;
                                                                            }
                                                                        } else if m
                                                                            == *CGlobals::Spe_Num_Mesh_PAO.offset(wan as isize)
                                                                                - 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_14923: {
                                                                                h3 = -(h1 + h2);
                                                                                f4 = f1;
                                                                            }
                                                                        }
                                                                        dum = f3 - f2;
                                                                        g1 = dum * dum1
                                                                            + (f2 - f1) * dum2;
                                                                        g2 = (f4 - f3) * dum3
                                                                            + dum * dum4;
                                                                        f = y22
                                                                            * (3.0f64 * f2
                                                                                + h2 * g1
                                                                                + (2.0f64 * f2
                                                                                    + h2 * g1)
                                                                                    * y2)
                                                                            + y12
                                                                                * (3.0f64 * f3
                                                                                    - h2 * g2
                                                                                    - (2.0f64
                                                                                        * f3
                                                                                        - h2 * g2)
                                                                                        * y1);
                                                                        df = 2.0f64 * y2 / h2
                                                                            * (3.0f64 * f2
                                                                                + h2 * g1
                                                                                + (2.0f64 * f2
                                                                                    + h2 * g1)
                                                                                    * y2)
                                                                            + y22
                                                                                * (2.0f64 * f2
                                                                                    + h2 * g1)
                                                                                / h2
                                                                            + 2.0f64 * y1 / h2
                                                                                * (3.0f64 * f3
                                                                                    - h2 * g2
                                                                                    - (2.0f64
                                                                                        * f3
                                                                                        - h2 * g2)
                                                                                        * y1)
                                                                            - y12
                                                                                * (2.0f64 * f3
                                                                                    - h2 * g2)
                                                                                / h2;
                                                                        if L0 == 0
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_14563: {
                                                                                a = 0.0f64;
                                                                                b = 0.5f64 * df
                                                                                    / rm;
                                                                                c = 0.0f64;
                                                                                d = f - b * rm * rm;
                                                                            }
                                                                        } else if L0 == 1
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_14566: {
                                                                                a = (rm * df - f)
                                                                                    / (2.0f64
                                                                                        * rm
                                                                                        * rm
                                                                                        * rm);
                                                                                b = 0.0f64;
                                                                                c = df
                                                                                    - 3.0f64
                                                                                        * a
                                                                                        * rm
                                                                                        * rm;
                                                                                d = 0.0f64;
                                                                            }
                                                                        } else {
                                                                            'port_c_scope_14567: {
                                                                                b = (3.0f64 * f
                                                                                    - rm * df)
                                                                                    / (rm * rm);
                                                                                a = (f - b
                                                                                    * rm
                                                                                    * rm)
                                                                                    / (rm
                                                                                        * rm
                                                                                        * rm);
                                                                                c = 0.0f64;
                                                                                d = 0.0f64;
                                                                            }
                                                                        }
                                                                        *(*RF
                                                                            .offset(L0 as isize))
                                                                        .offset(Mul0 as isize) =
                                                                            a * R * R * R
                                                                                + b * R * R
                                                                                + c * R
                                                                                + d;
                                                                    }
                                                                    Mul0 += 1;
                                                                }
                                                                }
                                                            }
                                                            L0 += 1;
                                                        }
                                                    }
                                                }
                                            } else {
                                                'port_c_scope_13905: {
                                                    loop {
                                                        'port_c_scope_14435: {
                                                            m = (mp_min + mp_max)
                                                                / 2 as ::core::ffi::c_int;
                                                            if *(*CGlobals::Spe_PAO_RV
                                                                .offset(wan as isize))
                                                            .offset(m as isize)
                                                                < R
                                                            {
                                                                mp_min = m;
                                                            } else {
                                                                mp_max = m;
                                                            }
                                                        }
                                                        if !(mp_max - mp_min
                                                            != 1 as ::core::ffi::c_int)
                                                        {
                                                            break;
                                                        }
                                                    }
                                                    m = mp_max;
                                                    h1 = *(*CGlobals::Spe_PAO_RV
                                                        .offset(wan as isize))
                                                    .offset((m - 1 as ::core::ffi::c_int) as isize)
                                                        - *(*CGlobals::Spe_PAO_RV
                                                            .offset(wan as isize))
                                                        .offset(
                                                            (m - 2 as ::core::ffi::c_int) as isize,
                                                        );
                                                    h2 = *(*CGlobals::Spe_PAO_RV
                                                        .offset(wan as isize))
                                                    .offset(m as isize)
                                                        - *(*CGlobals::Spe_PAO_RV
                                                            .offset(wan as isize))
                                                        .offset(
                                                            (m - 1 as ::core::ffi::c_int) as isize,
                                                        );
                                                    h3 = *(*CGlobals::Spe_PAO_RV
                                                        .offset(wan as isize))
                                                    .offset((m + 1 as ::core::ffi::c_int) as isize)
                                                        - *(*CGlobals::Spe_PAO_RV
                                                            .offset(wan as isize))
                                                        .offset(m as isize);
                                                    x1 = R - *(*CGlobals::Spe_PAO_RV
                                                        .offset(wan as isize))
                                                    .offset((m - 1 as ::core::ffi::c_int) as isize);
                                                    x2 = R - *(*CGlobals::Spe_PAO_RV
                                                        .offset(wan as isize))
                                                    .offset(m as isize);
                                                    y1 = x1 / h2;
                                                    y2 = x2 / h2;
                                                    y12 = y1 * y1;
                                                    y22 = y2 * y2;
                                                    dum = h1 + h2;
                                                    dum1 = h1 / h2 / dum;
                                                    dum2 = h2 / h1 / dum;
                                                    dum = h2 + h3;
                                                    dum3 = h2 / h3 / dum;
                                                    dum4 = h3 / h2 / dum;
                                                    'port_c_scope_13923: {
                                                        L0 = 0 as ::core::ffi::c_int;
                                                        while L0
                                                            <= *CGlobals::Spe_MaxL_Basis
                                                                .offset(wan as isize)
                                                        {
                                                            'port_c_scope_13927: {
                                                                'port_c_scope_13928: {
                                                                    Mul0 = 0 as ::core::ffi::c_int;
                                                                    while Mul0
                                                                    < *(*CGlobals::Spe_Num_Basis
                                                                        .offset(wan as isize))
                                                                    .offset(L0 as isize)
                                                                {
                                                                    'port_c_scope_13932: {
                                                                        f1 = *(*(*(*CGlobals::Spe_PAO_RWF.offset(wan as isize))
                                                                            .offset(L0 as isize))
                                                                            .offset(Mul0 as isize))
                                                                            .offset((m - 2 as ::core::ffi::c_int) as isize);
                                                                        f2 = *(*(*(*CGlobals::Spe_PAO_RWF.offset(wan as isize))
                                                                            .offset(L0 as isize))
                                                                            .offset(Mul0 as isize))
                                                                            .offset((m - 1 as ::core::ffi::c_int) as isize);
                                                                        f3 = *(*(*(*CGlobals::Spe_PAO_RWF
                                                                            .offset(
                                                                                wan as isize,
                                                                            ))
                                                                        .offset(L0 as isize))
                                                                        .offset(Mul0 as isize))
                                                                        .offset(m as isize);
                                                                        f4 = *(*(*(*CGlobals::Spe_PAO_RWF.offset(wan as isize))
                                                                            .offset(L0 as isize))
                                                                            .offset(Mul0 as isize))
                                                                            .offset((m + 1 as ::core::ffi::c_int) as isize);
                                                                        if m == 1 as ::core::ffi::c_int {
                                                                            'port_c_scope_14072: {
                                                                                h1 = -(h2 + h3);
                                                                                f1 = f4;
                                                                            }
                                                                        } else if m
                                                                            == *CGlobals::Spe_Num_Mesh_PAO.offset(wan as isize)
                                                                                - 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_14075: {
                                                                                h3 = -(h1 + h2);
                                                                                f4 = f1;
                                                                            }
                                                                        }
                                                                        dum = f3 - f2;
                                                                        g1 = dum * dum1
                                                                            + (f2 - f1) * dum2;
                                                                        g2 = (f4 - f3) * dum3
                                                                            + dum * dum4;
                                                                        f = y22
                                                                            * (3.0f64 * f2
                                                                                + h2 * g1
                                                                                + (2.0f64 * f2
                                                                                    + h2 * g1)
                                                                                    * y2)
                                                                            + y12
                                                                                * (3.0f64 * f3
                                                                                    - h2 * g2
                                                                                    - (2.0f64
                                                                                        * f3
                                                                                        - h2 * g2)
                                                                                        * y1);
                                                                        *(*RF
                                                                            .offset(L0 as isize))
                                                                        .offset(Mul0 as isize) = f;
                                                                    }
                                                                    Mul0 += 1;
                                                                }
                                                                }
                                                            }
                                                            L0 += 1;
                                                        }
                                                    }
                                                }
                                            }
                                            if po == 0 as ::core::ffi::c_int {
                                                'port_c_scope_13204: {
                                                    siQ = sin(Q);
                                                    coQ = cos(Q);
                                                    siP = sin(P);
                                                    coP = cos(P);
                                                    'port_c_scope_13209: {
                                                        L0 = 0 as ::core::ffi::c_int;
                                                        while L0
                                                            <= *CGlobals::Spe_MaxL_Basis
                                                                .offset(wan as isize)
                                                        {
                                                            'port_c_scope_13213: {
                                                                if L0 == 0 as ::core::ffi::c_int {
                                                                    'port_c_scope_13216: {
                                                                        *(*AF.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = 0.282094791773878f64;
                                                                    }
                                                                } else if L0
                                                                    == 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_13219: {
                                                                        dum = 0.48860251190292f64
                                                                            * siQ;
                                                                        *(*AF.offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = dum * coP;
                                                                        *(*AF.offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = dum * siP;
                                                                        *(*AF.offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = 0.48860251190292f64
                                                                            * coQ;
                                                                    }
                                                                } else if L0
                                                                    == 2 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_13222: {
                                                                        dum1 = siQ * siQ;
                                                                        dum2 = 1.09254843059208f64
                                                                            * siQ
                                                                            * coQ;
                                                                        *(*AF.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = 0.94617469575756f64
                                                                            * coQ
                                                                            * coQ
                                                                            - 0.31539156525252f64;
                                                                        *(*AF.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = 0.54627421529604f64
                                                                            * dum1
                                                                            * (1.0f64
                                                                                - 2.0f64
                                                                                    * siP
                                                                                    * siP);
                                                                        *(*AF.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = 1.09254843059208f64
                                                                            * dum1
                                                                            * siP
                                                                            * coP;
                                                                        *(*AF.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = dum2 * coP;
                                                                        *(*AF.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            4 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = dum2 * siP;
                                                                    }
                                                                } else if L0
                                                                    == 3 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_13225: {
                                                                        *(*AF.offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = 0.373176332590116f64
                                                                            * (5.0f64
                                                                                * coQ
                                                                                * coQ
                                                                                * coQ
                                                                                - 3.0f64 * coQ);
                                                                        *(*AF.offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = 0.457045799464466f64
                                                                            * coP
                                                                            * siQ
                                                                            * (5.0f64 * coQ * coQ
                                                                                - 1.0f64);
                                                                        *(*AF.offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = 0.457045799464466f64
                                                                            * siP
                                                                            * siQ
                                                                            * (5.0f64 * coQ * coQ
                                                                                - 1.0f64);
                                                                        *(*AF.offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = 1.44530572132028f64
                                                                            * siQ
                                                                            * siQ
                                                                            * coQ
                                                                            * (coP * coP
                                                                                - siP * siP);
                                                                        *(*AF.offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            4 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = 2.89061144264055f64
                                                                            * siQ
                                                                            * siQ
                                                                            * coQ
                                                                            * siP
                                                                            * coP;
                                                                        *(*AF.offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            5 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = 0.590043589926644f64
                                                                            * siQ
                                                                            * siQ
                                                                            * siQ
                                                                            * (4.0f64
                                                                                * coP
                                                                                * coP
                                                                                * coP
                                                                                - 3.0f64 * coP);
                                                                        *(*AF.offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            6 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = 0.590043589926644f64
                                                                            * siQ
                                                                            * siQ
                                                                            * siQ
                                                                            * (3.0f64 * siP
                                                                                - 4.0f64
                                                                                    * siP
                                                                                    * siP
                                                                                    * siP);
                                                                    }
                                                                } else if 4 as ::core::ffi::c_int
                                                                    <= L0
                                                                {
                                                                    'port_c_scope_13228: {
                                                                        'port_c_scope_13229: {
                                                                            m = -L0;
                                                                            while m <= L0 {
                                                                                'port_c_scope_13404: {
                                                                                    ComplexSH(
                                                                                    L0,
                                                                                    m,
                                                                                    Q,
                                                                                    P,
                                                                                    &raw mut *(&raw mut SH as *mut [::core::ffi::c_double; 2])
                                                                                        .offset((L0 + m) as isize) as *mut ::core::ffi::c_double,
                                                                                    &raw mut *(&raw mut dSHt as *mut [::core::ffi::c_double; 2])
                                                                                        .offset((L0 + m) as isize) as *mut ::core::ffi::c_double,
                                                                                    &raw mut *(&raw mut dSHp as *mut [::core::ffi::c_double; 2])
                                                                                        .offset((L0 + m) as isize) as *mut ::core::ffi::c_double,
                                                                                );
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                        'port_c_scope_13230: {
                                                                            i =
                                                                            0 as ::core::ffi::c_int;
                                                                            while i
                                                                            < L0 * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_13234: {
                                                                                sum0 = 0.0f64;
                                                                                sum1 = 0.0f64;
                                                                                'port_c_scope_13237: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j
                                                                                        < L0 * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                                                                                    {
                                                                                        'port_c_scope_13259: {
                                                                                            sum0
                                                                                                += CGlobals::Comp2Real[L0 as usize][i as usize][j as usize].r
                                                                                                    * SH[j as usize][0 as ::core::ffi::c_int as usize]
                                                                                                    - CGlobals::Comp2Real[L0 as usize][i as usize][j as usize].i
                                                                                                        * SH[j as usize][1 as ::core::ffi::c_int as usize];
                                                                                            sum1
                                                                                                += CGlobals::Comp2Real[L0 as usize][i as usize][j as usize].r
                                                                                                    * SH[j as usize][1 as ::core::ffi::c_int as usize]
                                                                                                    + CGlobals::Comp2Real[L0 as usize][i as usize][j as usize].i
                                                                                                        * SH[j as usize][0 as ::core::ffi::c_int as usize];
                                                                                        }
                                                                                        j += 1;
                                                                                    }
                                                                                }
                                                                                *(*AF.offset(L0 as isize)).offset(i as isize) = sum0
                                                                                    + sum1;
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            L0 += 1;
                                                        }
                                                    }
                                                }
                                            }
                                            i1 = -(1 as ::core::ffi::c_int);
                                            'port_c_scope_13110: {
                                                L0 = 0 as ::core::ffi::c_int;
                                                while L0
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(wan as isize)
                                                {
                                                    'port_c_scope_13114: {
                                                        'port_c_scope_13115: {
                                                            Mul0 = 0 as ::core::ffi::c_int;
                                                            while Mul0
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(wan as isize))
                                                                .offset(L0 as isize)
                                                            {
                                                                'port_c_scope_13119: {
                                                                    'port_c_scope_13120: {
                                                                        M0 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while M0 <= 2
                                                                            as ::core::ffi::c_int
                                                                            * L0
                                                                        {
                                                                            'port_c_scope_13124: {
                                                                                i1 += 1;
                                                                                *Chi0.offset(
                                                                                    i1 as isize,
                                                                                ) = *(*RF.offset(
                                                                                    L0 as isize,
                                                                                ))
                                                                                .offset(
                                                                                    Mul0 as isize,
                                                                                )
                                                                                    * *(*AF
                                                                                        .offset(
                                                                                        L0 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        M0 as isize,
                                                                                    );
                                                                            }
                                                                            M0 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                Mul0 += 1;
                                                            }
                                                        }
                                                    }
                                                    L0 += 1;
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_13080: {
                                            Get_Cnt_Orbitals(Mc_AN, x, y, z, Chi0);
                                        }
                                    }
                                    'port_c_scope_13042: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < NO0 {
                                            'port_c_scope_13046: {
                                                *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                    .offset(Nc as isize))
                                                .offset(i as isize) =
                                                    *Chi0.offset(i as isize) as Type_Orbs_Grid;
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                Nc += 1;
                            }
                        }
                        free(Chi0 as *mut ::core::ffi::c_void);
                        'port_c_scope_12947: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_12998: {
                                    free(*RF.offset(i as isize) as *mut ::core::ffi::c_void);
                                }
                                i += 1;
                            }
                        }
                        free(RF as *mut ::core::ffi::c_void);
                        'port_c_scope_12949: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_12961: {
                                    free(*AF.offset(i as isize) as *mut ::core::ffi::c_void);
                                }
                                i += 1;
                            }
                        }
                        free(AF as *mut ::core::ffi::c_void);
                    }
                });
                dtime(&raw mut Etime_atom);
                *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_9672: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_9701: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_9703: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_9707: {
                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            if *CGlobals::G2ID.offset(Gh_AN as isize) != myid {
                                'port_c_scope_9711: {
                                    Mh_AN = *CGlobals::F_G2M.offset(Gh_AN as isize);
                                    Rnh = *(*CGlobals::ncn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    if Cnt_kind == 0 as ::core::ffi::c_int {
                                        NO1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                    } else {
                                        NO1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                    }
                                    crate::port_openmp::parallel(&|| {
                                        // Original OpenMP private environment; join precedes the caller continuation.
                                        let mut OMPID: ::core::ffi::c_int = 0;
                                        let mut Nthrds: ::core::ffi::c_int = 0;
                                        let mut Nprocs: ::core::ffi::c_int = 0;
                                        let mut Nog: ::core::ffi::c_int = 0;
                                        let mut Nc: ::core::ffi::c_long = 0;
                                        let mut GNc: ::core::ffi::c_int = 0;
                                        let mut GRc: ::core::ffi::c_int = 0;
                                        let mut x: ::core::ffi::c_double = 0.;
                                        let mut y: ::core::ffi::c_double = 0.;
                                        let mut z: ::core::ffi::c_double = 0.;
                                        let mut j: ::core::ffi::c_int = 0;
                                        'port_c_scope_9716: {
                                            let mut Chi0: *mut ::core::ffi::c_double =
                                                ::core::ptr::null_mut::<::core::ffi::c_double>();
                                            let mut Cxyz0: [::core::ffi::c_double; 4] = [0.; 4];
                                            let mut RF: *mut *mut ::core::ffi::c_double =
                                                ::core::ptr::null_mut::<*mut ::core::ffi::c_double>(
                                                );
                                            let mut AF: *mut *mut ::core::ffi::c_double =
                                                ::core::ptr::null_mut::<*mut ::core::ffi::c_double>(
                                                );
                                            let mut i: ::core::ffi::c_int = 0;
                                            let mut L0: ::core::ffi::c_int = 0;
                                            let mut Mul0: ::core::ffi::c_int = 0;
                                            let mut M0: ::core::ffi::c_int = 0;
                                            let mut i1: ::core::ffi::c_int = 0;
                                            let mut S_coordinate: [::core::ffi::c_double; 3] =
                                                [0.; 3];
                                            let mut dum: ::core::ffi::c_double = 0.;
                                            let mut dum1: ::core::ffi::c_double = 0.;
                                            let mut dum2: ::core::ffi::c_double = 0.;
                                            let mut dum3: ::core::ffi::c_double = 0.;
                                            let mut dum4: ::core::ffi::c_double = 0.;
                                            let mut a: ::core::ffi::c_double = 0.;
                                            let mut b: ::core::ffi::c_double = 0.;
                                            let mut c: ::core::ffi::c_double = 0.;
                                            let mut d: ::core::ffi::c_double = 0.;
                                            let mut siQ: ::core::ffi::c_double = 0.;
                                            let mut coQ: ::core::ffi::c_double = 0.;
                                            let mut siP: ::core::ffi::c_double = 0.;
                                            let mut coP: ::core::ffi::c_double = 0.;
                                            let mut Q: ::core::ffi::c_double = 0.;
                                            let mut P: ::core::ffi::c_double = 0.;
                                            let mut R: ::core::ffi::c_double = 0.;
                                            let mut rm: ::core::ffi::c_double = 0.;
                                            let mut df: ::core::ffi::c_double = 0.;
                                            let mut sum0: ::core::ffi::c_double = 0.;
                                            let mut sum1: ::core::ffi::c_double = 0.;
                                            let mut SH: [[::core::ffi::c_double; 2];
                                                (Supported_MaxL * 2 + 1) as usize] =
                                                [[0.; 2]; (Supported_MaxL * 2 + 1) as usize];
                                            let mut dSHt: [[::core::ffi::c_double; 2];
                                                (Supported_MaxL * 2 + 1) as usize] =
                                                [[0.; 2]; (Supported_MaxL * 2 + 1) as usize];
                                            let mut dSHp: [[::core::ffi::c_double; 2];
                                                (Supported_MaxL * 2 + 1) as usize] =
                                                [[0.; 2]; (Supported_MaxL * 2 + 1) as usize];
                                            let mut mp_min: ::core::ffi::c_int = 0;
                                            let mut mp_max: ::core::ffi::c_int = 0;
                                            let mut m: ::core::ffi::c_int = 0;
                                            let mut po: ::core::ffi::c_int = 0;
                                            let mut wan: ::core::ffi::c_int = 0;
                                            let mut h1: ::core::ffi::c_double = 0.;
                                            let mut h2: ::core::ffi::c_double = 0.;
                                            let mut h3: ::core::ffi::c_double = 0.;
                                            let mut f1: ::core::ffi::c_double = 0.;
                                            let mut f2: ::core::ffi::c_double = 0.;
                                            let mut f3: ::core::ffi::c_double = 0.;
                                            let mut f4: ::core::ffi::c_double = 0.;
                                            let mut g1: ::core::ffi::c_double = 0.;
                                            let mut g2: ::core::ffi::c_double = 0.;
                                            let mut x1: ::core::ffi::c_double = 0.;
                                            let mut x2: ::core::ffi::c_double = 0.;
                                            let mut y1: ::core::ffi::c_double = 0.;
                                            let mut y2: ::core::ffi::c_double = 0.;
                                            let mut y12: ::core::ffi::c_double = 0.;
                                            let mut y22: ::core::ffi::c_double = 0.;
                                            let mut f: ::core::ffi::c_double = 0.;
                                            let mut r: ::core::ffi::c_double = 0.;
                                            let mut r1: ::core::ffi::c_double = 0.;
                                            let mut theta: ::core::ffi::c_double = 0.;
                                            let mut phi: ::core::ffi::c_double = 0.;
                                            let mut Min_r: ::core::ffi::c_double = 0.;
                                            Chi0 = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        CGlobals::List_YOUSO
                                                            [7 as ::core::ffi::c_int as usize]
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut ::core::ffi::c_double;
                                            RF =
                                                malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(
                                                            (CGlobals::List_YOUSO
                                                                [25 as ::core::ffi::c_int as usize]
                                                                + 1 as ::core::ffi::c_int)
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                            'port_c_scope_9735: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_12722: {
                                                        let fresh2 =
                                                            &raw mut *RF.offset(i as isize);
                                                        *fresh2 = malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    CGlobals::List_YOUSO[24
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            AF =
                                                malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(
                                                            (CGlobals::List_YOUSO
                                                                [25 as ::core::ffi::c_int as usize]
                                                                + 1 as ::core::ffi::c_int)
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                            'port_c_scope_9737: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_12659: {
                                                        let fresh3 =
                                                            &raw mut *AF.offset(i as isize);
                                                        *fresh3 = malloc(
                                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                            .wrapping_mul(
                                                                (2 as ::core::ffi::c_int
                                                                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                                                        + 1 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
                                                                    as size_t,
                                                            ),
                                                    ) as *mut ::core::ffi::c_double;
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            OMPID = omp_get_thread_num();
                                            Nthrds = omp_get_num_threads();
                                            Nprocs = omp_get_num_procs();
                                            'port_c_scope_9741: {
                                                Nog = OMPID
                                                    * *(*CGlobals::NumOLG.offset(Mc_AN as isize))
                                                        .offset(h_AN as isize)
                                                    / Nthrds;
                                                while Nog
                                                    < (OMPID + 1 as ::core::ffi::c_int)
                                                        * *(*CGlobals::NumOLG
                                                            .offset(Mc_AN as isize))
                                                        .offset(h_AN as isize)
                                                        / Nthrds
                                                {
                                                    'port_c_scope_9831: {
                                                        Nc = *(*(*CGlobals::GListTAtoms1
                                                            .offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(Nog as isize)
                                                            as ::core::ffi::c_long;
                                                        GNc = *(*CGlobals::GridListAtom
                                                            .offset(Mc_AN as isize))
                                                        .offset(Nc as isize);
                                                        GRc = *(*CGlobals::CellListAtom
                                                            .offset(Mc_AN as isize))
                                                        .offset(Nc as isize);
                                                        Get_Grid_XYZ(
                                                            GNc,
                                                            &raw mut Cxyz0
                                                                as *mut ::core::ffi::c_double,
                                                        );
                                                        x = Cxyz0[1 as ::core::ffi::c_int as usize]
                                                            + *(*CGlobals::atv
                                                                .offset(GRc as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                            - *(*CGlobals::Gxyz
                                                                .offset(Gh_AN as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                            - *(*CGlobals::atv
                                                                .offset(Rnh as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            );
                                                        y = Cxyz0[2 as ::core::ffi::c_int as usize]
                                                            + *(*CGlobals::atv
                                                                .offset(GRc as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                            - *(*CGlobals::Gxyz
                                                                .offset(Gh_AN as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                            - *(*CGlobals::atv
                                                                .offset(Rnh as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            );
                                                        z = Cxyz0[3 as ::core::ffi::c_int as usize]
                                                            + *(*CGlobals::atv
                                                                .offset(GRc as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            )
                                                            - *(*CGlobals::Gxyz
                                                                .offset(Gh_AN as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            )
                                                            - *(*CGlobals::atv
                                                                .offset(Rnh as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            );
                                                        if Cnt_kind == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_9885: {
                                                                wan = Hwan;
                                                                Min_r = 10e-15f64;
                                                                dum = x * x + y * y;
                                                                r = sqrt(dum + z * z);
                                                                r1 = sqrt(dum);
                                                                if Min_r <= r {
                                                                    'port_c_scope_12231: {
                                                                        if r < fabs(z) {
                                                                            dum1 = sgn(z) * 1.0f64;
                                                                        } else {
                                                                            dum1 = z / r;
                                                                        }
                                                                        theta = acos(dum1);
                                                                        if Min_r <= r1 {
                                                                            'port_c_scope_12248: {
                                                                                if 0.0f64 <= x {
                                                                                    'port_c_scope_12256: {
                                                                                        if r1
                                                                                            < fabs(
                                                                                                y,
                                                                                            )
                                                                                        {
                                                                                            dum1 = sgn(y) * 1.0f64;
                                                                                        } else {
                                                                                            dum1 = y
                                                                                            / r1;
                                                                                        }
                                                                                        phi = asin(
                                                                                            dum1,
                                                                                        );
                                                                                    }
                                                                                } else {
                                                                                    'port_c_scope_12257: {
                                                                                        if r1
                                                                                            < fabs(
                                                                                                y,
                                                                                            )
                                                                                        {
                                                                                            dum1 = sgn(y) * 1.0f64;
                                                                                        } else {
                                                                                            dum1 = y
                                                                                            / r1;
                                                                                        }
                                                                                        phi = PI
                                                                                        - asin(
                                                                                            dum1,
                                                                                        );
                                                                                    }
                                                                                }
                                                                            }
                                                                        } else {
                                                                            'port_c_scope_12249: {
                                                                                phi = 0.0f64;
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                    'port_c_scope_12232: {
                                                                        theta = 0.5f64 * PI;
                                                                        phi = 0.0f64;
                                                                    }
                                                                }
                                                                R = r;
                                                                Q = theta;
                                                                P = phi;
                                                                po = 0 as ::core::ffi::c_int;
                                                                mp_min = 0 as ::core::ffi::c_int;
                                                                mp_max = *CGlobals::Spe_Num_Mesh_PAO
                                                                    .offset(wan as isize)
                                                                    - 1 as ::core::ffi::c_int;
                                                                if *(*CGlobals::Spe_PAO_RV
                                                                    .offset(wan as isize))
                                                                .offset(
                                                                    (*CGlobals::Spe_Num_Mesh_PAO
                                                                        .offset(wan as isize)
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ) < R
                                                                {
                                                                    'port_c_scope_10729: {
                                                                        'port_c_scope_12127: {
                                                                            L0 =
                                                                            0 as ::core::ffi::c_int;
                                                                            while L0
                                                                            <= *CGlobals::Spe_MaxL_Basis
                                                                                .offset(
                                                                                    wan as isize,
                                                                                )
                                                                        {
                                                                            'port_c_scope_12135: {
                                                                                'port_c_scope_12136: {
                                                                                    Mul0 = 0 as ::core::ffi::c_int;
                                                                                    while Mul0
                                                                                        < *(*CGlobals::Spe_Num_Basis.offset(wan as isize))
                                                                                            .offset(L0 as isize)
                                                                                    {
                                                                                        'port_c_scope_12140: {
                                                                                            *(*RF.offset(L0 as isize)).offset(Mul0 as isize) = 0.0f64;
                                                                                        }
                                                                                        Mul0 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            L0 += 1;
                                                                        }
                                                                        }
                                                                        po =
                                                                            1 as ::core::ffi::c_int;
                                                                    }
                                                                } else if R
                                                                    < *(*CGlobals::Spe_PAO_RV
                                                                        .offset(wan as isize))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                {
                                                                    'port_c_scope_10732: {
                                                                        m = 4 as ::core::ffi::c_int;
                                                                        rm = *(*CGlobals::Spe_PAO_RV
                                                                        .offset(wan as isize))
                                                                    .offset(m as isize);
                                                                        h1 = *(*CGlobals::Spe_PAO_RV
                                                                        .offset(wan as isize))
                                                                    .offset(
                                                                        (m - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ) - *(*CGlobals::Spe_PAO_RV
                                                                        .offset(wan as isize))
                                                                    .offset(
                                                                        (m - 2
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    );
                                                                        h2 = *(*CGlobals::Spe_PAO_RV.offset(wan as isize))
                                                                        .offset(m as isize)
                                                                        - *(*CGlobals::Spe_PAO_RV.offset(wan as isize))
                                                                            .offset((m - 1 as ::core::ffi::c_int) as isize);
                                                                        h3 = *(*CGlobals::Spe_PAO_RV
                                                                        .offset(wan as isize))
                                                                    .offset(
                                                                        (m + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ) - *(*CGlobals::Spe_PAO_RV
                                                                        .offset(wan as isize))
                                                                    .offset(m as isize);
                                                                        x1 = rm - *(*CGlobals::Spe_PAO_RV
                                                                        .offset(wan as isize))
                                                                    .offset(
                                                                        (m - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    );
                                                                        x2 = rm
                                                                        - *(*CGlobals::Spe_PAO_RV.offset(
                                                                            wan as isize,
                                                                        ))
                                                                        .offset(m as isize);
                                                                        y1 = x1 / h2;
                                                                        y2 = x2 / h2;
                                                                        y12 = y1 * y1;
                                                                        y22 = y2 * y2;
                                                                        dum = h1 + h2;
                                                                        dum1 = h1 / h2 / dum;
                                                                        dum2 = h2 / h1 / dum;
                                                                        dum = h2 + h3;
                                                                        dum3 = h2 / h3 / dum;
                                                                        dum4 = h3 / h2 / dum;
                                                                        'port_c_scope_11325: {
                                                                            L0 =
                                                                            0 as ::core::ffi::c_int;
                                                                            while L0
                                                                            <= *CGlobals::Spe_MaxL_Basis
                                                                                .offset(
                                                                                    wan as isize,
                                                                                )
                                                                        {
                                                                            'port_c_scope_11329: {
                                                                                'port_c_scope_11330: {
                                                                                    Mul0 = 0 as ::core::ffi::c_int;
                                                                                    while Mul0
                                                                                        < *(*CGlobals::Spe_Num_Basis.offset(wan as isize))
                                                                                            .offset(L0 as isize)
                                                                                    {
                                                                                        'port_c_scope_11334: {
                                                                                            f1 = *(*(*(*CGlobals::Spe_PAO_RWF.offset(wan as isize))
                                                                                                .offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((m - 2 as ::core::ffi::c_int) as isize);
                                                                                            f2 = *(*(*(*CGlobals::Spe_PAO_RWF.offset(wan as isize))
                                                                                                .offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((m - 1 as ::core::ffi::c_int) as isize);
                                                                                            f3 = *(*(*(*CGlobals::Spe_PAO_RWF.offset(wan as isize))
                                                                                                .offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset(m as isize);
                                                                                            f4 = *(*(*(*CGlobals::Spe_PAO_RWF.offset(wan as isize))
                                                                                                .offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((m + 1 as ::core::ffi::c_int) as isize);
                                                                                            if m == 1 as ::core::ffi::c_int {
                                                                                                'port_c_scope_11748: {
                                                                                                    h1 = -(h2 + h3);
                                                                                                    f1 = f4;
                                                                                                }
                                                                                            } else if m
                                                                                                == *CGlobals::Spe_Num_Mesh_PAO.offset(wan as isize)
                                                                                                    - 1 as ::core::ffi::c_int
                                                                                            {
                                                                                                'port_c_scope_11751: {
                                                                                                    h3 = -(h1 + h2);
                                                                                                    f4 = f1;
                                                                                                }
                                                                                            }
                                                                                            dum = f3 - f2;
                                                                                            g1 = dum * dum1 + (f2 - f1) * dum2;
                                                                                            g2 = (f4 - f3) * dum3 + dum * dum4;
                                                                                            f = y22
                                                                                                * (3.0f64 * f2 + h2 * g1
                                                                                                    + (2.0f64 * f2 + h2 * g1) * y2)
                                                                                                + y12
                                                                                                    * (3.0f64 * f3 - h2 * g2
                                                                                                        - (2.0f64 * f3 - h2 * g2) * y1);
                                                                                            df = 2.0f64 * y2 / h2
                                                                                                * (3.0f64 * f2 + h2 * g1
                                                                                                    + (2.0f64 * f2 + h2 * g1) * y2)
                                                                                                + y22 * (2.0f64 * f2 + h2 * g1) / h2
                                                                                                + 2.0f64 * y1 / h2
                                                                                                    * (3.0f64 * f3 - h2 * g2
                                                                                                        - (2.0f64 * f3 - h2 * g2) * y1)
                                                                                                - y12 * (2.0f64 * f3 - h2 * g2) / h2;
                                                                                            if L0 == 0 as ::core::ffi::c_int {
                                                                                                'port_c_scope_11391: {
                                                                                                    a = 0.0f64;
                                                                                                    b = 0.5f64 * df / rm;
                                                                                                    c = 0.0f64;
                                                                                                    d = f - b * rm * rm;
                                                                                                }
                                                                                            } else if L0 == 1 as ::core::ffi::c_int {
                                                                                                'port_c_scope_11394: {
                                                                                                    a = (rm * df - f) / (2.0f64 * rm * rm * rm);
                                                                                                    b = 0.0f64;
                                                                                                    c = df - 3.0f64 * a * rm * rm;
                                                                                                    d = 0.0f64;
                                                                                                }
                                                                                            } else {
                                                                                                'port_c_scope_11395: {
                                                                                                    b = (3.0f64 * f - rm * df) / (rm * rm);
                                                                                                    a = (f - b * rm * rm) / (rm * rm * rm);
                                                                                                    c = 0.0f64;
                                                                                                    d = 0.0f64;
                                                                                                }
                                                                                            }
                                                                                            *(*RF.offset(L0 as isize)).offset(Mul0 as isize) = a
                                                                                                * R * R * R + b * R * R + c * R + d;
                                                                                        }
                                                                                        Mul0 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            L0 += 1;
                                                                        }
                                                                        }
                                                                    }
                                                                } else {
                                                                    'port_c_scope_10733: {
                                                                        loop {
                                                                            'port_c_scope_11263: {
                                                                                m = (mp_min + mp_max) / 2 as ::core::ffi::c_int;
                                                                                if *(*CGlobals::Spe_PAO_RV
                                                                                .offset(
                                                                                    wan as isize,
                                                                                ))
                                                                            .offset(m as isize)
                                                                                < R
                                                                            {
                                                                                mp_min = m;
                                                                            } else {
                                                                                mp_max = m;
                                                                            }
                                                                            }
                                                                            if !(mp_max - mp_min != 1 as ::core::ffi::c_int) {
                                                                            break;
                                                                        }
                                                                        }
                                                                        m = mp_max;
                                                                        h1 = *(*CGlobals::Spe_PAO_RV
                                                                        .offset(wan as isize))
                                                                    .offset(
                                                                        (m - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ) - *(*CGlobals::Spe_PAO_RV
                                                                        .offset(wan as isize))
                                                                    .offset(
                                                                        (m - 2
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    );
                                                                        h2 = *(*CGlobals::Spe_PAO_RV.offset(wan as isize))
                                                                        .offset(m as isize)
                                                                        - *(*CGlobals::Spe_PAO_RV.offset(wan as isize))
                                                                            .offset((m - 1 as ::core::ffi::c_int) as isize);
                                                                        h3 = *(*CGlobals::Spe_PAO_RV
                                                                        .offset(wan as isize))
                                                                    .offset(
                                                                        (m + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ) - *(*CGlobals::Spe_PAO_RV
                                                                        .offset(wan as isize))
                                                                    .offset(m as isize);
                                                                        x1 = R - *(*CGlobals::Spe_PAO_RV
                                                                        .offset(wan as isize))
                                                                    .offset(
                                                                        (m - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    );
                                                                        x2 = R
                                                                        - *(*CGlobals::Spe_PAO_RV.offset(
                                                                            wan as isize,
                                                                        ))
                                                                        .offset(m as isize);
                                                                        y1 = x1 / h2;
                                                                        y2 = x2 / h2;
                                                                        y12 = y1 * y1;
                                                                        y22 = y2 * y2;
                                                                        dum = h1 + h2;
                                                                        dum1 = h1 / h2 / dum;
                                                                        dum2 = h2 / h1 / dum;
                                                                        dum = h2 + h3;
                                                                        dum3 = h2 / h3 / dum;
                                                                        dum4 = h3 / h2 / dum;
                                                                        'port_c_scope_10751: {
                                                                            L0 =
                                                                            0 as ::core::ffi::c_int;
                                                                            while L0
                                                                            <= *CGlobals::Spe_MaxL_Basis
                                                                                .offset(
                                                                                    wan as isize,
                                                                                )
                                                                        {
                                                                            'port_c_scope_10755: {
                                                                                'port_c_scope_10756: {
                                                                                    Mul0 = 0 as ::core::ffi::c_int;
                                                                                    while Mul0
                                                                                        < *(*CGlobals::Spe_Num_Basis.offset(wan as isize))
                                                                                            .offset(L0 as isize)
                                                                                    {
                                                                                        'port_c_scope_10760: {
                                                                                            f1 = *(*(*(*CGlobals::Spe_PAO_RWF.offset(wan as isize))
                                                                                                .offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((m - 2 as ::core::ffi::c_int) as isize);
                                                                                            f2 = *(*(*(*CGlobals::Spe_PAO_RWF.offset(wan as isize))
                                                                                                .offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((m - 1 as ::core::ffi::c_int) as isize);
                                                                                            f3 = *(*(*(*CGlobals::Spe_PAO_RWF.offset(wan as isize))
                                                                                                .offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset(m as isize);
                                                                                            f4 = *(*(*(*CGlobals::Spe_PAO_RWF.offset(wan as isize))
                                                                                                .offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((m + 1 as ::core::ffi::c_int) as isize);
                                                                                            if m == 1 as ::core::ffi::c_int {
                                                                                                'port_c_scope_10900: {
                                                                                                    h1 = -(h2 + h3);
                                                                                                    f1 = f4;
                                                                                                }
                                                                                            } else if m
                                                                                                == *CGlobals::Spe_Num_Mesh_PAO.offset(wan as isize)
                                                                                                    - 1 as ::core::ffi::c_int
                                                                                            {
                                                                                                'port_c_scope_10903: {
                                                                                                    h3 = -(h1 + h2);
                                                                                                    f4 = f1;
                                                                                                }
                                                                                            }
                                                                                            dum = f3 - f2;
                                                                                            g1 = dum * dum1 + (f2 - f1) * dum2;
                                                                                            g2 = (f4 - f3) * dum3 + dum * dum4;
                                                                                            f = y22
                                                                                                * (3.0f64 * f2 + h2 * g1
                                                                                                    + (2.0f64 * f2 + h2 * g1) * y2)
                                                                                                + y12
                                                                                                    * (3.0f64 * f3 - h2 * g2
                                                                                                        - (2.0f64 * f3 - h2 * g2) * y1);
                                                                                            *(*RF.offset(L0 as isize)).offset(Mul0 as isize) = f;
                                                                                        }
                                                                                        Mul0 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            L0 += 1;
                                                                        }
                                                                        }
                                                                    }
                                                                }
                                                                if po == 0 as ::core::ffi::c_int {
                                                                    'port_c_scope_10015: {
                                                                        siQ = sin(Q);
                                                                        coQ = cos(Q);
                                                                        siP = sin(P);
                                                                        coP = cos(P);
                                                                        'port_c_scope_10020: {
                                                                            L0 =
                                                                            0 as ::core::ffi::c_int;
                                                                            while L0
                                                                            <= *CGlobals::Spe_MaxL_Basis
                                                                                .offset(
                                                                                    wan as isize,
                                                                                )
                                                                        {
                                                                            'port_c_scope_10024: {
                                                                                if L0 == 0 as ::core::ffi::c_int {
                                                                                    'port_c_scope_10027: {
                                                                                        *(*AF.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize) = 0.282094791773878f64;
                                                                                    }
                                                                                } else if L0 == 1 as ::core::ffi::c_int {
                                                                                    'port_c_scope_10030: {
                                                                                        dum = 0.48860251190292f64 * siQ;
                                                                                        *(*AF.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize) = dum * coP;
                                                                                        *(*AF.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize) = dum * siP;
                                                                                        *(*AF.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize) = 0.48860251190292f64
                                                                                            * coQ;
                                                                                    }
                                                                                } else if L0 == 2 as ::core::ffi::c_int {
                                                                                    'port_c_scope_10033: {
                                                                                        dum1 = siQ * siQ;
                                                                                        dum2 = 1.09254843059208f64 * siQ * coQ;
                                                                                        *(*AF.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize) = 0.94617469575756f64
                                                                                            * coQ * coQ - 0.31539156525252f64;
                                                                                        *(*AF.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize) = 0.54627421529604f64
                                                                                            * dum1 * (1.0f64 - 2.0f64 * siP * siP);
                                                                                        *(*AF.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize) = 1.09254843059208f64
                                                                                            * dum1 * siP * coP;
                                                                                        *(*AF.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(3 as ::core::ffi::c_int as isize) = dum2 * coP;
                                                                                        *(*AF.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(4 as ::core::ffi::c_int as isize) = dum2 * siP;
                                                                                    }
                                                                                } else if L0 == 3 as ::core::ffi::c_int {
                                                                                    'port_c_scope_10036: {
                                                                                        *(*AF.offset(3 as ::core::ffi::c_int as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize) = 0.373176332590116f64
                                                                                            * (5.0f64 * coQ * coQ * coQ - 3.0f64 * coQ);
                                                                                        *(*AF.offset(3 as ::core::ffi::c_int as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize) = 0.457045799464466f64
                                                                                            * coP * siQ * (5.0f64 * coQ * coQ - 1.0f64);
                                                                                        *(*AF.offset(3 as ::core::ffi::c_int as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize) = 0.457045799464466f64
                                                                                            * siP * siQ * (5.0f64 * coQ * coQ - 1.0f64);
                                                                                        *(*AF.offset(3 as ::core::ffi::c_int as isize))
                                                                                            .offset(3 as ::core::ffi::c_int as isize) = 1.44530572132028f64
                                                                                            * siQ * siQ * coQ * (coP * coP - siP * siP);
                                                                                        *(*AF.offset(3 as ::core::ffi::c_int as isize))
                                                                                            .offset(4 as ::core::ffi::c_int as isize) = 2.89061144264055f64
                                                                                            * siQ * siQ * coQ * siP * coP;
                                                                                        *(*AF.offset(3 as ::core::ffi::c_int as isize))
                                                                                            .offset(5 as ::core::ffi::c_int as isize) = 0.590043589926644f64
                                                                                            * siQ * siQ * siQ
                                                                                            * (4.0f64 * coP * coP * coP - 3.0f64 * coP);
                                                                                        *(*AF.offset(3 as ::core::ffi::c_int as isize))
                                                                                            .offset(6 as ::core::ffi::c_int as isize) = 0.590043589926644f64
                                                                                            * siQ * siQ * siQ
                                                                                            * (3.0f64 * siP - 4.0f64 * siP * siP * siP);
                                                                                    }
                                                                                } else if 4 as ::core::ffi::c_int <= L0 {
                                                                                    'port_c_scope_10039: {
                                                                                        'port_c_scope_10040: {
                                                                                            m = -L0;
                                                                                            while m <= L0 {
                                                                                                'port_c_scope_10219: {
                                                                                                    ComplexSH(
                                                                                                        L0,
                                                                                                        m,
                                                                                                        Q,
                                                                                                        P,
                                                                                                        &raw mut *(&raw mut SH as *mut [::core::ffi::c_double; 2])
                                                                                                            .offset((L0 + m) as isize)
                                                                                                            as *mut ::core::ffi::c_double,
                                                                                                        &raw mut *(&raw mut dSHt
                                                                                                            as *mut [::core::ffi::c_double; 2])
                                                                                                            .offset((L0 + m) as isize)
                                                                                                            as *mut ::core::ffi::c_double,
                                                                                                        &raw mut *(&raw mut dSHp
                                                                                                            as *mut [::core::ffi::c_double; 2])
                                                                                                            .offset((L0 + m) as isize) as *mut ::core::ffi::c_double,
                                                                                                    );
                                                                                                }
                                                                                                m += 1;
                                                                                            }
                                                                                        }
                                                                                        'port_c_scope_10041: {
                                                                                            i = 0 as ::core::ffi::c_int;
                                                                                            while i
                                                                                                < L0 * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                                                                                            {
                                                                                                'port_c_scope_10045: {
                                                                                                    sum0 = 0.0f64;
                                                                                                    sum1 = 0.0f64;
                                                                                                    'port_c_scope_10048: {
                                                                                                        j = 0 as ::core::ffi::c_int;
                                                                                                        while j
                                                                                                            < L0 * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                                                                                                        {
                                                                                                            'port_c_scope_10070: {
                                                                                                                sum0
                                                                                                                    += CGlobals::Comp2Real[L0 as usize][i as usize][j as usize].r
                                                                                                                        * SH[j as usize][0 as ::core::ffi::c_int as usize]
                                                                                                                        - CGlobals::Comp2Real[L0 as usize][i as usize][j as usize].i
                                                                                                                            * SH[j as usize][1 as ::core::ffi::c_int as usize];
                                                                                                                sum1
                                                                                                                    += CGlobals::Comp2Real[L0 as usize][i as usize][j as usize].r
                                                                                                                        * SH[j as usize][1 as ::core::ffi::c_int as usize]
                                                                                                                        + CGlobals::Comp2Real[L0 as usize][i as usize][j as usize].i
                                                                                                                            * SH[j as usize][0 as ::core::ffi::c_int as usize];
                                                                                                            }
                                                                                                            j += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    *(*AF.offset(L0 as isize)).offset(i as isize) = sum0
                                                                                                        + sum1;
                                                                                                }
                                                                                                i += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                            L0 += 1;
                                                                        }
                                                                        }
                                                                    }
                                                                }
                                                                i1 = -(1 as ::core::ffi::c_int);
                                                                'port_c_scope_9921: {
                                                                    L0 = 0 as ::core::ffi::c_int;
                                                                    while L0
                                                                        <= *CGlobals::Spe_MaxL_Basis
                                                                            .offset(wan as isize)
                                                                    {
                                                                        'port_c_scope_9925: {
                                                                            'port_c_scope_9926: {
                                                                                Mul0 = 0 as ::core::ffi::c_int;
                                                                                while Mul0
                                                                                < *(*CGlobals::Spe_Num_Basis
                                                                                    .offset(
                                                                                    wan as isize,
                                                                                ))
                                                                                .offset(
                                                                                    L0 as isize,
                                                                                )
                                                                            {
                                                                                'port_c_scope_9930: {
                                                                                    'port_c_scope_9931: {
                                                                                        M0 = 0 as ::core::ffi::c_int;
                                                                                        while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                                                            'port_c_scope_9935: {
                                                                                                i1 += 1;
                                                                                                *Chi0.offset(i1 as isize) = *(*RF
                                                                                                    .offset(L0 as isize))
                                                                                                    .offset(Mul0 as isize)
                                                                                                    * *(*AF.offset(L0 as isize)).offset(M0 as isize);
                                                                                            }
                                                                                            M0 += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                Mul0 += 1;
                                                                            }
                                                                            }
                                                                        }
                                                                        L0 += 1;
                                                                    }
                                                                }
                                                            }
                                                        } else {
                                                            'port_c_scope_9886: {
                                                                Get_Cnt_Orbitals(
                                                                    Mh_AN, x, y, z, Chi0,
                                                                );
                                                            }
                                                        }
                                                        'port_c_scope_9840: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < NO1 {
                                                                'port_c_scope_9844: {
                                                                    *(*(*(*CGlobals::Orbs_Grid_FNAN
                                                                    .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(Nog as isize))
                                                                .offset(j as isize) = *Chi0
                                                                    .offset(j as isize)
                                                                    as Type_Orbs_Grid;
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                    Nog += 1;
                                                }
                                            }
                                            free(Chi0 as *mut ::core::ffi::c_void);
                                            'port_c_scope_9743: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_9795: {
                                                        free(*RF.offset(i as isize)
                                                            as *mut ::core::ffi::c_void);
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            free(RF as *mut ::core::ffi::c_void);
                                            'port_c_scope_9745: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_9758: {
                                                        free(*AF.offset(i as isize)
                                                            as *mut ::core::ffi::c_void);
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            free(AF as *mut ::core::ffi::c_void);
                                        }
                                    });
                                }
                            }
                        }
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, EXX_t, MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut mpi_comm_level1: MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_COMM_WORLD1: MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut SpeName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut SpeBasis: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut SpeBasisName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut SpeVPS: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_AtomicMass: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_MaxL_Basis: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_Basis: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EH0_scaling: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SO_factor: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Basis: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hund_J_Basis: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Nonzero_UJ: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Coulomb_Array: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut AMF_Array: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Bessel_j_Array0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Bessel_h_Array0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OrbPol_flag: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GxyzHistoryIn: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GxyzHistoryR: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut His_Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut atom_Fixed_XYZ: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitN_USpin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitN_DSpin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitMagneticMoment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Angle0_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Angle1_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitAngle0_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitAngle1_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Angle0_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Angle1_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OrbitalMoment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_SpinAngle: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut InitAngle0_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitAngle1_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Orbital_Moment_XYZ: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_OrbitalAngle: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut WhatSpecies: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GridN_Atom: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NormK: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Atom_Cut1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Core_Charge: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TGN_EH0: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dv_EH0: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_Mesh_VPS: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_Mesh_PAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_VPS_Pro: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_RVPS: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_LMAX: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_Mul: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_WhatAtom: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_NO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_CNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ONAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut natn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut natn_onan: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dis: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Arho_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Arho_EH0_Orb: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wt_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut atv: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ratv: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atv_ijk: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_XV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_RV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Atomic_Den: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Atomic_Den2: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_RWF: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_RF_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VPS_XV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VPS_RV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Vna: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VH_Atom: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Atomic_PCC: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VNL: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VNLE: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VPS_List: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_NLRF_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GListTAtoms1: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GListTAtoms2: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GridListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CellListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MGridListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Density_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Density_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Density_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ADensity_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PCCDensity_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PCCDensity_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vxc_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vxc_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vxc_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RefVxc_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RefVxc_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VEF_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VEF_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dVHart_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dVHart_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dVHart_Periodic_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Density_Periodic_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vpot_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vpot_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ReVKSk: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ImVKSk: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Residual_ReVKSk: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Residual_ImVKSk: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Orbs_Grid: *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub(super) static mut COrbs_Grid: *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub(super) static mut Orbs_Grid_FNAN: *mut *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNOs_Num_predefined: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_AO: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Num_predefined: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_file_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_file_MOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Coef: *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_MOs_Group: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_MOs: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Charge: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Energy: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntH0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iCntHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HCH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHCH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_L: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_p: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_CH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntOLP: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HisH1: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HisH2: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ResidualH1: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ResidualH2: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_Hub: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHNL0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntDS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_Zeeman_NCO: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_DecMulP: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Partial_DM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_onsite: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut v_eff: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NC_OcpN: *mut *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut NC_v_eff: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ResidualDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iResidualDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut S12: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NumOLG: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RNUM: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RNUM2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_T_k_op: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HOMOs_Coef: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut LUMOs_Coef: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Specified_Num: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Trans_Orbital: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_OpenCore_flag: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Spe2Ban: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Bulk_Num_HOMOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Bulk_Num_LUMOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Bulk_HOMO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CntCoes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntCoes_Species: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntOrb_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut EV_S: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut IEV_S: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut VPS_j_dependency: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Projector_VNA: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_proj_ene: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VNA_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_CrudeVNA_Bessel: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_ProductRF_Bessel:
            *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HVNA: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA;
    }
    unsafe extern "C" {
        pub(super) static mut CntDS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA;
    }
    unsafe extern "C" {
        pub(super) static mut HVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HVNA3: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntHVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntHVNA3: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Krylov_U: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut First_Moment_EC: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Second_Moment_EC: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut EC_matrix: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scale_rc_EKC: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InvHessian: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hessian: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEkin: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEv: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEcon: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEscc: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEvdw: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_spin: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_orbital: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut QAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO1_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut QAO2_coes: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut pre_spin_moment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_XMCD: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GL_Abscissae: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut GL_Weight: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Abscissae: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Weight: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Abscissae: [::core::ffi::c_double; 152];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Weight: [::core::ffi::c_double; 152];
    }
    unsafe extern "C" {
        pub(super) static mut GL_NormK: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut Atom_Symbol: [[::core::ffi::c_char; 4]; 104];
    }
    unsafe extern "C" {
        pub(super) static mut Atom_Weight: [::core::ffi::c_double; 104];
    }
    unsafe extern "C" {
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut init_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Right_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Left_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Stress_Tensor: [::core::ffi::c_double; 9];
    }
    unsafe extern "C" {
        pub(super) static mut UpV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_applied_pressure: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_applied_pressure_flag: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut Number_of_Electrons_Species_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Number_of_Electrons_Species: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut dipole_moment: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut TempPara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucore: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uhub: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uef: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Kerker_factor: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMoment: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomenty: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SD_step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_EvsLattice_Step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Restart_Spin_Angle_Theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Restart_Spin_Angle_Phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_EvsLattice_flag: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut MD_OutABC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Comp2Real: [[[dcomplex; 31]; 31]; 15];
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PresW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempTol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NPT_WV_F0: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut LatticeRestriction: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_AtGr: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atnum_AtGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AtomGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Temp_AtGr: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RandomF: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FricFac: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GB_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut alloc_first: [::core::ffi::c_int; 50];
    }
    unsafe extern "C" {
        pub(super) static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GeoOpt_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OutData_bin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNOs_Num_predefined_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut coordinates_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unitvector_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rediagonalize_flag_overlap_matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rediagonalize_flag_overlap_matrix_ELPA1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CntOrb_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CntOrb_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_non_eq_kpt: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut way_of_kpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut pop_anal_aow_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_dclno_threading: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EC_Sub_Dim: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Energy_Decomposition_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Exc0_correction_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
    }
    unsafe extern "C" {
        pub(super) static mut PreNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Runtest_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut E_Field_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Simple_InitCnt: [::core::ffi::c_int; 10];
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Extrapolated_Charge_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NEB_Num_Images: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut neb_type_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NEB_Spring_Const: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut SO_factor_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Leb_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Fixed_XYZ: [[::core::ffi::c_int; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_orbitals_sidx: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_orbitals_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CompTime: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filepath: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut command: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut ref_diff_charge_filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut restart_filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut DFT_DATA_PATH: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut Oopt_NormD: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SD_scaling: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SD_scaling_user: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_V: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mag_Field_Orbital: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mag_Field_Spin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut scf_fixed_origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut F_dVHart_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dftD_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Energy_Decomposition: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_WindowF_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_Erange: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut COHP_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_num_pairs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Orbital: [::core::ffi::c_char; 40];
    }
    unsafe extern "C" {
        pub(super) static mut base_core_hole_penalty_value: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Shortest_CellVec: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xanes_gs_file: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut xanes_gs_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut xanes_calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HOMO_XANES: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ChemP_XANES: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut xanes_energy_range: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmcd_calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cal_partial_charge: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ene_win_partial_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Band_Nkpath: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kPathUnit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_UnitCell: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Band_N_perpath: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kpath: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kname: *mut *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut DosGauss_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dos_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DosGauss_Num_Mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DosGauss_Width: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Dos_Erange: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Dos_Kgrid: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut fermisurfer_output: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut E_Field: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_new: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_near: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Top: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_JOB_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_DM_Snd_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Rcv_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Rcv_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_ONAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GD_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GA_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Sigma_EGAC: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut fGD_EGAC: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_spawn_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_spawn_stream: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Func_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Func_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Outer_Window_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Outer_Window_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Inner_Window_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Inner_Window_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Initial_Guess: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Num_Kinds_Projectors: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Wannier_Template_Projectors: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_MaxShells: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Minimizing_Max_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_ProSpeName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_ProName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Guide: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Pos: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_X_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Z_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Num_Pro: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_ProName2Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_NumL_Pro: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut WannierPro2SpeciesNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_Int_Bands: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_MLWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Dis_Mixing_Para: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Dis_Conv_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Dis_SCF_Max_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Scheme: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Secant_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_StepLength: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Secant_StepLength: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Conv_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_kmesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Readin_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Readin_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Euler_Rotation_Angle: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_RotMat_for_Real_Func:
            *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Select_Matrix: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Projector_Hybridize_Matrix:
            *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_Erange_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_Erange_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_smearing_kBT0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_smearing_kBT1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_smearing_bound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier90_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier90_CWF_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nrank_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ng1_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut slater_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut J: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_spe: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_mul: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_l: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_cut: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut lambda: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_ID1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_WD1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World_StartID1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_CommWD1_DCLNO: *mut MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut myworld1_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Comm_World1_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_ID2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_WD2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World_StartID2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_CommWD2_DCLNO: *mut MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut myworld2_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Comm_World2_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_only: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_NBO_FCenter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_FCenter: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_NHOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_NHO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_NBO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NHO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_SmallCell_Switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_Occ_or_Ryd: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_SmallCellFrac: [[::core::ffi::c_double; 3]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut NAO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2ID: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Species_Top: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Species_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num_WK: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num_WK: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Rcv_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_DS_NL_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_DS_NL_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_HFS_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_HFS_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_G2M: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_G2M: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_MAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_GAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pro_Snd_GAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pro_Snd_MAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pro_Snd_LAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pro_Snd_LAtom2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_A2B: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_A2B: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_A2B: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_A2B: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B2D: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B2D: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B2D: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B2D: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B_AB2CA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B_AB2CA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B_AB2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B_CA2CB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B_AB2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B_CA2CB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B_AB2CA: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B_AB2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B_AB2CA: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B_AB2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B_CA2CB: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B_CA2CB: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B_AB2CA_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B_AB2CA_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B_AB2CA_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B_AB2CA_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B_CA2CB_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B_CA2CB_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B_CA2CB_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B_CA2CB_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B2C_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B2C_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B2C_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B2C_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B2D_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B2D_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B2D_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B2D_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut time_per_atom: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_SNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MSpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid2_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid1_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_Max_NumGridB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B_AB2CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B_AB2CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B_AB2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B_AB2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B_CA2CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B_CA2CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_wall_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_direction: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut iESM: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut V_ESM: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_wall_height: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_wall_position: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_buffer_range: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Arti_Force: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Arti_Grad: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dftD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unit_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut maxn_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut beta_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut scal6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut C6_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RvdW_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut C6ij_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Rsum_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut n1_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n2_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n3_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut version_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD3_damp_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k3_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut sr6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut sr8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut alp6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut alp8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut r0ab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut a1_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut a2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut r2r4_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut r2r4ab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut cncut_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut n1_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n2_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n3_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut maxcn_dftD: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut C6ab_dftD: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcov_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcovab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_abc: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_origin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_mapN2n: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_lbound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_ubound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_electronic_band: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_nkpts: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_kpoint_name: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_path_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_Nkpath: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_N_perpath: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_kpath: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_kname: *mut *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut flag_unfold_origin: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut descS: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descC: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut descS2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descC2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF1: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF3: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF4: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF5: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut scf_convergence_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Global_Cnt_kind: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_freq_grid_number: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_max_unoccupied_state: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_FWHM: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_AddMaxE: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_max_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_min_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis_energy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis_cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Shift_ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_approach: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_printk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpox: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpoy: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpoz: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iH_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpox_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpoy_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpoz_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MME_allorb: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut g_exx: *mut EXX_t;
    }
}

#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_request_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct EXX_Struct {
    _private: [u8; 0],
}
