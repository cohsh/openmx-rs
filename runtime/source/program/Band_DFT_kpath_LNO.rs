// Original source: source/Band_DFT_kpath_LNO.c.
// /**********************************************************************
//   Band_DFT_kpath_LNO.c:
//
//      Band_DFT_kpath_LNO.c is a subroutine to calculate eigenenergies
//      at given k-points for writing the band dispersion
//      with localized natural orbitals (LNOs).
//
//      input: information of k points
//      output: None
//              file.Band
//
//   Log of Band_DFT_kpath_LNO.c:
//
//      05/May/2018  Released by by T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    #[link_name = "port_fclose"]
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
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
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn Hamiltonian_Band_NC(
        Host_ID1: ::core::ffi::c_int,
        RH: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        IH: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        H: *mut *mut dcomplex,
        MP: *mut ::core::ffi::c_int,
        k1: ::core::ffi::c_double,
        k2: ::core::ffi::c_double,
        k3: ::core::ffi::c_double,
    );
    fn Overlap_Band(
        Host_ID1: ::core::ffi::c_int,
        OLP: *mut *mut *mut *mut ::core::ffi::c_double,
        S: *mut *mut dcomplex,
        MP: *mut ::core::ffi::c_int,
        k1: ::core::ffi::c_double,
        k2: ::core::ffi::c_double,
        k3: ::core::ffi::c_double,
    );
    fn Matrix_Band_LNO(
        Host_ID1: ::core::ffi::c_int,
        spin: ::core::ffi::c_int,
        OLP: *mut *mut *mut *mut ::core::ffi::c_double,
        S: *mut *mut dcomplex,
        MP: *mut ::core::ffi::c_int,
        k1: ::core::ffi::c_double,
        k2: ::core::ffi::c_double,
        k3: ::core::ffi::c_double,
    );
    fn EigenBand_lapack(
        A: *mut *mut dcomplex,
        W: *mut ::core::ffi::c_double,
        N0: ::core::ffi::c_int,
        MaxN: ::core::ffi::c_int,
        ev_flag: ::core::ffi::c_int,
    );
    fn fnjoint(
        name1: *mut ::core::ffi::c_char,
        name2: *mut ::core::ffi::c_char,
        name3: *mut ::core::ffi::c_char,
    );
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    #[link_name = "port_PrintMemory"]
    fn PrintMemory(
        name: *mut ::core::ffi::c_char,
        size0: ::core::ffi::c_long,
        mode: *mut ::core::ffi::c_char,
    );
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);

    #[link_name = "port_MPI_Barrier"]
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Bcast"]
    fn MPI_Bcast(
        buffer: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        root: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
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
pub type MPI_Datatype = *mut ompi_datatype_t;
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
pub const Threshold_OLP_Eigen: ::core::ffi::c_double = 1.0e-9f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const MPI_INT: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_int).cast();
pub const MPI_DOUBLE: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_double).cast();
#[no_mangle]
pub unsafe extern "C" fn Band_DFT_kpath_LNO(
    mut nkpath: ::core::ffi::c_int,
    mut n_perk: *mut ::core::ffi::c_int,
    mut kpath: *mut *mut *mut ::core::ffi::c_double,
    mut kname: *mut *mut *mut ::core::ffi::c_char,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
) {
    if SpinP_switch == 0 as ::core::ffi::c_int || SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_11343: {
            Band_DFT_kpath_Col(nkpath, n_perk, kpath, kname, SpinP_switch, nh, ImNL, CntOLP);
        }
    } else if SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_11346: {
            printf(
                b"The calculation of band dispersion with LNOs is not supported.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
}
unsafe extern "C" fn Band_DFT_kpath_Col(
    mut nkpath: ::core::ffi::c_int,
    mut n_perk: *mut ::core::ffi::c_int,
    mut kpath: *mut *mut *mut ::core::ffi::c_double,
    mut kname: *mut *mut *mut ::core::ffi::c_char,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut arpo: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut num_kloop0: ::core::ffi::c_int = 0;
    let mut T_knum: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinsize: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut num2: ::core::ffi::c_int = 0;
    let mut RnB: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut S_knum: ::core::ffi::c_int = 0;
    let mut E_knum: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
    let mut s1: ::core::ffi::c_int = 0;
    let mut e1: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut kloop0: ::core::ffi::c_int = 0;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut snum_i: ::core::ffi::c_double = 0.;
    let mut snum_j: ::core::ffi::c_double = 0.;
    let mut snum_k: ::core::ffi::c_double = 0.;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumi: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut Dnum2: ::core::ffi::c_double = 0.;
    let mut AcP: ::core::ffi::c_double = 0.;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut EV_cut0: ::core::ffi::c_double = 0.;
    let mut ko: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut M1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut koS: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Dummy_ImNL: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut H: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut S: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut C: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut TmpM: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut EigenVal: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut ii: ::core::ffi::c_int = 0;
    let mut ij: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut u2: ::core::ffi::c_double = 0.;
    let mut v2: ::core::ffi::c_double = 0.;
    let mut uv: ::core::ffi::c_double = 0.;
    let mut vu: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut sumE: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut Resum: ::core::ffi::c_double = 0.;
    let mut ResumE: ::core::ffi::c_double = 0.;
    let mut Redum: ::core::ffi::c_double = 0.;
    let mut Redum2: ::core::ffi::c_double = 0.;
    let mut Imdum: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut SiloopTime: ::core::ffi::c_double = 0.;
    let mut EiloopTime: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ik_list: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i_perk_list: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i_perk: ::core::ffi::c_int = 0;
    let mut id: ::core::ffi::c_int = 0;
    let mut file_Band: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_Band: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_16543: {
            printf(b"Band_DFT_kpath_LNO start\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut TStime);
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_int;
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_11435: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_16501: {
                n += *CGlobals::LNO_Num.offset(i as isize);
            }
            i += 1;
        }
    }
    ko = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11437: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_16453: {
                let fresh0 = &raw mut *ko.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    koS = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    if firsttime != 0 {
        'port_c_scope_16406: {
            PrintMemory(
                b"Band_DFT_kpath_LNO: ko\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] as usize)
                    .wrapping_mul((n + 1 as ::core::ffi::c_int) as usize)
                    as ::core::ffi::c_long,
                NULL.cast(),
            );
        }
    }
    H = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_11441: {
        j = 0 as ::core::ffi::c_int;
        while j < n + 1 as ::core::ffi::c_int {
            'port_c_scope_16361: {
                let fresh1 = &raw mut *H.offset(j as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    TmpM = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_11443: {
        j = 0 as ::core::ffi::c_int;
        while j < n + 1 as ::core::ffi::c_int {
            'port_c_scope_16314: {
                let fresh2 = &raw mut *TmpM.offset(j as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    S = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_11445: {
        i = 0 as ::core::ffi::c_int;
        while i < n + 1 as ::core::ffi::c_int {
            'port_c_scope_16267: {
                let fresh3 = &raw mut *S.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    M1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    C = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_11448: {
        j = 0 as ::core::ffi::c_int;
        while j < n + 1 as ::core::ffi::c_int {
            'port_c_scope_16206: {
                let fresh4 = &raw mut *C.offset(j as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    if SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_16175: {
            spinsize = 1 as ::core::ffi::c_int;
        }
    } else if SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_16178: {
            spinsize = 2 as ::core::ffi::c_int;
        }
    } else if SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_16181: {
            spinsize = 1 as ::core::ffi::c_int;
        }
    }
    EigenVal = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((nkpath + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_11451: {
        ik = 0 as ::core::ffi::c_int;
        while ik <= nkpath {
            'port_c_scope_16051: {
                let fresh5 = &raw mut *EigenVal.offset(ik as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*n_perk.offset(ik as isize) + 1 as ::core::ffi::c_int) as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_16053: {
                    i_perk = 0 as ::core::ffi::c_int;
                    while i_perk <= *n_perk.offset(ik as isize) {
                        'port_c_scope_16057: {
                            let fresh6 =
                                &raw mut *(*EigenVal.offset(ik as isize)).offset(i_perk as isize);
                            *fresh6 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(spinsize as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_16059: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin < spinsize {
                                    'port_c_scope_16063: {
                                        let fresh7 = &raw mut *(*(*EigenVal.offset(ik as isize))
                                            .offset(i_perk as isize))
                                        .offset(spin as isize);
                                        *fresh7 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (n + 2 as ::core::ffi::c_int) as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    spin += 1;
                                }
                            }
                        }
                        i_perk += 1;
                    }
                }
            }
            ik += 1;
        }
    }
    if CGlobals::SO_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_15982: {
            Dummy_ImNL = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(1 as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            let fresh8 = &raw mut *Dummy_ImNL.offset(0 as ::core::ffi::c_int as isize);
            *fresh8 = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(1 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            let fresh9 = &raw mut *(*Dummy_ImNL.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize);
            *fresh9 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(1 as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            let fresh10 = &raw mut *(*(*Dummy_ImNL.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize);
            *fresh10 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(1 as size_t),
            ) as *mut ::core::ffi::c_double;
        }
    }
    if firsttime != 0 {
        PrintMemory(
            b"Band_DFT_kpath_LNO: D\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                .wrapping_mul(CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] as usize)
                .wrapping_mul(CGlobals::List_YOUSO[27 as ::core::ffi::c_int as usize] as usize)
                .wrapping_mul(CGlobals::List_YOUSO[28 as ::core::ffi::c_int as usize] as usize)
                .wrapping_mul(CGlobals::List_YOUSO[29 as ::core::ffi::c_int as usize] as usize)
                .wrapping_mul((n + 1 as ::core::ffi::c_int) as usize)
                as ::core::ffi::c_long,
            NULL.cast(),
        );
    }
    firsttime = 0 as ::core::ffi::c_int;
    dtime(&raw mut SiloopTime);
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_15795: {
            printf(b"kpath\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_15797: {
                ik = 1 as ::core::ffi::c_int;
                while ik <= nkpath {
                    'port_c_scope_15801: {
                        printf(
                            b"%d (%18.15f %18.15f %18.15f)->(%18.15f %18.15f %18.15f)\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            ik,
                            *(*(*kpath.offset(ik as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(ik as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(ik as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(ik as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(ik as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(ik as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize),
                        );
                        fflush(CGlobals::stdout);
                    }
                    ik += 1;
                }
            }
        }
    }
    T_knum = 0 as ::core::ffi::c_int;
    'port_c_scope_11458: {
        ik = 1 as ::core::ffi::c_int;
        while ik <= nkpath {
            'port_c_scope_15773: {
                T_knum += *n_perk.offset(ik as isize);
            }
            ik += 1;
        }
    }
    ik_list = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((T_knum + 3 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    i_perk_list = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((T_knum + 3 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    arpo = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    T_knum = 0 as ::core::ffi::c_int;
    'port_c_scope_11463: {
        ik = 1 as ::core::ffi::c_int;
        while ik <= nkpath {
            'port_c_scope_15680: {
                'port_c_scope_15681: {
                    i_perk = 1 as ::core::ffi::c_int;
                    while i_perk <= *n_perk.offset(ik as isize) {
                        'port_c_scope_15685: {
                            *ik_list.offset(T_knum as isize) = ik;
                            *i_perk_list.offset(T_knum as isize) = i_perk;
                            T_knum += 1;
                        }
                        i_perk += 1;
                    }
                }
            }
            ik += 1;
        }
    }
    if T_knum <= myid {
        'port_c_scope_15560: {
            S_knum = -(10 as ::core::ffi::c_int);
            E_knum = -(100 as ::core::ffi::c_int);
            num_kloop0 = 1 as ::core::ffi::c_int;
        }
    } else if T_knum < numprocs {
        'port_c_scope_15563: {
            S_knum = myid;
            E_knum = myid;
            num_kloop0 = 1 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_15564: {
            tmp = T_knum as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            num_kloop0 = tmp as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
            S_knum = (myid as ::core::ffi::c_double * (tmp + 0.0001f64)) as ::core::ffi::c_int;
            E_knum = ((myid + 1 as ::core::ffi::c_int) as ::core::ffi::c_double * (tmp + 0.0001f64))
                as ::core::ffi::c_int
                - 1 as ::core::ffi::c_int;
            if myid == numprocs - 1 as ::core::ffi::c_int {
                E_knum = T_knum - 1 as ::core::ffi::c_int;
            }
            if E_knum < 0 as ::core::ffi::c_int {
                E_knum = 0 as ::core::ffi::c_int;
            }
        }
    }
    'port_c_scope_11465: {
        kloop0 = 0 as ::core::ffi::c_int;
        while kloop0 < num_kloop0 {
            'port_c_scope_12668: {
                kloop = kloop0 + S_knum;
                *arpo.offset(myid as isize) = -(1 as ::core::ffi::c_int);
                if S_knum <= kloop && kloop <= E_knum {
                    *arpo.offset(myid as isize) = kloop;
                }
                'port_c_scope_12672: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < numprocs {
                        'port_c_scope_15479: {
                            MPI_Bcast(
                                arpo.offset(ID as isize) as *mut ::core::ffi::c_int
                                    as *mut ::core::ffi::c_void,
                                1 as ::core::ffi::c_int,
                                MPI_INT,
                                ID,
                                CGlobals::mpi_comm_level1,
                            );
                        }
                        ID += 1;
                    }
                }
                'port_c_scope_12673: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= SpinP_switch {
                        'port_c_scope_12677: {
                            'port_c_scope_12678: {
                                ID = 0 as ::core::ffi::c_int;
                                while ID < numprocs {
                                    'port_c_scope_15113: {
                                        kloop = *arpo.offset(ID as isize);
                                        if 0 as ::core::ffi::c_int <= kloop {
                                            'port_c_scope_15117: {
                                                ik = *ik_list.offset(kloop as isize);
                                                i_perk = *i_perk_list.offset(kloop as isize);
                                                id = 1 as ::core::ffi::c_int;
                                                k1 = *(*(*kpath.offset(ik as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(id as isize)
                                                    + (*(*(*kpath.offset(ik as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                    .offset(id as isize)
                                                        - *(*(*kpath.offset(ik as isize)).offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(id as isize))
                                                        * (i_perk - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double
                                                        / (*n_perk.offset(ik as isize)
                                                            - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double;
                                                id = 2 as ::core::ffi::c_int;
                                                k2 = *(*(*kpath.offset(ik as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(id as isize)
                                                    + (*(*(*kpath.offset(ik as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                    .offset(id as isize)
                                                        - *(*(*kpath.offset(ik as isize)).offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(id as isize))
                                                        * (i_perk - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double
                                                        / (*n_perk.offset(ik as isize)
                                                            - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double;
                                                id = 3 as ::core::ffi::c_int;
                                                k3 = *(*(*kpath.offset(ik as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(id as isize)
                                                    + (*(*(*kpath.offset(ik as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                    .offset(id as isize)
                                                        - *(*(*kpath.offset(ik as isize)).offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(id as isize))
                                                        * (i_perk - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double
                                                        / (*n_perk.offset(ik as isize)
                                                            - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double;
                                                Matrix_Band_LNO(
                                                    ID, spin, CntOLP, TmpM, MP, k1, k2, k3,
                                                );
                                                n = (*(*TmpM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .r
                                                    as ::core::ffi::c_int;
                                                if myid == ID {
                                                    'port_c_scope_15130: {
                                                        'port_c_scope_15131: {
                                                            i1 = 1 as ::core::ffi::c_int;
                                                            while i1 <= n {
                                                                'port_c_scope_15135: {
                                                                    'port_c_scope_15136: {
                                                                        j1 =
                                                                            1 as ::core::ffi::c_int;
                                                                        while j1 <= n {
                                                                            'port_c_scope_15140: {
                                                                                (*(*S.offset(i1 as isize)).offset(j1 as isize)).r = (*(*TmpM
                                                                                    .offset(i1 as isize))
                                                                                    .offset(j1 as isize))
                                                                                    .r;
                                                                                (*(*S.offset(i1 as isize)).offset(j1 as isize)).i = (*(*TmpM
                                                                                    .offset(i1 as isize))
                                                                                    .offset(j1 as isize))
                                                                                    .i;
                                                                            }
                                                                            j1 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                i1 += 1;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    ID += 1;
                                }
                            }
                            kloop = *arpo.offset(myid as isize);
                            if 0 as ::core::ffi::c_int <= kloop {
                                'port_c_scope_14889: {
                                    EigenBand_lapack(S, koS, n, n, 1 as ::core::ffi::c_int);
                                    if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                                        'port_c_scope_15040: {
                                            printf(
                                                b" myid=%2d kloop %2d  k1 k2 k3 %10.6f %10.6f %10.6f\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                myid,
                                                kloop,
                                                k1,
                                                k2,
                                                k3,
                                            );
                                            'port_c_scope_15042: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= n {
                                                    'port_c_scope_15046: {
                                                        printf(
                                                            b"  Eigenvalues of OLP  %2d  %15.12f\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            i1,
                                                            *koS.offset(i1 as isize),
                                                        );
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                        }
                                    }
                                    'port_c_scope_14892: {
                                        l = 1 as ::core::ffi::c_int;
                                        while l <= n {
                                            'port_c_scope_15013: {
                                                if *koS.offset(l as isize) < 0.0f64 {
                                                    *koS.offset(l as isize) = 1.0e-14f64;
                                                }
                                            }
                                            l += 1;
                                        }
                                    }
                                    'port_c_scope_14893: {
                                        l = 1 as ::core::ffi::c_int;
                                        while l <= n {
                                            *M1.offset(l as isize) =
                                                1.0f64 / sqrt(*koS.offset(l as isize));
                                            l += 1;
                                        }
                                    }
                                    crate::port_openmp::parallel(&|| {
                                        let mut i1: ::core::ffi::c_int = 0;
                                        let mut j1: ::core::ffi::c_int = 0;
                                        crate::port_openmp::port_for_static(
                                            1,
                                            n as ::core::ffi::c_long + 1,
                                            1,
                                            |port_first, port_last| 'port_c_scope_14894: {
                                                i1 = port_first as ::core::ffi::c_int;
                                                while (i1 as ::core::ffi::c_long) < port_last {
                                                    'port_c_scope_14898: {
                                                        'port_c_scope_14899: {
                                                            j1 = 1 as ::core::ffi::c_int;
                                                            while j1 <= n {
                                                                'port_c_scope_14903: {
                                                                    (*(*S.offset(i1 as isize))
                                                                        .offset(j1 as isize))
                                                                    .r = (*(*S
                                                                        .offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .r * *M1
                                                                        .offset(j1 as isize);
                                                                    (*(*S.offset(i1 as isize))
                                                                        .offset(j1 as isize))
                                                                    .i = (*(*S
                                                                        .offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .i * *M1
                                                                        .offset(j1 as isize);
                                                                }
                                                                j1 += 1;
                                                            }
                                                        }
                                                    }
                                                    i1 += 1;
                                                }
                                            },
                                        );
                                    });
                                }
                            }
                            'port_c_scope_12681: {
                                ID = 0 as ::core::ffi::c_int;
                                while ID < numprocs {
                                    'port_c_scope_14541: {
                                        kloop = *arpo.offset(ID as isize);
                                        if 0 as ::core::ffi::c_int <= kloop {
                                            'port_c_scope_14545: {
                                                ik = *ik_list.offset(kloop as isize);
                                                i_perk = *i_perk_list.offset(kloop as isize);
                                                id = 1 as ::core::ffi::c_int;
                                                k1 = *(*(*kpath.offset(ik as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(id as isize)
                                                    + (*(*(*kpath.offset(ik as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                    .offset(id as isize)
                                                        - *(*(*kpath.offset(ik as isize)).offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(id as isize))
                                                        * (i_perk - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double
                                                        / (*n_perk.offset(ik as isize)
                                                            - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double;
                                                id = 2 as ::core::ffi::c_int;
                                                k2 = *(*(*kpath.offset(ik as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(id as isize)
                                                    + (*(*(*kpath.offset(ik as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                    .offset(id as isize)
                                                        - *(*(*kpath.offset(ik as isize)).offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(id as isize))
                                                        * (i_perk - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double
                                                        / (*n_perk.offset(ik as isize)
                                                            - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double;
                                                id = 3 as ::core::ffi::c_int;
                                                k3 = *(*(*kpath.offset(ik as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(id as isize)
                                                    + (*(*(*kpath.offset(ik as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                    .offset(id as isize)
                                                        - *(*(*kpath.offset(ik as isize)).offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(id as isize))
                                                        * (i_perk - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double
                                                        / (*n_perk.offset(ik as isize)
                                                            - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double;
                                                Matrix_Band_LNO(
                                                    ID,
                                                    spin,
                                                    *nh.offset(spin as isize),
                                                    TmpM,
                                                    MP,
                                                    k1,
                                                    k2,
                                                    k3,
                                                );
                                                if myid == ID {
                                                    'port_c_scope_14557: {
                                                        'port_c_scope_14558: {
                                                            i1 = 1 as ::core::ffi::c_int;
                                                            while i1 <= n {
                                                                'port_c_scope_14562: {
                                                                    'port_c_scope_14563: {
                                                                        j1 =
                                                                            1 as ::core::ffi::c_int;
                                                                        while j1 <= n {
                                                                            'port_c_scope_14567: {
                                                                                (*(*H.offset(i1 as isize)).offset(j1 as isize)).r = (*(*TmpM
                                                                                    .offset(i1 as isize))
                                                                                    .offset(j1 as isize))
                                                                                    .r;
                                                                                (*(*H.offset(i1 as isize)).offset(j1 as isize)).i = (*(*TmpM
                                                                                    .offset(i1 as isize))
                                                                                    .offset(j1 as isize))
                                                                                    .i;
                                                                            }
                                                                            j1 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                i1 += 1;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    ID += 1;
                                }
                            }
                            kloop = *arpo.offset(myid as isize);
                            if 0 as ::core::ffi::c_int <= kloop {
                                'port_c_scope_12685: {
                                    ik = *ik_list.offset(kloop as isize);
                                    i_perk = *i_perk_list.offset(kloop as isize);
                                    crate::port_openmp::parallel(&|| {
                                        let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
                                        let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
                                        let mut i1: ::core::ffi::c_int = 0;
                                        let mut j1: ::core::ffi::c_int = 0;
                                        crate::port_openmp::port_for_static(
                                            1,
                                            n as ::core::ffi::c_long + 1,
                                            1,
                                            |port_first, port_last| 'port_c_scope_12688: {
                                                i1 = port_first as ::core::ffi::c_int;
                                                while (i1 as ::core::ffi::c_long) < port_last {
                                                    'port_c_scope_14432: {
                                                        'port_c_scope_14433: {
                                                            j1 = i1 + 1 as ::core::ffi::c_int;
                                                            while j1 <= n {
                                                                'port_c_scope_14437: {
                                                                    Ctmp1 = *(*S
                                                                        .offset(i1 as isize))
                                                                    .offset(j1 as isize);
                                                                    Ctmp2 = *(*S
                                                                        .offset(j1 as isize))
                                                                    .offset(i1 as isize);
                                                                    *(*S.offset(i1 as isize))
                                                                        .offset(j1 as isize) =
                                                                        Ctmp2;
                                                                    *(*S.offset(j1 as isize))
                                                                        .offset(i1 as isize) =
                                                                        Ctmp1;
                                                                }
                                                                j1 += 1;
                                                            }
                                                        }
                                                    }
                                                    i1 += 1;
                                                }
                                            },
                                        );
                                    });
                                    crate::port_openmp::parallel(&|| {
                                        let mut i1: ::core::ffi::c_int = 0;
                                        let mut j1: ::core::ffi::c_int = 0;
                                        let mut l: ::core::ffi::c_int = 0;
                                        crate::port_openmp::port_for_static(
                                            1,
                                            n as ::core::ffi::c_long + 1,
                                            1,
                                            |port_first, port_last| 'port_c_scope_12689: {
                                                i1 = port_first as ::core::ffi::c_int;
                                                while (i1 as ::core::ffi::c_long) < port_last {
                                                    'port_c_scope_13650: {
                                                        'port_c_scope_13651: {
                                                            j1 = 1 as ::core::ffi::c_int;
                                                            while j1 <= n - 3 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_13811: {
                                                                    let mut sum0: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    let mut sum1: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    let mut sum2: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    let mut sum3: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    let mut sumi0: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    let mut sumi1: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    let mut sumi2: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    let mut sumi3: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    'port_c_scope_13820: {
                                                                        l = 1 as ::core::ffi::c_int;
                                                                        while l <= n {
                                                                            'port_c_scope_13968: {
                                                                                sum0
                                                                            += (*(*H.offset(i1 as isize)).offset(l as isize)).r
                                                                                * (*(*S.offset((j1 + 0 as ::core::ffi::c_int) as isize))
                                                                                    .offset(l as isize))
                                                                                    .r
                                                                                - (*(*H.offset(i1 as isize)).offset(l as isize)).i
                                                                                    * (*(*S.offset((j1 + 0 as ::core::ffi::c_int) as isize))
                                                                                        .offset(l as isize))
                                                                                        .i;
                                                                                sum1
                                                                            += (*(*H.offset(i1 as isize)).offset(l as isize)).r
                                                                                * (*(*S.offset((j1 + 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(l as isize))
                                                                                    .r
                                                                                - (*(*H.offset(i1 as isize)).offset(l as isize)).i
                                                                                    * (*(*S.offset((j1 + 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset(l as isize))
                                                                                        .i;
                                                                                sum2
                                                                            += (*(*H.offset(i1 as isize)).offset(l as isize)).r
                                                                                * (*(*S.offset((j1 + 2 as ::core::ffi::c_int) as isize))
                                                                                    .offset(l as isize))
                                                                                    .r
                                                                                - (*(*H.offset(i1 as isize)).offset(l as isize)).i
                                                                                    * (*(*S.offset((j1 + 2 as ::core::ffi::c_int) as isize))
                                                                                        .offset(l as isize))
                                                                                        .i;
                                                                                sum3
                                                                            += (*(*H.offset(i1 as isize)).offset(l as isize)).r
                                                                                * (*(*S.offset((j1 + 3 as ::core::ffi::c_int) as isize))
                                                                                    .offset(l as isize))
                                                                                    .r
                                                                                - (*(*H.offset(i1 as isize)).offset(l as isize)).i
                                                                                    * (*(*S.offset((j1 + 3 as ::core::ffi::c_int) as isize))
                                                                                        .offset(l as isize))
                                                                                        .i;
                                                                                sumi0
                                                                            += (*(*H.offset(i1 as isize)).offset(l as isize)).r
                                                                                * (*(*S.offset((j1 + 0 as ::core::ffi::c_int) as isize))
                                                                                    .offset(l as isize))
                                                                                    .i
                                                                                + (*(*H.offset(i1 as isize)).offset(l as isize)).i
                                                                                    * (*(*S.offset((j1 + 0 as ::core::ffi::c_int) as isize))
                                                                                        .offset(l as isize))
                                                                                        .r;
                                                                                sumi1
                                                                            += (*(*H.offset(i1 as isize)).offset(l as isize)).r
                                                                                * (*(*S.offset((j1 + 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(l as isize))
                                                                                    .i
                                                                                + (*(*H.offset(i1 as isize)).offset(l as isize)).i
                                                                                    * (*(*S.offset((j1 + 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset(l as isize))
                                                                                        .r;
                                                                                sumi2
                                                                            += (*(*H.offset(i1 as isize)).offset(l as isize)).r
                                                                                * (*(*S.offset((j1 + 2 as ::core::ffi::c_int) as isize))
                                                                                    .offset(l as isize))
                                                                                    .i
                                                                                + (*(*H.offset(i1 as isize)).offset(l as isize)).i
                                                                                    * (*(*S.offset((j1 + 2 as ::core::ffi::c_int) as isize))
                                                                                        .offset(l as isize))
                                                                                        .r;
                                                                                sumi3
                                                                            += (*(*H.offset(i1 as isize)).offset(l as isize)).r
                                                                                * (*(*S.offset((j1 + 3 as ::core::ffi::c_int) as isize))
                                                                                    .offset(l as isize))
                                                                                    .i
                                                                                + (*(*H.offset(i1 as isize)).offset(l as isize)).i
                                                                                    * (*(*S.offset((j1 + 3 as ::core::ffi::c_int) as isize))
                                                                                        .offset(l as isize))
                                                                                        .r;
                                                                            }
                                                                            l += 1;
                                                                        }
                                                                    }
                                                                    (*(*C.offset(
                                                                        (j1 + 0
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .r = sum0;
                                                                    (*(*C.offset(
                                                                        (j1 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .r = sum1;
                                                                    (*(*C.offset(
                                                                        (j1 + 2
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .r = sum2;
                                                                    (*(*C.offset(
                                                                        (j1 + 3
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .r = sum3;
                                                                    (*(*C.offset(
                                                                        (j1 + 0
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .i = sumi0;
                                                                    (*(*C.offset(
                                                                        (j1 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .i = sumi1;
                                                                    (*(*C.offset(
                                                                        (j1 + 2
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .i = sumi2;
                                                                    (*(*C.offset(
                                                                        (j1 + 3
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .i = sumi3;
                                                                }
                                                                j1 += 4 as ::core::ffi::c_int;
                                                            }
                                                        }
                                                        'port_c_scope_13652: {
                                                            while j1 <= n {
                                                                'port_c_scope_13655: {
                                                                    let mut sum0: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    let mut sumi0: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    'port_c_scope_13658: {
                                                                        l = 1 as ::core::ffi::c_int;
                                                                        while l <= n {
                                                                            'port_c_scope_13694: {
                                                                                sum0 += (*(*H
                                                                                    .offset(
                                                                                        i1 as isize,
                                                                                    ))
                                                                                .offset(l as isize))
                                                                                .r
                                                                                    * (*(*S
                                                                                        .offset(
                                                                                        j1 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        l as isize,
                                                                                    ))
                                                                                    .r
                                                                                    - (*(*H
                                                                                        .offset(
                                                                                        i1 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        l as isize,
                                                                                    ))
                                                                                    .i * (*(*S
                                                                                        .offset(
                                                                                        j1 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        l as isize,
                                                                                    ))
                                                                                    .i;
                                                                                sumi0 += (*(*H
                                                                                    .offset(
                                                                                        i1 as isize,
                                                                                    ))
                                                                                .offset(l as isize))
                                                                                .r
                                                                                    * (*(*S
                                                                                        .offset(
                                                                                        j1 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        l as isize,
                                                                                    ))
                                                                                    .i
                                                                                    + (*(*H
                                                                                        .offset(
                                                                                        i1 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        l as isize,
                                                                                    ))
                                                                                    .i * (*(*S
                                                                                        .offset(
                                                                                        j1 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        l as isize,
                                                                                    ))
                                                                                    .r;
                                                                            }
                                                                            l += 1;
                                                                        }
                                                                    }
                                                                    (*(*C.offset(j1 as isize))
                                                                        .offset(i1 as isize))
                                                                    .r = sum0;
                                                                    (*(*C.offset(j1 as isize))
                                                                        .offset(i1 as isize))
                                                                    .i = sumi0;
                                                                }
                                                                j1 += 1;
                                                            }
                                                        }
                                                    }
                                                    i1 += 1;
                                                }
                                            },
                                        );
                                    });
                                    crate::port_openmp::parallel(&|| {
                                        let mut i1: ::core::ffi::c_int = 0;
                                        let mut j1: ::core::ffi::c_int = 0;
                                        let mut l: ::core::ffi::c_int = 0;
                                        crate::port_openmp::port_for_static(
                                            1,
                                            n as ::core::ffi::c_long + 1,
                                            1,
                                            |port_first, port_last| 'port_c_scope_12690: {
                                                i1 = port_first as ::core::ffi::c_int;
                                                while (i1 as ::core::ffi::c_long) < port_last {
                                                    'port_c_scope_12868: {
                                                        'port_c_scope_12869: {
                                                            j1 = 1 as ::core::ffi::c_int;
                                                            while j1 <= n - 3 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_13029: {
                                                                    let mut sum0: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    let mut sum1: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    let mut sum2: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    let mut sum3: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    let mut sumi0: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    let mut sumi1: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    let mut sumi2: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    let mut sumi3: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    'port_c_scope_13038: {
                                                                        l = 1 as ::core::ffi::c_int;
                                                                        while l <= n {
                                                                            'port_c_scope_13186: {
                                                                                sum0
                                                                            += (*(*S.offset(i1 as isize)).offset(l as isize)).r
                                                                                * (*(*C.offset((j1 + 0 as ::core::ffi::c_int) as isize))
                                                                                    .offset(l as isize))
                                                                                    .r
                                                                                + (*(*S.offset(i1 as isize)).offset(l as isize)).i
                                                                                    * (*(*C.offset((j1 + 0 as ::core::ffi::c_int) as isize))
                                                                                        .offset(l as isize))
                                                                                        .i;
                                                                                sum1
                                                                            += (*(*S.offset(i1 as isize)).offset(l as isize)).r
                                                                                * (*(*C.offset((j1 + 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(l as isize))
                                                                                    .r
                                                                                + (*(*S.offset(i1 as isize)).offset(l as isize)).i
                                                                                    * (*(*C.offset((j1 + 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset(l as isize))
                                                                                        .i;
                                                                                sum2
                                                                            += (*(*S.offset(i1 as isize)).offset(l as isize)).r
                                                                                * (*(*C.offset((j1 + 2 as ::core::ffi::c_int) as isize))
                                                                                    .offset(l as isize))
                                                                                    .r
                                                                                + (*(*S.offset(i1 as isize)).offset(l as isize)).i
                                                                                    * (*(*C.offset((j1 + 2 as ::core::ffi::c_int) as isize))
                                                                                        .offset(l as isize))
                                                                                        .i;
                                                                                sum3
                                                                            += (*(*S.offset(i1 as isize)).offset(l as isize)).r
                                                                                * (*(*C.offset((j1 + 3 as ::core::ffi::c_int) as isize))
                                                                                    .offset(l as isize))
                                                                                    .r
                                                                                + (*(*S.offset(i1 as isize)).offset(l as isize)).i
                                                                                    * (*(*C.offset((j1 + 3 as ::core::ffi::c_int) as isize))
                                                                                        .offset(l as isize))
                                                                                        .i;
                                                                                sumi0
                                                                            += (*(*S.offset(i1 as isize)).offset(l as isize)).r
                                                                                * (*(*C.offset((j1 + 0 as ::core::ffi::c_int) as isize))
                                                                                    .offset(l as isize))
                                                                                    .i
                                                                                - (*(*S.offset(i1 as isize)).offset(l as isize)).i
                                                                                    * (*(*C.offset((j1 + 0 as ::core::ffi::c_int) as isize))
                                                                                        .offset(l as isize))
                                                                                        .r;
                                                                                sumi1
                                                                            += (*(*S.offset(i1 as isize)).offset(l as isize)).r
                                                                                * (*(*C.offset((j1 + 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(l as isize))
                                                                                    .i
                                                                                - (*(*S.offset(i1 as isize)).offset(l as isize)).i
                                                                                    * (*(*C.offset((j1 + 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset(l as isize))
                                                                                        .r;
                                                                                sumi2
                                                                            += (*(*S.offset(i1 as isize)).offset(l as isize)).r
                                                                                * (*(*C.offset((j1 + 2 as ::core::ffi::c_int) as isize))
                                                                                    .offset(l as isize))
                                                                                    .i
                                                                                - (*(*S.offset(i1 as isize)).offset(l as isize)).i
                                                                                    * (*(*C.offset((j1 + 2 as ::core::ffi::c_int) as isize))
                                                                                        .offset(l as isize))
                                                                                        .r;
                                                                                sumi3
                                                                            += (*(*S.offset(i1 as isize)).offset(l as isize)).r
                                                                                * (*(*C.offset((j1 + 3 as ::core::ffi::c_int) as isize))
                                                                                    .offset(l as isize))
                                                                                    .i
                                                                                - (*(*S.offset(i1 as isize)).offset(l as isize)).i
                                                                                    * (*(*C.offset((j1 + 3 as ::core::ffi::c_int) as isize))
                                                                                        .offset(l as isize))
                                                                                        .r;
                                                                            }
                                                                            l += 1;
                                                                        }
                                                                    }
                                                                    (*(*H.offset(i1 as isize))
                                                                        .offset(
                                                                        (j1 + 0
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .r = sum0;
                                                                    (*(*H.offset(i1 as isize))
                                                                        .offset(
                                                                        (j1 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .r = sum1;
                                                                    (*(*H.offset(i1 as isize))
                                                                        .offset(
                                                                        (j1 + 2
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .r = sum2;
                                                                    (*(*H.offset(i1 as isize))
                                                                        .offset(
                                                                        (j1 + 3
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .r = sum3;
                                                                    (*(*H.offset(i1 as isize))
                                                                        .offset(
                                                                        (j1 + 0
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .i = sumi0;
                                                                    (*(*H.offset(i1 as isize))
                                                                        .offset(
                                                                        (j1 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .i = sumi1;
                                                                    (*(*H.offset(i1 as isize))
                                                                        .offset(
                                                                        (j1 + 2
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .i = sumi2;
                                                                    (*(*H.offset(i1 as isize))
                                                                        .offset(
                                                                        (j1 + 3
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .i = sumi3;
                                                                }
                                                                j1 += 4 as ::core::ffi::c_int;
                                                            }
                                                        }
                                                        'port_c_scope_12870: {
                                                            while j1 <= n {
                                                                'port_c_scope_12873: {
                                                                    let mut sum0: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    let mut sumi0: ::core::ffi::c_double =
                                                                0.0f64;
                                                                    'port_c_scope_12876: {
                                                                        l = 1 as ::core::ffi::c_int;
                                                                        while l <= n {
                                                                            'port_c_scope_12912: {
                                                                                sum0 += (*(*S
                                                                                    .offset(
                                                                                        i1 as isize,
                                                                                    ))
                                                                                .offset(l as isize))
                                                                                .r
                                                                                    * (*(*C
                                                                                        .offset(
                                                                                        j1 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        l as isize,
                                                                                    ))
                                                                                    .r
                                                                                    + (*(*S
                                                                                        .offset(
                                                                                        i1 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        l as isize,
                                                                                    ))
                                                                                    .i * (*(*C
                                                                                        .offset(
                                                                                        j1 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        l as isize,
                                                                                    ))
                                                                                    .i;
                                                                                sumi0 += (*(*S
                                                                                    .offset(
                                                                                        i1 as isize,
                                                                                    ))
                                                                                .offset(l as isize))
                                                                                .r
                                                                                    * (*(*C
                                                                                        .offset(
                                                                                        j1 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        l as isize,
                                                                                    ))
                                                                                    .i
                                                                                    - (*(*S
                                                                                        .offset(
                                                                                        i1 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        l as isize,
                                                                                    ))
                                                                                    .i * (*(*C
                                                                                        .offset(
                                                                                        j1 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        l as isize,
                                                                                    ))
                                                                                    .r;
                                                                            }
                                                                            l += 1;
                                                                        }
                                                                    }
                                                                    (*(*H.offset(i1 as isize))
                                                                        .offset(j1 as isize))
                                                                    .r = sum0;
                                                                    (*(*H.offset(i1 as isize))
                                                                        .offset(j1 as isize))
                                                                    .i = sumi0;
                                                                }
                                                                j1 += 1;
                                                            }
                                                        }
                                                    }
                                                    i1 += 1;
                                                }
                                            },
                                        );
                                    });
                                    crate::port_openmp::parallel(&|| {
                                        let mut i1: ::core::ffi::c_int = 0;
                                        let mut j1: ::core::ffi::c_int = 0;
                                        crate::port_openmp::port_for_static(
                                            1,
                                            n as ::core::ffi::c_long + 1,
                                            1,
                                            |port_first, port_last| 'port_c_scope_12691: {
                                                i1 = port_first as ::core::ffi::c_int;
                                                while (i1 as ::core::ffi::c_long) < port_last {
                                                    'port_c_scope_12821: {
                                                        'port_c_scope_12822: {
                                                            j1 = 1 as ::core::ffi::c_int;
                                                            while j1 <= n {
                                                                'port_c_scope_12826: {
                                                                    *(*C.offset(i1 as isize))
                                                                        .offset(j1 as isize) =
                                                                        *(*H.offset(i1 as isize))
                                                                            .offset(j1 as isize);
                                                                }
                                                                j1 += 1;
                                                            }
                                                        }
                                                    }
                                                    i1 += 1;
                                                }
                                            },
                                        );
                                    });
                                    EigenBand_lapack(
                                        C,
                                        *ko.offset(spin as isize),
                                        n,
                                        n,
                                        0 as ::core::ffi::c_int,
                                    );
                                    if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                                        'port_c_scope_12739: {
                                            printf(
                                                b" myid=%2d kloop %2d  k1 k2 k3 %10.6f %10.6f %10.6f\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                myid,
                                                kloop,
                                                k1,
                                                k2,
                                                k3,
                                            );
                                            'port_c_scope_12741: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= n {
                                                    'port_c_scope_12745: {
                                                        printf(
                                                            b"  Eigenvalues of Hks  %2d  %15.12f\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            i1,
                                                            *(*ko.offset(spin as isize)).offset(i1 as isize),
                                                        );
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                        }
                                    }
                                    'port_c_scope_12694: {
                                        l = 1 as ::core::ffi::c_int;
                                        while l <= n {
                                            'port_c_scope_12698: {
                                                *(*(*(*EigenVal.offset(ik as isize))
                                                    .offset(i_perk as isize))
                                                .offset(spin as isize))
                                                .offset((l - 1 as ::core::ffi::c_int) as isize) =
                                                    *(*ko.offset(spin as isize)).offset(l as isize);
                                            }
                                            l += 1;
                                        }
                                    }
                                }
                            }
                        }
                        spin += 1;
                    }
                }
            }
            kloop0 += 1;
        }
    }
    tmp = T_knum as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
    'port_c_scope_11467: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_12444: {
                'port_c_scope_12445: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < T_knum {
                        'port_c_scope_12449: {
                            ik = *ik_list.offset(kloop as isize);
                            i_perk = *i_perk_list.offset(kloop as isize);
                            'port_c_scope_12452: {
                                ID = 0 as ::core::ffi::c_int;
                                while ID < numprocs {
                                    'port_c_scope_12498: {
                                        if T_knum <= ID {
                                            'port_c_scope_12522: {
                                                s1 = -(10 as ::core::ffi::c_int);
                                                e1 = -(100 as ::core::ffi::c_int);
                                            }
                                        } else if T_knum < numprocs {
                                            'port_c_scope_12525: {
                                                s1 = ID;
                                                e1 = ID;
                                            }
                                        } else {
                                            'port_c_scope_12526: {
                                                s1 = (ID as ::core::ffi::c_double
                                                    * (tmp + 0.0001f64))
                                                    as ::core::ffi::c_int;
                                                e1 = ((ID + 1 as ::core::ffi::c_int)
                                                    as ::core::ffi::c_double
                                                    * (tmp + 0.0001f64))
                                                    as ::core::ffi::c_int
                                                    - 1 as ::core::ffi::c_int;
                                                if ID == numprocs - 1 as ::core::ffi::c_int {
                                                    e1 = T_knum - 1 as ::core::ffi::c_int;
                                                }
                                                if e1 < 0 as ::core::ffi::c_int {
                                                    e1 = 0 as ::core::ffi::c_int;
                                                }
                                            }
                                        }
                                        if s1 <= kloop && kloop <= e1 {
                                            ID1 = ID;
                                        }
                                    }
                                    ID += 1;
                                }
                            }
                            MPI_Bcast(
                                (*(*(*EigenVal.offset(ik as isize)).offset(i_perk as isize))
                                    .offset(spin as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                n + 1 as ::core::ffi::c_int,
                                MPI_DOUBLE,
                                ID1,
                                CGlobals::mpi_comm_level1,
                            );
                        }
                        kloop += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_11858: {
            strcpy(
                &raw mut file_Band as *mut ::core::ffi::c_char,
                b".LNO.Band\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_Band as *mut ::core::ffi::c_char,
            );
            fp_Band = fopen(
                &raw mut file_Band as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_Band == NULL.cast() {
                'port_c_scope_12381: {
                    printf(
                        b"<Band_DFT_kpath> can not open a file (%s)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut file_Band as *mut ::core::ffi::c_char,
                    );
                    return;
                }
            }
            fprintf(
                fp_Band,
                b" %d  %d  %18.15f\n\0" as *const u8 as *const ::core::ffi::c_char,
                n,
                SpinP_switch,
                CGlobals::ChemP,
            );
            'port_c_scope_11863: {
                i = 1 as ::core::ffi::c_int;
                while i <= 3 as ::core::ffi::c_int {
                    'port_c_scope_12328: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= 3 as ::core::ffi::c_int {
                            'port_c_scope_12332: {
                                fprintf(
                                    fp_Band,
                                    b"%18.15f \0" as *const u8 as *const ::core::ffi::c_char,
                                    CGlobals::rtv[i as usize][j as usize],
                                );
                            }
                            j += 1;
                        }
                    }
                    i += 1;
                }
            }
            fprintf(fp_Band, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            fprintf(
                fp_Band,
                b"%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                nkpath,
            );
            'port_c_scope_11866: {
                i = 1 as ::core::ffi::c_int;
                while i <= nkpath {
                    'port_c_scope_12194: {
                        fprintf(
                            fp_Band,
                            b"%d %18.15f %18.15f %18.15f  %18.15f %18.15f %18.15f  %s %s\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            *n_perk.offset(i as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize),
                            *(*kname.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize),
                            *(*kname.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
            'port_c_scope_11867: {
                ik = 1 as ::core::ffi::c_int;
                while ik <= nkpath {
                    'port_c_scope_11879: {
                        'port_c_scope_11880: {
                            i_perk = 1 as ::core::ffi::c_int;
                            while i_perk <= *n_perk.offset(ik as isize) {
                                'port_c_scope_11884: {
                                    id = 1 as ::core::ffi::c_int;
                                    k1 = *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*kpath.offset(ik as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*kpath.offset(ik as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * (i_perk - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                            / (*n_perk.offset(ik as isize)
                                                - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                    id = 2 as ::core::ffi::c_int;
                                    k2 = *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*kpath.offset(ik as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*kpath.offset(ik as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * (i_perk - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                            / (*n_perk.offset(ik as isize)
                                                - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                    id = 3 as ::core::ffi::c_int;
                                    k3 = *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*kpath.offset(ik as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*kpath.offset(ik as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * (i_perk - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                            / (*n_perk.offset(ik as isize)
                                                - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                    'port_c_scope_11891: {
                                        spin = 0 as ::core::ffi::c_int;
                                        while spin <= SpinP_switch {
                                            'port_c_scope_11895: {
                                                fprintf(
                                                    fp_Band,
                                                    b"%d %18.15f %18.15f %18.15f\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    n,
                                                    k1,
                                                    k2,
                                                    k3,
                                                );
                                                'port_c_scope_11897: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l < n {
                                                        'port_c_scope_11911: {
                                                            fprintf(
                                                                fp_Band,
                                                                b"%18.15f \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                *(*(*(*EigenVal
                                                                    .offset(ik as isize))
                                                                .offset(i_perk as isize))
                                                                .offset(spin as isize))
                                                                .offset(l as isize),
                                                            );
                                                        }
                                                        l += 1;
                                                    }
                                                }
                                                fprintf(
                                                    fp_Band,
                                                    b"\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                            }
                                            spin += 1;
                                        }
                                    }
                                }
                                i_perk += 1;
                            }
                        }
                    }
                    ik += 1;
                }
            }
            fclose(fp_Band);
        }
    }
    free(MP as *mut ::core::ffi::c_void);
    'port_c_scope_11470: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_11827: {
                free(*ko.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ko as *mut ::core::ffi::c_void);
    free(koS as *mut ::core::ffi::c_void);
    'port_c_scope_11473: {
        j = 0 as ::core::ffi::c_int;
        while j < n + 1 as ::core::ffi::c_int {
            'port_c_scope_11788: {
                free(*H.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(H as *mut ::core::ffi::c_void);
    'port_c_scope_11475: {
        j = 0 as ::core::ffi::c_int;
        while j < n + 1 as ::core::ffi::c_int {
            'port_c_scope_11756: {
                free(*TmpM.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(TmpM as *mut ::core::ffi::c_void);
    'port_c_scope_11477: {
        i = 0 as ::core::ffi::c_int;
        while i < n + 1 as ::core::ffi::c_int {
            'port_c_scope_11723: {
                free(*S.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S as *mut ::core::ffi::c_void);
    free(M1 as *mut ::core::ffi::c_void);
    'port_c_scope_11480: {
        j = 0 as ::core::ffi::c_int;
        while j < n + 1 as ::core::ffi::c_int {
            'port_c_scope_11682: {
                free(*C.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(C as *mut ::core::ffi::c_void);
    'port_c_scope_11482: {
        ik = 0 as ::core::ffi::c_int;
        while ik <= nkpath {
            'port_c_scope_11584: {
                'port_c_scope_11585: {
                    i_perk = 0 as ::core::ffi::c_int;
                    while i_perk <= *n_perk.offset(ik as isize) {
                        'port_c_scope_11601: {
                            'port_c_scope_11602: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin < spinsize {
                                    'port_c_scope_11622: {
                                        free(
                                            *(*(*EigenVal.offset(ik as isize))
                                                .offset(i_perk as isize))
                                            .offset(spin as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    spin += 1;
                                }
                            }
                            free(*(*EigenVal.offset(ik as isize)).offset(i_perk as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i_perk += 1;
                    }
                }
                free(*EigenVal.offset(ik as isize) as *mut ::core::ffi::c_void);
            }
            ik += 1;
        }
    }
    free(EigenVal as *mut ::core::ffi::c_void);
    if CGlobals::SO_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_11523: {
            free(
                *(*(*Dummy_ImNL.offset(0 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
            );
            free(
                *(*Dummy_ImNL.offset(0 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
            );
            free(*Dummy_ImNL.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
            free(Dummy_ImNL as *mut ::core::ffi::c_void);
        }
    }
    free(ik_list as *mut ::core::ffi::c_void);
    free(i_perk_list as *mut ::core::ffi::c_void);
    free(arpo as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
}
unsafe extern "C" fn Band_DFT_kpath_NonCol(
    mut nkpath: ::core::ffi::c_int,
    mut n_perk: *mut ::core::ffi::c_int,
    mut kpath: *mut *mut *mut ::core::ffi::c_double,
    mut kname: *mut *mut *mut ::core::ffi::c_char,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut num2: ::core::ffi::c_int = 0;
    let mut RnB: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut ii1: ::core::ffi::c_int = 0;
    let mut jj1: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut EV_cut0: ::core::ffi::c_double = 0.;
    let mut snum_i: ::core::ffi::c_double = 0.;
    let mut snum_j: ::core::ffi::c_double = 0.;
    let mut snum_k: ::core::ffi::c_double = 0.;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumi: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut Dnum2: ::core::ffi::c_double = 0.;
    let mut AcP: ::core::ffi::c_double = 0.;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut M1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut koS: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Dummy_ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
    let mut H: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut S: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut C: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut TmpM: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut EigenVal: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut ii: ::core::ffi::c_int = 0;
    let mut ij: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut ik_list: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i_perk_list: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut arpo: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut u2: ::core::ffi::c_double = 0.;
    let mut v2: ::core::ffi::c_double = 0.;
    let mut uv: ::core::ffi::c_double = 0.;
    let mut vu: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut sumE: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut Resum: ::core::ffi::c_double = 0.;
    let mut ResumE: ::core::ffi::c_double = 0.;
    let mut Redum: ::core::ffi::c_double = 0.;
    let mut Redum2: ::core::ffi::c_double = 0.;
    let mut Imdum: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut SiloopTime: ::core::ffi::c_double = 0.;
    let mut EiloopTime: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
    let mut e1: ::core::ffi::c_int = 0;
    let mut s1: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut T_knum: ::core::ffi::c_int = 0;
    let mut mn: ::core::ffi::c_int = 0;
    let mut S_knum: ::core::ffi::c_int = 0;
    let mut E_knum: ::core::ffi::c_int = 0;
    let mut num_kloop0: ::core::ffi::c_int = 0;
    let mut kloop0: ::core::ffi::c_int = 0;
    let mut spinsize: ::core::ffi::c_int = 0;
    let mut i_perk: ::core::ffi::c_int = 0;
    let mut id: ::core::ffi::c_int = 0;
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut file_Band: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_Band: *mut FILE = ::core::ptr::null_mut::<FILE>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_22672: {
            printf(b"Band_DFT_kpath start\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut TStime);
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_18467: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_22631: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n = n + *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    n2 = 2 as ::core::ffi::c_int * n + 2 as ::core::ffi::c_int;
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_int;
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    koS = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    H = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_18473: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_22545: {
                let fresh11 = &raw mut *H.offset(j as isize);
                *fresh11 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    TmpM = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_18475: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_22506: {
                let fresh12 = &raw mut *TmpM.offset(j as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    S = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_18477: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_22467: {
                let fresh13 = &raw mut *S.offset(i as isize);
                *fresh13 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    M1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    C = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_18480: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_22417: {
                let fresh14 = &raw mut *C.offset(j as isize);
                *fresh14 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    if SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_22385: {
            spinsize = 1 as ::core::ffi::c_int;
        }
    } else if SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_22388: {
            spinsize = 2 as ::core::ffi::c_int;
        }
    } else if SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_22391: {
            spinsize = 1 as ::core::ffi::c_int;
        }
    }
    EigenVal = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((nkpath + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_18483: {
        ik = 0 as ::core::ffi::c_int;
        while ik <= nkpath {
            'port_c_scope_22301: {
                let fresh15 = &raw mut *EigenVal.offset(ik as isize);
                *fresh15 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        (*n_perk.offset(ik as isize) + 1 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_22303: {
                    i_perk = 0 as ::core::ffi::c_int;
                    while i_perk <= *n_perk.offset(ik as isize) {
                        'port_c_scope_22307: {
                            let fresh16 =
                                &raw mut *(*EigenVal.offset(ik as isize)).offset(i_perk as isize);
                            *fresh16 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        i_perk += 1;
                    }
                }
            }
            ik += 1;
        }
    }
    if CGlobals::SO_switch == 0 as ::core::ffi::c_int
        && CGlobals::Hub_U_switch == 0 as ::core::ffi::c_int
        && CGlobals::Constraint_NCS_switch == 0 as ::core::ffi::c_int
        && CGlobals::Zeeman_NCS_switch == 0 as ::core::ffi::c_int
        && CGlobals::Zeeman_NCO_switch == 0 as ::core::ffi::c_int
    {
        'port_c_scope_22189: {
            Dummy_ImNL = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(1 as size_t),
            ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
            let fresh17 = &raw mut *Dummy_ImNL.offset(0 as ::core::ffi::c_int as isize);
            *fresh17 = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(1 as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            let fresh18 = &raw mut *(*Dummy_ImNL.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize);
            *fresh18 = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(1 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            let fresh19 = &raw mut *(*(*Dummy_ImNL.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize);
            *fresh19 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(1 as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            let fresh20 = &raw mut *(*(*(*Dummy_ImNL.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize);
            *fresh20 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(1 as size_t),
            ) as *mut ::core::ffi::c_double;
        }
    }
    dtime(&raw mut SiloopTime);
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_22068: {
            printf(b"kpath\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_22070: {
                ik = 1 as ::core::ffi::c_int;
                while ik <= nkpath {
                    'port_c_scope_22074: {
                        printf(
                            b"%d (%18.15f %18.15f %18.15f)->(%18.15f %18.15f %18.15f)\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            ik,
                            *(*(*kpath.offset(ik as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(ik as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(ik as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(ik as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(ik as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(ik as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize),
                        );
                        fflush(CGlobals::stdout);
                    }
                    ik += 1;
                }
            }
        }
    }
    T_knum = 0 as ::core::ffi::c_int;
    'port_c_scope_18488: {
        ik = 1 as ::core::ffi::c_int;
        while ik <= nkpath {
            'port_c_scope_22046: {
                T_knum += *n_perk.offset(ik as isize);
            }
            ik += 1;
        }
    }
    ik_list = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((T_knum + 3 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    i_perk_list = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((T_knum + 3 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    arpo = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    T_knum = 0 as ::core::ffi::c_int;
    'port_c_scope_18493: {
        ik = 1 as ::core::ffi::c_int;
        while ik <= nkpath {
            'port_c_scope_21954: {
                'port_c_scope_21955: {
                    i_perk = 1 as ::core::ffi::c_int;
                    while i_perk <= *n_perk.offset(ik as isize) {
                        'port_c_scope_21959: {
                            *ik_list.offset(T_knum as isize) = ik;
                            *i_perk_list.offset(T_knum as isize) = i_perk;
                            T_knum += 1;
                        }
                        i_perk += 1;
                    }
                }
            }
            ik += 1;
        }
    }
    if T_knum <= myid {
        'port_c_scope_21834: {
            S_knum = -(10 as ::core::ffi::c_int);
            E_knum = -(100 as ::core::ffi::c_int);
            num_kloop0 = 1 as ::core::ffi::c_int;
        }
    } else if T_knum < numprocs {
        'port_c_scope_21837: {
            S_knum = myid;
            E_knum = myid;
            num_kloop0 = 1 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_21838: {
            tmp = T_knum as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            num_kloop0 = tmp as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
            S_knum = (myid as ::core::ffi::c_double * (tmp + 0.0001f64)) as ::core::ffi::c_int;
            E_knum = ((myid + 1 as ::core::ffi::c_int) as ::core::ffi::c_double * (tmp + 0.0001f64))
                as ::core::ffi::c_int
                - 1 as ::core::ffi::c_int;
            if myid == numprocs - 1 as ::core::ffi::c_int {
                E_knum = T_knum - 1 as ::core::ffi::c_int;
            }
            if E_knum < 0 as ::core::ffi::c_int {
                E_knum = 0 as ::core::ffi::c_int;
            }
        }
    }
    'port_c_scope_18495: {
        kloop0 = 0 as ::core::ffi::c_int;
        while kloop0 < num_kloop0 {
            'port_c_scope_19609: {
                kloop = kloop0 + S_knum;
                *arpo.offset(myid as isize) = -(1 as ::core::ffi::c_int);
                if S_knum <= kloop && kloop <= E_knum {
                    *arpo.offset(myid as isize) = kloop;
                }
                'port_c_scope_19613: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < numprocs {
                        'port_c_scope_21754: {
                            MPI_Bcast(
                                arpo.offset(ID as isize) as *mut ::core::ffi::c_int
                                    as *mut ::core::ffi::c_void,
                                1 as ::core::ffi::c_int,
                                MPI_INT,
                                ID,
                                CGlobals::mpi_comm_level1,
                            );
                        }
                        ID += 1;
                    }
                }
                'port_c_scope_19614: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < numprocs {
                        'port_c_scope_21397: {
                            kloop = *arpo.offset(ID as isize);
                            if 0 as ::core::ffi::c_int <= kloop {
                                'port_c_scope_21401: {
                                    ik = *ik_list.offset(kloop as isize);
                                    i_perk = *i_perk_list.offset(kloop as isize);
                                    id = 1 as ::core::ffi::c_int;
                                    k1 = *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*kpath.offset(ik as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*kpath.offset(ik as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * (i_perk - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                            / (*n_perk.offset(ik as isize)
                                                - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                    id = 2 as ::core::ffi::c_int;
                                    k2 = *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*kpath.offset(ik as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*kpath.offset(ik as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * (i_perk - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                            / (*n_perk.offset(ik as isize)
                                                - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                    id = 3 as ::core::ffi::c_int;
                                    k3 = *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*kpath.offset(ik as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*kpath.offset(ik as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * (i_perk - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                            / (*n_perk.offset(ik as isize)
                                                - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                    Overlap_Band(ID, CntOLP, TmpM, MP, k1, k2, k3);
                                    n = (*(*TmpM.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .r
                                        as ::core::ffi::c_int;
                                    if myid == ID {
                                        'port_c_scope_21414: {
                                            'port_c_scope_21415: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= n {
                                                    'port_c_scope_21419: {
                                                        'port_c_scope_21420: {
                                                            j1 = 1 as ::core::ffi::c_int;
                                                            while j1 <= n {
                                                                'port_c_scope_21424: {
                                                                    (*(*S.offset(i1 as isize))
                                                                        .offset(j1 as isize))
                                                                    .r = (*(*TmpM
                                                                        .offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .r;
                                                                    (*(*S.offset(i1 as isize))
                                                                        .offset(j1 as isize))
                                                                    .i = (*(*TmpM
                                                                        .offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .i;
                                                                }
                                                                j1 += 1;
                                                            }
                                                        }
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        ID += 1;
                    }
                }
                kloop = *arpo.offset(myid as isize);
                if 0 as ::core::ffi::c_int <= kloop {
                    'port_c_scope_21193: {
                        EigenBand_lapack(S, ko, n, n, 1 as ::core::ffi::c_int);
                        'port_c_scope_21195: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= n {
                                'port_c_scope_21315: {
                                    if *ko.offset(l as isize) < 0.0f64 {
                                        'port_c_scope_21331: {
                                            *ko.offset(l as isize) = 1.0e-14f64;
                                            if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                                                'port_c_scope_21335: {
                                                    printf(
                                                        b"found an eigenvalue smaller than %10.8f of OLP kloop=%2d\n\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        Threshold_OLP_Eigen,
                                                        kloop,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    *koS.offset(l as isize) = *ko.offset(l as isize);
                                }
                                l += 1;
                            }
                        }
                        'port_c_scope_21196: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= n {
                                *M1.offset(l as isize) = 1.0f64 / sqrt(*ko.offset(l as isize));
                                l += 1;
                            }
                        }
                        crate::port_openmp::parallel(&|| {
                            let mut i1: ::core::ffi::c_int = 0;
                            let mut j1: ::core::ffi::c_int = 0;
                            crate::port_openmp::port_for_static(
                                1,
                                n as ::core::ffi::c_long + 1,
                                1,
                                |port_first, port_last| 'port_c_scope_21197: {
                                    i1 = port_first as ::core::ffi::c_int;
                                    while (i1 as ::core::ffi::c_long) < port_last {
                                        'port_c_scope_21201: {
                                            'port_c_scope_21202: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= n {
                                                    'port_c_scope_21206: {
                                                        (*(*S.offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                        .r = (*(*S.offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                        .r * *M1.offset(j1 as isize);
                                                        (*(*S.offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                        .i = (*(*S.offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                        .i * *M1.offset(j1 as isize);
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                },
                            );
                        });
                    }
                }
                'port_c_scope_19617: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < numprocs {
                        'port_c_scope_20798: {
                            kloop = *arpo.offset(ID as isize);
                            if 0 as ::core::ffi::c_int <= kloop {
                                'port_c_scope_20802: {
                                    ik = *ik_list.offset(kloop as isize);
                                    i_perk = *i_perk_list.offset(kloop as isize);
                                    id = 1 as ::core::ffi::c_int;
                                    k1 = *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*kpath.offset(ik as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*kpath.offset(ik as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * (i_perk - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                            / (*n_perk.offset(ik as isize)
                                                - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                    id = 2 as ::core::ffi::c_int;
                                    k2 = *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*kpath.offset(ik as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*kpath.offset(ik as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * (i_perk - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                            / (*n_perk.offset(ik as isize)
                                                - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                    id = 3 as ::core::ffi::c_int;
                                    k3 = *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*kpath.offset(ik as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*kpath.offset(ik as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * (i_perk - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                            / (*n_perk.offset(ik as isize)
                                                - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                    if CGlobals::SO_switch == 0 as ::core::ffi::c_int
                                        && CGlobals::Hub_U_switch == 0 as ::core::ffi::c_int
                                        && CGlobals::Constraint_NCS_switch
                                            == 0 as ::core::ffi::c_int
                                        && CGlobals::Zeeman_NCS_switch == 0 as ::core::ffi::c_int
                                        && CGlobals::Zeeman_NCO_switch == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_20896: {
                                            Hamiltonian_Band_NC(
                                                ID, nh, Dummy_ImNL, TmpM, MP, k1, k2, k3,
                                            );
                                        }
                                    } else {
                                        'port_c_scope_20897: {
                                            Hamiltonian_Band_NC(ID, nh, ImNL, TmpM, MP, k1, k2, k3);
                                        }
                                    }
                                    if myid == ID {
                                        'port_c_scope_20814: {
                                            'port_c_scope_20815: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= 2 as ::core::ffi::c_int * n {
                                                    'port_c_scope_20819: {
                                                        'port_c_scope_20820: {
                                                            j1 = 1 as ::core::ffi::c_int;
                                                            while j1 <= 2 as ::core::ffi::c_int * n
                                                            {
                                                                'port_c_scope_20824: {
                                                                    (*(*H.offset(i1 as isize))
                                                                        .offset(j1 as isize))
                                                                    .r = (*(*TmpM
                                                                        .offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .r;
                                                                    (*(*H.offset(i1 as isize))
                                                                        .offset(j1 as isize))
                                                                    .i = (*(*TmpM
                                                                        .offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .i;
                                                                }
                                                                j1 += 1;
                                                            }
                                                        }
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        ID += 1;
                    }
                }
                kloop = *arpo.offset(myid as isize);
                if 0 as ::core::ffi::c_int <= kloop {
                    'port_c_scope_19621: {
                        ik = *ik_list.offset(kloop as isize);
                        i_perk = *i_perk_list.offset(kloop as isize);
                        crate::port_openmp::parallel(&|| {
                            let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
                            let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
                            let mut i1: ::core::ffi::c_int = 0;
                            let mut j1: ::core::ffi::c_int = 0;
                            crate::port_openmp::port_for_static(
                                1,
                                n as ::core::ffi::c_long + 1,
                                1,
                                |port_first, port_last| 'port_c_scope_19624: {
                                    i1 = port_first as ::core::ffi::c_int;
                                    while (i1 as ::core::ffi::c_long) < port_last {
                                        'port_c_scope_20689: {
                                            'port_c_scope_20690: {
                                                j1 = i1 + 1 as ::core::ffi::c_int;
                                                while j1 <= n {
                                                    'port_c_scope_20694: {
                                                        Ctmp1 = *(*S.offset(i1 as isize))
                                                            .offset(j1 as isize);
                                                        Ctmp2 = *(*S.offset(j1 as isize))
                                                            .offset(i1 as isize);
                                                        *(*S.offset(i1 as isize))
                                                            .offset(j1 as isize) = Ctmp2;
                                                        *(*S.offset(j1 as isize))
                                                            .offset(i1 as isize) = Ctmp1;
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                },
                            );
                        });
                        crate::port_openmp::parallel(&|| {
                            let mut i1: ::core::ffi::c_int = 0;
                            let mut j1: ::core::ffi::c_int = 0;
                            let mut l: ::core::ffi::c_int = 0;
                            crate::port_openmp::port_for_static(
                                1,
                                (2 as ::core::ffi::c_int * n) as ::core::ffi::c_long + 1,
                                1,
                                |port_first, port_last| 'port_c_scope_19625: {
                                    i1 = port_first as ::core::ffi::c_int;
                                    while (i1 as ::core::ffi::c_long) < port_last {
                                        'port_c_scope_20357: {
                                            'port_c_scope_20358: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= n {
                                                    'port_c_scope_20362: {
                                                        let mut sum0: ::core::ffi::c_double =
                                                            0.0f64;
                                                        let mut sum1: ::core::ffi::c_double =
                                                            0.0f64;
                                                        let mut sumi0: ::core::ffi::c_double =
                                                            0.0f64;
                                                        let mut sumi1: ::core::ffi::c_double =
                                                            0.0f64;
                                                        'port_c_scope_20367: {
                                                            l = 1 as ::core::ffi::c_int;
                                                            while l <= n {
                                                                'port_c_scope_20447: {
                                                                    sum0 += (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*S
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r - (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*S
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i;
                                                                    sum1 += (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .r * (*(*S
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r - (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .i * (*(*S
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i;
                                                                    sumi0 += (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*S
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i + (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*S
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r;
                                                                    sumi1 += (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .r * (*(*S
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i + (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .i * (*(*S
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r;
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                        (*(*C.offset(
                                                            (2 as ::core::ffi::c_int * j1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(i1 as isize))
                                                        .r = sum0;
                                                        (*(*C.offset(
                                                            (2 as ::core::ffi::c_int * j1) as isize,
                                                        ))
                                                        .offset(i1 as isize))
                                                        .r = sum1;
                                                        (*(*C.offset(
                                                            (2 as ::core::ffi::c_int * j1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(i1 as isize))
                                                        .i = sumi0;
                                                        (*(*C.offset(
                                                            (2 as ::core::ffi::c_int * j1) as isize,
                                                        ))
                                                        .offset(i1 as isize))
                                                        .i = sumi1;
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                },
                            );
                        });
                        crate::port_openmp::parallel(&|| {
                            let mut i1: ::core::ffi::c_int = 0;
                            let mut j1: ::core::ffi::c_int = 0;
                            let mut l: ::core::ffi::c_int = 0;
                            crate::port_openmp::port_for_static(
                                1,
                                n as ::core::ffi::c_long + 1,
                                1,
                                |port_first, port_last| 'port_c_scope_19626: {
                                    i1 = port_first as ::core::ffi::c_int;
                                    while (i1 as ::core::ffi::c_long) < port_last {
                                        'port_c_scope_20025: {
                                            'port_c_scope_20026: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= 2 as ::core::ffi::c_int * n {
                                                    'port_c_scope_20030: {
                                                        let mut sum0: ::core::ffi::c_double =
                                                            0.0f64;
                                                        let mut sum1: ::core::ffi::c_double =
                                                            0.0f64;
                                                        let mut sumi0: ::core::ffi::c_double =
                                                            0.0f64;
                                                        let mut sumi1: ::core::ffi::c_double =
                                                            0.0f64;
                                                        'port_c_scope_20035: {
                                                            l = 1 as ::core::ffi::c_int;
                                                            while l <= n {
                                                                'port_c_scope_20115: {
                                                                    sum0 += (*(*S
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r + (*(*S
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i;
                                                                    sum1 += (*(*S
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .r + (*(*S
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .i;
                                                                    sumi0 += (*(*S
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i - (*(*S
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r;
                                                                    sumi1 += (*(*S
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .i - (*(*S
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .r;
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                        (*(*H.offset(
                                                            (2 as ::core::ffi::c_int * i1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(j1 as isize))
                                                        .r = sum0;
                                                        (*(*H.offset(
                                                            (2 as ::core::ffi::c_int * i1) as isize,
                                                        ))
                                                        .offset(j1 as isize))
                                                        .r = sum1;
                                                        (*(*H.offset(
                                                            (2 as ::core::ffi::c_int * i1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(j1 as isize))
                                                        .i = sumi0;
                                                        (*(*H.offset(
                                                            (2 as ::core::ffi::c_int * i1) as isize,
                                                        ))
                                                        .offset(j1 as isize))
                                                        .i = sumi1;
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                },
                            );
                        });
                        crate::port_openmp::parallel(&|| {
                            let mut i1: ::core::ffi::c_int = 0;
                            let mut j1: ::core::ffi::c_int = 0;
                            crate::port_openmp::port_for_static(
                                1,
                                (2 as ::core::ffi::c_int * n) as ::core::ffi::c_long + 1,
                                1,
                                |port_first, port_last| 'port_c_scope_19627: {
                                    i1 = port_first as ::core::ffi::c_int;
                                    while (i1 as ::core::ffi::c_long) < port_last {
                                        'port_c_scope_19950: {
                                            'port_c_scope_19951: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= 2 as ::core::ffi::c_int * n {
                                                    'port_c_scope_19955: {
                                                        (*(*C.offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                        .r = (*(*H.offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                        .r;
                                                        (*(*C.offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                        .i = (*(*H.offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                        .i;
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                },
                            );
                        });
                        EV_cut0 = Threshold_OLP_Eigen;
                        'port_c_scope_19629: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_19690: {
                                    if *koS.offset(i1 as isize) < EV_cut0 {
                                        'port_c_scope_19854: {
                                            (*(*C.offset(
                                                (2 as ::core::ffi::c_int * i1
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .offset(
                                                (2 as ::core::ffi::c_int * i1
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .r += pow(*koS.offset(i1 as isize) / EV_cut0, -2.0f64)
                                                - 1.0f64;
                                            (*(*C.offset(
                                                (2 as ::core::ffi::c_int * i1) as isize,
                                            ))
                                            .offset((2 as ::core::ffi::c_int * i1) as isize))
                                            .r += pow(*koS.offset(i1 as isize) / EV_cut0, -2.0f64)
                                                - 1.0f64;
                                        }
                                    }
                                    if 1.0e+3f64
                                        < (*(*C.offset(
                                            (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ))
                                        .offset(
                                            (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ))
                                        .r
                                    {
                                        'port_c_scope_19694: {
                                            'port_c_scope_19695: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= 2 as ::core::ffi::c_int * n {
                                                    'port_c_scope_19745: {
                                                        *(*C.offset(
                                                            (2 as ::core::ffi::c_int * i1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(j1 as isize) =
                                                            Complex(0.0f64, 0.0f64);
                                                        *(*C.offset(j1 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ) = Complex(0.0f64, 0.0f64);
                                                        *(*C.offset(
                                                            (2 as ::core::ffi::c_int * i1) as isize,
                                                        ))
                                                        .offset(j1 as isize) =
                                                            Complex(0.0f64, 0.0f64);
                                                        *(*C.offset(j1 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1) as isize,
                                                        ) = Complex(0.0f64, 0.0f64);
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                            *(*C.offset(
                                                (2 as ::core::ffi::c_int * i1
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .offset(
                                                (2 as ::core::ffi::c_int * i1
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ) = Complex(1.0e+4f64, 0.0f64);
                                            *(*C.offset((2 as ::core::ffi::c_int * i1) as isize))
                                                .offset((2 as ::core::ffi::c_int * i1) as isize) =
                                                Complex(1.0e+4f64, 0.0f64);
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        n1 = 2 as ::core::ffi::c_int * n;
                        EigenBand_lapack(C, ko, n1, n1, 0 as ::core::ffi::c_int);
                        'port_c_scope_19632: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= n1 {
                                'port_c_scope_19636: {
                                    *(*(*EigenVal.offset(ik as isize)).offset(i_perk as isize))
                                        .offset((l - 1 as ::core::ffi::c_int) as isize) =
                                        *ko.offset(l as isize);
                                }
                                l += 1;
                            }
                        }
                    }
                }
            }
            kloop0 += 1;
        }
    }
    tmp = T_knum as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
    'port_c_scope_18497: {
        kloop = 0 as ::core::ffi::c_int;
        while kloop < T_knum {
            'port_c_scope_19404: {
                ik = *ik_list.offset(kloop as isize);
                i_perk = *i_perk_list.offset(kloop as isize);
                'port_c_scope_19407: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < numprocs {
                        'port_c_scope_19447: {
                            if T_knum <= ID {
                                'port_c_scope_19471: {
                                    s1 = -(10 as ::core::ffi::c_int);
                                    e1 = -(100 as ::core::ffi::c_int);
                                }
                            } else if T_knum < numprocs {
                                'port_c_scope_19474: {
                                    s1 = ID;
                                    e1 = ID;
                                }
                            } else {
                                'port_c_scope_19475: {
                                    s1 = (ID as ::core::ffi::c_double * (tmp + 0.0001f64))
                                        as ::core::ffi::c_int;
                                    e1 = ((ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                        * (tmp + 0.0001f64))
                                        as ::core::ffi::c_int
                                        - 1 as ::core::ffi::c_int;
                                    if ID == numprocs - 1 as ::core::ffi::c_int {
                                        e1 = T_knum - 1 as ::core::ffi::c_int;
                                    }
                                    if e1 < 0 as ::core::ffi::c_int {
                                        e1 = 0 as ::core::ffi::c_int;
                                    }
                                }
                            }
                            if s1 <= kloop && kloop <= e1 {
                                ID1 = ID;
                            }
                        }
                        ID += 1;
                    }
                }
                MPI_Bcast(
                    (*(*EigenVal.offset(ik as isize)).offset(i_perk as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    2 as ::core::ffi::c_int * n + 1 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    ID1,
                    CGlobals::mpi_comm_level1,
                );
            }
            kloop += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_18852: {
            strcpy(
                &raw mut file_Band as *mut ::core::ffi::c_char,
                b".LNO.Band\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_Band as *mut ::core::ffi::c_char,
            );
            fp_Band = fopen(
                &raw mut file_Band as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_Band == NULL.cast() {
                'port_c_scope_19355: {
                    printf(
                        b"<Band_DFT_kpath> can not open a file (%s)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut file_Band as *mut ::core::ffi::c_char,
                    );
                    return;
                }
            }
            fprintf(
                fp_Band,
                b" %d  %d  %18.15f\n\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int * n,
                0 as ::core::ffi::c_int,
                CGlobals::ChemP,
            );
            'port_c_scope_18857: {
                i = 1 as ::core::ffi::c_int;
                while i <= 3 as ::core::ffi::c_int {
                    'port_c_scope_19303: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= 3 as ::core::ffi::c_int {
                            'port_c_scope_19307: {
                                fprintf(
                                    fp_Band,
                                    b"%18.15f \0" as *const u8 as *const ::core::ffi::c_char,
                                    CGlobals::rtv[i as usize][j as usize],
                                );
                            }
                            j += 1;
                        }
                    }
                    i += 1;
                }
            }
            fprintf(fp_Band, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            fprintf(
                fp_Band,
                b"%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                nkpath,
            );
            'port_c_scope_18860: {
                i = 1 as ::core::ffi::c_int;
                while i <= nkpath {
                    'port_c_scope_19171: {
                        fprintf(
                            fp_Band,
                            b"%d %18.15f %18.15f %18.15f  %18.15f %18.15f %18.15f  %s %s\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            *n_perk.offset(i as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize),
                            *(*kname.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize),
                            *(*kname.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
            'port_c_scope_18861: {
                ik = 1 as ::core::ffi::c_int;
                while ik <= nkpath {
                    'port_c_scope_18872: {
                        'port_c_scope_18873: {
                            i_perk = 1 as ::core::ffi::c_int;
                            while i_perk <= *n_perk.offset(ik as isize) {
                                'port_c_scope_18877: {
                                    id = 1 as ::core::ffi::c_int;
                                    k1 = *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*kpath.offset(ik as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*kpath.offset(ik as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * (i_perk - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                            / (*n_perk.offset(ik as isize)
                                                - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                    id = 2 as ::core::ffi::c_int;
                                    k2 = *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*kpath.offset(ik as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*kpath.offset(ik as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * (i_perk - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                            / (*n_perk.offset(ik as isize)
                                                - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                    id = 3 as ::core::ffi::c_int;
                                    k3 = *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*kpath.offset(ik as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*kpath.offset(ik as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * (i_perk - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                            / (*n_perk.offset(ik as isize)
                                                - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                    fprintf(
                                        fp_Band,
                                        b"%d %18.15f %18.15f %18.15f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        2 as ::core::ffi::c_int * n,
                                        k1,
                                        k2,
                                        k3,
                                    );
                                    'port_c_scope_18885: {
                                        l = 0 as ::core::ffi::c_int;
                                        while l < 2 as ::core::ffi::c_int * n {
                                            'port_c_scope_18897: {
                                                fprintf(
                                                    fp_Band,
                                                    b"%18.15f \0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *(*(*EigenVal.offset(ik as isize))
                                                        .offset(i_perk as isize))
                                                    .offset(l as isize),
                                                );
                                            }
                                            l += 1;
                                        }
                                    }
                                    fprintf(
                                        fp_Band,
                                        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                                i_perk += 1;
                            }
                        }
                    }
                    ik += 1;
                }
            }
            fclose(fp_Band);
        }
    }
    free(MP as *mut ::core::ffi::c_void);
    free(ko as *mut ::core::ffi::c_void);
    free(koS as *mut ::core::ffi::c_void);
    'port_c_scope_18502: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_18810: {
                free(*H.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(H as *mut ::core::ffi::c_void);
    'port_c_scope_18504: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_18780: {
                free(*TmpM.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(TmpM as *mut ::core::ffi::c_void);
    'port_c_scope_18506: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_18749: {
                free(*S.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S as *mut ::core::ffi::c_void);
    free(M1 as *mut ::core::ffi::c_void);
    'port_c_scope_18509: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_18710: {
                free(*C.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(C as *mut ::core::ffi::c_void);
    if CGlobals::SO_switch == 0 as ::core::ffi::c_int
        && CGlobals::Hub_U_switch == 0 as ::core::ffi::c_int
        && CGlobals::Constraint_NCS_switch == 0 as ::core::ffi::c_int
        && CGlobals::Zeeman_NCS_switch == 0 as ::core::ffi::c_int
        && CGlobals::Zeeman_NCO_switch == 0 as ::core::ffi::c_int
    {
        'port_c_scope_18610: {
            free(
                *(*(*(*Dummy_ImNL.offset(0 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
            );
            free(
                *(*(*Dummy_ImNL.offset(0 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
            );
            free(
                *(*Dummy_ImNL.offset(0 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
            );
            free(*Dummy_ImNL.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
            free(Dummy_ImNL as *mut ::core::ffi::c_void);
        }
    }
    'port_c_scope_18512: {
        ik = 0 as ::core::ffi::c_int;
        while ik <= nkpath {
            'port_c_scope_18555: {
                'port_c_scope_18556: {
                    i_perk = 0 as ::core::ffi::c_int;
                    while i_perk <= *n_perk.offset(ik as isize) {
                        'port_c_scope_18572: {
                            free(*(*EigenVal.offset(ik as isize)).offset(i_perk as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i_perk += 1;
                    }
                }
                free(*EigenVal.offset(ik as isize) as *mut ::core::ffi::c_void);
            }
            ik += 1;
        }
    }
    free(EigenVal as *mut ::core::ffi::c_void);
    free(ik_list as *mut ::core::ffi::c_void);
    free(i_perk_list as *mut ::core::ffi::c_void);
    free(arpo as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, EXX_t, MPI_Comm, Type_DS_VNA,
        Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;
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
        pub(super) static mut FNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SNAN_DCLNO: *mut ::core::ffi::c_int;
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
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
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
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut TempPara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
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
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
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
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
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
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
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
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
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
        pub(super) static mut Restart_Spin_Angle_Phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Restart_Spin_Angle_Theta: ::core::ffi::c_double;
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
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Comp2Real: [[[dcomplex; 31]; 31]; 15];
    }
    unsafe extern "C" {
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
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
        pub(super) static mut NH_R: ::core::ffi::c_double;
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
        pub(super) static mut AtomGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atnum_AtGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Temp_AtGr: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FricFac: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RandomF: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GB_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut alloc_first: [::core::ffi::c_int; 50];
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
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
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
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
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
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
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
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
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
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
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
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
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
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
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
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
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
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
        pub(super) static mut Max_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Num_Leb_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_factor_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Fixed_XYZ: [[::core::ffi::c_int; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_flag: ::core::ffi::c_int;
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
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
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
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dftD_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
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
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Indx_Rcv_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_JOB_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Matomnum_DM_Snd_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_GA_EGAC: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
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
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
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
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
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
        pub(super) static mut Total_Num_NBO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_NHO: ::core::ffi::c_int;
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
        pub(super) static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut My_NGrid1_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid2_Poisson: ::core::ffi::c_int;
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
        pub(super) static mut My_Max_NumGridB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridC: ::core::ffi::c_int;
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
        pub(super) static mut ESM_wall_position: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_wall_height: ::core::ffi::c_double;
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
        pub(super) static mut n2_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n1_CN_DFT_D: ::core::ffi::c_int;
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
        pub(super) static mut my_pcol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut my_pcol_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_min_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_max_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis_cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis_energy: ::core::ffi::c_double;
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
pub struct ompi_datatype_t {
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

pub const YOUSO10: ::core::ffi::c_int = 500;

pub const fp_bsize: ::core::ffi::c_int = 2097152;
