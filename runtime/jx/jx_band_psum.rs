// Original source: source/jx_band_psum.c.
// /*
// Calculation of exchange coupling constant J_{ij} between periodic images of atoms i and j.
// Refer to arXiv:1907.08341 for details.
// */
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;

    fn MPI_Allreduce(
        sendbuf: *const ::core::ffi::c_void,
        recvbuf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        op: MPI_Op,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn matmul_dcomplex_lapack(
        typeA: *mut ::core::ffi::c_char,
        typeB: *mut ::core::ffi::c_char,
        m: ::core::ffi::c_int,
        n: ::core::ffi::c_int,
        k: ::core::ffi::c_int,
        A_2d: *mut *mut dcomplex,
        B_2d: *mut *mut dcomplex,
        C_2d: *mut *mut dcomplex,
    );
    fn Overlap_Band(
        OLP: *mut *mut *mut *mut ::core::ffi::c_double,
        S: *mut *mut dcomplex,
        MP: *mut ::core::ffi::c_int,
        k1: ::core::ffi::c_double,
        k2: ::core::ffi::c_double,
        k3: ::core::ffi::c_double,
    );
    fn Hamiltonian_Band(
        RH: *mut *mut *mut *mut ::core::ffi::c_double,
        H: *mut *mut dcomplex,
        MP: *mut ::core::ffi::c_int,
        k1: ::core::ffi::c_double,
        k2: ::core::ffi::c_double,
        k3: ::core::ffi::c_double,
    );
    fn dtime(t: *mut ::core::ffi::c_double);
    fn gen_eigval_herm(
        A: *mut *mut dcomplex,
        B: *mut *mut dcomplex,
        V: *mut ::core::ffi::c_double,
        N: ::core::ffi::c_int,
    );
    fn dcplx_basis_transformation(
        num: ::core::ffi::c_int,
        trns_mat_1: *mut *mut dcomplex,
        mat: *mut *mut dcomplex,
        trns_mat_2: *mut *mut dcomplex,
    );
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
pub type MPI_Comm = *mut ompi_communicator_t;
pub type MPI_Datatype = *mut ompi_datatype_t;
pub type MPI_Op = *mut ompi_op_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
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

#[no_mangle]
pub unsafe extern "C" fn Jij_band_psum(mut comm1: MPI_Comm) {
    let mut id_ij_each: ::core::ffi::c_int = 0;
    let mut id_bunch: ::core::ffi::c_int = 0;
    let mut id_ij_total: ::core::ffi::c_int = 0;
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut k: ::core::ffi::c_int = 0;
    static mut l: ::core::ffi::c_int = 0;
    static mut n: ::core::ffi::c_int = 0;
    static mut ct_AN: ::core::ffi::c_int = 0;
    static mut h_AN: ::core::ffi::c_int = 0;
    static mut Gh_AN: ::core::ffi::c_int = 0;
    static mut TNO1: ::core::ffi::c_int = 0;
    static mut TNO2: ::core::ffi::c_int = 0;
    static mut spin: ::core::ffi::c_int = 0;
    static mut Rn: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut T_NumOrbs: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
    let mut kprocs: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut KGrids: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut JrTk: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut JiTk: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    static mut ij: ::core::ffi::c_int = 0;
    static mut ik: ::core::ffi::c_int = 0;
    static mut knum_switch: ::core::ffi::c_int = 0;
    static mut k1: ::core::ffi::c_double = 0.;
    static mut k2: ::core::ffi::c_double = 0.;
    static mut k3: ::core::ffi::c_double = 0.;
    static mut H: *mut *mut dcomplex = ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    static mut S: *mut *mut dcomplex = ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    static mut vec_eig: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    static mut OLP_eigen_cut: ::core::ffi::c_double = 1.0e-10f64;
    static mut MP_1st: ::core::ffi::c_int = 0;
    static mut MP_2nd: ::core::ffi::c_int = 0;
    static mut id_1st: ::core::ffi::c_int = 0;
    static mut id_2nd: ::core::ffi::c_int = 0;
    static mut NumOrbs_1st: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    static mut NumOrbs_2nd: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    static mut dH_1st: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    static mut dH_2nd: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    static mut val_eig: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    static mut vec_eig_1st: *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut *mut dcomplex>() as *mut *mut *mut *mut *mut dcomplex;
    static mut vec_eig_2nd: *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut *mut dcomplex>() as *mut *mut *mut *mut *mut dcomplex;
    static mut Jr_sum: ::core::ffi::c_double = 0.;
    static mut Ji_sum: ::core::ffi::c_double = 0.;
    static mut Jr_node: ::core::ffi::c_double = 0.;
    static mut Ji_node: ::core::ffi::c_double = 0.;
    static mut Jk_i: ::core::ffi::c_double = 0.;
    static mut Jk_r: ::core::ffi::c_double = 0.;
    static mut J_ij: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut time_start: ::core::ffi::c_double = 0.;
    static mut time_eig: ::core::ffi::c_double = 0.;
    static mut time_Jij: ::core::ffi::c_double = 0.;
    static mut dt_eig: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut dt_Jij: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    MPI_Comm_size(comm1, &raw mut numprocs);
    MPI_Comm_rank(comm1, &raw mut myid);
    NumOrbs_1st = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut ::core::ffi::c_int;
    NumOrbs_2nd = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut ::core::ffi::c_int;
    dH_1st = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut *mut *mut dcomplex;
    dH_2nd = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut *mut *mut dcomplex;
    vec_eig_1st = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut *mut *mut *mut *mut dcomplex;
    vec_eig_2nd = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut *mut *mut *mut *mut dcomplex;
    J_ij = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut ::core::ffi::c_double;
    dt_eig = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut ::core::ffi::c_double;
    dt_Jij = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut ::core::ffi::c_double;
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    T_NumOrbs = 0 as ::core::ffi::c_int;
    'port_c_scope_10239: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            'port_c_scope_14645: {
                ct_AN = i + 1 as ::core::ffi::c_int;
                *MP.offset((i + 1 as ::core::ffi::c_int) as isize) =
                    T_NumOrbs + 1 as ::core::ffi::c_int;
                T_NumOrbs = T_NumOrbs + *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
            }
            i += 1;
        }
    }
    KGrids = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
            (CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                / numprocs
                + 1 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10241: {
        kprocs = 0 as ::core::ffi::c_int;
        while kprocs
            < CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                / numprocs
                + 1 as ::core::ffi::c_int
        {
            'port_c_scope_14566: {
                let fresh0 = &raw mut *KGrids.offset(kprocs as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            kprocs += 1;
        }
    }
    kloop = -(1 as ::core::ffi::c_int);
    'port_c_scope_10243: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_14399: {
                'port_c_scope_14400: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize] {
                        'port_c_scope_14404: {
                            'port_c_scope_14405: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize] {
                                    kloop += 1;
                                    kprocs = kloop / numprocs;
                                    if !(kloop % numprocs != myid) {
                                        *(*KGrids.offset(kprocs as isize))
                                            .offset(0 as ::core::ffi::c_int as isize) = -0.5f64
                                            + (2.0f64 * i as ::core::ffi::c_double + 1.0f64)
                                                / (2.0f64
                                                    * CGlobals::num_Kgrid
                                                        [0 as ::core::ffi::c_int as usize]
                                                        as ::core::ffi::c_double);
                                        *(*KGrids.offset(kprocs as isize))
                                            .offset(1 as ::core::ffi::c_int as isize) = -0.5f64
                                            + (2.0f64 * j as ::core::ffi::c_double + 1.0f64)
                                                / (2.0f64
                                                    * CGlobals::num_Kgrid
                                                        [1 as ::core::ffi::c_int as usize]
                                                        as ::core::ffi::c_double);
                                        *(*KGrids.offset(kprocs as isize))
                                            .offset(2 as ::core::ffi::c_int as isize) = -0.5f64
                                            + (2.0f64 * k as ::core::ffi::c_double + 1.0f64)
                                                / (2.0f64
                                                    * CGlobals::num_Kgrid
                                                        [2 as ::core::ffi::c_int as usize]
                                                        as ::core::ffi::c_double);
                                    }
                                    k += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    H = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_10245: {
        j = 0 as ::core::ffi::c_int;
        while j <= T_NumOrbs {
            'port_c_scope_14354: {
                let fresh1 = &raw mut *H.offset(j as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    S = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_10247: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_14309: {
                let fresh2 = &raw mut *S.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    val_eig = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t).wrapping_mul(
            (CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                / numprocs
                + 1 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_10249: {
        kprocs = 0 as ::core::ffi::c_int;
        while kprocs
            < CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                / numprocs
                + 1 as ::core::ffi::c_int
        {
            'port_c_scope_14190: {
                let fresh3 = &raw mut *val_eig.offset(kprocs as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_14192: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_14196: {
                            let fresh4 =
                                &raw mut *(*val_eig.offset(kprocs as isize)).offset(spin as isize);
                            *fresh4 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        spin += 1;
                    }
                }
            }
            kprocs += 1;
        }
    }
    if myid == Host_ID && Flag_interactive == 0 as ::core::ffi::c_int {
        'port_c_scope_14141: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
            printf(
                b"    i     j             J [meV]         J [mRy]   time_eig [s]   time_Jij [s]\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"-----------------------------------------------------------------------------\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
        }
    }
    'port_c_scope_10251: {
        id_bunch = 0 as ::core::ffi::c_int;
        while (id_bunch as ::core::ffi::c_double)
            < CGlobals::num_ij_total as ::core::ffi::c_double
                / (1.0f64 * CGlobals::num_ij_bunch as ::core::ffi::c_double)
                - 1.0e-10f64
        {
            'port_c_scope_10543: {
                dtime(&raw mut time_start);
                MPI_Barrier(comm1);
                'port_c_scope_10546: {
                    id_ij_each = 0 as ::core::ffi::c_int;
                    while id_ij_each < CGlobals::num_ij_bunch {
                        id_ij_total = CGlobals::num_ij_bunch * id_bunch + id_ij_each;
                        if id_ij_total >= CGlobals::num_ij_total {
                            break;
                        }
                        id_1st = *(*CGlobals::id_atom.offset(id_ij_total as isize))
                            .offset(0 as ::core::ffi::c_int as isize);
                        id_2nd = *(*CGlobals::id_atom.offset(id_ij_total as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        *NumOrbs_1st.offset(id_ij_each as isize) =
                            *CGlobals::Total_NumOrbs.offset(id_1st as isize);
                        *NumOrbs_2nd.offset(id_ij_each as isize) =
                            *CGlobals::Total_NumOrbs.offset(id_2nd as isize);
                        let fresh5 = &raw mut *dH_1st.offset(id_ij_each as isize);
                        *fresh5 = malloc(
                            (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                                (*NumOrbs_1st.offset(id_ij_each as isize) + 1 as ::core::ffi::c_int)
                                    as size_t,
                            ),
                        ) as *mut *mut dcomplex;
                        'port_c_scope_13049: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= *NumOrbs_1st.offset(id_ij_each as isize) {
                                'port_c_scope_13978: {
                                    let fresh6 = &raw mut *(*dH_1st.offset(id_ij_each as isize))
                                        .offset(i as isize);
                                    *fresh6 = malloc(
                                        (::core::mem::size_of::<dcomplex>() as size_t)
                                            .wrapping_mul(
                                                (*NumOrbs_1st.offset(id_ij_each as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut dcomplex;
                                }
                                i += 1;
                            }
                        }
                        let fresh7 = &raw mut *dH_2nd.offset(id_ij_each as isize);
                        *fresh7 = malloc(
                            (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                                (*NumOrbs_2nd.offset(id_ij_each as isize) + 1 as ::core::ffi::c_int)
                                    as size_t,
                            ),
                        ) as *mut *mut dcomplex;
                        'port_c_scope_13051: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= *NumOrbs_2nd.offset(id_ij_each as isize) {
                                'port_c_scope_13913: {
                                    let fresh8 = &raw mut *(*dH_2nd.offset(id_ij_each as isize))
                                        .offset(i as isize);
                                    *fresh8 = malloc(
                                        (::core::mem::size_of::<dcomplex>() as size_t)
                                            .wrapping_mul(
                                                (*NumOrbs_2nd.offset(id_ij_each as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut dcomplex;
                                }
                                i += 1;
                            }
                        }
                        let fresh9 = &raw mut *vec_eig_1st.offset(id_ij_each as isize);
                        *fresh9 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                                        * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                                        * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                                        / numprocs
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        ) as *mut *mut *mut *mut dcomplex;
                        let fresh10 = &raw mut *vec_eig_2nd.offset(id_ij_each as isize);
                        *fresh10 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                                        * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                                        * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                                        / numprocs
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        ) as *mut *mut *mut *mut dcomplex;
                        'port_c_scope_13054: {
                            kprocs = 0 as ::core::ffi::c_int;
                            while kprocs
                                < CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                                    * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                                    * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                                    / numprocs
                                    + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_13592: {
                                    let fresh11 = &raw mut *(*vec_eig_1st
                                        .offset(id_ij_each as isize))
                                    .offset(kprocs as isize);
                                    *fresh11 = malloc(
                                        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                                            .wrapping_mul(
                                                (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut *mut dcomplex;
                                    let fresh12 = &raw mut *(*vec_eig_2nd
                                        .offset(id_ij_each as isize))
                                    .offset(kprocs as isize);
                                    *fresh12 = malloc(
                                        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                                            .wrapping_mul(
                                                (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut *mut dcomplex;
                                    'port_c_scope_13595: {
                                        spin = 0 as ::core::ffi::c_int;
                                        while spin <= CGlobals::SpinP_switch {
                                            'port_c_scope_13599: {
                                                let fresh13 = &raw mut *(*(*vec_eig_1st
                                                    .offset(id_ij_each as isize))
                                                .offset(kprocs as isize))
                                                .offset(spin as isize);
                                                *fresh13 = malloc(
                                                    (::core::mem::size_of::<*mut dcomplex>()
                                                        as size_t)
                                                        .wrapping_mul(
                                                            (*NumOrbs_1st
                                                                .offset(id_ij_each as isize)
                                                                + 1 as ::core::ffi::c_int)
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut dcomplex;
                                                'port_c_scope_13601: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i
                                                        <= *NumOrbs_1st.offset(id_ij_each as isize)
                                                    {
                                                        'port_c_scope_13684: {
                                                            let fresh14 =
                                                                &raw mut *(*(*(*vec_eig_1st
                                                                    .offset(id_ij_each as isize))
                                                                .offset(kprocs as isize))
                                                                .offset(spin as isize))
                                                                .offset(i as isize);
                                                            *fresh14 = malloc(
                                                                (::core::mem::size_of::<dcomplex>() as size_t)
                                                                    .wrapping_mul(
                                                                        (T_NumOrbs + 1 as ::core::ffi::c_int) as size_t,
                                                                    ),
                                                            ) as *mut dcomplex;
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                let fresh15 = &raw mut *(*(*vec_eig_2nd
                                                    .offset(id_ij_each as isize))
                                                .offset(kprocs as isize))
                                                .offset(spin as isize);
                                                *fresh15 = malloc(
                                                    (::core::mem::size_of::<*mut dcomplex>()
                                                        as size_t)
                                                        .wrapping_mul(
                                                            (*NumOrbs_2nd
                                                                .offset(id_ij_each as isize)
                                                                + 1 as ::core::ffi::c_int)
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut dcomplex;
                                                'port_c_scope_13603: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i
                                                        <= *NumOrbs_2nd.offset(id_ij_each as isize)
                                                    {
                                                        'port_c_scope_13607: {
                                                            let fresh16 =
                                                                &raw mut *(*(*(*vec_eig_2nd
                                                                    .offset(id_ij_each as isize))
                                                                .offset(kprocs as isize))
                                                                .offset(spin as isize))
                                                                .offset(i as isize);
                                                            *fresh16 = malloc(
                                                                (::core::mem::size_of::<dcomplex>() as size_t)
                                                                    .wrapping_mul(
                                                                        (T_NumOrbs + 1 as ::core::ffi::c_int) as size_t,
                                                                    ),
                                                            ) as *mut dcomplex;
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                            spin += 1;
                                        }
                                    }
                                }
                                kprocs += 1;
                            }
                        }
                        ct_AN = *(*CGlobals::id_atom.offset(id_ij_total as isize))
                            .offset(0 as ::core::ffi::c_int as isize);
                        'port_c_scope_13056: {
                            h_AN = 0 as ::core::ffi::c_int;
                            while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                Gh_AN =
                                    *(*CGlobals::natn.offset(ct_AN as isize)).offset(h_AN as isize);
                                Rn = *(*CGlobals::ncn.offset(ct_AN as isize)).offset(h_AN as isize);
                                if Gh_AN
                                    == *(*CGlobals::id_atom.offset(id_ij_total as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                    && Rn == 0 as ::core::ffi::c_int
                                {
                                    break;
                                }
                                h_AN += 1;
                            }
                        }
                        (*(*(*dH_1st.offset(id_ij_each as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize))
                        .r = 0.0f64;
                        (*(*(*dH_1st.offset(id_ij_each as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize))
                        .i = 0.0f64;
                        'port_c_scope_13059: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *NumOrbs_1st.offset(id_ij_each as isize) {
                                'port_c_scope_13375: {
                                    'port_c_scope_13376: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < *NumOrbs_1st.offset(id_ij_each as isize) {
                                            'port_c_scope_13380: {
                                                (*(*(*dH_1st.offset(id_ij_each as isize))
                                                    .offset(
                                                        (i + 1 as ::core::ffi::c_int) as isize,
                                                    ))
                                                .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                .r = *(*(*(*(*CGlobals::Hks
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(ct_AN as isize))
                                                .offset(h_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize)
                                                    - *(*(*(*(*CGlobals::Hks.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(ct_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                (*(*(*dH_1st.offset(id_ij_each as isize))
                                                    .offset(
                                                        (i + 1 as ::core::ffi::c_int) as isize,
                                                    ))
                                                .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                .i = 0.0f64;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        ct_AN = *(*CGlobals::id_atom.offset(id_ij_total as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        'port_c_scope_13061: {
                            h_AN = 0 as ::core::ffi::c_int;
                            while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                Gh_AN =
                                    *(*CGlobals::natn.offset(ct_AN as isize)).offset(h_AN as isize);
                                Rn = *(*CGlobals::ncn.offset(ct_AN as isize)).offset(h_AN as isize);
                                if Gh_AN
                                    == *(*CGlobals::id_atom.offset(id_ij_total as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                    && Rn == 0 as ::core::ffi::c_int
                                {
                                    break;
                                }
                                h_AN += 1;
                            }
                        }
                        (*(*(*dH_2nd.offset(id_ij_each as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize))
                        .r = 0.0f64;
                        (*(*(*dH_2nd.offset(id_ij_each as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize))
                        .i = 0.0f64;
                        'port_c_scope_13064: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *NumOrbs_2nd.offset(id_ij_each as isize) {
                                'port_c_scope_13154: {
                                    'port_c_scope_13155: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < *NumOrbs_2nd.offset(id_ij_each as isize) {
                                            'port_c_scope_13159: {
                                                (*(*(*dH_2nd.offset(id_ij_each as isize))
                                                    .offset(
                                                        (i + 1 as ::core::ffi::c_int) as isize,
                                                    ))
                                                .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                .r = *(*(*(*(*CGlobals::Hks
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(ct_AN as isize))
                                                .offset(h_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize)
                                                    - *(*(*(*(*CGlobals::Hks.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(ct_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                (*(*(*dH_2nd.offset(id_ij_each as isize))
                                                    .offset(
                                                        (i + 1 as ::core::ffi::c_int) as isize,
                                                    ))
                                                .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                .i = 0.0f64;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        if CGlobals::flag_LNO == 1 as ::core::ffi::c_int {
                            'port_c_scope_13067: {
                                dcplx_basis_transformation(
                                    *NumOrbs_1st.offset(id_ij_each as isize),
                                    *(*CGlobals::LNO_mat.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(id_1st as isize),
                                    *dH_1st.offset(id_ij_each as isize),
                                    *(*CGlobals::LNO_mat.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(id_1st as isize),
                                );
                                dcplx_basis_transformation(
                                    *NumOrbs_2nd.offset(id_ij_each as isize),
                                    *(*CGlobals::LNO_mat.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(id_2nd as isize),
                                    *dH_2nd.offset(id_ij_each as isize),
                                    *(*CGlobals::LNO_mat.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(id_2nd as isize),
                                );
                            }
                        }
                        id_ij_each += 1;
                    }
                }
                'port_c_scope_10547: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop
                        < CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                            * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                            * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                    {
                        kprocs = kloop / numprocs;
                        if !(kloop % numprocs != myid) {
                            k1 = *(*KGrids.offset(kprocs as isize))
                                .offset(0 as ::core::ffi::c_int as isize);
                            k2 = *(*KGrids.offset(kprocs as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                            k3 = *(*KGrids.offset(kprocs as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                            Overlap_Band(CGlobals::OLP, S, MP, k1, k2, k3);
                            'port_c_scope_12570: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin <= CGlobals::SpinP_switch {
                                    'port_c_scope_12574: {
                                        Hamiltonian_Band(
                                            *CGlobals::Hks.offset(spin as isize),
                                            H,
                                            MP,
                                            k1,
                                            k2,
                                            k3,
                                        );
                                        gen_eigval_herm(
                                            H,
                                            S,
                                            *(*val_eig.offset(kprocs as isize))
                                                .offset(spin as isize),
                                            T_NumOrbs,
                                        );
                                        'port_c_scope_12577: {
                                            id_ij_each = 0 as ::core::ffi::c_int;
                                            while id_ij_each < CGlobals::num_ij_bunch {
                                                id_ij_total =
                                                    CGlobals::num_ij_bunch * id_bunch + id_ij_each;
                                                if id_ij_total >= CGlobals::num_ij_total {
                                                    break;
                                                }
                                                MP_1st = *MP.offset(
                                                    *(*CGlobals::id_atom
                                                        .offset(id_ij_total as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                        as isize,
                                                );
                                                MP_2nd = *MP.offset(
                                                    *(*CGlobals::id_atom
                                                        .offset(id_ij_total as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                        as isize,
                                                );
                                                'port_c_scope_12586: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < *NumOrbs_1st
                                                        .offset(id_ij_each as isize)
                                                    {
                                                        'port_c_scope_12709: {
                                                            'port_c_scope_12710: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < T_NumOrbs {
                                                                    'port_c_scope_12714: {
                                                                        (*(*(*(*(*vec_eig_1st.offset(id_ij_each as isize))
                                                                            .offset(kprocs as isize))
                                                                            .offset(spin as isize))
                                                                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                            .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                                            .r = (*(*H.offset((i + MP_1st) as isize))
                                                                            .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                                            .r;
                                                                        (*(*(*(*(*vec_eig_1st.offset(id_ij_each as isize))
                                                                            .offset(kprocs as isize))
                                                                            .offset(spin as isize))
                                                                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                            .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                                            .i = (*(*H.offset((i + MP_1st) as isize))
                                                                            .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                                            .i;
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                'port_c_scope_12587: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < *NumOrbs_2nd
                                                        .offset(id_ij_each as isize)
                                                    {
                                                        'port_c_scope_12591: {
                                                            'port_c_scope_12592: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < T_NumOrbs {
                                                                    'port_c_scope_12596: {
                                                                        (*(*(*(*(*vec_eig_2nd.offset(id_ij_each as isize))
                                                                            .offset(kprocs as isize))
                                                                            .offset(spin as isize))
                                                                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                            .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                                            .r = (*(*H.offset((i + MP_2nd) as isize))
                                                                            .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                                            .r;
                                                                        (*(*(*(*(*vec_eig_2nd.offset(id_ij_each as isize))
                                                                            .offset(kprocs as isize))
                                                                            .offset(spin as isize))
                                                                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                            .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                                            .i = (*(*H.offset((i + MP_2nd) as isize))
                                                                            .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                                            .i;
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                id_ij_each += 1;
                                            }
                                        }
                                    }
                                    spin += 1;
                                }
                            }
                        }
                        kloop += 1;
                    }
                }
                MPI_Barrier(comm1);
                dtime(&raw mut time_eig);
                *dt_eig.offset(0 as ::core::ffi::c_int as isize) = time_eig - time_start;
                'port_c_scope_10551: {
                    id_ij_each = 1 as ::core::ffi::c_int;
                    while id_ij_each < CGlobals::num_ij_bunch {
                        'port_c_scope_12522: {
                            *dt_eig.offset(id_ij_each as isize) = 0.0f64;
                        }
                        id_ij_each += 1;
                    }
                }
                'port_c_scope_10552: {
                    id_ij_each = 0 as ::core::ffi::c_int;
                    while id_ij_each < CGlobals::num_ij_bunch {
                        id_ij_total = CGlobals::num_ij_bunch * id_bunch + id_ij_each;
                        if id_ij_total >= CGlobals::num_ij_total {
                            break;
                        }
                        dtime(&raw mut time_start);
                        Jr_node = 0.0f64;
                        Ji_node = 0.0f64;
                        'port_c_scope_11022: {
                            kloop = 0 as ::core::ffi::c_int;
                            while kloop
                                < CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                                    * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                                    * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                            {
                                kprocs = kloop / numprocs;
                                if !(kloop % numprocs != myid) {
                                    k1 = *(*KGrids.offset(kprocs as isize))
                                        .offset(0 as ::core::ffi::c_int as isize);
                                    k2 = *(*KGrids.offset(kprocs as isize))
                                        .offset(1 as ::core::ffi::c_int as isize);
                                    k3 = *(*KGrids.offset(kprocs as isize))
                                        .offset(2 as ::core::ffi::c_int as isize);
                                    Jij_band_psum_partial_mat_calc(
                                        T_NumOrbs,
                                        *NumOrbs_1st.offset(id_ij_each as isize),
                                        *NumOrbs_2nd.offset(id_ij_each as isize),
                                        *dH_1st.offset(id_ij_each as isize),
                                        *dH_2nd.offset(id_ij_each as isize),
                                        *(*vec_eig_1st.offset(id_ij_each as isize))
                                            .offset(kprocs as isize),
                                        *(*vec_eig_2nd.offset(id_ij_each as isize))
                                            .offset(kprocs as isize),
                                        *val_eig.offset(kprocs as isize),
                                        &raw mut Jk_r,
                                        &raw mut Jk_i,
                                    );
                                    Jr_node += Jk_r;
                                    Ji_node += Jk_i;
                                }
                                kloop += 1;
                            }
                        }
                        Jr_sum = 0.0f64;
                        Ji_sum = 0.0f64;
                        MPI_Allreduce(
                            &raw mut Jr_node as *const ::core::ffi::c_void,
                            &raw mut Jr_sum as *mut ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            MPI_DOUBLE,
                            MPI_SUM,
                            comm1,
                        );
                        MPI_Allreduce(
                            &raw mut Ji_node as *const ::core::ffi::c_void,
                            &raw mut Ji_sum as *mut ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            MPI_DOUBLE,
                            MPI_SUM,
                            comm1,
                        );
                        dtime(&raw mut time_Jij);
                        *dt_Jij.offset(id_ij_each as isize) = time_Jij - time_start;
                        *J_ij.offset(id_ij_each as isize) = Jr_sum
                            / (CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                                * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                                * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize])
                                as ::core::ffi::c_double;
                        id_ij_each += 1;
                    }
                }
                'port_c_scope_10553: {
                    id_ij_each = 0 as ::core::ffi::c_int;
                    while id_ij_each < CGlobals::num_ij_bunch {
                        id_ij_total = CGlobals::num_ij_bunch * id_bunch + id_ij_each;
                        if id_ij_total >= CGlobals::num_ij_total {
                            break;
                        }
                        if myid == Host_ID {
                            'port_c_scope_10912: {
                                printf(
                                    b"%5i %5i %19.12f %19.12f %14.5f %14.5f\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    *(*CGlobals::id_atom.offset(id_ij_total as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    *(*CGlobals::id_atom.offset(id_ij_total as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    *J_ij.offset(id_ij_each as isize)
                                        * 27.211386f64
                                        * 1000 as ::core::ffi::c_int as ::core::ffi::c_double,
                                    *J_ij.offset(id_ij_each as isize)
                                        * 2 as ::core::ffi::c_int as ::core::ffi::c_double
                                        * 1000 as ::core::ffi::c_int as ::core::ffi::c_double,
                                    *dt_eig.offset(id_ij_each as isize),
                                    *dt_Jij.offset(id_ij_each as isize),
                                );
                                fflush(CGlobals::stdout);
                            }
                        }
                        id_ij_each += 1;
                    }
                }
                MPI_Barrier(comm1);
                'port_c_scope_10555: {
                    id_ij_each = 0 as ::core::ffi::c_int;
                    while id_ij_each < CGlobals::num_ij_bunch {
                        id_ij_total = CGlobals::num_ij_bunch * id_bunch + id_ij_each;
                        if id_ij_total >= CGlobals::num_ij_total {
                            break;
                        }
                        'port_c_scope_10562: {
                            j = 0 as ::core::ffi::c_int;
                            while j < *NumOrbs_1st.offset(id_ij_each as isize)
                                + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_10839: {
                                    free(*(*dH_1st.offset(id_ij_each as isize)).offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(*dH_1st.offset(id_ij_each as isize) as *mut ::core::ffi::c_void);
                        'port_c_scope_10564: {
                            j = 0 as ::core::ffi::c_int;
                            while j < *NumOrbs_2nd.offset(id_ij_each as isize)
                                + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_10796: {
                                    free(*(*dH_2nd.offset(id_ij_each as isize)).offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(*dH_2nd.offset(id_ij_each as isize) as *mut ::core::ffi::c_void);
                        'port_c_scope_10566: {
                            kprocs = 0 as ::core::ffi::c_int;
                            while kprocs
                                < CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                                    * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                                    * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                                    / numprocs
                                    + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_10593: {
                                    'port_c_scope_10594: {
                                        spin = 0 as ::core::ffi::c_int;
                                        while spin <= CGlobals::SpinP_switch {
                                            'port_c_scope_10628: {
                                                'port_c_scope_10629: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j
                                                        <= *NumOrbs_1st.offset(id_ij_each as isize)
                                                    {
                                                        'port_c_scope_10711: {
                                                            free(
                                                                *(*(*(*vec_eig_1st
                                                                    .offset(id_ij_each as isize))
                                                                .offset(kprocs as isize))
                                                                .offset(spin as isize))
                                                                .offset(j as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                                'port_c_scope_10630: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j
                                                        <= *NumOrbs_2nd.offset(id_ij_each as isize)
                                                    {
                                                        'port_c_scope_10672: {
                                                            free(
                                                                *(*(*(*vec_eig_2nd
                                                                    .offset(id_ij_each as isize))
                                                                .offset(kprocs as isize))
                                                                .offset(spin as isize))
                                                                .offset(j as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*vec_eig_1st.offset(id_ij_each as isize))
                                                        .offset(kprocs as isize))
                                                    .offset(spin as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                                free(
                                                    *(*(*vec_eig_2nd.offset(id_ij_each as isize))
                                                        .offset(kprocs as isize))
                                                    .offset(spin as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            spin += 1;
                                        }
                                    }
                                    free(
                                        *(*vec_eig_1st.offset(id_ij_each as isize))
                                            .offset(kprocs as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                    free(
                                        *(*vec_eig_2nd.offset(id_ij_each as isize))
                                            .offset(kprocs as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                kprocs += 1;
                            }
                        }
                        free(*vec_eig_1st.offset(id_ij_each as isize) as *mut ::core::ffi::c_void);
                        free(*vec_eig_2nd.offset(id_ij_each as isize) as *mut ::core::ffi::c_void);
                        id_ij_each += 1;
                    }
                }
            }
            id_bunch += 1;
        }
    }
    'port_c_scope_10252: {
        kprocs = 0 as ::core::ffi::c_int;
        while kprocs
            < CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                / numprocs
                + 1 as ::core::ffi::c_int
        {
            'port_c_scope_10471: {
                'port_c_scope_10472: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_10487: {
                            free(*(*val_eig.offset(kprocs as isize)).offset(spin as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        spin += 1;
                    }
                }
                free(*val_eig.offset(kprocs as isize) as *mut ::core::ffi::c_void);
            }
            kprocs += 1;
        }
    }
    free(val_eig as *mut ::core::ffi::c_void);
    'port_c_scope_10254: {
        kprocs = 0 as ::core::ffi::c_int;
        while kprocs
            < CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                / numprocs
                + 1 as ::core::ffi::c_int
        {
            'port_c_scope_10418: {
                free(*KGrids.offset(kprocs as isize) as *mut ::core::ffi::c_void);
            }
            kprocs += 1;
        }
    }
    free(KGrids as *mut ::core::ffi::c_void);
    free(MP as *mut ::core::ffi::c_void);
    'port_c_scope_10257: {
        j = 0 as ::core::ffi::c_int;
        while j <= T_NumOrbs {
            'port_c_scope_10380: {
                free(*H.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(H as *mut ::core::ffi::c_void);
    'port_c_scope_10259: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_10348: {
                free(*S.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S as *mut ::core::ffi::c_void);
    free(NumOrbs_1st as *mut ::core::ffi::c_void);
    free(NumOrbs_2nd as *mut ::core::ffi::c_void);
    free(dH_1st as *mut ::core::ffi::c_void);
    free(dH_2nd as *mut ::core::ffi::c_void);
    free(vec_eig_1st as *mut ::core::ffi::c_void);
    free(vec_eig_2nd as *mut ::core::ffi::c_void);
    free(J_ij as *mut ::core::ffi::c_void);
    free(dt_eig as *mut ::core::ffi::c_void);
    free(dt_Jij as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Jij_band_psum_partial_mat_calc(
    mut T_NumOrbs: ::core::ffi::c_int,
    mut NumOrbs_1st: ::core::ffi::c_int,
    mut NumOrbs_2nd: ::core::ffi::c_int,
    mut dH_1st: *mut *mut dcomplex,
    mut dH_2nd: *mut *mut dcomplex,
    mut Ci: *mut *mut *mut dcomplex,
    mut Cj: *mut *mut *mut dcomplex,
    mut val_eig: *mut *mut ::core::ffi::c_double,
    mut Jk_r: *mut ::core::ffi::c_double,
    mut Jk_i: *mut ::core::ffi::c_double,
) {
    static mut spin: ::core::ffi::c_int = 0;
    static mut spin1: ::core::ffi::c_int = 0;
    static mut spin2: ::core::ffi::c_int = 0;
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut Fftn: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut J_ij: dcomplex = dcomplex { r: 0., i: 0. };
    static mut kB: ::core::ffi::c_double = 0.000003166813628f64;
    static mut dFftn: ::core::ffi::c_double = 0.;
    static mut dval_eig: ::core::ffi::c_double = 0.;
    static mut mat_temp: *mut *mut dcomplex =
        ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    static mut VVi: *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut dcomplex>() as *mut *mut *mut *mut dcomplex;
    static mut VVj: *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut dcomplex>() as *mut *mut *mut *mut dcomplex;
    VVi = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut dcomplex;
    'port_c_scope_11255: {
        spin1 = 0 as ::core::ffi::c_int;
        while spin1 <= CGlobals::SpinP_switch {
            'port_c_scope_12288: {
                let fresh17 = &raw mut *VVi.offset(spin1 as isize);
                *fresh17 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut dcomplex;
                'port_c_scope_12290: {
                    spin2 = 0 as ::core::ffi::c_int;
                    while spin2 <= 1 as ::core::ffi::c_int {
                        'port_c_scope_12294: {
                            let fresh18 =
                                &raw mut *(*VVi.offset(spin1 as isize)).offset(spin2 as isize);
                            *fresh18 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                    .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                            ) as *mut *mut dcomplex;
                            'port_c_scope_12296: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= T_NumOrbs {
                                    'port_c_scope_12300: {
                                        let fresh19 = &raw mut *(*(*VVi.offset(spin1 as isize))
                                            .offset(spin2 as isize))
                                        .offset(i as isize);
                                        *fresh19 = malloc(
                                            (::core::mem::size_of::<dcomplex>() as size_t)
                                                .wrapping_mul(
                                                    (T_NumOrbs + 1 as ::core::ffi::c_int) as size_t,
                                                ),
                                        )
                                            as *mut dcomplex;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        spin2 += 1;
                    }
                }
            }
            spin1 += 1;
        }
    }
    VVj = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut dcomplex;
    'port_c_scope_11257: {
        spin1 = 0 as ::core::ffi::c_int;
        while spin1 <= CGlobals::SpinP_switch {
            'port_c_scope_12167: {
                let fresh20 = &raw mut *VVj.offset(spin1 as isize);
                *fresh20 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut dcomplex;
                'port_c_scope_12169: {
                    spin2 = 0 as ::core::ffi::c_int;
                    while spin2 <= CGlobals::SpinP_switch {
                        'port_c_scope_12173: {
                            let fresh21 =
                                &raw mut *(*VVj.offset(spin1 as isize)).offset(spin2 as isize);
                            *fresh21 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                    .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                            ) as *mut *mut dcomplex;
                            'port_c_scope_12175: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= T_NumOrbs {
                                    'port_c_scope_12179: {
                                        let fresh22 = &raw mut *(*(*VVj.offset(spin1 as isize))
                                            .offset(spin2 as isize))
                                        .offset(i as isize);
                                        *fresh22 = malloc(
                                            (::core::mem::size_of::<dcomplex>() as size_t)
                                                .wrapping_mul(
                                                    (T_NumOrbs + 1 as ::core::ffi::c_int) as size_t,
                                                ),
                                        )
                                            as *mut dcomplex;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        spin2 += 1;
                    }
                }
            }
            spin1 += 1;
        }
    }
    mat_temp = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_11259: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_12122: {
                let fresh23 = &raw mut *mat_temp.offset(i as isize);
                *fresh23 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((NumOrbs_1st + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    'port_c_scope_11260: {
        spin1 = 0 as ::core::ffi::c_int;
        while spin1 <= CGlobals::SpinP_switch {
            'port_c_scope_12037: {
                'port_c_scope_12038: {
                    spin2 = 0 as ::core::ffi::c_int;
                    while spin2 <= CGlobals::SpinP_switch {
                        'port_c_scope_12042: {
                            matmul_dcomplex_lapack(
                                b"C\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                T_NumOrbs,
                                NumOrbs_1st,
                                NumOrbs_1st,
                                *Ci.offset(spin1 as isize),
                                dH_1st,
                                mat_temp,
                            );
                            matmul_dcomplex_lapack(
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                T_NumOrbs,
                                T_NumOrbs,
                                NumOrbs_1st,
                                mat_temp,
                                *Ci.offset(spin2 as isize),
                                *(*VVi.offset(spin1 as isize)).offset(spin2 as isize),
                            );
                        }
                        spin2 += 1;
                    }
                }
            }
            spin1 += 1;
        }
    }
    'port_c_scope_11261: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_12014: {
                free(*mat_temp.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(mat_temp as *mut ::core::ffi::c_void);
    mat_temp = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_11264: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_11963: {
                let fresh24 = &raw mut *mat_temp.offset(i as isize);
                *fresh24 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((NumOrbs_2nd + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    'port_c_scope_11265: {
        spin1 = 0 as ::core::ffi::c_int;
        while spin1 <= CGlobals::SpinP_switch {
            'port_c_scope_11865: {
                'port_c_scope_11866: {
                    spin2 = 0 as ::core::ffi::c_int;
                    while spin2 <= CGlobals::SpinP_switch {
                        'port_c_scope_11870: {
                            matmul_dcomplex_lapack(
                                b"C\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                T_NumOrbs,
                                NumOrbs_2nd,
                                NumOrbs_2nd,
                                *Cj.offset(spin1 as isize),
                                dH_2nd,
                                mat_temp,
                            );
                            matmul_dcomplex_lapack(
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                T_NumOrbs,
                                T_NumOrbs,
                                NumOrbs_2nd,
                                mat_temp,
                                *Cj.offset(spin2 as isize),
                                *(*VVj.offset(spin1 as isize)).offset(spin2 as isize),
                            );
                        }
                        spin2 += 1;
                    }
                }
            }
            spin1 += 1;
        }
    }
    'port_c_scope_11266: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_11842: {
                free(*mat_temp.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(mat_temp as *mut ::core::ffi::c_void);
    Fftn = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11269: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_11789: {
                let fresh25 = &raw mut *Fftn.offset(spin as isize);
                *fresh25 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    'port_c_scope_11270: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_11721: {
                'port_c_scope_11722: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= T_NumOrbs {
                        'port_c_scope_11726: {
                            *(*Fftn.offset(spin as isize)).offset(i as isize) = 1.0f64
                                / (exp((*(*val_eig.offset(spin as isize)).offset(i as isize)
                                    - CGlobals::ChemP)
                                    / (kB * CGlobals::E_Temp))
                                    + 1.0f64);
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    *Jk_r = 0.0f64;
    *Jk_i = 0.0f64;
    'port_c_scope_11273: {
        i = 1 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_11457: {
                'port_c_scope_11458: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= T_NumOrbs {
                        'port_c_scope_11462: {
                            dFftn = *(*Fftn.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize)
                                - *(*Fftn.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(j as isize);
                            dval_eig = *(*val_eig.offset(1 as ::core::ffi::c_int as isize))
                                .offset(j as isize)
                                - *(*val_eig.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize);
                            *Jk_r = *Jk_r
                                + 0.25f64
                                    * (dFftn / dval_eig)
                                    * ((*(*(*(*VVj.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(i as isize))
                                    .offset(j as isize))
                                    .r * (*(*(*(*VVi
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(j as isize))
                                    .offset(i as isize))
                                    .r - (*(*(*(*VVj
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(i as isize))
                                    .offset(j as isize))
                                    .i * (*(*(*(*VVi
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(j as isize))
                                    .offset(i as isize))
                                    .i);
                            *Jk_i = *Jk_i
                                + 0.25f64
                                    * (dFftn / dval_eig)
                                    * ((*(*(*(*VVj.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(i as isize))
                                    .offset(j as isize))
                                    .r * (*(*(*(*VVi
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(j as isize))
                                    .offset(i as isize))
                                    .i + (*(*(*(*VVj
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(i as isize))
                                    .offset(j as isize))
                                    .i * (*(*(*(*VVi
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(j as isize))
                                    .offset(i as isize))
                                    .r);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_11274: {
        spin1 = 0 as ::core::ffi::c_int;
        while spin1 <= CGlobals::SpinP_switch {
            'port_c_scope_11327: {
                'port_c_scope_11328: {
                    spin2 = 0 as ::core::ffi::c_int;
                    while spin2 <= 1 as ::core::ffi::c_int {
                        'port_c_scope_11355: {
                            'port_c_scope_11356: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= T_NumOrbs {
                                    'port_c_scope_11391: {
                                        free(
                                            *(*(*VVi.offset(spin1 as isize)).offset(spin2 as isize))
                                                .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                        free(
                                            *(*(*VVj.offset(spin1 as isize)).offset(spin2 as isize))
                                                .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(*(*VVi.offset(spin1 as isize)).offset(spin2 as isize)
                                as *mut ::core::ffi::c_void);
                            free(*(*VVj.offset(spin1 as isize)).offset(spin2 as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        spin2 += 1;
                    }
                }
                free(*VVi.offset(spin1 as isize) as *mut ::core::ffi::c_void);
                free(*VVj.offset(spin1 as isize) as *mut ::core::ffi::c_void);
            }
            spin1 += 1;
        }
    }
    free(VVi as *mut ::core::ffi::c_void);
    free(VVj as *mut ::core::ffi::c_void);
    'port_c_scope_11277: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_11289: {
                free(*Fftn.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Fftn as *mut ::core::ffi::c_void);
}
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const Flag_interactive: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{dcomplex, ompi_predefined_datatype_t, ompi_predefined_op_t, FILE};
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_sum: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Catomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Latomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ratomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Valence_Electrons: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_NumOrbs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut natn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atv: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut atv_ijk: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHks: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dipole_moment_core: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut version: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut order_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cc_vec: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpo: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPmo: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dipole_moment_background: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut filename_scfout: *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut filename_jxconfig: *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut flag_periodic_sum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut flag_minimal: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_poles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_Kgrid: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut num_ij_total: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_ij_bunch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut id_atom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut id_cell: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut flag_LNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_mat: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Num: *mut ::core::ffi::c_int;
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
pub struct ompi_datatype_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_op_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_op_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_datatype_t {
    _private: [u8; 0],
}

pub const MPI_DOUBLE: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_double).cast();

pub const MPI_SUM: MPI_Op = (&raw mut CGlobals::ompi_mpi_op_sum).cast();
