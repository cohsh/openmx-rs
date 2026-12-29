// Original source: source/TRAN_CDen_Main.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    #[link_name = "port_fclose"]
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    #[link_name = "port_fopen"]
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    #[link_name = "port_fwrite"]
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn fileno(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fftw_execute(p: fftw_plan);
    fn fftw_destroy_plan(p: fftw_plan);
    fn fftw_malloc(n: size_t) -> *mut ::core::ffi::c_void;
    fn fftw_free(p: *mut ::core::ffi::c_void);
    fn fftw_plan_dft_1d(
        n: ::core::ffi::c_int,
        r#in: *mut fftw_complex,
        out: *mut fftw_complex,
        sign: ::core::ffi::c_int,
        flags: ::core::ffi::c_uint,
    ) -> fftw_plan;

    fn MPI_Allreduce(
        sendbuf: *const ::core::ffi::c_void,
        recvbuf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        op: MPI_Op,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Barrier"]
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn fsync(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn Get_dOrbitals(
        wan: ::core::ffi::c_int,
        R: ::core::ffi::c_double,
        Q: ::core::ffi::c_double,
        P: ::core::ffi::c_double,
        dChi: *mut *mut ::core::ffi::c_double,
    );
    fn Fuzzy_Weight(
        ct_AN: ::core::ffi::c_int,
        Mc_AN: ::core::ffi::c_int,
        Rn: ::core::ffi::c_int,
        x: ::core::ffi::c_double,
        y: ::core::ffi::c_double,
        z: ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Dot_Product(
        a: *mut ::core::ffi::c_double,
        b: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Get_Grid_XYZ(GN: ::core::ffi::c_int, xyz: *mut ::core::ffi::c_double);
    fn Get_Value_inReal2D(
        complex_flag: ::core::ffi::c_int,
        ReVr: *mut ::core::ffi::c_double,
        ImVr: *mut ::core::ffi::c_double,
        ReVk: *mut ::core::ffi::c_double,
        ImVk: *mut ::core::ffi::c_double,
    );
    fn FFT2D_Poisson(
        ReRhor: *mut ::core::ffi::c_double,
        ImRhor: *mut ::core::ffi::c_double,
        ReRhok: *mut ::core::ffi::c_double,
        ImRhok: *mut ::core::ffi::c_double,
    );
    fn zgtsv_(
        n: *mut INTEGER,
        nrhs: *mut INTEGER,
        dl: *mut dcomplex,
        d__: *mut dcomplex,
        du: *mut dcomplex,
        b: *mut dcomplex,
        ldb: *mut INTEGER,
        info: *mut INTEGER,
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
pub type fftw_complex = [::core::ffi::c_double; 2];
pub type fftw_plan = *mut fftw_plan_s;
pub type MPI_Comm = *mut ompi_communicator_t;
pub type MPI_Datatype = *mut ompi_datatype_t;
pub type MPI_Op = *mut ompi_op_t;
pub type Type_DS_VNA = ::core::ffi::c_float;
pub type Type_Orbs_Grid = ::core::ffi::c_float;
pub type INTEGER = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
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
pub const FFTW_ESTIMATE: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int;
pub const MPI_IN_PLACE: *mut ::core::ffi::c_void =
    1 as ::core::ffi::c_int as *mut ::core::ffi::c_void;
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const BohrR: ::core::ffi::c_double = 0.529177249f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

unsafe extern "C" fn TRAN_Calc_Orb2Real(
    mut NUM_c: ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut JOrb: *mut *mut ::core::ffi::c_double,
    mut JReal: *mut ::core::ffi::c_double,
    mut SCC: *mut dcomplex,
) {
    let mut myid: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut Rnh: ::core::ffi::c_int = 0;
    let mut Nog: ::core::ffi::c_int = 0;
    let mut Nc: ::core::ffi::c_int = 0;
    let mut Nh: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    'port_c_scope_15858: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_15898: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_15900: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                        Mh_AN = *CGlobals::F_G2M.offset(Gh_AN as isize);
                        Rnh = *(*CGlobals::ncn.offset(Gc_AN as isize)).offset(h_AN as isize);
                        if !(*(*CGlobals::atv_ijk.offset(Rnh as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            != 0 as ::core::ffi::c_int)
                        {
                            'port_c_scope_15909: {
                                Nog = 0 as ::core::ffi::c_int;
                                while Nog
                                    < *(*CGlobals::NumOLG.offset(Mc_AN as isize))
                                        .offset(h_AN as isize)
                                {
                                    'port_c_scope_15913: {
                                        Nc = *(*(*CGlobals::GListTAtoms1.offset(Mc_AN as isize))
                                            .offset(h_AN as isize))
                                        .offset(Nog as isize);
                                        Nh = *(*(*CGlobals::GListTAtoms2.offset(Mc_AN as isize))
                                            .offset(h_AN as isize))
                                        .offset(Nog as isize);
                                        GN = *(*CGlobals::GridListAtom.offset(Mc_AN as isize))
                                            .offset(Nc as isize);
                                        Rn = *(*CGlobals::CellListAtom.offset(Mc_AN as isize))
                                            .offset(Nc as isize);
                                        if *CGlobals::G2ID.offset(Gh_AN as isize) == myid {
                                            'port_c_scope_15920: {
                                                'port_c_scope_16044: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < *CGlobals::Spe_Total_CNO.offset(
                                                        *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize)
                                                            as isize,
                                                    ) {
                                                        'port_c_scope_16048: {
                                                            'port_c_scope_16049: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < *CGlobals::Spe_Total_CNO
                                                                    .offset(
                                                                        *CGlobals::WhatSpecies
                                                                            .offset(Gh_AN as isize)
                                                                            as isize,
                                                                    )
                                                                {
                                                                    'port_c_scope_16053: {
                                                                        *JReal.offset(GN as isize)
                                                                            += *(*JOrb
                                                                                .offset(
                                                                                    (*MP.offset(Gc_AN as isize) + i - 1 as ::core::ffi::c_int)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (*MP.offset(Gh_AN as isize) + j - 1 as ::core::ffi::c_int)
                                                                                        as isize,
                                                                                )
                                                                                * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                                                    .offset(Nc as isize))
                                                                                    .offset(i as isize) as ::core::ffi::c_double
                                                                                * *(*(*CGlobals::Orbs_Grid.offset(Mh_AN as isize))
                                                                                    .offset(Nh as isize))
                                                                                    .offset(j as isize) as ::core::ffi::c_double;
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                        } else {
                                            'port_c_scope_15921: {
                                                'port_c_scope_15922: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < *CGlobals::Spe_Total_CNO.offset(
                                                        *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize)
                                                            as isize,
                                                    ) {
                                                        'port_c_scope_15926: {
                                                            'port_c_scope_15927: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < *CGlobals::Spe_Total_CNO
                                                                    .offset(
                                                                        *CGlobals::WhatSpecies
                                                                            .offset(Gh_AN as isize)
                                                                            as isize,
                                                                    )
                                                                {
                                                                    'port_c_scope_15931: {
                                                                        *JReal.offset(GN as isize)
                                                                            += *(*JOrb
                                                                                .offset(
                                                                                    (*MP.offset(Gc_AN as isize) + i - 1 as ::core::ffi::c_int)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (*MP.offset(Gh_AN as isize) + j - 1 as ::core::ffi::c_int)
                                                                                        as isize,
                                                                                )
                                                                                * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                                                    .offset(Nc as isize))
                                                                                    .offset(i as isize) as ::core::ffi::c_double
                                                                                * *(*(*(*CGlobals::Orbs_Grid_FNAN.offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(Nog as isize))
                                                                                    .offset(j as isize) as ::core::ffi::c_double;
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    Nog += 1;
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
    MPI_Allreduce(
        MPI_IN_PLACE,
        JReal as *mut ::core::ffi::c_void,
        CGlobals::TNumGrid,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
}
unsafe extern "C" fn TRAN_Current_dOrb(
    mut NUM_c: ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut JSym: *mut *mut *mut ::core::ffi::c_double,
    mut JASym: *mut *mut ::core::ffi::c_double,
    mut JReal: *mut *mut ::core::ffi::c_double,
) {
    let mut myid: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut Rnh: ::core::ffi::c_int = 0;
    let mut Nog: ::core::ffi::c_int = 0;
    let mut Nc: ::core::ffi::c_int = 0;
    let mut Nh: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut iaxis: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut dorbs0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tmp: [::core::ffi::c_double; 3] = [0.; 3];
    dorbs0 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(4 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_16336: {
        iaxis = 0 as ::core::ffi::c_int;
        while iaxis < 4 as ::core::ffi::c_int {
            let fresh0 = &raw mut *dorbs0.offset(iaxis as isize);
            *fresh0 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_double;
            iaxis += 1;
        }
    }
    'port_c_scope_16337: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c {
            'port_c_scope_17250: {
                'port_c_scope_17251: {
                    j = 0 as ::core::ffi::c_int;
                    while j < NUM_c {
                        'port_c_scope_17255: {
                            'port_c_scope_17256: {
                                iaxis = 0 as ::core::ffi::c_int;
                                while iaxis < 2 as ::core::ffi::c_int {
                                    tmp[iaxis as usize] = *(*(*JSym.offset(iaxis as isize))
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    iaxis += 1;
                                }
                            }
                            'port_c_scope_17257: {
                                iaxis = 0 as ::core::ffi::c_int;
                                while iaxis < 3 as ::core::ffi::c_int {
                                    *(*(*JSym.offset(iaxis as isize)).offset(i as isize))
                                        .offset(j as isize) = CGlobals::rtv
                                        [2 as ::core::ffi::c_int as usize]
                                        [(iaxis + 1 as ::core::ffi::c_int) as usize]
                                        * tmp[0 as ::core::ffi::c_int as usize]
                                        + CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                            [(iaxis + 1 as ::core::ffi::c_int) as usize]
                                            * tmp[1 as ::core::ffi::c_int as usize];
                                    iaxis += 1;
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
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    'port_c_scope_16339: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_16538: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_16540: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                        Mh_AN = *CGlobals::F_G2M.offset(Gh_AN as isize);
                        Rnh = *(*CGlobals::ncn.offset(Gc_AN as isize)).offset(h_AN as isize);
                        if !(*(*CGlobals::atv_ijk.offset(Rnh as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            != 0 as ::core::ffi::c_int)
                        {
                            'port_c_scope_16549: {
                                Nog = 0 as ::core::ffi::c_int;
                                while Nog
                                    < *(*CGlobals::NumOLG.offset(Mc_AN as isize))
                                        .offset(h_AN as isize)
                                {
                                    Nc = *(*(*CGlobals::GListTAtoms1.offset(Mc_AN as isize))
                                        .offset(h_AN as isize))
                                    .offset(Nog as isize);
                                    Nh = *(*(*CGlobals::GListTAtoms2.offset(Mc_AN as isize))
                                        .offset(h_AN as isize))
                                    .offset(Nog as isize);
                                    GN = *(*CGlobals::GridListAtom.offset(Mc_AN as isize))
                                        .offset(Nc as isize);
                                    Rn = *(*CGlobals::CellListAtom.offset(Mc_AN as isize))
                                        .offset(Nc as isize);
                                    if !(*(*CGlobals::atv_ijk.offset(Rn as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        != 0 as ::core::ffi::c_int)
                                    {
                                        Get_Grid_XYZ(
                                            GN,
                                            &raw mut Cxyz as *mut ::core::ffi::c_double,
                                        );
                                        x = Cxyz[1 as ::core::ffi::c_int as usize]
                                            + *(*CGlobals::atv.offset(Rn as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                            - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                .offset(1 as ::core::ffi::c_int as isize);
                                        y = Cxyz[2 as ::core::ffi::c_int as usize]
                                            + *(*CGlobals::atv.offset(Rn as isize))
                                                .offset(2 as ::core::ffi::c_int as isize)
                                            - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                .offset(2 as ::core::ffi::c_int as isize);
                                        z = Cxyz[3 as ::core::ffi::c_int as usize]
                                            + *(*CGlobals::atv.offset(Rn as isize))
                                                .offset(3 as ::core::ffi::c_int as isize)
                                            - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                .offset(3 as ::core::ffi::c_int as isize);
                                        Get_dOrbitals(
                                            *CGlobals::WhatSpecies.offset(Gc_AN as isize),
                                            x,
                                            y,
                                            z,
                                            dorbs0,
                                        );
                                        if *CGlobals::G2ID.offset(Gh_AN as isize) == myid {
                                            'port_c_scope_16566: {
                                                'port_c_scope_16772: {
                                                    iaxis = 0 as ::core::ffi::c_int;
                                                    while iaxis < 3 as ::core::ffi::c_int {
                                                        'port_c_scope_16776: {
                                                            'port_c_scope_16777: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < *CGlobals::Spe_Total_CNO
                                                                    .offset(
                                                                        *CGlobals::WhatSpecies
                                                                            .offset(Gc_AN as isize)
                                                                            as isize,
                                                                    )
                                                                {
                                                                    'port_c_scope_16781: {
                                                                        'port_c_scope_16782: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j
                                                                                < *CGlobals::Spe_Total_CNO
                                                                                    .offset(*CGlobals::WhatSpecies.offset(Gh_AN as isize) as isize)
                                                                            {
                                                                                'port_c_scope_16786: {
                                                                                    *(*JReal.offset(iaxis as isize)).offset(GN as isize)
                                                                                        += *(*JASym
                                                                                            .offset(
                                                                                                (*MP.offset(Gc_AN as isize) + i - 1 as ::core::ffi::c_int)
                                                                                                    as isize,
                                                                                            ))
                                                                                            .offset(
                                                                                                (*MP.offset(Gh_AN as isize) + j - 1 as ::core::ffi::c_int)
                                                                                                    as isize,
                                                                                            )
                                                                                            * *(*dorbs0
                                                                                                .offset((iaxis + 1 as ::core::ffi::c_int) as isize))
                                                                                                .offset(i as isize)
                                                                                            * *(*(*CGlobals::Orbs_Grid.offset(Mh_AN as isize))
                                                                                                .offset(Nh as isize))
                                                                                                .offset(j as isize) as ::core::ffi::c_double
                                                                                            + *(*(*JSym.offset(iaxis as isize))
                                                                                                .offset(
                                                                                                    (*MP.offset(Gc_AN as isize) + i - 1 as ::core::ffi::c_int)
                                                                                                        as isize,
                                                                                                ))
                                                                                                .offset(
                                                                                                    (*MP.offset(Gh_AN as isize) + j - 1 as ::core::ffi::c_int)
                                                                                                        as isize,
                                                                                                )
                                                                                                * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                                                                    .offset(Nc as isize))
                                                                                                    .offset(i as isize) as ::core::ffi::c_double
                                                                                                * *(*(*CGlobals::Orbs_Grid.offset(Mh_AN as isize))
                                                                                                    .offset(Nh as isize))
                                                                                                    .offset(j as isize) as ::core::ffi::c_double;
                                                                                }
                                                                                j += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                        }
                                                        iaxis += 1;
                                                    }
                                                }
                                            }
                                        } else {
                                            'port_c_scope_16567: {
                                                'port_c_scope_16568: {
                                                    iaxis = 0 as ::core::ffi::c_int;
                                                    while iaxis < 3 as ::core::ffi::c_int {
                                                        'port_c_scope_16572: {
                                                            'port_c_scope_16573: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < *CGlobals::Spe_Total_CNO
                                                                    .offset(
                                                                        *CGlobals::WhatSpecies
                                                                            .offset(Gc_AN as isize)
                                                                            as isize,
                                                                    )
                                                                {
                                                                    'port_c_scope_16577: {
                                                                        'port_c_scope_16578: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j
                                                                                < *CGlobals::Spe_Total_CNO
                                                                                    .offset(*CGlobals::WhatSpecies.offset(Gh_AN as isize) as isize)
                                                                            {
                                                                                'port_c_scope_16582: {
                                                                                    *(*JReal.offset(iaxis as isize)).offset(GN as isize)
                                                                                        += *(*JASym
                                                                                            .offset(
                                                                                                (*MP.offset(Gc_AN as isize) + i - 1 as ::core::ffi::c_int)
                                                                                                    as isize,
                                                                                            ))
                                                                                            .offset(
                                                                                                (*MP.offset(Gh_AN as isize) + j - 1 as ::core::ffi::c_int)
                                                                                                    as isize,
                                                                                            )
                                                                                            * *(*dorbs0
                                                                                                .offset((iaxis + 1 as ::core::ffi::c_int) as isize))
                                                                                                .offset(i as isize)
                                                                                            * *(*(*(*CGlobals::Orbs_Grid_FNAN.offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(Nog as isize))
                                                                                                .offset(j as isize) as ::core::ffi::c_double
                                                                                            + *(*(*JSym.offset(iaxis as isize))
                                                                                                .offset(
                                                                                                    (*MP.offset(Gc_AN as isize) + i - 1 as ::core::ffi::c_int)
                                                                                                        as isize,
                                                                                                ))
                                                                                                .offset(
                                                                                                    (*MP.offset(Gh_AN as isize) + j - 1 as ::core::ffi::c_int)
                                                                                                        as isize,
                                                                                                )
                                                                                                * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                                                                    .offset(Nc as isize))
                                                                                                    .offset(i as isize) as ::core::ffi::c_double
                                                                                                * *(*(*(*CGlobals::Orbs_Grid_FNAN.offset(Mc_AN as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset(Nog as isize))
                                                                                                    .offset(j as isize) as ::core::ffi::c_double;
                                                                                }
                                                                                j += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                        }
                                                        iaxis += 1;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    Nog += 1;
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
    'port_c_scope_16340: {
        GN = 0 as ::core::ffi::c_int;
        while GN < CGlobals::TNumGrid {
            'port_c_scope_16420: {
                'port_c_scope_16421: {
                    iaxis = 0 as ::core::ffi::c_int;
                    while iaxis < 3 as ::core::ffi::c_int {
                        tmp[iaxis as usize] = *(*JReal.offset(iaxis as isize)).offset(GN as isize);
                        iaxis += 1;
                    }
                }
                'port_c_scope_16422: {
                    iaxis = 0 as ::core::ffi::c_int;
                    while iaxis < 3 as ::core::ffi::c_int {
                        *(*JReal.offset(iaxis as isize)).offset(GN as isize) = CGlobals::tv
                            [(iaxis + 1 as ::core::ffi::c_int) as usize]
                            [1 as ::core::ffi::c_int as usize]
                            * tmp[0 as ::core::ffi::c_int as usize]
                            + CGlobals::tv[(iaxis + 1 as ::core::ffi::c_int) as usize]
                                [2 as ::core::ffi::c_int as usize]
                                * tmp[1 as ::core::ffi::c_int as usize]
                            + CGlobals::tv[(iaxis + 1 as ::core::ffi::c_int) as usize]
                                [3 as ::core::ffi::c_int as usize]
                                * tmp[2 as ::core::ffi::c_int as usize];
                        iaxis += 1;
                    }
                }
            }
            GN += 1;
        }
    }
    'port_c_scope_16341: {
        iaxis = 0 as ::core::ffi::c_int;
        while iaxis < 3 as ::core::ffi::c_int {
            MPI_Allreduce(
                MPI_IN_PLACE,
                *JReal.offset(iaxis as isize) as *mut ::core::ffi::c_void,
                CGlobals::TNumGrid,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            iaxis += 1;
        }
    }
    'port_c_scope_16342: {
        iaxis = 0 as ::core::ffi::c_int;
        while iaxis < 4 as ::core::ffi::c_int {
            free(*dorbs0.offset(iaxis as isize) as *mut ::core::ffi::c_void);
            iaxis += 1;
        }
    }
    free(dorbs0 as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn TRAN_Integrate1D(
    mut Jmat: *mut *mut ::core::ffi::c_double,
    mut Jbound: *mut *mut dcomplex,
    mut Current: *mut ::core::ffi::c_double,
) {
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut Jloc: ::core::ffi::c_double = 0.;
    let mut Jtot: ::core::ffi::c_double = 0.;
    let mut length_tv1: ::core::ffi::c_double = 0.;
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    length_tv1 = CGlobals::length_gtv[1 as ::core::ffi::c_int as usize]
        * CGlobals::Ngrid1 as ::core::ffi::c_double;
    if myid == Host_ID {
        printf(
            b"    Sum of current in real space [Ampere] \n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    'port_c_scope_17417: {
        iside = 0 as ::core::ffi::c_int;
        while iside < 2 as ::core::ffi::c_int {
            'port_c_scope_17602: {
                Jtot = 0.0f64;
                'port_c_scope_17604: {
                    i1 = 0 as ::core::ffi::c_int;
                    while i1 < CGlobals::Ngrid1 {
                        'port_c_scope_17648: {
                            'port_c_scope_17649: {
                                i2 = 0 as ::core::ffi::c_int;
                                while i2 < CGlobals::Ngrid2 {
                                    'port_c_scope_17653: {
                                        'port_c_scope_17654: {
                                            i3 = 0 as ::core::ffi::c_int;
                                            while i3 < CGlobals::Ngrid3 {
                                                'port_c_scope_17658: {
                                                    (*(*Jbound.offset(iside as isize)).offset(
                                                        (i3 + i2 * CGlobals::Ngrid3) as isize,
                                                    ))
                                                    .r = (*(*Jbound.offset(iside as isize))
                                                        .offset(
                                                            (i3 + i2 * CGlobals::Ngrid3) as isize,
                                                        ))
                                                    .r + *(*Jmat.offset(iside as isize))
                                                        .offset(
                                                            (i3 + i2 * CGlobals::Ngrid3
                                                                + i1 * CGlobals::Ngrid3
                                                                    * CGlobals::Ngrid2)
                                                                as isize,
                                                        )
                                                        * CGlobals::length_gtv
                                                            [1 as ::core::ffi::c_int as usize];
                                                    Jtot += *(*Jmat.offset(iside as isize)).offset(
                                                        (i3 + i2 * CGlobals::Ngrid3
                                                            + i1 * CGlobals::Ngrid3
                                                                * CGlobals::Ngrid2)
                                                            as isize,
                                                    );
                                                }
                                                i3 += 1;
                                            }
                                        }
                                    }
                                    i2 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                Jtot *= 0.0066236178f64 * CGlobals::GridVol;
                if myid == Host_ID {
                    'port_c_scope_17608: {
                        if iside == 0 as ::core::ffi::c_int {
                            printf(
                                b"      Left: %15.5e\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Jtot,
                            );
                        } else {
                            printf(
                                b"      Right: %15.5e\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Jtot,
                            );
                        }
                    }
                }
            }
            iside += 1;
        }
    }
    'port_c_scope_17418: {
        iside = 0 as ::core::ffi::c_int;
        while iside < 2 as ::core::ffi::c_int {
            'port_c_scope_17422: {
                'port_c_scope_17423: {
                    i2 = 0 as ::core::ffi::c_int;
                    while i2 < CGlobals::Ngrid2 {
                        'port_c_scope_17427: {
                            'port_c_scope_17428: {
                                i3 = 0 as ::core::ffi::c_int;
                                while i3 < CGlobals::Ngrid3 {
                                    'port_c_scope_17432: {
                                        Jloc = *Current.offset(
                                            (i3 + i2 * CGlobals::Ngrid3
                                                + iside
                                                    * (CGlobals::Ngrid1 - 1 as ::core::ffi::c_int)
                                                    * CGlobals::Ngrid3
                                                    * CGlobals::Ngrid2)
                                                as isize,
                                        ) / length_tv1;
                                        *Current.offset(
                                            (i3 + i2 * CGlobals::Ngrid3
                                                + iside
                                                    * (CGlobals::Ngrid1 - 1 as ::core::ffi::c_int)
                                                    * CGlobals::Ngrid3
                                                    * CGlobals::Ngrid2)
                                                as isize,
                                        ) = (*(*Jbound.offset(iside as isize))
                                            .offset((i3 + i2 * CGlobals::Ngrid3) as isize))
                                        .r * length_tv1;
                                        (*(*Jbound.offset(iside as isize))
                                            .offset((i3 + i2 * CGlobals::Ngrid3) as isize))
                                        .r = (*(*Jbound.offset(iside as isize))
                                            .offset((i3 + i2 * CGlobals::Ngrid3) as isize))
                                        .r - Jloc;
                                        (*(*Jbound.offset(iside as isize))
                                            .offset((i3 + i2 * CGlobals::Ngrid3) as isize))
                                        .i = 0.0f64;
                                    }
                                    i3 += 1;
                                }
                            }
                        }
                        i2 += 1;
                    }
                }
            }
            iside += 1;
        }
    };
}
unsafe extern "C" fn TRAN_Current_NonLoc(
    mut Rho: *mut ::core::ffi::c_double,
    mut Current: *mut *mut ::core::ffi::c_double,
) {
    let mut iaxis: ::core::ffi::c_int = 0;
    let mut jaxis: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut i1p: ::core::ffi::c_int = 0;
    let mut i2p: ::core::ffi::c_int = 0;
    let mut i3p: ::core::ffi::c_int = 0;
    let mut i1m: ::core::ffi::c_int = 0;
    let mut i2m: ::core::ffi::c_int = 0;
    let mut i3m: ::core::ffi::c_int = 0;
    let mut dfrac1: ::core::ffi::c_double = 0.;
    let mut dfrac2: ::core::ffi::c_double = 0.;
    let mut dfrac3: ::core::ffi::c_double = 0.;
    let mut dcurrent: [[::core::ffi::c_double; 3]; 3] = [[0.; 3]; 3];
    let mut tmp: [::core::ffi::c_double; 3] = [0.; 3];
    dfrac1 = 2.0f64 / CGlobals::Ngrid1 as ::core::ffi::c_double;
    dfrac2 = 2.0f64 / CGlobals::Ngrid2 as ::core::ffi::c_double;
    dfrac3 = 2.0f64 / CGlobals::Ngrid3 as ::core::ffi::c_double;
    'port_c_scope_17832: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < CGlobals::Ngrid1 {
            'port_c_scope_17836: {
                if i1 == 0 as ::core::ffi::c_int {
                    i1m = i1;
                } else {
                    i1m = (i1 - 1 as ::core::ffi::c_int + CGlobals::Ngrid1) % CGlobals::Ngrid1;
                }
                if i1 == CGlobals::Ngrid1 - 1 as ::core::ffi::c_int {
                    i1p = i1;
                } else {
                    i1p = (i1 + 1 as ::core::ffi::c_int + CGlobals::Ngrid1) % CGlobals::Ngrid1;
                }
                'port_c_scope_17839: {
                    i2 = 0 as ::core::ffi::c_int;
                    while i2 < CGlobals::Ngrid2 {
                        'port_c_scope_17843: {
                            i2m = (i2 - 1 as ::core::ffi::c_int + CGlobals::Ngrid2)
                                % CGlobals::Ngrid2;
                            i2p = (i2 + 1 as ::core::ffi::c_int + CGlobals::Ngrid2)
                                % CGlobals::Ngrid2;
                            'port_c_scope_17846: {
                                i3 = 0 as ::core::ffi::c_int;
                                while i3 < CGlobals::Ngrid3 {
                                    'port_c_scope_17850: {
                                        i3m = (i3 - 1 as ::core::ffi::c_int + CGlobals::Ngrid3)
                                            % CGlobals::Ngrid3;
                                        i3p = (i3 + 1 as ::core::ffi::c_int + CGlobals::Ngrid3)
                                            % CGlobals::Ngrid3;
                                        'port_c_scope_17853: {
                                            iaxis = 0 as ::core::ffi::c_int;
                                            while iaxis < 3 as ::core::ffi::c_int {
                                                'port_c_scope_18161: {
                                                    if i1 == 0 as ::core::ffi::c_int
                                                        || i1
                                                            == CGlobals::Ngrid1
                                                                - 1 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_18300: {
                                                            dcurrent[iaxis as usize][0
                                                                as ::core::ffi::c_int
                                                                as usize] = (*(*Current
                                                                .offset(iaxis as isize))
                                                            .offset(
                                                                (i3 + i2 * CGlobals::Ngrid3
                                                                    + i1p
                                                                        * CGlobals::Ngrid2
                                                                        * CGlobals::Ngrid3)
                                                                    as isize,
                                                            ) - *(*Current
                                                                .offset(iaxis as isize))
                                                            .offset(
                                                                (i3 + i2 * CGlobals::Ngrid3
                                                                    + i1m
                                                                        * CGlobals::Ngrid2
                                                                        * CGlobals::Ngrid3)
                                                                    as isize,
                                                            )) / (0.5f64 * dfrac1);
                                                        }
                                                    } else {
                                                        'port_c_scope_18301: {
                                                            dcurrent[iaxis as usize][0
                                                                as ::core::ffi::c_int
                                                                as usize] = (*(*Current
                                                                .offset(iaxis as isize))
                                                            .offset(
                                                                (i3 + i2 * CGlobals::Ngrid3
                                                                    + i1p
                                                                        * CGlobals::Ngrid2
                                                                        * CGlobals::Ngrid3)
                                                                    as isize,
                                                            ) - *(*Current
                                                                .offset(iaxis as isize))
                                                            .offset(
                                                                (i3 + i2 * CGlobals::Ngrid3
                                                                    + i1m
                                                                        * CGlobals::Ngrid2
                                                                        * CGlobals::Ngrid3)
                                                                    as isize,
                                                            )) / dfrac1;
                                                        }
                                                    }
                                                    dcurrent[iaxis as usize]
                                                        [1 as ::core::ffi::c_int as usize] =
                                                        (*(*Current.offset(iaxis as isize))
                                                            .offset(
                                                                (i3 + i2p * CGlobals::Ngrid3
                                                                    + i1 * CGlobals::Ngrid2
                                                                        * CGlobals::Ngrid3)
                                                                    as isize,
                                                            )
                                                            - *(*Current.offset(iaxis as isize))
                                                                .offset(
                                                                    (i3 + i2m * CGlobals::Ngrid3
                                                                        + i1 * CGlobals::Ngrid2
                                                                            * CGlobals::Ngrid3)
                                                                        as isize,
                                                                ))
                                                            / dfrac2;
                                                    dcurrent[iaxis as usize]
                                                        [2 as ::core::ffi::c_int as usize] =
                                                        (*(*Current.offset(iaxis as isize))
                                                            .offset(
                                                                (i3p + i2 * CGlobals::Ngrid3
                                                                    + i1 * CGlobals::Ngrid2
                                                                        * CGlobals::Ngrid3)
                                                                    as isize,
                                                            )
                                                            - *(*Current.offset(iaxis as isize))
                                                                .offset(
                                                                    (i3m + i2 * CGlobals::Ngrid3
                                                                        + i1 * CGlobals::Ngrid2
                                                                            * CGlobals::Ngrid3)
                                                                        as isize,
                                                                ))
                                                            / dfrac3;
                                                }
                                                iaxis += 1;
                                            }
                                        }
                                        'port_c_scope_17854: {
                                            iaxis = 0 as ::core::ffi::c_int;
                                            while iaxis < 3 as ::core::ffi::c_int {
                                                'port_c_scope_18040: {
                                                    'port_c_scope_18041: {
                                                        jaxis = 0 as ::core::ffi::c_int;
                                                        while jaxis < 3 as ::core::ffi::c_int {
                                                            tmp[jaxis as usize] = dcurrent
                                                                [iaxis as usize]
                                                                [jaxis as usize];
                                                            jaxis += 1;
                                                        }
                                                    }
                                                    'port_c_scope_18042: {
                                                        jaxis = 0 as ::core::ffi::c_int;
                                                        while jaxis < 3 as ::core::ffi::c_int {
                                                            'port_c_scope_18046: {
                                                                dcurrent[iaxis as usize][jaxis as usize] = (CGlobals::rtv[1
                                                                    as ::core::ffi::c_int
                                                                    as usize][(jaxis + 1 as ::core::ffi::c_int) as usize]
                                                                    * tmp[0 as ::core::ffi::c_int as usize]
                                                                    + CGlobals::rtv[2 as ::core::ffi::c_int
                                                                        as usize][(jaxis + 1 as ::core::ffi::c_int) as usize]
                                                                        * tmp[1 as ::core::ffi::c_int as usize]
                                                                    + CGlobals::rtv[3 as ::core::ffi::c_int
                                                                        as usize][(jaxis + 1 as ::core::ffi::c_int) as usize]
                                                                        * tmp[2 as ::core::ffi::c_int as usize]) / (2.0f64 * PI);
                                                            }
                                                            jaxis += 1;
                                                        }
                                                    }
                                                }
                                                iaxis += 1;
                                            }
                                        }
                                        'port_c_scope_17855: {
                                            iaxis = 0 as ::core::ffi::c_int;
                                            while iaxis < 3 as ::core::ffi::c_int {
                                                'port_c_scope_17915: {
                                                    'port_c_scope_17916: {
                                                        jaxis = 0 as ::core::ffi::c_int;
                                                        while jaxis < 3 as ::core::ffi::c_int {
                                                            tmp[jaxis as usize] = dcurrent
                                                                [jaxis as usize]
                                                                [iaxis as usize];
                                                            jaxis += 1;
                                                        }
                                                    }
                                                    'port_c_scope_17917: {
                                                        jaxis = 0 as ::core::ffi::c_int;
                                                        while jaxis < 3 as ::core::ffi::c_int {
                                                            'port_c_scope_17921: {
                                                                dcurrent[jaxis as usize][iaxis as usize] = (CGlobals::rtv[1
                                                                    as ::core::ffi::c_int
                                                                    as usize][(jaxis + 1 as ::core::ffi::c_int) as usize]
                                                                    * tmp[0 as ::core::ffi::c_int as usize]
                                                                    + CGlobals::rtv[2 as ::core::ffi::c_int
                                                                        as usize][(jaxis + 1 as ::core::ffi::c_int) as usize]
                                                                        * tmp[1 as ::core::ffi::c_int as usize]
                                                                    + CGlobals::rtv[3 as ::core::ffi::c_int
                                                                        as usize][(jaxis + 1 as ::core::ffi::c_int) as usize]
                                                                        * tmp[2 as ::core::ffi::c_int as usize]) / (2.0f64 * PI);
                                                            }
                                                            jaxis += 1;
                                                        }
                                                    }
                                                }
                                                iaxis += 1;
                                            }
                                        }
                                        *Rho.offset(
                                            (i3 + i2 * CGlobals::Ngrid3
                                                + i1 * CGlobals::Ngrid2 * CGlobals::Ngrid3)
                                                as isize,
                                        ) = -(dcurrent[0 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            + dcurrent[1 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize]
                                            + dcurrent[2 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize]);
                                    }
                                    i3 += 1;
                                }
                            }
                        }
                        i2 += 1;
                    }
                }
            }
            i1 += 1;
        }
    };
}
unsafe extern "C" fn TRAN_Current_Boundary(mut JBound: *mut *mut dcomplex) {
    let mut k2: ::core::ffi::c_int = 0;
    let mut k3: ::core::ffi::c_int = 0;
    let mut side: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut r#in: *mut fftw_complex = ::core::ptr::null_mut::<fftw_complex>();
    let mut out: *mut fftw_complex = ::core::ptr::null_mut::<fftw_complex>();
    let mut p: fftw_plan = ::core::ptr::null_mut::<fftw_plan_s>();
    r#in = fftw_malloc(
        (::core::mem::size_of::<fftw_complex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[17 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut fftw_complex;
    out = fftw_malloc(
        (::core::mem::size_of::<fftw_complex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[17 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut fftw_complex;
    'port_c_scope_18615: {
        side = 0 as ::core::ffi::c_int;
        while side <= 1 as ::core::ffi::c_int {
            'port_c_scope_18635: {
                p = fftw_plan_dft_1d(
                    CGlobals::Ngrid3,
                    r#in,
                    out,
                    -(1 as ::core::ffi::c_int),
                    FFTW_ESTIMATE,
                );
                'port_c_scope_18637: {
                    n2 = 0 as ::core::ffi::c_int;
                    while n2 < CGlobals::Ngrid2 {
                        'port_c_scope_18912: {
                            'port_c_scope_18913: {
                                n3 = 0 as ::core::ffi::c_int;
                                while n3 < CGlobals::Ngrid3 {
                                    'port_c_scope_18990: {
                                        (*r#in.offset(n3 as isize))
                                            [0 as ::core::ffi::c_int as usize] = (*(*JBound
                                            .offset(side as isize))
                                        .offset((n2 * CGlobals::Ngrid3 + n3) as isize))
                                        .r;
                                        (*r#in.offset(n3 as isize))
                                            [1 as ::core::ffi::c_int as usize] = (*(*JBound
                                            .offset(side as isize))
                                        .offset((n2 * CGlobals::Ngrid3 + n3) as isize))
                                        .i;
                                    }
                                    n3 += 1;
                                }
                            }
                            fftw_execute(p);
                            'port_c_scope_18915: {
                                k3 = 0 as ::core::ffi::c_int;
                                while k3 < CGlobals::Ngrid3 {
                                    'port_c_scope_18919: {
                                        (*(*JBound.offset(side as isize))
                                            .offset((n2 * CGlobals::Ngrid3 + k3) as isize))
                                        .r = (*out.offset(k3 as isize))
                                            [0 as ::core::ffi::c_int as usize];
                                        (*(*JBound.offset(side as isize))
                                            .offset((n2 * CGlobals::Ngrid3 + k3) as isize))
                                        .i = (*out.offset(k3 as isize))
                                            [1 as ::core::ffi::c_int as usize];
                                    }
                                    k3 += 1;
                                }
                            }
                        }
                        n2 += 1;
                    }
                }
                fftw_destroy_plan(p);
                p = fftw_plan_dft_1d(
                    CGlobals::Ngrid2,
                    r#in,
                    out,
                    -(1 as ::core::ffi::c_int),
                    FFTW_ESTIMATE,
                );
                'port_c_scope_18640: {
                    k3 = 0 as ::core::ffi::c_int;
                    while k3 < CGlobals::Ngrid3 {
                        'port_c_scope_18734: {
                            'port_c_scope_18735: {
                                n2 = 0 as ::core::ffi::c_int;
                                while n2 < CGlobals::Ngrid2 {
                                    'port_c_scope_18813: {
                                        (*r#in.offset(n2 as isize))
                                            [0 as ::core::ffi::c_int as usize] = (*(*JBound
                                            .offset(side as isize))
                                        .offset((n2 * CGlobals::Ngrid3 + k3) as isize))
                                        .r;
                                        (*r#in.offset(n2 as isize))
                                            [1 as ::core::ffi::c_int as usize] = (*(*JBound
                                            .offset(side as isize))
                                        .offset((n2 * CGlobals::Ngrid3 + k3) as isize))
                                        .i;
                                    }
                                    n2 += 1;
                                }
                            }
                            fftw_execute(p);
                            'port_c_scope_18737: {
                                k2 = 0 as ::core::ffi::c_int;
                                while k2 < CGlobals::Ngrid2 {
                                    'port_c_scope_18741: {
                                        (*(*JBound.offset(side as isize))
                                            .offset((k2 * CGlobals::Ngrid3 + k3) as isize))
                                        .r = (*out.offset(k2 as isize))
                                            [0 as ::core::ffi::c_int as usize];
                                        (*(*JBound.offset(side as isize))
                                            .offset((k2 * CGlobals::Ngrid3 + k3) as isize))
                                        .i = (*out.offset(k2 as isize))
                                            [1 as ::core::ffi::c_int as usize];
                                    }
                                    k2 += 1;
                                }
                            }
                        }
                        k3 += 1;
                    }
                }
                fftw_destroy_plan(p);
                tmp = 1.0f64 / (CGlobals::Ngrid2 * CGlobals::Ngrid3) as ::core::ffi::c_double;
                'port_c_scope_18643: {
                    k2 = 0 as ::core::ffi::c_int;
                    while k2 < CGlobals::Ngrid2 {
                        'port_c_scope_18647: {
                            'port_c_scope_18648: {
                                k3 = 0 as ::core::ffi::c_int;
                                while k3 < CGlobals::Ngrid3 {
                                    'port_c_scope_18652: {
                                        (*(*JBound.offset(side as isize))
                                            .offset((k2 * CGlobals::Ngrid3 + k3) as isize))
                                        .r *= tmp;
                                        (*(*JBound.offset(side as isize))
                                            .offset((k2 * CGlobals::Ngrid3 + k3) as isize))
                                        .i *= tmp;
                                    }
                                    k3 += 1;
                                }
                            }
                        }
                        k2 += 1;
                    }
                }
            }
            side += 1;
        }
    }
    fftw_free(r#in as *mut ::core::ffi::c_void);
    fftw_free(out as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn FFT2D_CurrentDensity(
    mut ReRhok: *mut ::core::ffi::c_double,
    mut ImRhok: *mut ::core::ffi::c_double,
) {
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut BN_CB: ::core::ffi::c_int = 0;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut ReRhor: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ImRhor: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    ReRhor = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::My_Max_NumGridB as size_t),
    ) as *mut ::core::ffi::c_double;
    ImRhor = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::My_Max_NumGridB as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_19125: {
        BN_AB = 0 as ::core::ffi::c_int;
        while BN_AB < CGlobals::My_NumGridB_AB {
            'port_c_scope_19203: {
                *ReRhor.offset(BN_AB as isize) = *ReRhok.offset(BN_AB as isize);
                *ImRhor.offset(BN_AB as isize) = 0.0f64;
            }
            BN_AB += 1;
        }
    }
    FFT2D_Poisson(ReRhor, ImRhor, ReRhok, ImRhok);
    tmp0 = 1.0f64 / (CGlobals::Ngrid3 * CGlobals::Ngrid2) as ::core::ffi::c_double;
    'port_c_scope_19128: {
        BN_CB = 0 as ::core::ffi::c_int;
        while BN_CB < CGlobals::My_NumGridB_CB {
            'port_c_scope_19148: {
                *ReRhok.offset(BN_CB as isize) *= tmp0;
                *ImRhok.offset(BN_CB as isize) *= tmp0;
            }
            BN_CB += 1;
        }
    }
    free(ReRhor as *mut ::core::ffi::c_void);
    free(ImRhor as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn TRAN_Poisson_Current(
    mut Rho: *mut ::core::ffi::c_double,
    mut Jbound: *mut *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut k3: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut GNs: ::core::ffi::c_int = 0;
    let mut BN_CB: ::core::ffi::c_int = 0;
    let mut N2D_12: ::core::ffi::c_int = 0;
    let mut N2D_23: ::core::ffi::c_int = 0;
    let mut sk2: ::core::ffi::c_double = 0.;
    let mut sk3: ::core::ffi::c_double = 0.;
    let mut Gx: ::core::ffi::c_double = 0.;
    let mut Gy: ::core::ffi::c_double = 0.;
    let mut Gz: ::core::ffi::c_double = 0.;
    let mut da2: ::core::ffi::c_double = 0.;
    let mut Gpara2: ::core::ffi::c_double = 0.;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut DL: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut D: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut DU: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut B: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut n: INTEGER = 0;
    let mut nrhs: INTEGER = 0;
    let mut ldb: INTEGER = 0;
    let mut info: INTEGER = 0;
    let mut ReRhok: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ImRhok: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    DL = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(CGlobals::Ngrid1 as size_t),
    ) as *mut dcomplex;
    D = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(CGlobals::Ngrid1 as size_t),
    ) as *mut dcomplex;
    DU = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(CGlobals::Ngrid1 as size_t),
    ) as *mut dcomplex;
    B = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(CGlobals::Ngrid1 as size_t),
    ) as *mut dcomplex;
    ReRhok = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::My_Max_NumGridB as size_t),
    ) as *mut ::core::ffi::c_double;
    ImRhok = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::My_Max_NumGridB as size_t),
    ) as *mut ::core::ffi::c_double;
    N2D_12 = CGlobals::Ngrid1 * CGlobals::Ngrid2;
    'port_c_scope_19279: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::My_Max_NumGridB {
            'port_c_scope_20363: {
                *ReRhok.offset(i as isize) = 0.0f64;
                *ImRhok.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_19280: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::My_NumGridB_AB {
            'port_c_scope_20319: {
                *ReRhok.offset(i as isize) = *Rho.offset(
                    (i + (myid * N2D_12 + numprocs - 1 as ::core::ffi::c_int) / numprocs
                        * CGlobals::Ngrid3) as isize,
                );
            }
            i += 1;
        }
    }
    'port_c_scope_19281: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::TNumGrid {
            *Rho.offset(i as isize) = 0.0f64;
            i += 1;
        }
    }
    FFT2D_CurrentDensity(ReRhok, ImRhok);
    da2 = Dot_Product(
        &raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
    );
    N2D_23 = CGlobals::Ngrid3 * CGlobals::Ngrid2;
    GNs = (myid * N2D_23 + numprocs - 1 as ::core::ffi::c_int) / numprocs * CGlobals::Ngrid1;
    'port_c_scope_19286: {
        BN_CB = 0 as ::core::ffi::c_int;
        while BN_CB < CGlobals::My_NumGridB_CB {
            'port_c_scope_19407: {
                GN = BN_CB + GNs;
                k3 = GN / (CGlobals::Ngrid2 * CGlobals::Ngrid1);
                k2 = (GN - k3 * CGlobals::Ngrid2 * CGlobals::Ngrid1) / CGlobals::Ngrid1;
                if k2 < CGlobals::Ngrid2 / 2 as ::core::ffi::c_int {
                    sk2 = k2 as ::core::ffi::c_double;
                } else {
                    sk2 = (k2 - CGlobals::Ngrid2) as ::core::ffi::c_double;
                }
                if k3 < CGlobals::Ngrid3 / 2 as ::core::ffi::c_int {
                    sk3 = k3 as ::core::ffi::c_double;
                } else {
                    sk3 = (k3 - CGlobals::Ngrid3) as ::core::ffi::c_double;
                }
                Gx = sk2
                    * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + sk3
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize];
                Gy = sk2
                    * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + sk3
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize];
                Gz = sk2
                    * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + sk3
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize];
                Gpara2 = Gx * Gx + Gy * Gy + Gz * Gz;
                'port_c_scope_19417: {
                    k1 = 0 as ::core::ffi::c_int;
                    while k1 < CGlobals::Ngrid1 - 1 as ::core::ffi::c_int {
                        'port_c_scope_20004: {
                            (*DL.offset(k1 as isize)).r = 1.0f64;
                            (*DL.offset(k1 as isize)).i = 0.0f64;
                            (*DU.offset(k1 as isize)).r = 1.0f64;
                            (*DU.offset(k1 as isize)).i = 0.0f64;
                        }
                        k1 += 1;
                    }
                }
                'port_c_scope_19418: {
                    k1 = 0 as ::core::ffi::c_int;
                    while k1 < CGlobals::Ngrid1 - 0 as ::core::ffi::c_int {
                        'port_c_scope_19963: {
                            (*D.offset(k1 as isize)).r = -2.0f64 - da2 * Gpara2;
                            (*D.offset(k1 as isize)).i = 0.0f64;
                        }
                        k1 += 1;
                    }
                }
                if k2 == 0 as ::core::ffi::c_int && k3 == 0 as ::core::ffi::c_int {
                    'port_c_scope_19926: {
                        'port_c_scope_19927: {
                            k1 = 0 as ::core::ffi::c_int;
                            while k1 < CGlobals::Ngrid1 {
                                'port_c_scope_19931: {
                                    *ReRhok.offset((BN_CB + k1) as isize) *=
                                        CGlobals::TRAN_Poisson_Gpara_Scaling;
                                }
                                k1 += 1;
                            }
                        }
                    }
                }
                'port_c_scope_19420: {
                    k1 = 0 as ::core::ffi::c_int;
                    while k1 < CGlobals::Ngrid1 - 0 as ::core::ffi::c_int {
                        'port_c_scope_19871: {
                            (*B.offset(k1 as isize)).r =
                                -da2 * *ReRhok.offset((BN_CB + k1) as isize);
                            (*B.offset(k1 as isize)).i =
                                -da2 * *ImRhok.offset((BN_CB + k1) as isize);
                        }
                        k1 += 1;
                    }
                }
                (*B.offset(0 as ::core::ffi::c_int as isize)).r = (*B
                    .offset(0 as ::core::ffi::c_int as isize))
                .r - 2.0f64
                    * sqrt(da2)
                    * (*(*Jbound.offset(0 as ::core::ffi::c_int as isize))
                        .offset((k3 + k2 * CGlobals::Ngrid3) as isize))
                    .r;
                (*B.offset(0 as ::core::ffi::c_int as isize)).i = (*B
                    .offset(0 as ::core::ffi::c_int as isize))
                .i - 2.0f64
                    * sqrt(da2)
                    * (*(*Jbound.offset(0 as ::core::ffi::c_int as isize))
                        .offset((k3 + k2 * CGlobals::Ngrid3) as isize))
                    .i;
                (*B.offset((CGlobals::Ngrid1 - 1 as ::core::ffi::c_int) as isize)).r = (*B
                    .offset((CGlobals::Ngrid1 - 1 as ::core::ffi::c_int) as isize))
                .r + 2.0f64
                    * sqrt(da2)
                    * (*(*Jbound.offset(1 as ::core::ffi::c_int as isize))
                        .offset((k3 + k2 * CGlobals::Ngrid3) as isize))
                    .r;
                (*B.offset((CGlobals::Ngrid1 - 1 as ::core::ffi::c_int) as isize)).i = (*B
                    .offset((CGlobals::Ngrid1 - 1 as ::core::ffi::c_int) as isize))
                .i + 2.0f64
                    * sqrt(da2)
                    * (*(*Jbound.offset(1 as ::core::ffi::c_int as isize))
                        .offset((k3 + k2 * CGlobals::Ngrid3) as isize))
                    .i;
                (*DL.offset((CGlobals::Ngrid1 - 2 as ::core::ffi::c_int) as isize)).r = 2.0f64;
                (*DU.offset(0 as ::core::ffi::c_int as isize)).r = 2.0f64;
                if k2 == 0 as ::core::ffi::c_int && k3 == 0 as ::core::ffi::c_int {
                    'port_c_scope_19429: {
                        *ReRhok.offset(BN_CB as isize) = 0.0f64;
                        *ReRhok.offset((BN_CB + 1 as ::core::ffi::c_int) as isize) =
                            ((*B.offset(0 as ::core::ffi::c_int as isize)).r
                                - (*D.offset(0 as ::core::ffi::c_int as isize)).r
                                    * *ReRhok.offset(BN_CB as isize))
                                / (*DU.offset(0 as ::core::ffi::c_int as isize)).r;
                        'port_c_scope_19528: {
                            k1 = 1 as ::core::ffi::c_int;
                            while k1 < CGlobals::Ngrid1 - 1 as ::core::ffi::c_int {
                                'port_c_scope_19557: {
                                    *ReRhok
                                        .offset((BN_CB + k1 + 1 as ::core::ffi::c_int) as isize) =
                                        ((*B.offset(k1 as isize)).r
                                            - (*DL
                                                .offset((k1 - 1 as ::core::ffi::c_int) as isize))
                                            .r * *ReRhok.offset(
                                                (BN_CB + k1 - 1 as ::core::ffi::c_int) as isize,
                                            )
                                            - (*D.offset(k1 as isize)).r
                                                * *ReRhok.offset((BN_CB + k1) as isize))
                                            / (*DU.offset(k1 as isize)).r;
                                }
                                k1 += 1;
                            }
                        }
                        'port_c_scope_19529: {
                            k1 = 0 as ::core::ffi::c_int;
                            while k1 < CGlobals::Ngrid1 {
                                'port_c_scope_19533: {
                                    *ImRhok.offset((BN_CB + k1) as isize) =
                                        0 as ::core::ffi::c_int as ::core::ffi::c_double;
                                }
                                k1 += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_19430: {
                        n = (CGlobals::Ngrid1 - 0 as ::core::ffi::c_int) as INTEGER;
                        nrhs = 1 as ::core::ffi::c_int as INTEGER;
                        ldb = (CGlobals::Ngrid1 - 0 as ::core::ffi::c_int) as INTEGER;
                        zgtsv_(
                            &raw mut n,
                            &raw mut nrhs,
                            DL,
                            D,
                            DU,
                            B,
                            &raw mut ldb,
                            &raw mut info,
                        );
                        'port_c_scope_19435: {
                            k1 = 0 as ::core::ffi::c_int;
                            while k1 < CGlobals::Ngrid1 - 0 as ::core::ffi::c_int {
                                'port_c_scope_19439: {
                                    *ReRhok.offset((BN_CB + k1) as isize) =
                                        (*B.offset(k1 as isize)).r;
                                    *ImRhok.offset((BN_CB + k1) as isize) =
                                        (*B.offset(k1 as isize)).i;
                                }
                                k1 += 1;
                            }
                        }
                    }
                }
            }
            BN_CB += CGlobals::Ngrid1;
        }
    }
    Get_Value_inReal2D(
        0 as ::core::ffi::c_int,
        Rho.offset(
            ((myid * N2D_12 + numprocs - 1 as ::core::ffi::c_int) / numprocs * CGlobals::Ngrid3)
                as isize,
        ) as *mut ::core::ffi::c_double,
        ::core::ptr::null_mut::<::core::ffi::c_double>(),
        ReRhok,
        ImRhok,
    );
    MPI_Allreduce(
        MPI_IN_PLACE,
        Rho as *mut ::core::ffi::c_void,
        CGlobals::TNumGrid,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    free(DL as *mut ::core::ffi::c_void);
    free(D as *mut ::core::ffi::c_void);
    free(DU as *mut ::core::ffi::c_void);
    free(B as *mut ::core::ffi::c_void);
    free(ReRhok as *mut ::core::ffi::c_void);
    free(ImRhok as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn TRAN_Current_AddNLoc(
    mut Rho: *mut ::core::ffi::c_double,
    mut Current: *mut *mut ::core::ffi::c_double,
) {
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut i1p: ::core::ffi::c_int = 0;
    let mut i2p: ::core::ffi::c_int = 0;
    let mut i3p: ::core::ffi::c_int = 0;
    let mut i1m: ::core::ffi::c_int = 0;
    let mut i2m: ::core::ffi::c_int = 0;
    let mut i3m: ::core::ffi::c_int = 0;
    let mut dfrac1: ::core::ffi::c_double = 0.;
    let mut dfrac2: ::core::ffi::c_double = 0.;
    let mut dfrac3: ::core::ffi::c_double = 0.;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    'port_c_scope_20492: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < CGlobals::Ngrid1 {
            'port_c_scope_20962: {
                dfrac1 = 0.0f64;
                'port_c_scope_20964: {
                    i2 = 0 as ::core::ffi::c_int;
                    while i2 < CGlobals::Ngrid2 * CGlobals::Ngrid3 {
                        dfrac1 += *(*Current.offset(0 as ::core::ffi::c_int as isize))
                            .offset((i2 + i1 * CGlobals::Ngrid2 * CGlobals::Ngrid3) as isize)
                            / (CGlobals::length_gtv[1 as ::core::ffi::c_int as usize]
                                * CGlobals::Ngrid1 as ::core::ffi::c_double);
                        i2 += 1;
                    }
                }
                dfrac1 *= 0.0066236178f64 * CGlobals::GridVol
                    / CGlobals::length_gtv[1 as ::core::ffi::c_int as usize];
            }
            i1 += 1;
        }
    }
    dfrac1 = 2.0f64 / CGlobals::Ngrid1 as ::core::ffi::c_double;
    dfrac2 = 2.0f64 / CGlobals::Ngrid2 as ::core::ffi::c_double;
    dfrac3 = 2.0f64 / CGlobals::Ngrid3 as ::core::ffi::c_double;
    'port_c_scope_20496: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < CGlobals::Ngrid1 {
            'port_c_scope_20580: {
                i1m = (i1 - 1 as ::core::ffi::c_int + CGlobals::Ngrid1) % CGlobals::Ngrid1;
                i1p = (i1 + 1 as ::core::ffi::c_int + CGlobals::Ngrid1) % CGlobals::Ngrid1;
                'port_c_scope_20583: {
                    i2 = 0 as ::core::ffi::c_int;
                    while i2 < CGlobals::Ngrid2 {
                        'port_c_scope_20587: {
                            i2m = (i2 - 1 as ::core::ffi::c_int + CGlobals::Ngrid2)
                                % CGlobals::Ngrid2;
                            i2p = (i2 + 1 as ::core::ffi::c_int + CGlobals::Ngrid2)
                                % CGlobals::Ngrid2;
                            'port_c_scope_20590: {
                                i3 = 0 as ::core::ffi::c_int;
                                while i3 < CGlobals::Ngrid3 {
                                    'port_c_scope_20594: {
                                        i3m = (i3 - 1 as ::core::ffi::c_int + CGlobals::Ngrid3)
                                            % CGlobals::Ngrid3;
                                        i3p = (i3 + 1 as ::core::ffi::c_int + CGlobals::Ngrid3)
                                            % CGlobals::Ngrid3;
                                        if i1 != 0 as ::core::ffi::c_int
                                            && i1 != CGlobals::Ngrid1 - 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_20750: {
                                                *(*Current
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(
                                                    (i3 + i2 * CGlobals::Ngrid3
                                                        + i1 * CGlobals::Ngrid2 * CGlobals::Ngrid3)
                                                        as isize,
                                                ) -= (*Rho.offset(
                                                    (i3 + i2 * CGlobals::Ngrid3
                                                        + i1p * CGlobals::Ngrid2 * CGlobals::Ngrid3)
                                                        as isize,
                                                ) - *Rho.offset(
                                                    (i3 + i2 * CGlobals::Ngrid3
                                                        + i1m * CGlobals::Ngrid2 * CGlobals::Ngrid3)
                                                        as isize,
                                                )) / dfrac1;
                                            }
                                        }
                                        *(*Current.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(
                                                (i3 + i2 * CGlobals::Ngrid3
                                                    + i1 * CGlobals::Ngrid2 * CGlobals::Ngrid3)
                                                    as isize,
                                            ) -= (*Rho.offset(
                                            (i3 + i2p * CGlobals::Ngrid3
                                                + i1 * CGlobals::Ngrid2 * CGlobals::Ngrid3)
                                                as isize,
                                        ) - *Rho.offset(
                                            (i3 + i2m * CGlobals::Ngrid3
                                                + i1 * CGlobals::Ngrid2 * CGlobals::Ngrid3)
                                                as isize,
                                        )) / dfrac2;
                                        *(*Current.offset(2 as ::core::ffi::c_int as isize))
                                            .offset(
                                                (i3 + i2 * CGlobals::Ngrid3
                                                    + i1 * CGlobals::Ngrid2 * CGlobals::Ngrid3)
                                                    as isize,
                                            ) -= (*Rho.offset(
                                            (i3p + i2 * CGlobals::Ngrid3
                                                + i1 * CGlobals::Ngrid2 * CGlobals::Ngrid3)
                                                as isize,
                                        ) - *Rho.offset(
                                            (i3m + i2 * CGlobals::Ngrid3
                                                + i1 * CGlobals::Ngrid2 * CGlobals::Ngrid3)
                                                as isize,
                                        )) / dfrac3;
                                    }
                                    i3 += 1;
                                }
                            }
                        }
                        i2 += 1;
                    }
                }
            }
            i1 += 1;
        }
    }
    'port_c_scope_20497: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < CGlobals::Ngrid1 {
            'port_c_scope_20501: {
                dfrac1 = 0.0f64;
                'port_c_scope_20503: {
                    i2 = 0 as ::core::ffi::c_int;
                    while i2 < CGlobals::Ngrid2 * CGlobals::Ngrid3 {
                        dfrac1 += *(*Current.offset(0 as ::core::ffi::c_int as isize))
                            .offset((i2 + i1 * CGlobals::Ngrid2 * CGlobals::Ngrid3) as isize)
                            / (CGlobals::length_gtv[1 as ::core::ffi::c_int as usize]
                                * CGlobals::Ngrid1 as ::core::ffi::c_double);
                        i2 += 1;
                    }
                }
                dfrac1 *= 0.0066236178f64 * CGlobals::GridVol
                    / CGlobals::length_gtv[1 as ::core::ffi::c_int as usize];
            }
            i1 += 1;
        }
    };
}
unsafe extern "C" fn TRAN_Current_Spin(mut CDensity: *mut *mut *mut ::core::ffi::c_double) {
    let mut iaxis: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut CDensity0: ::core::ffi::c_double = 0.;
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_21051: {
            'port_c_scope_21168: {
                iaxis = 0 as ::core::ffi::c_int;
                while iaxis < 3 as ::core::ffi::c_int {
                    'port_c_scope_21172: {
                        'port_c_scope_21173: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::TNumGrid {
                                *(*(*CDensity.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(iaxis as isize))
                                .offset(i as isize) = 2.0f64
                                    * *(*(*CDensity.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(iaxis as isize))
                                    .offset(i as isize);
                                i += 1;
                            }
                        }
                    }
                    iaxis += 1;
                }
            }
        }
    } else {
        'port_c_scope_21052: {
            'port_c_scope_21053: {
                iaxis = 0 as ::core::ffi::c_int;
                while iaxis < 3 as ::core::ffi::c_int {
                    'port_c_scope_21057: {
                        'port_c_scope_21058: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::TNumGrid {
                                'port_c_scope_21062: {
                                    CDensity0 = *(*(*CDensity
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(iaxis as isize))
                                    .offset(i as isize)
                                        + *(*(*CDensity.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(iaxis as isize))
                                        .offset(i as isize);
                                    *(*(*CDensity.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(iaxis as isize))
                                    .offset(i as isize) = *(*(*CDensity
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(iaxis as isize))
                                    .offset(i as isize)
                                        - *(*(*CDensity.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(iaxis as isize))
                                        .offset(i as isize);
                                    *(*(*CDensity.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(iaxis as isize))
                                    .offset(i as isize) = CDensity0;
                                }
                                i += 1;
                            }
                        }
                    }
                    iaxis += 1;
                }
            }
        }
    };
}
unsafe extern "C" fn Print_CubeTitle_CDensity(mut fp: *mut FILE, mut ispin: ::core::ffi::c_int) {
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    if ispin == 0 as ::core::ffi::c_int {
        fprintf(
            fp,
            b" Charge Current Density \n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        fprintf(
            fp,
            b" Spin Current Density \n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    fprintf(
        fp,
        b" The component parallel to the a-axis \n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"%5d%12.6lf%12.6lf%12.6lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::atomnum,
        CGlobals::Grid_Origin[1 as ::core::ffi::c_int as usize],
        CGlobals::Grid_Origin[2 as ::core::ffi::c_int as usize],
        CGlobals::Grid_Origin[3 as ::core::ffi::c_int as usize],
    );
    fprintf(
        fp,
        b"%5d%12.6lf%12.6lf%12.6lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::Ngrid1,
        CGlobals::gtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
        CGlobals::gtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
        CGlobals::gtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
    );
    fprintf(
        fp,
        b"%5d%12.6lf%12.6lf%12.6lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::Ngrid2,
        CGlobals::gtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
        CGlobals::gtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
        CGlobals::gtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
    );
    fprintf(
        fp,
        b"%5d%12.6lf%12.6lf%12.6lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::Ngrid3,
        CGlobals::gtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
        CGlobals::gtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
        CGlobals::gtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
    );
    'port_c_scope_21238: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_21242: {
                spe = *CGlobals::WhatSpecies.offset(ct_AN as isize);
                fprintf(
                    fp,
                    b"%5d%12.6lf%12.6lf%12.6lf%12.6lf\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    *CGlobals::Spe_WhatAtom.offset(spe as isize),
                    *CGlobals::Spe_Core_Charge.offset(spe as isize)
                        - *CGlobals::InitN_USpin.offset(ct_AN as isize)
                        - *CGlobals::InitN_DSpin.offset(ct_AN as isize),
                    *(*CGlobals::Gxyz.offset(ct_AN as isize))
                        .offset(1 as ::core::ffi::c_int as isize),
                    *(*CGlobals::Gxyz.offset(ct_AN as isize))
                        .offset(2 as ::core::ffi::c_int as isize),
                    *(*CGlobals::Gxyz.offset(ct_AN as isize))
                        .offset(3 as ::core::ffi::c_int as isize),
                );
            }
            ct_AN += 1;
        }
    };
}
unsafe extern "C" fn Print_CubeTitle_CDensity_Bin(
    mut fp: *mut FILE,
    mut ispin: ::core::ffi::c_int,
) {
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut clist: [::core::ffi::c_char; 300] = [0; 300];
    let mut dlist: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    if ispin == 0 as ::core::ffi::c_int {
        sprintf(
            &raw mut clist as *mut ::core::ffi::c_char,
            b" Charge Current Density \n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        sprintf(
            &raw mut clist as *mut ::core::ffi::c_char,
            b" Spin Current Density \n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    fwrite(
        &raw mut clist as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        200 as size_t,
        fp,
    );
    sprintf(
        &raw mut clist as *mut ::core::ffi::c_char,
        b" The component parallel to the a-axis \n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fwrite(
        &raw mut clist as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        200 as size_t,
        fp,
    );
    fwrite(
        &raw mut CGlobals::atomnum as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    );
    fwrite(
        (&raw mut CGlobals::Grid_Origin as *mut ::core::ffi::c_double)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        3 as size_t,
        fp,
    );
    fwrite(
        &raw mut CGlobals::Ngrid1 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    );
    fwrite(
        (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        3 as size_t,
        fp,
    );
    fwrite(
        &raw mut CGlobals::Ngrid2 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    );
    fwrite(
        (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        3 as size_t,
        fp,
    );
    fwrite(
        &raw mut CGlobals::Ngrid3 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    );
    fwrite(
        (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        3 as size_t,
        fp,
    );
    dlist = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t)
            .wrapping_mul(5 as size_t),
    ) as *mut ::core::ffi::c_double;
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_21501: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_21529: {
                spe = *CGlobals::WhatSpecies.offset(ct_AN as isize);
                *dlist.offset(n as isize) =
                    *CGlobals::Spe_WhatAtom.offset(spe as isize) as ::core::ffi::c_double;
                n += 1;
                *dlist.offset(n as isize) = *CGlobals::Spe_Core_Charge.offset(spe as isize)
                    - *CGlobals::InitN_USpin.offset(ct_AN as isize)
                    - *CGlobals::InitN_DSpin.offset(ct_AN as isize);
                n += 1;
                *dlist.offset(n as isize) = *(*CGlobals::Gxyz.offset(ct_AN as isize))
                    .offset(1 as ::core::ffi::c_int as isize);
                n += 1;
                *dlist.offset(n as isize) = *(*CGlobals::Gxyz.offset(ct_AN as isize))
                    .offset(2 as ::core::ffi::c_int as isize);
                n += 1;
                *dlist.offset(n as isize) = *(*CGlobals::Gxyz.offset(ct_AN as isize))
                    .offset(3 as ::core::ffi::c_int as isize);
                n += 1;
            }
            ct_AN += 1;
        }
    }
    fwrite(
        dlist as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        (CGlobals::atomnum * 5 as ::core::ffi::c_int) as size_t,
        fp,
    );
    free(dlist as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Print_CubeCData_CDensity(
    mut fp: *mut FILE,
    mut data: *mut ::core::ffi::c_double,
) {
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    'port_c_scope_21839: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < CGlobals::Ngrid1 {
            'port_c_scope_21843: {
                'port_c_scope_21844: {
                    i2 = 0 as ::core::ffi::c_int;
                    while i2 < CGlobals::Ngrid2 {
                        'port_c_scope_21848: {
                            'port_c_scope_21849: {
                                i3 = 0 as ::core::ffi::c_int;
                                while i3 < CGlobals::Ngrid3 {
                                    'port_c_scope_21869: {
                                        GN = i1 * CGlobals::Ngrid2 * CGlobals::Ngrid3
                                            + i2 * CGlobals::Ngrid3
                                            + i3;
                                        fprintf(
                                            fp,
                                            b"%13.3E\0" as *const u8 as *const ::core::ffi::c_char,
                                            *data.offset(GN as isize),
                                        );
                                        if (i3 + 1 as ::core::ffi::c_int) % 6 as ::core::ffi::c_int
                                            == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_21874: {
                                                fprintf(
                                                    fp,
                                                    b"\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                            }
                                        }
                                    }
                                    i3 += 1;
                                }
                            }
                            if CGlobals::Ngrid3 % 6 as ::core::ffi::c_int != 0 as ::core::ffi::c_int
                            {
                                fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            }
                        }
                        i2 += 1;
                    }
                }
            }
            i1 += 1;
        }
    };
}
unsafe extern "C" fn TRAN_Current_OutPutCube(
    mut CDensity: *mut *mut *mut ::core::ffi::c_double,
    mut TRAN_OffDiagonalCurrent: ::core::ffi::c_int,
) {
    let mut fd: ::core::ffi::c_int = 0;
    let mut ispin: ::core::ffi::c_int = 0;
    let mut igrid: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut myid: ::core::ffi::c_int = 0;
    let mut file1: [::core::ffi::c_char; 500] = [0; 500];
    let mut Out_Extention: [::core::ffi::c_char; 500] = [0; 500];
    let mut write_mode: [::core::ffi::c_char; 500] = [0; 500];
    let mut length_tv1: ::core::ffi::c_double = 0.;
    let mut CDensity0: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    length_tv1 = CGlobals::length_gtv[1 as ::core::ffi::c_int as usize]
        * CGlobals::Ngrid1 as ::core::ffi::c_double;
    CDensity0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_21978: {
            if CGlobals::OutData_bin_flag != 0 {
                'port_c_scope_22268: {
                    sprintf(
                        &raw mut Out_Extention as *mut ::core::ffi::c_char,
                        b".cube.bin\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    sprintf(
                        &raw mut write_mode as *mut ::core::ffi::c_char,
                        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            } else {
                'port_c_scope_22269: {
                    sprintf(
                        &raw mut Out_Extention as *mut ::core::ffi::c_char,
                        b".cube\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    sprintf(
                        &raw mut write_mode as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            'port_c_scope_21980: {
                ispin = 0 as ::core::ffi::c_int;
                while ispin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_21984: {
                        if ispin == 0 as ::core::ffi::c_int {
                            'port_c_scope_22129: {
                                sprintf(
                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                    b"%s%s.curden1%s\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                    &raw mut Out_Extention as *mut ::core::ffi::c_char,
                                );
                                printf(
                                    b"  Charge-current density along a-axis: %s\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                );
                            }
                        } else if ispin == 1 as ::core::ffi::c_int {
                            'port_c_scope_22132: {
                                sprintf(
                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                    b"%s%s.scurden1%s\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                    &raw mut Out_Extention as *mut ::core::ffi::c_char,
                                );
                                printf(
                                    b"  Spin-current density along a-axis: %s\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                );
                            }
                        } else if ispin == 2 as ::core::ffi::c_int
                            && TRAN_OffDiagonalCurrent == 1 as ::core::ffi::c_int
                        {
                            'port_c_scope_22135: {
                                sprintf(
                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                    b"%s%s.odcurden1_r%s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                    &raw mut Out_Extention as *mut ::core::ffi::c_char,
                                );
                                printf(
                                    b"  Off-diagonal current density along a-axis (real): %s\n\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                );
                            }
                        } else if ispin == 3 as ::core::ffi::c_int
                            && TRAN_OffDiagonalCurrent == 1 as ::core::ffi::c_int
                        {
                            'port_c_scope_22138: {
                                sprintf(
                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                    b"%s%s.odcurden1_i%s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                    &raw mut Out_Extention as *mut ::core::ffi::c_char,
                                );
                                printf(
                                    b"  Off-diagonal current density along a-axis (imaginal): %s\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                );
                            }
                        }
                        fp = fopen(
                            &raw mut file1 as *mut ::core::ffi::c_char,
                            &raw mut write_mode as *mut ::core::ffi::c_char,
                        ) as *mut FILE;
                        if !fp.is_null() {
                            'port_c_scope_21988: {
                                'port_c_scope_21997: {
                                    igrid = 0 as ::core::ffi::c_int;
                                    while igrid < CGlobals::TNumGrid {
                                        *CDensity0.offset(igrid as isize) = *(*(*CDensity
                                            .offset(ispin as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(igrid as isize)
                                            / length_tv1;
                                        igrid += 1;
                                    }
                                }
                                if CGlobals::OutData_bin_flag != 0 {
                                    'port_c_scope_22008: {
                                        Print_CubeTitle_CDensity_Bin(fp, ispin);
                                        fwrite(
                                            CDensity0 as *const ::core::ffi::c_void,
                                            ::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t,
                                            (CGlobals::Ngrid1 * CGlobals::Ngrid2 * CGlobals::Ngrid3)
                                                as size_t,
                                            fp,
                                        );
                                    }
                                } else {
                                    'port_c_scope_22009: {
                                        Print_CubeTitle_CDensity(fp, ispin);
                                        Print_CubeCData_CDensity(fp, CDensity0);
                                        fd = fileno(fp);
                                        fsync(fd);
                                    }
                                }
                                fclose(fp);
                            }
                        } else {
                            'port_c_scope_21989: {
                                printf(
                                    b"Failure of saving CurrentDensity\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            }
                        }
                    }
                    ispin += 1;
                }
            }
        }
    }
    free(CDensity0 as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Print_VectorData_CDensity(
    mut CDensity: *mut *mut ::core::ffi::c_double,
    mut ispin: ::core::ffi::c_int,
    mut numcur: ::core::ffi::c_int,
    mut curindx: *mut ::core::ffi::c_int,
    mut TRAN_OffDiagonalCurrent: ::core::ffi::c_int,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut myid: ::core::ffi::c_int = 0;
    let mut file1: [::core::ffi::c_char; 500] = [0; 500];
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_22359: {
            if ispin == 0 as ::core::ffi::c_int {
                'port_c_scope_22721: {
                    sprintf(
                        &raw mut file1 as *mut ::core::ffi::c_char,
                        b"%s%s.curden.xsf\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    printf(
                        b"  Charge-current density: %s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut file1 as *mut ::core::ffi::c_char,
                    );
                }
            } else if ispin == 1 as ::core::ffi::c_int {
                'port_c_scope_22724: {
                    sprintf(
                        &raw mut file1 as *mut ::core::ffi::c_char,
                        b"%s%s.scurden.xsf\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    printf(
                        b"  Spin-current density: %s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut file1 as *mut ::core::ffi::c_char,
                    );
                }
            } else if ispin == 2 as ::core::ffi::c_int
                && TRAN_OffDiagonalCurrent == 1 as ::core::ffi::c_int
            {
                'port_c_scope_22727: {
                    sprintf(
                        &raw mut file1 as *mut ::core::ffi::c_char,
                        b"%s%s.odcurden_r.xsf\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    printf(
                        b"  Off-diagonal current density (real): %s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut file1 as *mut ::core::ffi::c_char,
                    );
                }
            } else if ispin == 3 as ::core::ffi::c_int
                && TRAN_OffDiagonalCurrent == 1 as ::core::ffi::c_int
            {
                'port_c_scope_22730: {
                    sprintf(
                        &raw mut file1 as *mut ::core::ffi::c_char,
                        b"%s%s.odcurden_i.xsf\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    printf(
                        b"  Off-diagonal current density (imaginal): %s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut file1 as *mut ::core::ffi::c_char,
                    );
                }
            }
            fp = fopen(
                &raw mut file1 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp.is_null() {
                'port_c_scope_22363: {
                    fprintf(
                        fp,
                        b"CRYSTAL\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"PRIMVEC\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b" %10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        BohrR
                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp,
                        b" %10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        BohrR
                            * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp,
                        b" %10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        BohrR
                            * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp,
                        b"PRIMCOORD\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"%4d 1\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::atomnum + numcur,
                    );
                    'port_c_scope_22378: {
                        k = 1 as ::core::ffi::c_int;
                        while k <= CGlobals::atomnum {
                            'port_c_scope_22480: {
                                i = *CGlobals::WhatSpecies.offset(k as isize);
                                j = *CGlobals::Spe_WhatAtom.offset(i as isize);
                                fprintf(
                                    fp,
                                    b"%s   %8.5f  %8.5f  %8.5f   0.0 0.0 0.0\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut *(&raw mut CGlobals::Atom_Symbol
                                        as *mut [::core::ffi::c_char; 4])
                                        .offset(j as isize)
                                        as *mut ::core::ffi::c_char,
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        * BohrR,
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        * BohrR,
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        * BohrR,
                                );
                            }
                            k += 1;
                        }
                    }
                    'port_c_scope_22379: {
                        i = 0 as ::core::ffi::c_int;
                        while i < numcur {
                            'port_c_scope_22390: {
                                GN = *curindx.offset(i as isize);
                                Get_Grid_XYZ(GN, &raw mut Cxyz as *mut ::core::ffi::c_double);
                                fprintf(
                                    fp,
                                    b"X %13.3E %13.3E %13.3E %13.3E %13.3E %13.3E\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    BohrR * Cxyz[1 as ::core::ffi::c_int as usize],
                                    BohrR * Cxyz[2 as ::core::ffi::c_int as usize],
                                    BohrR * Cxyz[3 as ::core::ffi::c_int as usize],
                                    *(*CDensity.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(GN as isize),
                                    *(*CDensity.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(GN as isize),
                                    *(*CDensity.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(GN as isize),
                                );
                            }
                            i += 1;
                        }
                    }
                    fclose(fp);
                }
            } else {
                'port_c_scope_22364: {
                    printf(
                        b"Failure of saving CurrentDensity\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
    }
}
unsafe extern "C" fn Print_VectorData_CDensity_bin(
    mut CDensity: *mut *mut ::core::ffi::c_double,
    mut ispin: ::core::ffi::c_int,
    mut numcur: ::core::ffi::c_int,
    mut curindx: *mut ::core::ffi::c_int,
    mut TRAN_OffDiagonalCurrent: ::core::ffi::c_int,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut tv0: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    let mut myid: ::core::ffi::c_int = 0;
    let mut file1: [::core::ffi::c_char; 500] = [0; 500];
    let mut clist: [::core::ffi::c_char; 300] = [0; 300];
    let mut dlist: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_22867: {
            if ispin == 0 as ::core::ffi::c_int {
                'port_c_scope_23363: {
                    sprintf(
                        &raw mut file1 as *mut ::core::ffi::c_char,
                        b"%s%s.curden.xsf.bin\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    printf(
                        b"  Charge-current density: %s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut file1 as *mut ::core::ffi::c_char,
                    );
                }
            } else if ispin == 1 as ::core::ffi::c_int {
                'port_c_scope_23366: {
                    sprintf(
                        &raw mut file1 as *mut ::core::ffi::c_char,
                        b"%s%s.scurden.xsf.bin\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    printf(
                        b"  Spin-current density: %s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut file1 as *mut ::core::ffi::c_char,
                    );
                }
            } else if ispin == 2 as ::core::ffi::c_int
                && TRAN_OffDiagonalCurrent == 1 as ::core::ffi::c_int
            {
                'port_c_scope_23369: {
                    sprintf(
                        &raw mut file1 as *mut ::core::ffi::c_char,
                        b"%s%s.odcurden_r.xsf.bin\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    printf(
                        b"  Off-diagonal current density (real): %s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut file1 as *mut ::core::ffi::c_char,
                    );
                }
            } else if ispin == 3 as ::core::ffi::c_int
                && TRAN_OffDiagonalCurrent == 1 as ::core::ffi::c_int
            {
                'port_c_scope_23372: {
                    sprintf(
                        &raw mut file1 as *mut ::core::ffi::c_char,
                        b"%s%s.odcurden_i.xsf.bin\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    printf(
                        b"  Off-diagonal current density (imaginal): %s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut file1 as *mut ::core::ffi::c_char,
                    );
                }
            }
            fp = fopen(
                &raw mut file1 as *mut ::core::ffi::c_char,
                b"wb\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp.is_null() {
                'port_c_scope_22871: {
                    sprintf(
                        &raw mut clist as *mut ::core::ffi::c_char,
                        b"CRYSTAL\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fwrite(
                        &raw mut clist as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        200 as size_t,
                        fp,
                    );
                    sprintf(
                        &raw mut clist as *mut ::core::ffi::c_char,
                        b"PRIMVEC\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fwrite(
                        &raw mut clist as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        200 as size_t,
                        fp,
                    );
                    'port_c_scope_22883: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= 3 as ::core::ffi::c_int {
                            'port_c_scope_23266: {
                                'port_c_scope_23267: {
                                    j = 1 as ::core::ffi::c_int;
                                    while j <= 3 as ::core::ffi::c_int {
                                        'port_c_scope_23271: {
                                            tv0[i as usize][j as usize] =
                                                BohrR * CGlobals::tv[i as usize][j as usize];
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    fwrite(
                        (&raw mut *(&raw mut tv0 as *mut [::core::ffi::c_double; 4])
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double
                            as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        3 as size_t,
                        fp,
                    );
                    fwrite(
                        (&raw mut *(&raw mut tv0 as *mut [::core::ffi::c_double; 4])
                            .offset(2 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double
                            as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        3 as size_t,
                        fp,
                    );
                    fwrite(
                        (&raw mut *(&raw mut tv0 as *mut [::core::ffi::c_double; 4])
                            .offset(3 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double
                            as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        3 as size_t,
                        fp,
                    );
                    fwrite(
                        &raw mut CGlobals::atomnum as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        1 as size_t,
                        fp,
                    );
                    fwrite(
                        &raw mut numcur as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        1 as size_t,
                        fp,
                    );
                    'port_c_scope_22889: {
                        k = 1 as ::core::ffi::c_int;
                        while k <= CGlobals::atomnum {
                            'port_c_scope_23078: {
                                i = *CGlobals::WhatSpecies.offset(k as isize);
                                j = *CGlobals::Spe_WhatAtom.offset(i as isize);
                                fwrite(
                                    &raw mut *(&raw mut CGlobals::Atom_Symbol
                                        as *mut [::core::ffi::c_char; 4])
                                        .offset(j as isize)
                                        as *mut ::core::ffi::c_char
                                        as *const ::core::ffi::c_void,
                                    ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                                    4 as size_t,
                                    fp,
                                );
                                Cxyz[1 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                                    .offset(k as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                    * BohrR;
                                Cxyz[2 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                                    .offset(k as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                    * BohrR;
                                Cxyz[3 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                                    .offset(k as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                    * BohrR;
                                fwrite(
                                    (&raw mut Cxyz as *mut ::core::ffi::c_double)
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                    3 as size_t,
                                    fp,
                                );
                            }
                            k += 1;
                        }
                    }
                    dlist = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(CGlobals::My_NumGridB_AB as size_t)
                            .wrapping_mul(6 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    n = 0 as ::core::ffi::c_int;
                    'port_c_scope_22892: {
                        i = 0 as ::core::ffi::c_int;
                        while i < numcur {
                            'port_c_scope_22925: {
                                GN = *curindx.offset(i as isize);
                                Get_Grid_XYZ(GN, &raw mut Cxyz as *mut ::core::ffi::c_double);
                                *dlist.offset(n as isize) =
                                    BohrR * Cxyz[1 as ::core::ffi::c_int as usize];
                                *dlist.offset((n + 1 as ::core::ffi::c_int) as isize) =
                                    BohrR * Cxyz[2 as ::core::ffi::c_int as usize];
                                *dlist.offset((n + 2 as ::core::ffi::c_int) as isize) =
                                    BohrR * Cxyz[3 as ::core::ffi::c_int as usize];
                                *dlist.offset((n + 3 as ::core::ffi::c_int) as isize) =
                                    *(*CDensity.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(GN as isize);
                                *dlist.offset((n + 4 as ::core::ffi::c_int) as isize) =
                                    *(*CDensity.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(GN as isize);
                                *dlist.offset((n + 5 as ::core::ffi::c_int) as isize) =
                                    *(*CDensity.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(GN as isize);
                                n += 6 as ::core::ffi::c_int;
                            }
                            i += 1;
                        }
                    }
                    fwrite(
                        dlist as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        n as size_t,
                        fp,
                    );
                    fclose(fp);
                    free(dlist as *mut ::core::ffi::c_void);
                }
            } else {
                'port_c_scope_22872: {
                    printf(
                        b"Failure of saving CurrentDensity\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
    }
}
unsafe extern "C" fn TRAN_Current_OutputVector(
    mut CDensity: *mut *mut *mut ::core::ffi::c_double,
    mut TRAN_OffDiagonalCurrent: ::core::ffi::c_int,
) {
    let mut ispin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut iaxis: ::core::ffi::c_int = 0;
    let mut numcur: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut interval: ::core::ffi::c_int = 0;
    let mut curindx: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut tmp: [::core::ffi::c_double; 3] = [0.; 3];
    let mut avecur: ::core::ffi::c_double = 0.;
    let mut avecur0: ::core::ffi::c_double = 0.;
    let mut maxcur: ::core::ffi::c_double = 0.;
    interval = 4 as ::core::ffi::c_int;
    curindx = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_23495: {
        ispin = 0 as ::core::ffi::c_int;
        while ispin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_23507: {
                'port_c_scope_23508: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::TNumGrid {
                        'port_c_scope_23951: {
                            'port_c_scope_23952: {
                                iaxis = 0 as ::core::ffi::c_int;
                                while iaxis < 3 as ::core::ffi::c_int {
                                    tmp[iaxis as usize] = *(*(*CDensity.offset(ispin as isize))
                                        .offset(iaxis as isize))
                                    .offset(i as isize);
                                    iaxis += 1;
                                }
                            }
                            'port_c_scope_23953: {
                                iaxis = 0 as ::core::ffi::c_int;
                                while iaxis < 3 as ::core::ffi::c_int {
                                    'port_c_scope_23957: {
                                        *(*(*CDensity.offset(ispin as isize))
                                            .offset(iaxis as isize))
                                        .offset(i as isize) = (CGlobals::rtv
                                            [1 as ::core::ffi::c_int as usize]
                                            [(iaxis + 1 as ::core::ffi::c_int) as usize]
                                            * tmp[0 as ::core::ffi::c_int as usize]
                                            + CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                                [(iaxis + 1 as ::core::ffi::c_int) as usize]
                                                * tmp[1 as ::core::ffi::c_int as usize]
                                            + CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                                [(iaxis + 1 as ::core::ffi::c_int) as usize]
                                                * tmp[2 as ::core::ffi::c_int as usize])
                                            / (2.0f64 * PI);
                                    }
                                    iaxis += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                maxcur = 0.0f64;
                avecur = 0.0f64;
                numcur = 0 as ::core::ffi::c_int;
                'port_c_scope_23512: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 < CGlobals::Ngrid1 - 1 as ::core::ffi::c_int {
                        'port_c_scope_23764: {
                            'port_c_scope_23765: {
                                i2 = 1 as ::core::ffi::c_int;
                                while i2 < CGlobals::Ngrid2 - 1 as ::core::ffi::c_int {
                                    'port_c_scope_23769: {
                                        'port_c_scope_23770: {
                                            i3 = 1 as ::core::ffi::c_int;
                                            while i3 < CGlobals::Ngrid3 - 1 as ::core::ffi::c_int {
                                                'port_c_scope_23774: {
                                                    GN = i1 * CGlobals::Ngrid2 * CGlobals::Ngrid3
                                                        + i2 * CGlobals::Ngrid3
                                                        + i3;
                                                    avecur0 = sqrt(
                                                        *(*(*CDensity.offset(ispin as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(GN as isize)
                                                            * *(*(*CDensity
                                                                .offset(ispin as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GN as isize)
                                                            + *(*(*CDensity
                                                                .offset(ispin as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GN as isize)
                                                                * *(*(*CDensity
                                                                    .offset(ispin as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(GN as isize)
                                                            + *(*(*CDensity
                                                                .offset(ispin as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GN as isize)
                                                                * *(*(*CDensity
                                                                    .offset(ispin as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(GN as isize),
                                                    );
                                                    avecur += avecur0;
                                                    if avecur0 > maxcur {
                                                        maxcur = avecur0;
                                                    }
                                                    numcur += 1;
                                                }
                                                i3 += interval;
                                            }
                                        }
                                    }
                                    i2 += interval;
                                }
                            }
                        }
                        i1 += interval;
                    }
                }
                avecur /= (1 as ::core::ffi::c_int * numcur) as ::core::ffi::c_double;
                maxcur *= 0.1f64;
                numcur = 0 as ::core::ffi::c_int;
                'port_c_scope_23516: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 < CGlobals::Ngrid1 - 1 as ::core::ffi::c_int {
                        'port_c_scope_23564: {
                            'port_c_scope_23565: {
                                i2 = 1 as ::core::ffi::c_int;
                                while i2 < CGlobals::Ngrid2 - 1 as ::core::ffi::c_int {
                                    'port_c_scope_23569: {
                                        'port_c_scope_23570: {
                                            i3 = 1 as ::core::ffi::c_int;
                                            while i3 < CGlobals::Ngrid3 - 1 as ::core::ffi::c_int {
                                                'port_c_scope_23574: {
                                                    GN = i1 * CGlobals::Ngrid2 * CGlobals::Ngrid3
                                                        + i2 * CGlobals::Ngrid3
                                                        + i3;
                                                    avecur0 = sqrt(
                                                        *(*(*CDensity.offset(ispin as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(GN as isize)
                                                            * *(*(*CDensity
                                                                .offset(ispin as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GN as isize)
                                                            + *(*(*CDensity
                                                                .offset(ispin as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GN as isize)
                                                                * *(*(*CDensity
                                                                    .offset(ispin as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(GN as isize)
                                                            + *(*(*CDensity
                                                                .offset(ispin as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GN as isize)
                                                                * *(*(*CDensity
                                                                    .offset(ispin as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(GN as isize),
                                                    );
                                                    if avecur0 > maxcur {
                                                        'port_c_scope_23579: {
                                                            *curindx.offset(numcur as isize) = GN;
                                                            numcur += 1;
                                                        }
                                                    }
                                                }
                                                i3 += interval;
                                            }
                                        }
                                    }
                                    i2 += interval;
                                }
                            }
                        }
                        i1 += interval;
                    }
                }
                if CGlobals::OutData_bin_flag != 0 {
                    'port_c_scope_23519: {
                        Print_VectorData_CDensity_bin(
                            *CDensity.offset(ispin as isize),
                            ispin,
                            numcur,
                            curindx,
                            TRAN_OffDiagonalCurrent,
                        );
                    }
                } else {
                    'port_c_scope_23520: {
                        Print_VectorData_CDensity(
                            *CDensity.offset(ispin as isize),
                            ispin,
                            numcur,
                            curindx,
                            TRAN_OffDiagonalCurrent,
                        );
                    }
                }
            }
            ispin += 1;
        }
    }
    free(curindx as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Print_Voronoi_CDensity(
    mut VCurrent: *mut *mut ::core::ffi::c_double,
    mut ispin: ::core::ffi::c_int,
    mut TRAN_OffDiagonalCurrent: ::core::ffi::c_int,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut file1: [::core::ffi::c_char; 500] = [0; 500];
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_24118: {
            if ispin == 0 as ::core::ffi::c_int {
                'port_c_scope_24411: {
                    sprintf(
                        &raw mut file1 as *mut ::core::ffi::c_char,
                        b"%s%s.curden_atom.xsf\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    printf(
                        b"  Voronoi Charge-current density: %s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut file1 as *mut ::core::ffi::c_char,
                    );
                }
            } else if ispin == 1 as ::core::ffi::c_int {
                'port_c_scope_24414: {
                    sprintf(
                        &raw mut file1 as *mut ::core::ffi::c_char,
                        b"%s%s.scurden_atom.xsf\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    printf(
                        b"  Voronoi Spin-current density: %s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut file1 as *mut ::core::ffi::c_char,
                    );
                }
            } else if ispin == 2 as ::core::ffi::c_int
                && TRAN_OffDiagonalCurrent == 1 as ::core::ffi::c_int
            {
                'port_c_scope_24417: {
                    sprintf(
                        &raw mut file1 as *mut ::core::ffi::c_char,
                        b"%s%s.odcurden_atom_r.xsf\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    printf(
                        b"  Voronoi Off-diagonal current density (real): %s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut file1 as *mut ::core::ffi::c_char,
                    );
                }
            } else if ispin == 3 as ::core::ffi::c_int
                && TRAN_OffDiagonalCurrent == 1 as ::core::ffi::c_int
            {
                'port_c_scope_24420: {
                    sprintf(
                        &raw mut file1 as *mut ::core::ffi::c_char,
                        b"%s%s.odcurden_atom_i.xsf\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    printf(
                        b"  Voronoi Off-diagonal current density (imaginal): %s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut file1 as *mut ::core::ffi::c_char,
                    );
                }
            }
            fp = fopen(
                &raw mut file1 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp.is_null() {
                'port_c_scope_24122: {
                    fprintf(
                        fp,
                        b"CRYSTAL\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"PRIMVEC\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b" %10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        BohrR
                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp,
                        b" %10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        BohrR
                            * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp,
                        b" %10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        BohrR
                            * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize],
                        BohrR
                            * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp,
                        b"PRIMCOORD\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"%4d 1\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::atomnum,
                    );
                    'port_c_scope_24137: {
                        k = 1 as ::core::ffi::c_int;
                        while k <= CGlobals::atomnum {
                            'port_c_scope_24148: {
                                i = *CGlobals::WhatSpecies.offset(k as isize);
                                j = *CGlobals::Spe_WhatAtom.offset(i as isize);
                                fprintf(
                                    fp,
                                    b"%s   %8.5f  %8.5f  %8.5f  %13.3e  %13.3e  %13.3e\n\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut *(&raw mut CGlobals::Atom_Symbol
                                        as *mut [::core::ffi::c_char; 4])
                                        .offset(j as isize)
                                        as *mut ::core::ffi::c_char,
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        * BohrR,
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        * BohrR,
                                    *(*CGlobals::Gxyz.offset(k as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        * BohrR,
                                    *(*VCurrent.offset(k as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    *(*VCurrent.offset(k as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    *(*VCurrent.offset(k as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                );
                            }
                            k += 1;
                        }
                    }
                    fclose(fp);
                }
            } else {
                'port_c_scope_24123: {
                    printf(
                        b"Failure of saving CurrentDensity\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
    }
}
unsafe extern "C" fn TRAN_Voronoi_CDEN(
    mut CDensity: *mut *mut *mut ::core::ffi::c_double,
    mut TRAN_OffDiagonalCurrent: ::core::ffi::c_int,
) {
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Nog: ::core::ffi::c_int = 0;
    let mut GNc: ::core::ffi::c_int = 0;
    let mut GRc: ::core::ffi::c_int = 0;
    let mut ispin: ::core::ffi::c_int = 0;
    let mut iaxis: ::core::ffi::c_int = 0;
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut FuzzyW: ::core::ffi::c_double = 0.;
    let mut VCurrent: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut Voronoi_Vol: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    VCurrent = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_24549: {
        ispin = 0 as ::core::ffi::c_int;
        while ispin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_25076: {
                let fresh1 = &raw mut *VCurrent.offset(ispin as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_25078: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_25082: {
                            let fresh2 =
                                &raw mut *(*VCurrent.offset(ispin as isize)).offset(Gc_AN as isize);
                            *fresh2 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(3 as size_t),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_25084: {
                                iaxis = 0 as ::core::ffi::c_int;
                                while iaxis < 3 as ::core::ffi::c_int {
                                    *(*(*VCurrent.offset(ispin as isize)).offset(Gc_AN as isize))
                                        .offset(iaxis as isize) = 0.0f64;
                                    iaxis += 1;
                                }
                            }
                        }
                        Gc_AN += 1;
                    }
                }
            }
            ispin += 1;
        }
    }
    Voronoi_Vol = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_24551: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN < CGlobals::atomnum + 1 as ::core::ffi::c_int {
            *Voronoi_Vol.offset(Gc_AN as isize) = 0.0f64;
            Gc_AN += 1;
        }
    }
    'port_c_scope_24552: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_24805: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_24807: {
                    Nog = 0 as ::core::ffi::c_int;
                    while Nog
                        < *(*CGlobals::NumOLG.offset(Mc_AN as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                    {
                        'port_c_scope_24811: {
                            GNc = *(*CGlobals::GridListAtom.offset(Mc_AN as isize))
                                .offset(Nog as isize);
                            GRc = *(*CGlobals::CellListAtom.offset(Mc_AN as isize))
                                .offset(Nog as isize);
                            Get_Grid_XYZ(GNc, &raw mut Cxyz as *mut ::core::ffi::c_double);
                            x = Cxyz[1 as ::core::ffi::c_int as usize]
                                + *(*CGlobals::atv.offset(GRc as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                            y = Cxyz[2 as ::core::ffi::c_int as usize]
                                + *(*CGlobals::atv.offset(GRc as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                            z = Cxyz[3 as ::core::ffi::c_int as usize]
                                + *(*CGlobals::atv.offset(GRc as isize))
                                    .offset(3 as ::core::ffi::c_int as isize);
                            FuzzyW = Fuzzy_Weight(Gc_AN, Mc_AN, 0 as ::core::ffi::c_int, x, y, z);
                            'port_c_scope_24819: {
                                ispin = 0 as ::core::ffi::c_int;
                                while ispin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                                    'port_c_scope_24842: {
                                        'port_c_scope_24843: {
                                            iaxis = 0 as ::core::ffi::c_int;
                                            while iaxis < 3 as ::core::ffi::c_int {
                                                'port_c_scope_24847: {
                                                    *(*(*VCurrent.offset(ispin as isize))
                                                        .offset(Gc_AN as isize))
                                                    .offset(iaxis as isize) += FuzzyW
                                                        * *(*(*CDensity.offset(ispin as isize))
                                                            .offset(iaxis as isize))
                                                        .offset(GNc as isize)
                                                        * CGlobals::GridVol;
                                                }
                                                iaxis += 1;
                                            }
                                        }
                                    }
                                    ispin += 1;
                                }
                            }
                            *Voronoi_Vol.offset(Gc_AN as isize) +=
                                FuzzyW * CGlobals::GridVol * BohrR * BohrR * BohrR;
                        }
                        Nog += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_24553: {
        ispin = 0 as ::core::ffi::c_int;
        while ispin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_24740: {
                'port_c_scope_24741: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_24745: {
                            MPI_Allreduce(
                                MPI_IN_PLACE,
                                *(*VCurrent.offset(ispin as isize)).offset(Gc_AN as isize)
                                    as *mut ::core::ffi::c_void,
                                3 as ::core::ffi::c_int,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                    as MPI_Op,
                                CGlobals::mpi_comm_level1,
                            );
                        }
                        Gc_AN += 1;
                    }
                }
            }
            ispin += 1;
        }
    }
    MPI_Allreduce(
        MPI_IN_PLACE,
        Voronoi_Vol as *mut ::core::ffi::c_void,
        CGlobals::atomnum + 1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    'port_c_scope_24555: {
        ispin = 0 as ::core::ffi::c_int;
        while ispin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_24633: {
                'port_c_scope_24634: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_24653: {
                            'port_c_scope_24654: {
                                iaxis = 0 as ::core::ffi::c_int;
                                while iaxis < 3 as ::core::ffi::c_int {
                                    *(*(*VCurrent.offset(ispin as isize))
                                        .offset(Gc_AN as isize))
                                    .offset(iaxis as isize) /= *Voronoi_Vol.offset(Gc_AN as isize);
                                    iaxis += 1;
                                }
                            }
                        }
                        Gc_AN += 1;
                    }
                }
                Print_Voronoi_CDensity(
                    *VCurrent.offset(ispin as isize),
                    ispin,
                    TRAN_OffDiagonalCurrent,
                );
            }
            ispin += 1;
        }
    }
    'port_c_scope_24556: {
        ispin = 0 as ::core::ffi::c_int;
        while ispin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_24576: {
                'port_c_scope_24577: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_24593: {
                            free(*(*VCurrent.offset(ispin as isize)).offset(Gc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Gc_AN += 1;
                    }
                }
                free(*VCurrent.offset(ispin as isize) as *mut ::core::ffi::c_void);
            }
            ispin += 1;
        }
    }
    free(VCurrent as *mut ::core::ffi::c_void);
    free(Voronoi_Vol as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Output_AveCdensity(
    mut CDensity: *mut *mut *mut ::core::ffi::c_double,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut myid: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut iaxis: ::core::ffi::c_int = 0;
    let mut file1: [::core::ffi::c_char; 500] = [0; 500];
    let mut MaxJ0: ::core::ffi::c_double = 0.;
    let mut MaxJ: ::core::ffi::c_double = 0.;
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_25191: {
            sprintf(
                &raw mut file1 as *mut ::core::ffi::c_char,
                b"%s%s.paranegf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp = fopen(
                &raw mut file1 as *mut ::core::ffi::c_char,
                b"a\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp.is_null() {
                'port_c_scope_25195: {
                    fprintf(
                        fp,
                        b"\nMaximum currentdensity [a.u.]\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    MaxJ = 0.0f64;
                    'port_c_scope_25205: {
                        GN = 0 as ::core::ffi::c_int;
                        while GN < CGlobals::TNumGrid {
                            'port_c_scope_25228: {
                                MaxJ0 = 0.0f64;
                                'port_c_scope_25230: {
                                    iaxis = 0 as ::core::ffi::c_int;
                                    while iaxis < 3 as ::core::ffi::c_int {
                                        MaxJ0 += *(*(*CDensity
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(iaxis as isize))
                                        .offset(GN as isize)
                                            * *(*(*CDensity
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(iaxis as isize))
                                            .offset(GN as isize);
                                        iaxis += 1;
                                    }
                                }
                                MaxJ0 = sqrt(MaxJ0);
                                if MaxJ0 > MaxJ {
                                    MaxJ = MaxJ0;
                                }
                            }
                            GN += 1;
                        }
                    }
                    fprintf(
                        fp,
                        b"  Max.Currentdensity   %20.10e\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        MaxJ,
                    );
                    fclose(fp);
                }
            } else {
                'port_c_scope_25196: {
                    printf(b"Failure of saving MOs\n\0" as *const u8 as *const ::core::ffi::c_char);
                }
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_CDen_Main(
    mut NUM_c: ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut JLocSym: *mut *mut *mut *mut ::core::ffi::c_double,
    mut JLocASym: *mut *mut *mut ::core::ffi::c_double,
    mut Rho: *mut *mut *mut ::core::ffi::c_double,
    mut Jmat: *mut *mut *mut *mut ::core::ffi::c_double,
    mut SCC: *mut dcomplex,
    mut TRAN_OffDiagonalCurrent: ::core::ffi::c_int,
) {
    let mut myid: ::core::ffi::c_int = 0;
    let mut CDensity: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut RRho: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut RJmat: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ispin: ::core::ffi::c_int = 0;
    let mut iaxis: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    let mut Jbound: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        printf(
            b"Start Calculation of the currentdensity\n\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    CDensity = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_25373: {
        ispin = 0 as ::core::ffi::c_int;
        while ispin <= CGlobals::SpinP_switch {
            'port_c_scope_25910: {
                let fresh3 = &raw mut *CDensity.offset(ispin as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_25912: {
                    iaxis = 0 as ::core::ffi::c_int;
                    while iaxis < 3 as ::core::ffi::c_int {
                        'port_c_scope_25916: {
                            let fresh4 =
                                &raw mut *(*CDensity.offset(ispin as isize)).offset(iaxis as isize);
                            *fresh4 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(CGlobals::TNumGrid as size_t),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_25918: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::TNumGrid {
                                    'port_c_scope_25922: {
                                        *(*(*CDensity.offset(ispin as isize))
                                            .offset(iaxis as isize))
                                        .offset(i as isize) = 0.0f64;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        iaxis += 1;
                    }
                }
            }
            ispin += 1;
        }
    }
    RRho = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    RJmat = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    Jbound = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_25377: {
        iside = 0 as ::core::ffi::c_int;
        while iside < 2 as ::core::ffi::c_int {
            'port_c_scope_25830: {
                let fresh5 = &raw mut *RJmat.offset(iside as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::TNumGrid as size_t),
                ) as *mut ::core::ffi::c_double;
                let fresh6 = &raw mut *Jbound.offset(iside as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::Ngrid2 * CGlobals::Ngrid3) as size_t),
                ) as *mut dcomplex;
            }
            iside += 1;
        }
    }
    'port_c_scope_25378: {
        ispin = 0 as ::core::ffi::c_int;
        while ispin <= CGlobals::SpinP_switch {
            'port_c_scope_25552: {
                if myid == Host_ID {
                    printf(
                        b"  Spin #%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        ispin,
                    );
                }
                'port_c_scope_25554: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::TNumGrid {
                        *RRho.offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
                'port_c_scope_25555: {
                    iside = 0 as ::core::ffi::c_int;
                    while iside < 2 as ::core::ffi::c_int {
                        'port_c_scope_25712: {
                            'port_c_scope_25713: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::TNumGrid {
                                    *(*RJmat.offset(iside as isize)).offset(i as isize) = 0.0f64;
                                    i += 1;
                                }
                            }
                            'port_c_scope_25714: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::Ngrid2 * CGlobals::Ngrid3 {
                                    'port_c_scope_25718: {
                                        (*(*Jbound.offset(iside as isize)).offset(i as isize)).r =
                                            0.0f64;
                                        (*(*Jbound.offset(iside as isize)).offset(i as isize)).i =
                                            0.0f64;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        iside += 1;
                    }
                }
                TRAN_Calc_Orb2Real(NUM_c, MP, *Rho.offset(ispin as isize), RRho, SCC);
                TRAN_Calc_Orb2Real(
                    NUM_c,
                    MP,
                    *(*Jmat.offset(ispin as isize)).offset(0 as ::core::ffi::c_int as isize),
                    *RJmat.offset(0 as ::core::ffi::c_int as isize),
                    SCC,
                );
                TRAN_Calc_Orb2Real(
                    NUM_c,
                    MP,
                    *(*Jmat.offset(ispin as isize)).offset(1 as ::core::ffi::c_int as isize),
                    *RJmat.offset(1 as ::core::ffi::c_int as isize),
                    SCC,
                );
                TRAN_Current_dOrb(
                    NUM_c,
                    MP,
                    *JLocSym.offset(ispin as isize),
                    *JLocASym.offset(ispin as isize),
                    *CDensity.offset(ispin as isize),
                );
                TRAN_Current_NonLoc(RRho, *CDensity.offset(ispin as isize));
                TRAN_Integrate1D(
                    RJmat,
                    Jbound,
                    *(*CDensity.offset(ispin as isize)).offset(0 as ::core::ffi::c_int as isize),
                );
                TRAN_Current_Boundary(Jbound);
                TRAN_Poisson_Current(RRho, Jbound);
                TRAN_Current_AddNLoc(RRho, *CDensity.offset(ispin as isize));
            }
            ispin += 1;
        }
    }
    if myid == Host_ID {
        printf(b"\nOutput: Currentdensity [a.u.]\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    TRAN_Current_Spin(CDensity);
    TRAN_Current_OutPutCube(CDensity, TRAN_OffDiagonalCurrent);
    TRAN_Current_OutputVector(CDensity, TRAN_OffDiagonalCurrent);
    TRAN_Voronoi_CDEN(CDensity, TRAN_OffDiagonalCurrent);
    TRAN_Output_AveCdensity(CDensity);
    'port_c_scope_25385: {
        ispin = 0 as ::core::ffi::c_int;
        while ispin <= CGlobals::SpinP_switch {
            'port_c_scope_25456: {
                'port_c_scope_25457: {
                    iaxis = 0 as ::core::ffi::c_int;
                    while iaxis < 3 as ::core::ffi::c_int {
                        'port_c_scope_25473: {
                            free(*(*CDensity.offset(ispin as isize)).offset(iaxis as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        iaxis += 1;
                    }
                }
                free(*CDensity.offset(ispin as isize) as *mut ::core::ffi::c_void);
            }
            ispin += 1;
        }
    }
    free(CDensity as *mut ::core::ffi::c_void);
    free(RRho as *mut ::core::ffi::c_void);
    'port_c_scope_25388: {
        iside = 0 as ::core::ffi::c_int;
        while iside < 2 as ::core::ffi::c_int {
            'port_c_scope_25408: {
                free(*RJmat.offset(iside as isize) as *mut ::core::ffi::c_void);
                free(*Jbound.offset(iside as isize) as *mut ::core::ffi::c_void);
            }
            iside += 1;
        }
    }
    free(RJmat as *mut ::core::ffi::c_void);
    free(Jbound as *mut ::core::ffi::c_void);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, ompi_predefined_op_t, EXX_t,
        MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_sum: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
    }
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
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dis: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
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
        pub(super) static mut S_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G: *mut ::core::ffi::c_int;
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
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GL_Weight: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut GL_Abscissae: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Weight: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Abscissae: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Weight: [::core::ffi::c_double; 152];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Abscissae: [::core::ffi::c_double; 152];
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
        pub(super) static mut Left_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Right_tv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut gtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Stress_Tensor: [::core::ffi::c_double; 9];
    }
    unsafe extern "C" {
        pub(super) static mut MD_applied_pressure: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UpV: ::core::ffi::c_double;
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
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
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
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Kerker_factor: ::core::ffi::c_double;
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
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMoment: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomenty: ::core::ffi::c_double;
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
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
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
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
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
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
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
        pub(super) static mut AtomGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_AtGr: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atnum_AtGr: *mut ::core::ffi::c_int;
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
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut alloc_first: [::core::ffi::c_int; 50];
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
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
        pub(super) static mut OutData_bin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GeoOpt_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNOs_Num_predefined_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unitvector_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut coordinates_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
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
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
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
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut XC_switch: ::core::ffi::c_int;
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
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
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
        pub(super) static mut atomnum: ::core::ffi::c_int;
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
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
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
        pub(super) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Exc0_correction_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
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
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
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
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
    }
    unsafe extern "C" {
        pub(super) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PreNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Runtest_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Simple_InitCnt: [::core::ffi::c_int; 10];
    }
    unsafe extern "C" {
        pub(super) static mut E_Field_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Extrapolated_Charge_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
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
        pub(super) static mut command: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filepath: [::core::ffi::c_char; 500];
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
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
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
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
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
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Energy_Decomposition: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_WindowF_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_Erange: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut COHP_num_pairs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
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
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Orbital: [::core::ffi::c_char; 40];
    }
    unsafe extern "C" {
        pub(super) static mut Shortest_CellVec: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut base_core_hole_penalty_value: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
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
        pub(super) static mut ON2_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp: *mut dcomplex;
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
        pub(super) static mut EGAC_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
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
        pub(super) static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Rcv_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_DM_Snd_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Rcv_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Rcv_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_ONAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Sigma_EGAC: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GA_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GD_EGAC: *mut *mut *mut *mut dcomplex;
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
        pub(super) static mut Wannier_ProName2Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Num_Pro: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_NumL_Pro: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut WannierPro2SpeciesNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_MLWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_Int_Bands: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Readin_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Readin_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_kmesh: ::core::ffi::c_int;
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
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut J: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_spe: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_l: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_mul: [::core::ffi::c_int; 30];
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
        pub(super) static mut Num_Comm_World2_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut myworld2_DCLNO: ::core::ffi::c_int;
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
        pub(super) static mut S_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_HFS_Size_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MSpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0: ::core::ffi::c_int;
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
        pub(super) static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_Max_NumGridB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B2D: ::core::ffi::c_int;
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
        pub(super) static mut DFTD_IntDir3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir2: ::core::ffi::c_int;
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
        pub(super) static mut sr8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut sr6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut alp8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut alp6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut r0ab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut a2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut a1_dftD: ::core::ffi::c_double;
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
        pub(super) static mut n2_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n3_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n1_CN_DFT_D: ::core::ffi::c_int;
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
        pub(super) static mut na_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut descH2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descC2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descS2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut bhandle1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF1: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF3: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut my_pcol_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid2: ::core::ffi::c_int;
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
    unsafe extern "C" {
        pub(super) static mut TRAN_output_hks: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_output_TranMain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_hksoutfilename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_hksfilename: [[::core::ffi::c_char; 500]; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_region: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Original_Id: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Order_Lead_Side: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_grid_bound: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_grid_bound_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_grid_bound_diff: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_TKspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_TKspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_integration: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Poisson_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_FFTE_CpyNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_SCF_Iter_Band: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_SCF_iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_analysis: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_SCF_skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Poisson_Gpara_Scaling: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_mixweight_H_at_boundary: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut tran_NonSCF_bias: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_ChemP_Band: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Band2NEGF_Hartree: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize_e: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut atomnum_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ratomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Catomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Latomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut WhatSpecies_e: [*mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_CNO_e: [*mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_NO_e: [*mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut FNAN_e: [*mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut natn_e: [*mut *mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ncn_e: [*mut *mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut atv_ijk_e: [*mut *mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Origin_e: [[::core::ffi::c_double; 4]; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Gxyz_e: [*mut *mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut OLP_e: [*mut *mut *mut *mut *mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut H_e: [*mut *mut *mut *mut *mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut DM_e: [*mut *mut *mut *mut *mut *mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut dDen_Grid_e: [*mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut dVHart_Grid_e: [*mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut IntNgrid1_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut tv_e: [[[::core::ffi::c_double; 4]; 4]; 2];
    }
    unsafe extern "C" {
        pub(super) static mut gtv_e: [[[::core::ffi::c_double; 4]; 4]; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ChemP_e: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ElectrodeDensity_Grid: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ElectrodeADensity_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ElectrodedVHart_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VHart_Boundary: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut dDen_IntBoundary: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut VHart_Boundary_G: [*mut dcomplex; 2];
    }
    unsafe extern "C" {
        pub(super) static mut S00_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut S01_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut H00_e: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut H01_e: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut NUM_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut iLB_AN_e: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCC: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut SCL: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut SCR: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCC: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCL: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCR: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut NUM_c: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_omega_n_scf: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_omega_scf: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut tran_omega_weight_scf: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut tran_integ_method_scf: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_surfgreen_iteration_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_surfgreen_eps: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut tran_num_poles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_square_path_ene: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tran_square_path_ene_fix: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tran_square_path_div: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tran_square_path_bias_expandenergy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut tran_square_path_bias_div: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_thermalarc_path_ene: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut tran_thermalarc_path_ene_fix: [::core::ffi::c_int; 5];
    }
    unsafe extern "C" {
        pub(super) static mut tran_thermalarc_path_div: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut tran_thermalarc_path_bias_expandenergy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut tran_thermalarc_path_bias_div: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_line_path_div: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_line_path_string: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_energyrange: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_energydiv: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_iv_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_iv_energyrange: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_iv_energydiv: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_dos_energyrange: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut tran_dos_energydiv: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_dos_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_dos_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_iv: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut tran_bias_apply: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_biasvoltage_e: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut tran_gate_voltage: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_im_energy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_energy_step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_lower_bound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_upper_bound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_num_energy_step: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_GL_Abs: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_GL_Wgt: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHNL_e: [*mut *mut *mut *mut *mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut S00_nc_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut S01_nc_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut H00_nc_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut H01_nc_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut SCC_nc: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut SCL_nc: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut SCR_nc: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCC_nc: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCL_nc: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCR_nc: *mut dcomplex;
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
pub struct fftw_plan_s {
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
#[repr(C)]
pub struct EXX_Struct {
    _private: [u8; 0],
}
