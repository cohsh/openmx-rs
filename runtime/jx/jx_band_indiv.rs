// Original source: source/jx_band_indiv.c.
// /*
// Calculation of exchange coupling constant J_{i0,jR} between atom i at cell 0 and atom j at cell R.
// Refer to arXiv:1907.08341 for details.
// */
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;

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
    fn zero_cfrac(n: ::core::ffi::c_int, zp: *mut dcomplex, Rp: *mut dcomplex);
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
pub unsafe extern "C" fn Jij_band_indiv(mut comm1: MPI_Comm) {
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut k: ::core::ffi::c_int = 0;
    static mut l: ::core::ffi::c_int = 0;
    static mut n: ::core::ffi::c_int = 0;
    static mut ij: ::core::ffi::c_int = 0;
    static mut ik: ::core::ffi::c_int = 0;
    static mut j1: ::core::ffi::c_int = 0;
    static mut j2: ::core::ffi::c_int = 0;
    static mut ct_AN: ::core::ffi::c_int = 0;
    static mut h_AN: ::core::ffi::c_int = 0;
    static mut Gh_AN: ::core::ffi::c_int = 0;
    static mut TNO1: ::core::ffi::c_int = 0;
    static mut TNO2: ::core::ffi::c_int = 0;
    static mut spin: ::core::ffi::c_int = 0;
    static mut Rn: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut T_NumOrbs: ::core::ffi::c_int = 0;
    let mut NumOrbs_max: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut id_ij_each: ::core::ffi::c_int = 0;
    let mut id_ij_total: ::core::ffi::c_int = 0;
    let mut id_bunch: ::core::ffi::c_int = 0;
    static mut Jij: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut Jij_sum: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut kprocs: ::core::ffi::c_int = 0;
    let mut KGrids: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    static mut knum_switch: ::core::ffi::c_int = 0;
    static mut k1: ::core::ffi::c_double = 0.;
    static mut k2: ::core::ffi::c_double = 0.;
    static mut k3: ::core::ffi::c_double = 0.;
    static mut k_R: ::core::ffi::c_double = 0.;
    static mut H: *mut *mut dcomplex = ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    static mut S: *mut *mut dcomplex = ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    static mut id_1st: ::core::ffi::c_int = 0;
    static mut id_2nd: ::core::ffi::c_int = 0;
    static mut NumOrbs_1st: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    static mut NumOrbs_2nd: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    static mut MP_1st: ::core::ffi::c_int = 0;
    static mut MP_2nd: ::core::ffi::c_int = 0;
    static mut E_r: ::core::ffi::c_double = 0.;
    static mut E_i: ::core::ffi::c_double = 0.;
    static mut G_r: ::core::ffi::c_double = 0.;
    static mut G_i: ::core::ffi::c_double = 0.;
    static mut dH_1st: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    static mut dH_2nd: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    static mut S_1st: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    static mut S_2nd: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    static mut Z_Fermi: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    static mut Res_Fermi: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    static mut inv_beta: ::core::ffi::c_double = 0.;
    static mut Eloop: ::core::ffi::c_int = 0;
    static mut Ener: dcomplex = dcomplex { r: 0., i: 0. };
    static mut Green: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    static mut Green_up: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    static mut Green_down: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    static mut Green_up_sum: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    static mut Green_down_sum: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    static mut vec_eig_1st: *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut *mut dcomplex>() as *mut *mut *mut *mut *mut dcomplex;
    static mut vec_eig_2nd: *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut *mut dcomplex>() as *mut *mut *mut *mut *mut dcomplex;
    static mut val_eig: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    static mut eta: ::core::ffi::c_double = 1.0e-10f64;
    static mut kB: ::core::ffi::c_double = 0.000003166813628f64;
    let mut mat_1: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut mat_2: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    static mut time_eig_start: ::core::ffi::c_double = 0.;
    static mut time_eig_end: ::core::ffi::c_double = 0.;
    static mut time_Jij_start: ::core::ffi::c_double = 0.;
    static mut time_Jij_end: ::core::ffi::c_double = 0.;
    static mut dt_eig: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut dt_Jij: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    MPI_Comm_size(comm1, &raw mut numprocs);
    MPI_Comm_rank(comm1, &raw mut myid);
    MPI_Barrier(comm1);
    NumOrbs_1st = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut ::core::ffi::c_int;
    NumOrbs_2nd = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut ::core::ffi::c_int;
    Green_up = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut *mut *mut dcomplex;
    Green_down = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut *mut *mut dcomplex;
    Green_up_sum = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut *mut *mut dcomplex;
    Green_down_sum = malloc(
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
    dH_1st = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut *mut *mut dcomplex;
    dH_2nd = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut *mut *mut dcomplex;
    S_1st = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut *mut *mut dcomplex;
    S_2nd = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut *mut *mut dcomplex;
    Jij = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::num_ij_bunch as size_t),
    ) as *mut ::core::ffi::c_double;
    Jij_sum = malloc(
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
    NumOrbs_max = 0 as ::core::ffi::c_int;
    'port_c_scope_10257: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            'port_c_scope_16140: {
                ct_AN = i + 1 as ::core::ffi::c_int;
                *MP.offset((i + 1 as ::core::ffi::c_int) as isize) =
                    T_NumOrbs + 1 as ::core::ffi::c_int;
                T_NumOrbs = T_NumOrbs + *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                if NumOrbs_max < *CGlobals::Total_NumOrbs.offset(ct_AN as isize) {
                    'port_c_scope_16146: {
                        NumOrbs_max = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                    }
                }
            }
            i += 1;
        }
    }
    inv_beta = kB * CGlobals::E_Temp;
    Z_Fermi = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(CGlobals::num_poles as size_t),
    ) as *mut dcomplex;
    Res_Fermi = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(CGlobals::num_poles as size_t),
    ) as *mut dcomplex;
    zero_cfrac(CGlobals::num_poles, Z_Fermi, Res_Fermi);
    KGrids = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
            (CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                / numprocs
                + 1 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10263: {
        kprocs = 0 as ::core::ffi::c_int;
        while kprocs
            < CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                / numprocs
                + 1 as ::core::ffi::c_int
        {
            'port_c_scope_16014: {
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
    'port_c_scope_10265: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_15847: {
                'port_c_scope_15848: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize] {
                        'port_c_scope_15852: {
                            'port_c_scope_15853: {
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
    'port_c_scope_10267: {
        j = 0 as ::core::ffi::c_int;
        while j <= T_NumOrbs {
            'port_c_scope_15802: {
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
    'port_c_scope_10269: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_15757: {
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
    'port_c_scope_10271: {
        kprocs = 0 as ::core::ffi::c_int;
        while kprocs
            < CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                / numprocs
                + 1 as ::core::ffi::c_int
        {
            'port_c_scope_15638: {
                let fresh3 = &raw mut *val_eig.offset(kprocs as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_15640: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_15644: {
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
    CGlobals::total_mem += 2.0f64
        * ::core::mem::size_of::<dcomplex>() as ::core::ffi::c_double
        * CGlobals::num_poles as ::core::ffi::c_double;
    CGlobals::total_mem += 1.0f64
        * ::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_double
        * (CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
            * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
            * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
            / numprocs
            + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
        * 3 as ::core::ffi::c_int as ::core::ffi::c_double;
    CGlobals::total_mem += 7.0f64
        * ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_double
        * CGlobals::num_ij_bunch as ::core::ffi::c_double;
    CGlobals::total_mem += 4.0f64
        * ::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_double
        * CGlobals::num_ij_bunch as ::core::ffi::c_double;
    CGlobals::total_mem += 2.0f64
        * ::core::mem::size_of::<dcomplex>() as ::core::ffi::c_double
        * (T_NumOrbs + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
        * (T_NumOrbs + 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    CGlobals::total_mem += 1.0f64
        * ::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_double
        * (CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
            * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
            * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
            / numprocs
            + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
        * (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
        * (T_NumOrbs + 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    CGlobals::total_mem += 6.0f64
        * ::core::mem::size_of::<dcomplex>() as ::core::ffi::c_double
        * (NumOrbs_max + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
        * (NumOrbs_max + 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    CGlobals::total_mem += 2.0f64
        * ::core::mem::size_of::<dcomplex>() as ::core::ffi::c_double
        * (CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
            * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
            * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
            / numprocs
            + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
        * (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
        * (T_NumOrbs + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
        * (NumOrbs_max + 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    CGlobals::total_mem += 1.0f64
        * ::core::mem::size_of::<dcomplex>() as ::core::ffi::c_double
        * (NumOrbs_max + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
        * (T_NumOrbs + 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    CGlobals::total_mem += 1.0f64
        * ::core::mem::size_of::<dcomplex>() as ::core::ffi::c_double
        * (NumOrbs_max + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
        * (NumOrbs_max + 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    CGlobals::total_mem += 1.0f64
        * ::core::mem::size_of::<dcomplex>() as ::core::ffi::c_double
        * (NumOrbs_max + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
        * (T_NumOrbs + 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    CGlobals::total_mem = CGlobals::total_mem * numprocs as ::core::ffi::c_double;
    MPI_Barrier(comm1);
    if myid == Host_ID && Flag_interactive == 0 as ::core::ffi::c_int {
        'port_c_scope_15313: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
            printf(
                b"    i     j    c1    c2    c3            J [meV]            J [mRy]   time_eig [s]   time_Jij [s]\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"-------------------------------------------------------------------------------------------------\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
        }
    }
    'port_c_scope_10286: {
        id_bunch = 0 as ::core::ffi::c_int;
        while (id_bunch as ::core::ffi::c_double)
            < CGlobals::num_ij_total as ::core::ffi::c_double
                / (1.0f64 * CGlobals::num_ij_bunch as ::core::ffi::c_double)
                - 1.0e-10f64
        {
            'port_c_scope_10650: {
                'port_c_scope_10651: {
                    id_ij_each = 0 as ::core::ffi::c_int;
                    while id_ij_each < CGlobals::num_ij_bunch {
                        id_ij_total = CGlobals::num_ij_bunch * id_bunch + id_ij_each;
                        if !(id_ij_total >= CGlobals::num_ij_total) {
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
                                    (*NumOrbs_1st.offset(id_ij_each as isize)
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                            ) as *mut *mut dcomplex;
                            'port_c_scope_14023: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= *NumOrbs_1st.offset(id_ij_each as isize) {
                                    'port_c_scope_15160: {
                                        let fresh6 = &raw mut *(*dH_1st
                                            .offset(id_ij_each as isize))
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
                                    (*NumOrbs_2nd.offset(id_ij_each as isize)
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                            ) as *mut *mut dcomplex;
                            'port_c_scope_14025: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= *NumOrbs_2nd.offset(id_ij_each as isize) {
                                    'port_c_scope_15095: {
                                        let fresh8 = &raw mut *(*dH_2nd
                                            .offset(id_ij_each as isize))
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
                            let fresh9 = &raw mut *Green_up.offset(id_ij_each as isize);
                            *fresh9 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                                    (*NumOrbs_2nd.offset(id_ij_each as isize)
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                            ) as *mut *mut dcomplex;
                            'port_c_scope_14027: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= *NumOrbs_2nd.offset(id_ij_each as isize) {
                                    'port_c_scope_15030: {
                                        let fresh10 = &raw mut *(*Green_up
                                            .offset(id_ij_each as isize))
                                        .offset(i as isize);
                                        *fresh10 = malloc(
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
                            let fresh11 = &raw mut *Green_down.offset(id_ij_each as isize);
                            *fresh11 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                                    (*NumOrbs_1st.offset(id_ij_each as isize)
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                            ) as *mut *mut dcomplex;
                            'port_c_scope_14029: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= *NumOrbs_1st.offset(id_ij_each as isize) {
                                    'port_c_scope_14965: {
                                        let fresh12 = &raw mut *(*Green_down
                                            .offset(id_ij_each as isize))
                                        .offset(i as isize);
                                        *fresh12 = malloc(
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
                            let fresh13 = &raw mut *Green_up_sum.offset(id_ij_each as isize);
                            *fresh13 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                                    (*NumOrbs_2nd.offset(id_ij_each as isize)
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                            ) as *mut *mut dcomplex;
                            'port_c_scope_14031: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= *NumOrbs_2nd.offset(id_ij_each as isize) {
                                    'port_c_scope_14900: {
                                        let fresh14 = &raw mut *(*Green_up_sum
                                            .offset(id_ij_each as isize))
                                        .offset(i as isize);
                                        *fresh14 = malloc(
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
                            let fresh15 = &raw mut *Green_down_sum.offset(id_ij_each as isize);
                            *fresh15 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                                    (*NumOrbs_1st.offset(id_ij_each as isize)
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                            ) as *mut *mut dcomplex;
                            'port_c_scope_14033: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= *NumOrbs_1st.offset(id_ij_each as isize) {
                                    'port_c_scope_14835: {
                                        let fresh16 = &raw mut *(*Green_down_sum
                                            .offset(id_ij_each as isize))
                                        .offset(i as isize);
                                        *fresh16 = malloc(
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
                            let fresh17 = &raw mut *vec_eig_1st.offset(id_ij_each as isize);
                            *fresh17 = malloc(
                                (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                                            * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                                            * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                                            / numprocs
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut *mut dcomplex;
                            let fresh18 = &raw mut *vec_eig_2nd.offset(id_ij_each as isize);
                            *fresh18 = malloc(
                                (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                                            * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                                            * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                                            / numprocs
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut *mut dcomplex;
                            'port_c_scope_14036: {
                                kprocs = 0 as ::core::ffi::c_int;
                                while kprocs
                                    < CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                                        * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                                        * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                                        / numprocs
                                        + 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_14514: {
                                        let fresh19 = &raw mut *(*vec_eig_1st
                                            .offset(id_ij_each as isize))
                                        .offset(kprocs as isize);
                                        *fresh19 = malloc(
                                            (::core::mem::size_of::<*mut *mut dcomplex>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (CGlobals::SpinP_switch
                                                        + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut *mut *mut dcomplex;
                                        let fresh20 = &raw mut *(*vec_eig_2nd
                                            .offset(id_ij_each as isize))
                                        .offset(kprocs as isize);
                                        *fresh20 = malloc(
                                            (::core::mem::size_of::<*mut *mut dcomplex>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (CGlobals::SpinP_switch
                                                        + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut *mut *mut dcomplex;
                                        'port_c_scope_14517: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin <= CGlobals::SpinP_switch {
                                                'port_c_scope_14521: {
                                                    let fresh21 = &raw mut *(*(*vec_eig_1st
                                                        .offset(id_ij_each as isize))
                                                    .offset(kprocs as isize))
                                                    .offset(spin as isize);
                                                    *fresh21 = malloc(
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
                                                    'port_c_scope_14523: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i
                                                            <= *NumOrbs_1st
                                                                .offset(id_ij_each as isize)
                                                        {
                                                            'port_c_scope_14606: {
                                                                let fresh22 =
                                                                    &raw mut *(*(*(*vec_eig_1st
                                                                        .offset(
                                                                            id_ij_each as isize,
                                                                        ))
                                                                    .offset(kprocs as isize))
                                                                    .offset(spin as isize))
                                                                    .offset(i as isize);
                                                                *fresh22 = malloc(
                                                                    (::core::mem::size_of::<dcomplex>() as size_t)
                                                                        .wrapping_mul(
                                                                            (T_NumOrbs + 1 as ::core::ffi::c_int) as size_t,
                                                                        ),
                                                                ) as *mut dcomplex;
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    let fresh23 = &raw mut *(*(*vec_eig_2nd
                                                        .offset(id_ij_each as isize))
                                                    .offset(kprocs as isize))
                                                    .offset(spin as isize);
                                                    *fresh23 = malloc(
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
                                                    'port_c_scope_14525: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i
                                                            <= *NumOrbs_2nd
                                                                .offset(id_ij_each as isize)
                                                        {
                                                            'port_c_scope_14529: {
                                                                let fresh24 =
                                                                    &raw mut *(*(*(*vec_eig_2nd
                                                                        .offset(
                                                                            id_ij_each as isize,
                                                                        ))
                                                                    .offset(kprocs as isize))
                                                                    .offset(spin as isize))
                                                                    .offset(i as isize);
                                                                *fresh24 = malloc(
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
                            'port_c_scope_14038: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                    Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize))
                                        .offset(h_AN as isize);
                                    Rn = *(*CGlobals::ncn.offset(ct_AN as isize))
                                        .offset(h_AN as isize);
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
                            'port_c_scope_14039: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *NumOrbs_1st.offset(id_ij_each as isize) {
                                    'port_c_scope_14325: {
                                        'port_c_scope_14326: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < *NumOrbs_1st.offset(id_ij_each as isize) {
                                                'port_c_scope_14330: {
                                                    (*(*(*dH_1st.offset(id_ij_each as isize))
                                                        .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                        .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                        .r = *(*(*(*(*CGlobals::Hks.offset(0 as ::core::ffi::c_int as isize))
                                                        .offset(ct_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize)
                                                        - *(*(*(*(*CGlobals::Hks.offset(1 as ::core::ffi::c_int as isize))
                                                            .offset(ct_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                    (*(*(*dH_1st.offset(id_ij_each as isize))
                                                        .offset((i + 1 as ::core::ffi::c_int) as isize))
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
                            'port_c_scope_14041: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                    Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize))
                                        .offset(h_AN as isize);
                                    Rn = *(*CGlobals::ncn.offset(ct_AN as isize))
                                        .offset(h_AN as isize);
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
                            'port_c_scope_14042: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *NumOrbs_2nd.offset(id_ij_each as isize) {
                                    'port_c_scope_14132: {
                                        'port_c_scope_14133: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < *NumOrbs_2nd.offset(id_ij_each as isize) {
                                                'port_c_scope_14137: {
                                                    (*(*(*dH_2nd.offset(id_ij_each as isize))
                                                        .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                        .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                        .r = *(*(*(*(*CGlobals::Hks.offset(0 as ::core::ffi::c_int as isize))
                                                        .offset(ct_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize)
                                                        - *(*(*(*(*CGlobals::Hks.offset(1 as ::core::ffi::c_int as isize))
                                                            .offset(ct_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                    (*(*(*dH_2nd.offset(id_ij_each as isize))
                                                        .offset((i + 1 as ::core::ffi::c_int) as isize))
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
                                'port_c_scope_14045: {
                                    dcplx_basis_transformation(
                                        *NumOrbs_1st.offset(id_ij_each as isize),
                                        *(*CGlobals::LNO_mat
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(id_1st as isize),
                                        *dH_1st.offset(id_ij_each as isize),
                                        *(*CGlobals::LNO_mat
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(id_1st as isize),
                                    );
                                    dcplx_basis_transformation(
                                        *NumOrbs_2nd.offset(id_ij_each as isize),
                                        *(*CGlobals::LNO_mat
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(id_2nd as isize),
                                        *dH_2nd.offset(id_ij_each as isize),
                                        *(*CGlobals::LNO_mat
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(id_2nd as isize),
                                    );
                                }
                            }
                        }
                        id_ij_each += 1;
                    }
                }
                dtime(&raw mut time_eig_start);
                'port_c_scope_10653: {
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
                            'port_c_scope_13539: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin <= CGlobals::SpinP_switch {
                                    'port_c_scope_13543: {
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
                                        'port_c_scope_13546: {
                                            id_ij_each = 0 as ::core::ffi::c_int;
                                            while id_ij_each < CGlobals::num_ij_bunch {
                                                id_ij_total =
                                                    CGlobals::num_ij_bunch * id_bunch + id_ij_each;
                                                if !(id_ij_total >= CGlobals::num_ij_total) {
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
                                                    'port_c_scope_13555: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *NumOrbs_1st
                                                            .offset(id_ij_each as isize)
                                                        {
                                                            'port_c_scope_13678: {
                                                                'port_c_scope_13679: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < T_NumOrbs {
                                                                        'port_c_scope_13683: {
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
                                                    'port_c_scope_13556: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *NumOrbs_2nd
                                                            .offset(id_ij_each as isize)
                                                        {
                                                            'port_c_scope_13560: {
                                                                'port_c_scope_13561: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < T_NumOrbs {
                                                                        'port_c_scope_13565: {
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
                dtime(&raw mut time_eig_end);
                *dt_eig.offset(0 as ::core::ffi::c_int as isize) = time_eig_end - time_eig_start;
                'port_c_scope_10657: {
                    id_ij_each = 1 as ::core::ffi::c_int;
                    while id_ij_each < CGlobals::num_ij_bunch {
                        'port_c_scope_13490: {
                            *dt_eig.offset(id_ij_each as isize) = 0.0f64;
                        }
                        id_ij_each += 1;
                    }
                }
                'port_c_scope_10658: {
                    id_ij_each = 0 as ::core::ffi::c_int;
                    while id_ij_each < CGlobals::num_ij_bunch {
                        id_ij_total = CGlobals::num_ij_bunch * id_bunch + id_ij_each;
                        if !(id_ij_total >= CGlobals::num_ij_total) {
                            dtime(&raw mut time_Jij_start);
                            *Jij.offset(id_ij_each as isize) = 0.0f64;
                            'port_c_scope_10674: {
                                Eloop = 0 as ::core::ffi::c_int;
                                while Eloop < CGlobals::num_poles {
                                    'port_c_scope_11356: {
                                        Ener.r = CGlobals::ChemP;
                                        Ener.i = inv_beta * (*Z_Fermi.offset(Eloop as isize)).i;
                                        'port_c_scope_11359: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i <= *NumOrbs_1st.offset(id_ij_each as isize) {
                                                'port_c_scope_13322: {
                                                    'port_c_scope_13323: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j
                                                            <= *NumOrbs_2nd
                                                                .offset(id_ij_each as isize)
                                                        {
                                                            'port_c_scope_13327: {
                                                                (*(*(*Green_up.offset(
                                                                    id_ij_each as isize,
                                                                ))
                                                                .offset(j as isize))
                                                                .offset(i as isize))
                                                                .r = 0.0f64;
                                                                (*(*(*Green_up.offset(
                                                                    id_ij_each as isize,
                                                                ))
                                                                .offset(j as isize))
                                                                .offset(i as isize))
                                                                .i = 0.0f64;
                                                                (*(*(*Green_down.offset(
                                                                    id_ij_each as isize,
                                                                ))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .r = 0.0f64;
                                                                (*(*(*Green_down.offset(
                                                                    id_ij_each as isize,
                                                                ))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .i = 0.0f64;
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                        'port_c_scope_11360: {
                                            kloop = 0 as ::core::ffi::c_int;
                                            while kloop
                                                < CGlobals::num_Kgrid
                                                    [0 as ::core::ffi::c_int as usize]
                                                    * CGlobals::num_Kgrid
                                                        [1 as ::core::ffi::c_int as usize]
                                                    * CGlobals::num_Kgrid
                                                        [2 as ::core::ffi::c_int as usize]
                                            {
                                                kprocs = kloop / numprocs;
                                                if !(kloop % numprocs != myid) {
                                                    k1 = *(*KGrids.offset(kprocs as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize);
                                                    k2 = *(*KGrids.offset(kprocs as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                                    k3 = *(*KGrids.offset(kprocs as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                                    k_R = *(*KGrids.offset(kprocs as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                        * *(*CGlobals::id_cell
                                                            .offset(id_ij_total as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                            as ::core::ffi::c_double
                                                        + *(*KGrids.offset(kprocs as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                            * *(*CGlobals::id_cell
                                                                .offset(id_ij_total as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double
                                                        + *(*KGrids.offset(kprocs as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                            * *(*CGlobals::id_cell
                                                                .offset(id_ij_total as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double;
                                                    k_R = 2.0f64 * PI * k_R;
                                                    mat_1 = malloc(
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
                                                    mat_2 = malloc(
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
                                                    'port_c_scope_12059: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i
                                                            <= *NumOrbs_2nd
                                                                .offset(id_ij_each as isize)
                                                        {
                                                            'port_c_scope_13078: {
                                                                let fresh25 = &raw mut *mat_1
                                                                    .offset(i as isize);
                                                                *fresh25 = malloc(
                                                                    (::core::mem::size_of::<dcomplex>() as size_t)
                                                                        .wrapping_mul(
                                                                            (T_NumOrbs + 1 as ::core::ffi::c_int) as size_t,
                                                                        ),
                                                                ) as *mut dcomplex;
                                                                let fresh26 = &raw mut *mat_2
                                                                    .offset(i as isize);
                                                                *fresh26 = malloc(
                                                                    (::core::mem::size_of::<dcomplex>() as size_t)
                                                                        .wrapping_mul(
                                                                            (*NumOrbs_1st.offset(id_ij_each as isize)
                                                                                + 1 as ::core::ffi::c_int) as size_t,
                                                                        ),
                                                                ) as *mut dcomplex;
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    'port_c_scope_12060: {
                                                        i = 1 as ::core::ffi::c_int;
                                                        while i
                                                            <= *NumOrbs_2nd
                                                                .offset(id_ij_each as isize)
                                                        {
                                                            'port_c_scope_12857: {
                                                                'port_c_scope_12858: {
                                                                    n = 1 as ::core::ffi::c_int;
                                                                    while n <= T_NumOrbs {
                                                                        'port_c_scope_12862: {
                                                                            E_r = Ener.r
                                                                                - *(*(*val_eig.offset(kprocs as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(n as isize);
                                                                            E_i = Ener.i + eta;
                                                                            G_r = E_r
                                                                                / (E_r * E_r
                                                                                    + E_i * E_i);
                                                                            G_i = -E_i
                                                                                / (E_r * E_r
                                                                                    + E_i * E_i);
                                                                            (*(*mat_1.offset(i as isize)).offset(n as isize)).r = (*(*(*(*(*vec_eig_2nd
                                                                                .offset(id_ij_each as isize))
                                                                                .offset(kprocs as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(i as isize))
                                                                                .offset(n as isize))
                                                                                .r * G_r
                                                                                - (*(*(*(*(*vec_eig_2nd.offset(id_ij_each as isize))
                                                                                    .offset(kprocs as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(n as isize))
                                                                                    .i * G_i;
                                                                            (*(*mat_1.offset(i as isize)).offset(n as isize)).i = (*(*(*(*(*vec_eig_2nd
                                                                                .offset(id_ij_each as isize))
                                                                                .offset(kprocs as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(i as isize))
                                                                                .offset(n as isize))
                                                                                .r * G_i
                                                                                + (*(*(*(*(*vec_eig_2nd.offset(id_ij_each as isize))
                                                                                    .offset(kprocs as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(n as isize))
                                                                                    .i * G_r;
                                                                        }
                                                                        n += 1;
                                                                    }
                                                                }
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    matmul_dcomplex_lapack(
                                                        b"N\0" as *const u8
                                                            as *const ::core::ffi::c_char
                                                            as *mut ::core::ffi::c_char,
                                                        b"C\0" as *const u8
                                                            as *const ::core::ffi::c_char
                                                            as *mut ::core::ffi::c_char,
                                                        *NumOrbs_2nd.offset(id_ij_each as isize),
                                                        *NumOrbs_1st.offset(id_ij_each as isize),
                                                        T_NumOrbs,
                                                        mat_1,
                                                        *(*(*vec_eig_1st
                                                            .offset(id_ij_each as isize))
                                                        .offset(kprocs as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize),
                                                        mat_2,
                                                    );
                                                    'port_c_scope_12062: {
                                                        i = 1 as ::core::ffi::c_int;
                                                        while i
                                                            <= *NumOrbs_2nd
                                                                .offset(id_ij_each as isize)
                                                        {
                                                            'port_c_scope_12682: {
                                                                'port_c_scope_12683: {
                                                                    j = 1 as ::core::ffi::c_int;
                                                                    while j
                                                                        <= *NumOrbs_1st.offset(
                                                                            id_ij_each as isize,
                                                                        )
                                                                    {
                                                                        'port_c_scope_12687: {
                                                                            (*(*(*Green_up.offset(id_ij_each as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize))
                                                                                .r
                                                                                += (*(*mat_2.offset(i as isize)).offset(j as isize)).r
                                                                                    * cos(k_R)
                                                                                    - (*(*mat_2.offset(i as isize)).offset(j as isize)).i
                                                                                        * sin(k_R);
                                                                            (*(*(*Green_up.offset(id_ij_each as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize))
                                                                                .i
                                                                                += (*(*mat_2.offset(i as isize)).offset(j as isize)).r
                                                                                    * sin(k_R)
                                                                                    + (*(*mat_2.offset(i as isize)).offset(j as isize)).i
                                                                                        * cos(k_R);
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    'port_c_scope_12063: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i
                                                            <= *NumOrbs_2nd
                                                                .offset(id_ij_each as isize)
                                                        {
                                                            'port_c_scope_12644: {
                                                                free(*mat_1.offset(i as isize)
                                                                    as *mut ::core::ffi::c_void);
                                                                free(*mat_2.offset(i as isize)
                                                                    as *mut ::core::ffi::c_void);
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    free(mat_1 as *mut ::core::ffi::c_void);
                                                    free(mat_2 as *mut ::core::ffi::c_void);
                                                    mat_1 = malloc(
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
                                                    mat_2 = malloc(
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
                                                    'port_c_scope_12068: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i
                                                            <= *NumOrbs_1st
                                                                .offset(id_ij_each as isize)
                                                        {
                                                            'port_c_scope_12538: {
                                                                let fresh27 = &raw mut *mat_1
                                                                    .offset(i as isize);
                                                                *fresh27 = malloc(
                                                                    (::core::mem::size_of::<dcomplex>() as size_t)
                                                                        .wrapping_mul(
                                                                            (T_NumOrbs + 1 as ::core::ffi::c_int) as size_t,
                                                                        ),
                                                                ) as *mut dcomplex;
                                                                let fresh28 = &raw mut *mat_2
                                                                    .offset(i as isize);
                                                                *fresh28 = malloc(
                                                                    (::core::mem::size_of::<dcomplex>() as size_t)
                                                                        .wrapping_mul(
                                                                            (*NumOrbs_2nd.offset(id_ij_each as isize)
                                                                                + 1 as ::core::ffi::c_int) as size_t,
                                                                        ),
                                                                ) as *mut dcomplex;
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    'port_c_scope_12069: {
                                                        n = 1 as ::core::ffi::c_int;
                                                        while n <= T_NumOrbs {
                                                            'port_c_scope_12309: {
                                                                E_r = Ener.r
                                                                    - *(*(*val_eig
                                                                        .offset(kprocs as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(n as isize);
                                                                E_i = Ener.i + eta;
                                                                G_r = E_r / (E_r * E_r + E_i * E_i);
                                                                G_i =
                                                                    -E_i / (E_r * E_r + E_i * E_i);
                                                                'port_c_scope_12314: {
                                                                    i = 1 as ::core::ffi::c_int;
                                                                    while i
                                                                        <= *NumOrbs_1st.offset(
                                                                            id_ij_each as isize,
                                                                        )
                                                                    {
                                                                        'port_c_scope_12318: {
                                                                            (*(*mat_1.offset(i as isize)).offset(n as isize)).r = (*(*(*(*(*vec_eig_1st
                                                                                .offset(id_ij_each as isize))
                                                                                .offset(kprocs as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(i as isize))
                                                                                .offset(n as isize))
                                                                                .r * G_r
                                                                                - (*(*(*(*(*vec_eig_1st.offset(id_ij_each as isize))
                                                                                    .offset(kprocs as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(n as isize))
                                                                                    .i * G_i;
                                                                            (*(*mat_1.offset(i as isize)).offset(n as isize)).i = (*(*(*(*(*vec_eig_1st
                                                                                .offset(id_ij_each as isize))
                                                                                .offset(kprocs as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(i as isize))
                                                                                .offset(n as isize))
                                                                                .r * G_i
                                                                                + (*(*(*(*(*vec_eig_1st.offset(id_ij_each as isize))
                                                                                    .offset(kprocs as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(n as isize))
                                                                                    .i * G_r;
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                            n += 1;
                                                        }
                                                    }
                                                    matmul_dcomplex_lapack(
                                                        b"N\0" as *const u8
                                                            as *const ::core::ffi::c_char
                                                            as *mut ::core::ffi::c_char,
                                                        b"C\0" as *const u8
                                                            as *const ::core::ffi::c_char
                                                            as *mut ::core::ffi::c_char,
                                                        *NumOrbs_1st.offset(id_ij_each as isize),
                                                        *NumOrbs_2nd.offset(id_ij_each as isize),
                                                        T_NumOrbs,
                                                        mat_1,
                                                        *(*(*vec_eig_2nd
                                                            .offset(id_ij_each as isize))
                                                        .offset(kprocs as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize),
                                                        mat_2,
                                                    );
                                                    'port_c_scope_12071: {
                                                        i = 1 as ::core::ffi::c_int;
                                                        while i
                                                            <= *NumOrbs_1st
                                                                .offset(id_ij_each as isize)
                                                        {
                                                            'port_c_scope_12128: {
                                                                'port_c_scope_12129: {
                                                                    j = 1 as ::core::ffi::c_int;
                                                                    while j
                                                                        <= *NumOrbs_2nd.offset(
                                                                            id_ij_each as isize,
                                                                        )
                                                                    {
                                                                        'port_c_scope_12133: {
                                                                            (*(*(*Green_down.offset(id_ij_each as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize))
                                                                                .r
                                                                                += (*(*mat_2.offset(i as isize)).offset(j as isize)).r
                                                                                    * cos(-k_R)
                                                                                    - (*(*mat_2.offset(i as isize)).offset(j as isize)).i
                                                                                        * sin(-k_R);
                                                                            (*(*(*Green_down.offset(id_ij_each as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize))
                                                                                .i
                                                                                += (*(*mat_2.offset(i as isize)).offset(j as isize)).r
                                                                                    * sin(-k_R)
                                                                                    + (*(*mat_2.offset(i as isize)).offset(j as isize)).i
                                                                                        * cos(-k_R);
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    'port_c_scope_12072: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i
                                                            <= *NumOrbs_1st
                                                                .offset(id_ij_each as isize)
                                                        {
                                                            'port_c_scope_12090: {
                                                                free(*mat_1.offset(i as isize)
                                                                    as *mut ::core::ffi::c_void);
                                                                free(*mat_2.offset(i as isize)
                                                                    as *mut ::core::ffi::c_void);
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    free(mat_1 as *mut ::core::ffi::c_void);
                                                    free(mat_2 as *mut ::core::ffi::c_void);
                                                }
                                                kloop += 1;
                                            }
                                        }
                                        MPI_Barrier(comm1);
                                        'port_c_scope_11362: {
                                            i = 1 as ::core::ffi::c_int;
                                            while i <= *NumOrbs_2nd.offset(id_ij_each as isize) {
                                                'port_c_scope_11793: {
                                                    'port_c_scope_11794: {
                                                        j = 1 as ::core::ffi::c_int;
                                                        while j
                                                            <= *NumOrbs_1st
                                                                .offset(id_ij_each as isize)
                                                        {
                                                            'port_c_scope_11798: {
                                                                MPI_Allreduce(
                                                                    &raw mut (*(*(*Green_up.offset(id_ij_each as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .r as *const ::core::ffi::c_void,
                                                                    &raw mut (*(*(*Green_up_sum.offset(id_ij_each as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .r as *mut ::core::ffi::c_void,
                                                                    1 as ::core::ffi::c_int,
                                                                    MPI_DOUBLE,
                                                                    MPI_SUM,
                                                                    comm1,
                                                                );
                                                                MPI_Allreduce(
                                                                    &raw mut (*(*(*Green_up.offset(id_ij_each as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .i as *const ::core::ffi::c_void,
                                                                    &raw mut (*(*(*Green_up_sum.offset(id_ij_each as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .i as *mut ::core::ffi::c_void,
                                                                    1 as ::core::ffi::c_int,
                                                                    MPI_DOUBLE,
                                                                    MPI_SUM,
                                                                    comm1,
                                                                );
                                                                MPI_Allreduce(
                                                                    &raw mut (*(*(*Green_down.offset(id_ij_each as isize))
                                                                        .offset(j as isize))
                                                                        .offset(i as isize))
                                                                        .r as *const ::core::ffi::c_void,
                                                                    &raw mut (*(*(*Green_down_sum.offset(id_ij_each as isize))
                                                                        .offset(j as isize))
                                                                        .offset(i as isize))
                                                                        .r as *mut ::core::ffi::c_void,
                                                                    1 as ::core::ffi::c_int,
                                                                    MPI_DOUBLE,
                                                                    MPI_SUM,
                                                                    comm1,
                                                                );
                                                                MPI_Allreduce(
                                                                    &raw mut (*(*(*Green_down.offset(id_ij_each as isize))
                                                                        .offset(j as isize))
                                                                        .offset(i as isize))
                                                                        .i as *const ::core::ffi::c_void,
                                                                    &raw mut (*(*(*Green_down_sum.offset(id_ij_each as isize))
                                                                        .offset(j as isize))
                                                                        .offset(i as isize))
                                                                        .i as *mut ::core::ffi::c_void,
                                                                    1 as ::core::ffi::c_int,
                                                                    MPI_DOUBLE,
                                                                    MPI_SUM,
                                                                    comm1,
                                                                );
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                        MPI_Barrier(comm1);
                                        mat_1 = malloc(
                                            (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                .wrapping_mul(
                                                    (*NumOrbs_1st.offset(id_ij_each as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut *mut dcomplex;
                                        mat_2 = malloc(
                                            (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                .wrapping_mul(
                                                    (*NumOrbs_1st.offset(id_ij_each as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut *mut dcomplex;
                                        'port_c_scope_11366: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i <= *NumOrbs_1st.offset(id_ij_each as isize) {
                                                'port_c_scope_11689: {
                                                    let fresh29 =
                                                        &raw mut *mat_1.offset(i as isize);
                                                    *fresh29 = malloc(
                                                        (::core::mem::size_of::<dcomplex>()
                                                            as size_t)
                                                            .wrapping_mul(
                                                                (*NumOrbs_2nd
                                                                    .offset(id_ij_each as isize)
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as size_t,
                                                            ),
                                                    )
                                                        as *mut dcomplex;
                                                    let fresh30 =
                                                        &raw mut *mat_2.offset(i as isize);
                                                    *fresh30 = malloc(
                                                        (::core::mem::size_of::<dcomplex>()
                                                            as size_t)
                                                            .wrapping_mul(
                                                                (*NumOrbs_2nd
                                                                    .offset(id_ij_each as isize)
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as size_t,
                                                            ),
                                                    )
                                                        as *mut dcomplex;
                                                }
                                                i += 1;
                                            }
                                        }
                                        matmul_dcomplex_lapack(
                                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            *NumOrbs_1st.offset(id_ij_each as isize),
                                            *NumOrbs_2nd.offset(id_ij_each as isize),
                                            *NumOrbs_1st.offset(id_ij_each as isize),
                                            *dH_1st.offset(id_ij_each as isize),
                                            *Green_down_sum.offset(id_ij_each as isize),
                                            mat_1,
                                        );
                                        matmul_dcomplex_lapack(
                                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            *NumOrbs_1st.offset(id_ij_each as isize),
                                            *NumOrbs_2nd.offset(id_ij_each as isize),
                                            *NumOrbs_2nd.offset(id_ij_each as isize),
                                            mat_1,
                                            *dH_2nd.offset(id_ij_each as isize),
                                            mat_2,
                                        );
                                        'port_c_scope_11369: {
                                            i = 1 as ::core::ffi::c_int;
                                            while i <= *NumOrbs_1st.offset(id_ij_each as isize) {
                                                'port_c_scope_11428: {
                                                    'port_c_scope_11429: {
                                                        j = 1 as ::core::ffi::c_int;
                                                        while j
                                                            <= *NumOrbs_2nd
                                                                .offset(id_ij_each as isize)
                                                        {
                                                            'port_c_scope_11433: {
                                                                *Jij.offset(id_ij_each as isize)
                                                                    += (*Res_Fermi.offset(Eloop as isize)).r
                                                                        * ((*(*mat_2.offset(i as isize)).offset(j as isize)).r
                                                                            * (*(*(*Green_up_sum.offset(id_ij_each as isize))
                                                                                .offset(j as isize))
                                                                                .offset(i as isize))
                                                                                .r
                                                                            - (*(*mat_2.offset(i as isize)).offset(j as isize)).i
                                                                                * (*(*(*Green_up_sum.offset(id_ij_each as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(i as isize))
                                                                                    .i)
                                                                        - (*Res_Fermi.offset(Eloop as isize)).i
                                                                            * ((*(*mat_2.offset(i as isize)).offset(j as isize)).r
                                                                                * (*(*(*Green_up_sum.offset(id_ij_each as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(i as isize))
                                                                                    .i
                                                                                + (*(*mat_2.offset(i as isize)).offset(j as isize)).i
                                                                                    * (*(*(*Green_up_sum.offset(id_ij_each as isize))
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
                                        'port_c_scope_11370: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i <= *NumOrbs_1st.offset(id_ij_each as isize) {
                                                'port_c_scope_11390: {
                                                    free(*mat_1.offset(i as isize)
                                                        as *mut ::core::ffi::c_void);
                                                    free(*mat_2.offset(i as isize)
                                                        as *mut ::core::ffi::c_void);
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(mat_1 as *mut ::core::ffi::c_void);
                                        free(mat_2 as *mut ::core::ffi::c_void);
                                    }
                                    Eloop += 1;
                                }
                            }
                            dtime(&raw mut time_Jij_end);
                            *dt_Jij.offset(id_ij_each as isize) = time_Jij_end - time_Jij_start;
                            *Jij.offset(id_ij_each as isize) = 0.5f64
                                * *Jij.offset(id_ij_each as isize)
                                * inv_beta
                                / (CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                                    * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                                    * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                                    * (CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                                        * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                                        * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]))
                                    as ::core::ffi::c_double;
                            if myid == Host_ID {
                                'port_c_scope_11167: {
                                    printf(
                                        b"%5i %5i %5i %5i %5i %18.12f %18.12f %14.5f %14.5f\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                        *(*CGlobals::id_atom.offset(id_ij_total as isize))
                                            .offset(0 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::id_atom.offset(id_ij_total as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::id_cell.offset(id_ij_total as isize))
                                            .offset(0 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::id_cell.offset(id_ij_total as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::id_cell.offset(id_ij_total as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                                        *Jij.offset(id_ij_each as isize)
                                            * 27.211386f64
                                            * 1000 as ::core::ffi::c_int as ::core::ffi::c_double,
                                        *Jij.offset(id_ij_each as isize)
                                            * 2 as ::core::ffi::c_int as ::core::ffi::c_double
                                            * 1000 as ::core::ffi::c_int as ::core::ffi::c_double,
                                        *dt_eig.offset(id_ij_each as isize),
                                        *dt_Jij.offset(id_ij_each as isize),
                                    );
                                    fflush(CGlobals::stdout);
                                }
                            }
                            'port_c_scope_10679: {
                                j = 0 as ::core::ffi::c_int;
                                while j < *NumOrbs_1st.offset(id_ij_each as isize)
                                    + 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_11136: {
                                        free(
                                            *(*dH_1st.offset(id_ij_each as isize))
                                                .offset(j as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    j += 1;
                                }
                            }
                            free(*dH_1st.offset(id_ij_each as isize) as *mut ::core::ffi::c_void);
                            'port_c_scope_10681: {
                                j = 0 as ::core::ffi::c_int;
                                while j < *NumOrbs_2nd.offset(id_ij_each as isize)
                                    + 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_11093: {
                                        free(
                                            *(*dH_2nd.offset(id_ij_each as isize))
                                                .offset(j as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    j += 1;
                                }
                            }
                            free(*dH_2nd.offset(id_ij_each as isize) as *mut ::core::ffi::c_void);
                            'port_c_scope_10683: {
                                j = 0 as ::core::ffi::c_int;
                                while j < *NumOrbs_2nd.offset(id_ij_each as isize)
                                    + 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_11050: {
                                        free(
                                            *(*Green_up.offset(id_ij_each as isize))
                                                .offset(j as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    j += 1;
                                }
                            }
                            free(*Green_up.offset(id_ij_each as isize) as *mut ::core::ffi::c_void);
                            'port_c_scope_10685: {
                                j = 0 as ::core::ffi::c_int;
                                while j < *NumOrbs_1st.offset(id_ij_each as isize)
                                    + 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_11007: {
                                        free(
                                            *(*Green_down.offset(id_ij_each as isize))
                                                .offset(j as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    j += 1;
                                }
                            }
                            free(
                                *Green_down.offset(id_ij_each as isize) as *mut ::core::ffi::c_void
                            );
                            'port_c_scope_10687: {
                                j = 0 as ::core::ffi::c_int;
                                while j < *NumOrbs_2nd.offset(id_ij_each as isize)
                                    + 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_10964: {
                                        free(
                                            *(*Green_up_sum.offset(id_ij_each as isize))
                                                .offset(j as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    j += 1;
                                }
                            }
                            free(*Green_up_sum.offset(id_ij_each as isize)
                                as *mut ::core::ffi::c_void);
                            'port_c_scope_10689: {
                                j = 0 as ::core::ffi::c_int;
                                while j < *NumOrbs_1st.offset(id_ij_each as isize)
                                    + 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_10921: {
                                        free(
                                            *(*Green_down_sum.offset(id_ij_each as isize))
                                                .offset(j as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    j += 1;
                                }
                            }
                            free(*Green_down_sum.offset(id_ij_each as isize)
                                as *mut ::core::ffi::c_void);
                            'port_c_scope_10691: {
                                kprocs = 0 as ::core::ffi::c_int;
                                while kprocs
                                    < CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                                        * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                                        * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                                        / numprocs
                                        + 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_10718: {
                                        'port_c_scope_10719: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin <= CGlobals::SpinP_switch {
                                                'port_c_scope_10753: {
                                                    'port_c_scope_10754: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j
                                                            <= *NumOrbs_1st
                                                                .offset(id_ij_each as isize)
                                                        {
                                                            'port_c_scope_10836: {
                                                                free(
                                                                    *(*(*(*vec_eig_1st.offset(
                                                                        id_ij_each as isize,
                                                                    ))
                                                                    .offset(kprocs as isize))
                                                                    .offset(spin as isize))
                                                                    .offset(j as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                    'port_c_scope_10755: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j
                                                            <= *NumOrbs_2nd
                                                                .offset(id_ij_each as isize)
                                                        {
                                                            'port_c_scope_10797: {
                                                                free(
                                                                    *(*(*(*vec_eig_2nd.offset(
                                                                        id_ij_each as isize,
                                                                    ))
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
                                                        *(*(*vec_eig_1st
                                                            .offset(id_ij_each as isize))
                                                        .offset(kprocs as isize))
                                                        .offset(spin as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                    free(
                                                        *(*(*vec_eig_2nd
                                                            .offset(id_ij_each as isize))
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
                            free(*vec_eig_1st.offset(id_ij_each as isize)
                                as *mut ::core::ffi::c_void);
                            free(*vec_eig_2nd.offset(id_ij_each as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        id_ij_each += 1;
                    }
                }
                MPI_Barrier(comm1);
            }
            id_bunch += 1;
        }
    }
    free(NumOrbs_1st as *mut ::core::ffi::c_void);
    free(NumOrbs_2nd as *mut ::core::ffi::c_void);
    free(vec_eig_1st as *mut ::core::ffi::c_void);
    free(vec_eig_2nd as *mut ::core::ffi::c_void);
    free(dH_1st as *mut ::core::ffi::c_void);
    free(dH_2nd as *mut ::core::ffi::c_void);
    free(S_1st as *mut ::core::ffi::c_void);
    free(S_2nd as *mut ::core::ffi::c_void);
    free(Jij as *mut ::core::ffi::c_void);
    free(Jij_sum as *mut ::core::ffi::c_void);
    free(dt_eig as *mut ::core::ffi::c_void);
    free(dt_Jij as *mut ::core::ffi::c_void);
    free(Green_up as *mut ::core::ffi::c_void);
    free(Green_down as *mut ::core::ffi::c_void);
    free(Green_up_sum as *mut ::core::ffi::c_void);
    free(Green_down_sum as *mut ::core::ffi::c_void);
    free(Z_Fermi as *mut ::core::ffi::c_void);
    free(Res_Fermi as *mut ::core::ffi::c_void);
    'port_c_scope_10305: {
        kprocs = 0 as ::core::ffi::c_int;
        while kprocs
            < CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                / numprocs
                + 1 as ::core::ffi::c_int
        {
            'port_c_scope_10449: {
                'port_c_scope_10450: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_10465: {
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
    'port_c_scope_10307: {
        kprocs = 0 as ::core::ffi::c_int;
        while kprocs
            < CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                * CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                / numprocs
                + 1 as ::core::ffi::c_int
        {
            'port_c_scope_10396: {
                free(*KGrids.offset(kprocs as isize) as *mut ::core::ffi::c_void);
            }
            kprocs += 1;
        }
    }
    free(KGrids as *mut ::core::ffi::c_void);
    free(MP as *mut ::core::ffi::c_void);
    'port_c_scope_10310: {
        j = 0 as ::core::ffi::c_int;
        while j <= T_NumOrbs {
            'port_c_scope_10358: {
                free(*H.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(H as *mut ::core::ffi::c_void);
    'port_c_scope_10312: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_10326: {
                free(*S.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S as *mut ::core::ffi::c_void);
}
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const Flag_interactive: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;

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
        pub(super) static mut total_mem: ::core::ffi::c_double;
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
