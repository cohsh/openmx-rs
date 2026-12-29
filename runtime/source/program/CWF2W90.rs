// Original source: source/CWF2W90.c.
// /**********************************************************************
//   CWF2W90.c:
//
//    CWF2W90.c is a subroutine to generate files which interface
//    with Wannier90, including mmn, amn, eig, and win files.
//
//   Log of CWF2W90.c:
//
//    01/Feb./2026  Released by T.Ozaki and B.B. Prasad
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
    fn setvbuf(
        __stream: *mut FILE,
        __buf: *mut ::core::ffi::c_char,
        __modes: ::core::ffi::c_int,
        __n: size_t,
    ) -> ::core::ffi::c_int;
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
    #[link_name = "port_fread"]
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    #[link_name = "port_fwrite"]
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn unlink(__name: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn rmdir(__path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn closedir(__dirp: *mut DIR) -> ::core::ffi::c_int;
    fn opendir(__name: *const ::core::ffi::c_char) -> *mut DIR;
    fn readdir(__dirp: *mut DIR) -> *mut dirent;
    fn Dot_Product(
        a: *mut ::core::ffi::c_double,
        b: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn qsort_double_int(
        n: ::core::ffi::c_long,
        a: *mut ::core::ffi::c_double,
        b: *mut ::core::ffi::c_int,
    );
    fn Get_Grid_XYZ(GN: ::core::ffi::c_int, xyz: *mut ::core::ffi::c_double);
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);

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
    fn dgesvd_(
        JOBU: *mut ::core::ffi::c_char,
        JOBVT: *mut ::core::ffi::c_char,
        M: *mut INTEGER,
        N: *mut INTEGER,
        A: *mut ::core::ffi::c_double,
        LDA: *mut INTEGER,
        S: *mut ::core::ffi::c_double,
        U: *mut ::core::ffi::c_double,
        LDU: *mut INTEGER,
        VT: *mut ::core::ffi::c_double,
        LDVT: *mut INTEGER,
        WORK: *mut ::core::ffi::c_double,
        LWORK: *mut INTEGER,
        INFO: *mut INTEGER,
    );
    fn zgemm_(
        TRANSA: *mut ::core::ffi::c_char,
        TRANSB: *mut ::core::ffi::c_char,
        M: *mut ::core::ffi::c_int,
        N: *mut ::core::ffi::c_int,
        K: *mut ::core::ffi::c_int,
        alpha: *mut dcomplex,
        A: *mut dcomplex,
        LDA: *mut ::core::ffi::c_int,
        B: *mut dcomplex,
        LDB: *mut ::core::ffi::c_int,
        beta: *mut dcomplex,
        C: *mut dcomplex,
        LDC: *mut ::core::ffi::c_int,
    );
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __ino_t = ::core::ffi::c_ulong;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dirent {
    pub d_ino: __ino_t,
    pub d_off: __off_t,
    pub d_reclen: ::core::ffi::c_ushort,
    pub d_type: ::core::ffi::c_uchar,
    pub d_name: [::core::ffi::c_char; 256],
}
pub type DIR = __dirstream;
pub type Type_DS_VNA = ::core::ffi::c_float;
pub type Type_Orbs_Grid = ::core::ffi::c_float;
pub type INTEGER = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub type MPI_Comm = *mut ompi_communicator_t;
pub type MPI_Datatype = *mut ompi_datatype_t;
pub type MPI_Op = *mut ompi_op_t;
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
pub const _IOFBF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const BohrR: ::core::ffi::c_double = 0.529177249f64;
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const fp_bsize: ::core::ffi::c_int = 2097152 as ::core::ffi::c_int;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const MPI_IN_PLACE: *mut ::core::ffi::c_void =
    1 as ::core::ffi::c_int as *mut ::core::ffi::c_void;

pub const debug6: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const smallvalue: ::core::ffi::c_double = 1.0e-5f64;

#[no_mangle]
pub unsafe extern "C" fn CWF2W90(
    mut k_op: *mut *mut *mut ::core::ffi::c_int,
    mut T_k_op: *mut ::core::ffi::c_int,
    mut T_k_ID: *mut *mut ::core::ffi::c_int,
    mut T_KGrids1: *mut ::core::ffi::c_double,
    mut T_KGrids2: *mut ::core::ffi::c_double,
    mut T_KGrids3: *mut ::core::ffi::c_double,
    mut MP: *mut ::core::ffi::c_int,
    mut order_GA: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut My_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SP_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SP_Atoms: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut size_OLPexp: ::core::ffi::c_int = 0;
    let mut k2k: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut T_knum: ::core::ffi::c_int = 0;
    let mut OLPexp: *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null_mut::<*mut *mut *mut *mut dcomplex>();
    let mut OLPexp_1D: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut ctmp: dcomplex = dcomplex { r: 0., i: 0. };
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if ::core::mem::size_of::<dcomplex>() as usize
        != (2 as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_double>() as usize)
    {
        'port_c_scope_31358: {
            printf(
                b"Error 1: 'CWF2W90' does not work properly in your computational environment.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if myid == Host_ID {
        'port_c_scope_31329: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
            printf(b"CWF2W90 starts.\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
        }
    }
    Set_bvector(
        CGlobals::Kspace_grid1,
        CGlobals::Kspace_grid2,
        CGlobals::Kspace_grid3,
        30 as ::core::ffi::c_int,
    );
    OLPexp = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::tot_bvector as size_t),
    ) as *mut *mut *mut *mut *mut dcomplex;
    'port_c_scope_11366: {
        b = 0 as ::core::ffi::c_int;
        while b < CGlobals::tot_bvector {
            'port_c_scope_21814: {
                let fresh0 = &raw mut *OLPexp.offset(b as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut dcomplex;
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_21817: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_21821: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_21975: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_21976: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                }
                            }
                            let fresh1 =
                                &raw mut *(*OLPexp.offset(b as isize)).offset(Mc_AN as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut *mut *mut dcomplex;
                            'port_c_scope_21824: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_21828: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_21896: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_21897: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh2 = &raw mut *(*(*OLPexp.offset(b as isize))
                                            .offset(Mc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh2 = malloc(
                                            (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut dcomplex;
                                        'port_c_scope_21831: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_21835: {
                                                    let fresh3 = &raw mut *(*(*(*OLPexp
                                                        .offset(b as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh3 = malloc(
                                                        (::core::mem::size_of::<dcomplex>()
                                                            as size_t)
                                                            .wrapping_mul(tno1 as size_t),
                                                    )
                                                        as *mut dcomplex;
                                                }
                                                i += 1;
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
            }
            b += 1;
        }
    }
    My_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    SP_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    SP_Atoms = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    size_OLPexp = Get_OneD_OLPexp_Col(
        0 as ::core::ffi::c_int,
        *OLPexp.offset(0 as ::core::ffi::c_int as isize),
        &raw mut ctmp,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    OLPexp_1D = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::tot_bvector as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_11372: {
        b = 0 as ::core::ffi::c_int;
        while b < CGlobals::tot_bvector {
            'port_c_scope_21716: {
                let fresh4 = &raw mut *OLPexp_1D.offset(b as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(size_OLPexp as size_t),
                ) as *mut dcomplex;
            }
            b += 1;
        }
    }
    k2k = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::Kspace_grid1 as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_11374: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Kspace_grid1 {
            'port_c_scope_21644: {
                let fresh5 = &raw mut *k2k.offset(i as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(CGlobals::Kspace_grid2 as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_21646: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Kspace_grid2 {
                        'port_c_scope_21650: {
                            let fresh6 = &raw mut *(*k2k.offset(i as isize)).offset(j as isize);
                            *fresh6 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(CGlobals::Kspace_grid3 as size_t),
                            ) as *mut ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if CGlobals::Solver == 2 as ::core::ffi::c_int {
        'port_c_scope_21496: {
            k_op = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Kspace_grid1 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_int;
            'port_c_scope_21498: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_21569: {
                        let fresh7 = &raw mut *k_op.offset(i as isize);
                        *fresh7 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                .wrapping_mul(CGlobals::Kspace_grid2 as size_t),
                        ) as *mut *mut ::core::ffi::c_int;
                        'port_c_scope_21571: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_21575: {
                                    let fresh8 =
                                        &raw mut *(*k_op.offset(i as isize)).offset(j as isize);
                                    *fresh8 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                            .wrapping_mul(CGlobals::Kspace_grid3 as size_t),
                                    )
                                        as *mut ::core::ffi::c_int;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            *(*(*k_op.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            T_KGrids1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(1 as size_t),
            ) as *mut ::core::ffi::c_double;
            T_KGrids2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(1 as size_t),
            ) as *mut ::core::ffi::c_double;
            T_KGrids3 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(1 as size_t),
            ) as *mut ::core::ffi::c_double;
            *T_KGrids1.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
            *T_KGrids2.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
            *T_KGrids3.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
        }
    }
    T_knum = 0 as ::core::ffi::c_int;
    'port_c_scope_11377: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Kspace_grid1 {
            'port_c_scope_21417: {
                'port_c_scope_21418: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Kspace_grid2 {
                        'port_c_scope_21422: {
                            'port_c_scope_21423: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Kspace_grid3 {
                                    'port_c_scope_21427: {
                                        if (0 as ::core::ffi::c_int)
                                            < *(*(*k_op.offset(i as isize)).offset(j as isize))
                                                .offset(k as isize)
                                        {
                                            'port_c_scope_21430: {
                                                *(*(*k2k.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize) = T_knum;
                                                T_knum += 1;
                                            }
                                        }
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
    if myid == Host_ID {
        'port_c_scope_20563: {
            if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                'port_c_scope_20566: {
                    Generate_amn_Col(k_op, k2k);
                }
            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_20569: {
                    Generate_amn_NC(k_op, k2k);
                }
            }
        }
    }
    Calc_OLPexp(
        OLPexp, OLPexp_1D, MP, order_GA, My_NZeros, SP_NZeros, SP_Atoms,
    );
    if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
        'port_c_scope_14616: {
            Generate_mmn_Col(
                OLPexp_1D, k_op, k2k, T_KGrids1, T_KGrids2, T_KGrids3, order_GA, MP,
            );
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_14619: {
            Generate_mmn_NC(
                OLPexp_1D, k_op, k2k, T_KGrids1, T_KGrids2, T_KGrids3, order_GA, MP,
            );
        }
    }
    if myid == Host_ID {
        'port_c_scope_13972: {
            if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                'port_c_scope_13975: {
                    Generate_eig_Col(k_op, k2k);
                }
            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_13978: {
                    Generate_eig_NC(k_op, k2k);
                }
            }
        }
    }
    if myid == Host_ID {
        Generate_win(k_op, k2k, T_KGrids1, T_KGrids2, T_KGrids3);
    }
    MPI_Allreduce(
        MPI_IN_PLACE,
        &raw mut CGlobals::error_counter as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    if (0 as ::core::ffi::c_int) < CGlobals::error_counter && myid == Host_ID {
        'port_c_scope_12056: {
            printf(
                b"\nCWF2W90 encountered error. Please check error messages.\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
        }
    } else if myid == Host_ID {
        'port_c_scope_12059: {
            printf(
                b"\nCWF2W90 was successfully performed.\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_12080: {
                    printf(
                        b" %s_0.amn\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" %s_0.mmn\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" %s_0.eig\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" %s_0.win\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                }
            } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_12083: {
                    printf(
                        b" %s_0.amn\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" %s_1.amn\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" %s_0.mmn\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" %s_1.mmn\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" %s_0.eig\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" %s_1.eig\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" %s_0.win\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" %s_1.win\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                }
            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_12086: {
                    printf(
                        b" %s.amn\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" %s.mmn\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" %s.eig\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" %s.win\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                }
            }
            printf(b"\nare generated.\n\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == Host_ID {
        'port_c_scope_11923: {
            let mut operate: [::core::ffi::c_char; 1000] = [0; 1000];
            sprintf(
                &raw mut operate as *mut ::core::ffi::c_char,
                b"%s%s_evec\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            let mut dp: *mut DIR = opendir(&raw mut operate as *mut ::core::ffi::c_char);
            if !dp.is_null() {
                'port_c_scope_11939: {
                    let mut de: *mut dirent = ::core::ptr::null_mut::<dirent>();
                    'port_CWF2W90_directory_entries: loop {
                        de = readdir(dp);
                        if de.is_null() {
                            break;
                        }
                        'port_c_scope_11958: {
                            if strcmp(
                                &raw mut (*de).d_name as *mut ::core::ffi::c_char,
                                b".\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0 as ::core::ffi::c_int
                            {
                                continue 'port_CWF2W90_directory_entries;
                            }
                            if strcmp(
                                &raw mut (*de).d_name as *mut ::core::ffi::c_char,
                                b"..\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0 as ::core::ffi::c_int
                            {
                                continue 'port_CWF2W90_directory_entries;
                            }
                            let mut path: [::core::ffi::c_char; 8192] = [0; 8192];
                            sprintf(
                                &raw mut path as *mut ::core::ffi::c_char,
                                b"%s/%s\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut operate as *mut ::core::ffi::c_char,
                                &raw mut (*de).d_name as *mut ::core::ffi::c_char,
                            );
                            unlink(&raw mut path as *mut ::core::ffi::c_char);
                        }
                    }
                    closedir(dp);
                }
            }
            rmdir(&raw mut operate as *mut ::core::ffi::c_char);
        }
    }
    'port_c_scope_11387: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::tot_bvector {
            'port_c_scope_11902: {
                free(*CGlobals::frac_bv.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::frac_bv as *mut ::core::ffi::c_void);
    'port_c_scope_11389: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::tot_bvector {
            'port_c_scope_11872: {
                free(*CGlobals::bvector.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::bvector as *mut ::core::ffi::c_void);
    'port_c_scope_11391: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::tot_bvector {
            'port_c_scope_11842: {
                free(*CGlobals::frac_bv_int.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::frac_bv_int as *mut ::core::ffi::c_void);
    free(My_NZeros as *mut ::core::ffi::c_void);
    free(SP_NZeros as *mut ::core::ffi::c_void);
    free(SP_Atoms as *mut ::core::ffi::c_void);
    'port_c_scope_11396: {
        b = 0 as ::core::ffi::c_int;
        while b < CGlobals::tot_bvector {
            'port_c_scope_11791: {
                free(*OLPexp_1D.offset(b as isize) as *mut ::core::ffi::c_void);
            }
            b += 1;
        }
    }
    free(OLPexp_1D as *mut ::core::ffi::c_void);
    'port_c_scope_11398: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Kspace_grid1 {
            'port_c_scope_11733: {
                'port_c_scope_11734: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Kspace_grid2 {
                        'port_c_scope_11749: {
                            free(*(*k2k.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*k2k.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(k2k as *mut ::core::ffi::c_void);
    'port_c_scope_11400: {
        b = 0 as ::core::ffi::c_int;
        while b < CGlobals::tot_bvector {
            'port_c_scope_11501: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_11503: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_11519: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_11658: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_11659: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_11521: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_11541: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_11601: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_11602: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_11543: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_11567: {
                                                    free(
                                                        *(*(*(*OLPexp.offset(b as isize))
                                                            .offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(
                                            *(*(*OLPexp.offset(b as isize)).offset(Mc_AN as isize))
                                                .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(*(*OLPexp.offset(b as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*OLPexp.offset(b as isize) as *mut ::core::ffi::c_void);
            }
            b += 1;
        }
    }
    free(OLPexp as *mut ::core::ffi::c_void);
    if CGlobals::Solver == 2 as ::core::ffi::c_int {
        'port_c_scope_11404: {
            'port_c_scope_11405: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_11438: {
                        'port_c_scope_11439: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_11455: {
                                    free(*(*k_op.offset(i as isize)).offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(*k_op.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(k_op as *mut ::core::ffi::c_void);
            free(T_KGrids1 as *mut ::core::ffi::c_void);
            free(T_KGrids2 as *mut ::core::ffi::c_void);
            free(T_KGrids3 as *mut ::core::ffi::c_void);
        }
    }
}
unsafe extern "C" fn Generate_win(
    mut k_op: *mut *mut *mut ::core::ffi::c_int,
    mut k2k: *mut *mut *mut ::core::ffi::c_int,
    mut T_KGrids1: *mut ::core::ffi::c_double,
    mut T_KGrids2: *mut ::core::ffi::c_double,
    mut T_KGrids3: *mut ::core::ffi::c_double,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinsize: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ia: ::core::ffi::c_int = 0;
    let mut ja: ::core::ffi::c_int = 0;
    let mut ka: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut ika: ::core::ffi::c_int = 0;
    let mut itmp: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut sign: ::core::ffi::c_double = 0.;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut fname: [::core::ffi::c_char; 500] = [0; 500];
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        spinsize = 1 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        spinsize = 2 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        spinsize = 1 as ::core::ffi::c_int;
    }
    'port_c_scope_12425: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_12429: {
                if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                    'port_c_scope_13896: {
                        sprintf(
                            &raw mut fname as *mut ::core::ffi::c_char,
                            b"%s%s_%d.win\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                            spin,
                        );
                    }
                } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                    'port_c_scope_13899: {
                        sprintf(
                            &raw mut fname as *mut ::core::ffi::c_char,
                            b"%s%s.win\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                        );
                    }
                }
                fp = fopen(
                    &raw mut fname as *mut ::core::ffi::c_char,
                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if !fp.is_null() {
                    'port_c_scope_12433: {
                        setvbuf(
                            fp,
                            &raw mut buf as *mut ::core::ffi::c_char,
                            _IOFBF,
                            fp_bsize as size_t,
                        );
                        fprintf(
                            fp,
                            b"num_bands %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            CGlobals::Num_KS_states_CWF,
                        );
                        fprintf(
                            fp,
                            b"num_wann %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            CGlobals::TNum_CWFs,
                        );
                        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fprintf(
                            fp,
                            b"!spinors T\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fprintf(
                            fp,
                            b"dis_num_iter 0\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"num_iter 0\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fprintf(
                            fp,
                            b"bands_plot T\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"bands_num_points 200\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"bands_plot_format gnuplot\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fprintf(
                            fp,
                            b"!restart = plot\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fprintf(
                            fp,
                            b"!kpath = .true.\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"!kpath_task = bands\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"!kpath_num_points = 200\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"!kpath_bands_colour = none\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fprintf(
                            fp,
                            b"begin kpoint_path\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        'port_c_scope_12476: {
                            i = 1 as ::core::ffi::c_int;
                            while i <= CGlobals::Band_Nkpath {
                                'port_c_scope_13601: {
                                    fprintf(
                                        fp,
                                        b"  %s %lf %lf %lf  %s %lf %lf %lf\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        *(*CGlobals::Band_kname.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(3 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::Band_kname.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(3 as ::core::ffi::c_int as isize),
                                    );
                                }
                                i += 1;
                            }
                        }
                        fprintf(
                            fp,
                            b"end kpoint_path\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fprintf(
                            fp,
                            b"!For POSTW90 (Berry Module)\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"berry = T                  # default = F\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"berry_task = sc            # kubo|ahc|morb|shc|sc\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"berry_kmesh = 100 100 100\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"!berry_curv_adpt_kmesh = 3          # when berry_task = ahc|shc (default = 1)\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"!berry_curv_adpt_kmesh_thresh =     # when berry_task = ahc|shc (default = 100)\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fprintf(
                            fp,
                            b"fermi_energy = 0.0         # default = 0.0 (or, top of VB energy in the case of a semiconductor)\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"!fermi_energy_min  = -3.0\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"!fermi_energy_max  =  3.0\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"!fermi_energy_step =  0.1  # default = 0.01\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fprintf(
                            fp,
                            b"kubo_freq_min = 0.0      # for computing optical conductivity, JDOS, ac SHC, shift current conductivity\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"kubo_freq_max = 10.0\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"kubo_freq_step = 0.01    # for getting smooth spectrum (default = 0.01)\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"kubo_adpt_smr = T\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"!kubo_adpt_smr = F        # default = T\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"!kubo_smr_fixed_en_width = 0.04  # default = 0\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"!scissors_shift =        # default = 0 i.e., no scissors shift applied.\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"!num_valence_bands =     # no default value\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fprintf(
                            fp,
                            b"sc_eta = 0.040           # default = 0.04\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"sc_phase_conv = 2\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fprintf(
                            fp,
                            b"begin unit_cell_cart\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(fp, b"Ang\n\0" as *const u8 as *const ::core::ffi::c_char);
                        'port_c_scope_12505: {
                            i = 1 as ::core::ffi::c_int;
                            while i <= 3 as ::core::ffi::c_int {
                                'port_c_scope_13336: {
                                    fprintf(
                                        fp,
                                        b"  %18.12f %18.12f %18.12f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        CGlobals::tv[i as usize][1 as ::core::ffi::c_int as usize]
                                            * BohrR,
                                        CGlobals::tv[i as usize][2 as ::core::ffi::c_int as usize]
                                            * BohrR,
                                        CGlobals::tv[i as usize][3 as ::core::ffi::c_int as usize]
                                            * BohrR,
                                    );
                                }
                                i += 1;
                            }
                        }
                        fprintf(
                            fp,
                            b"end unit_cell_cart\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fprintf(
                            fp,
                            b"begin atoms_frac\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        'port_c_scope_12509: {
                            Gc_AN = 1 as ::core::ffi::c_int;
                            while Gc_AN <= CGlobals::atomnum {
                                'port_c_scope_13003: {
                                    Cxyz[1 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                                        .offset(Gc_AN as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                                    Cxyz[2 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                                        .offset(Gc_AN as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                                    Cxyz[3 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                                        .offset(Gc_AN as isize))
                                    .offset(3 as ::core::ffi::c_int as isize);
                                    *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                        .offset(1 as ::core::ffi::c_int as isize) = Dot_Product(
                                        &raw mut Cxyz as *mut ::core::ffi::c_double,
                                        &raw mut *(&raw mut CGlobals::rtv
                                            as *mut [::core::ffi::c_double; 4])
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                    ) * 0.5f64
                                        / PI;
                                    *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                        .offset(2 as ::core::ffi::c_int as isize) = Dot_Product(
                                        &raw mut Cxyz as *mut ::core::ffi::c_double,
                                        &raw mut *(&raw mut CGlobals::rtv
                                            as *mut [::core::ffi::c_double; 4])
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                    ) * 0.5f64
                                        / PI;
                                    *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                        .offset(3 as ::core::ffi::c_int as isize) = Dot_Product(
                                        &raw mut Cxyz as *mut ::core::ffi::c_double,
                                        &raw mut *(&raw mut CGlobals::rtv
                                            as *mut [::core::ffi::c_double; 4])
                                            .offset(3 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                    ) * 0.5f64
                                        / PI;
                                    'port_c_scope_13010: {
                                        i = 1 as ::core::ffi::c_int;
                                        while i <= 3 as ::core::ffi::c_int {
                                            'port_c_scope_13066: {
                                                itmp = *(*CGlobals::Cell_Gxyz
                                                    .offset(Gc_AN as isize))
                                                .offset(i as isize)
                                                    as ::core::ffi::c_int;
                                                if 1.0f64
                                                    < *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                                        .offset(i as isize)
                                                {
                                                    'port_c_scope_13070: {
                                                        *(*CGlobals::Cell_Gxyz
                                                            .offset(Gc_AN as isize))
                                                        .offset(i as isize) = fabs(
                                                            *(*CGlobals::Cell_Gxyz
                                                                .offset(Gc_AN as isize))
                                                            .offset(i as isize)
                                                                - itmp as ::core::ffi::c_double,
                                                        );
                                                    }
                                                } else if *(*CGlobals::Cell_Gxyz
                                                    .offset(Gc_AN as isize))
                                                .offset(i as isize)
                                                    < -1.0e-13f64
                                                {
                                                    'port_c_scope_13073: {
                                                        *(*CGlobals::Cell_Gxyz
                                                            .offset(Gc_AN as isize))
                                                        .offset(i as isize) = fabs(
                                                            *(*CGlobals::Cell_Gxyz
                                                                .offset(Gc_AN as isize))
                                                            .offset(i as isize)
                                                                + (abs(itmp)
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as ::core::ffi::c_double,
                                                        );
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                    k = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    fprintf(
                                        fp,
                                        b" %4s %18.14f %18.14f %18.14f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        *CGlobals::SpeName.offset(k as isize),
                                        *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                            .offset(3 as ::core::ffi::c_int as isize),
                                    );
                                }
                                Gc_AN += 1;
                            }
                        }
                        fprintf(
                            fp,
                            b"end atoms_frac\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fprintf(
                            fp,
                            b"mp_grid %d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            CGlobals::Kspace_grid1,
                            CGlobals::Kspace_grid2,
                            CGlobals::Kspace_grid3,
                        );
                        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fprintf(
                            fp,
                            b"begin_kpoints\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                            'port_c_scope_12534: {
                                ik = 0 as ::core::ffi::c_int;
                                'port_c_scope_12637: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::Kspace_grid1 {
                                        'port_c_scope_12641: {
                                            'port_c_scope_12642: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < CGlobals::Kspace_grid2 {
                                                    'port_c_scope_12646: {
                                                        'port_c_scope_12647: {
                                                            k = 0 as ::core::ffi::c_int;
                                                            while k < CGlobals::Kspace_grid3 {
                                                                'port_c_scope_12651: {
                                                                    representative_ijk(
                                                                        i,
                                                                        j,
                                                                        k,
                                                                        CGlobals::Kspace_grid1,
                                                                        CGlobals::Kspace_grid2,
                                                                        CGlobals::Kspace_grid3,
                                                                        k_op,
                                                                        &raw mut ia,
                                                                        &raw mut ja,
                                                                        &raw mut ka,
                                                                    );
                                                                    ika = *(*(*k2k
                                                                        .offset(ia as isize))
                                                                    .offset(ja as isize))
                                                                    .offset(ka as isize);
                                                                    if *(*(*k_op
                                                                        .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize)
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_12740: {
                                                                            sign = -1.0f64;
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_12741: {
                                                                            sign = 1.0f64;
                                                                        }
                                                                    }
                                                                    k1 = sign
                                                                        * *T_KGrids1
                                                                            .offset(ika as isize);
                                                                    k2 = sign
                                                                        * *T_KGrids2
                                                                            .offset(ika as isize);
                                                                    k3 = sign
                                                                        * *T_KGrids3
                                                                            .offset(ika as isize);
                                                                    if k1 < 0.0f64 {
                                                                        k1 += 1.0f64;
                                                                    }
                                                                    if k2 < 0.0f64 {
                                                                        k2 += 1.0f64;
                                                                    }
                                                                    if k3 < 0.0f64 {
                                                                        k3 += 1.0f64;
                                                                    }
                                                                    fprintf(
                                                                        fp,
                                                                        b"%16.12f %16.12f %16.12f\n\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        k1,
                                                                        k2,
                                                                        k3,
                                                                    );
                                                                    ik += 1;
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
                            }
                        } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                            'port_c_scope_12537: {
                                ik = 0 as ::core::ffi::c_int;
                                'port_c_scope_12539: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::Kspace_grid1 {
                                        'port_c_scope_12543: {
                                            'port_c_scope_12544: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < CGlobals::Kspace_grid2 {
                                                    'port_c_scope_12548: {
                                                        'port_c_scope_12549: {
                                                            k = 0 as ::core::ffi::c_int;
                                                            while k < CGlobals::Kspace_grid3 {
                                                                'port_c_scope_12553: {
                                                                    ika = *(*(*k2k
                                                                        .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize);
                                                                    fprintf(
                                                                        fp,
                                                                        b"%18.14f %18.14f %18.14f\n\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        *T_KGrids1.offset(ika as isize),
                                                                        *T_KGrids2.offset(ika as isize),
                                                                        *T_KGrids3.offset(ika as isize),
                                                                    );
                                                                    ik += 1;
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
                            }
                        }
                        fprintf(
                            fp,
                            b"end_kpoints\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fclose(fp);
                    }
                } else {
                    'port_c_scope_12434: {
                        printf(
                            b"Failure of saving %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut fname as *mut ::core::ffi::c_char,
                        );
                        fflush(CGlobals::stdout);
                        CGlobals::error_counter += 1;
                    }
                }
            }
            spin += 1;
        }
    };
}
unsafe extern "C" fn Generate_eig_Col(
    mut k_op: *mut *mut *mut ::core::ffi::c_int,
    mut k2k: *mut *mut *mut ::core::ffi::c_int,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut jj: ::core::ffi::c_int = 0;
    let mut kk: ::core::ffi::c_int = 0;
    let mut ik_file: ::core::ffi::c_int = 0;
    let mut fname: [::core::ffi::c_char; 500] = [0; 500];
    let mut fn_eval: [::core::ffi::c_char; 500] = [0; 500];
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_eval: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    eval = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::Num_KS_states_CWF as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_14296: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_14308: {
                sprintf(
                    &raw mut fname as *mut ::core::ffi::c_char,
                    b"%s%s_%d.eig\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    spin,
                );
                fp = fopen(
                    &raw mut fname as *mut ::core::ffi::c_char,
                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if !fp.is_null() {
                    'port_c_scope_14312: {
                        setvbuf(
                            fp,
                            &raw mut buf as *mut ::core::ffi::c_char,
                            _IOFBF,
                            fp_bsize as size_t,
                        );
                        ik = 0 as ::core::ffi::c_int;
                        'port_c_scope_14334: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::Kspace_grid1 {
                                'port_c_scope_14345: {
                                    'port_c_scope_14346: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::Kspace_grid2 {
                                            'port_c_scope_14350: {
                                                'port_c_scope_14351: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < CGlobals::Kspace_grid3 {
                                                        'port_c_scope_14355: {
                                                            representative_ijk(
                                                                i,
                                                                j,
                                                                k,
                                                                CGlobals::Kspace_grid1,
                                                                CGlobals::Kspace_grid2,
                                                                CGlobals::Kspace_grid3,
                                                                k_op,
                                                                &raw mut ii,
                                                                &raw mut jj,
                                                                &raw mut kk,
                                                            );
                                                            ik_file = *(*(*k2k
                                                                .offset(ii as isize))
                                                            .offset(jj as isize))
                                                            .offset(kk as isize);
                                                            sprintf(
                                                                &raw mut fn_eval
                                                                    as *mut ::core::ffi::c_char,
                                                                b"%s%s_evec/eval_%d_%d\0"
                                                                    as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                &raw mut CGlobals::filepath
                                                                    as *mut ::core::ffi::c_char,
                                                                &raw mut CGlobals::filename
                                                                    as *mut ::core::ffi::c_char,
                                                                spin,
                                                                ik_file,
                                                            );
                                                            fp_eval = fopen(
                                                                &raw mut fn_eval
                                                                    as *mut ::core::ffi::c_char,
                                                                b"rb\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                            )
                                                                as *mut FILE;
                                                            if !fp_eval.is_null() {
                                                                'port_c_scope_14365: {
                                                                    fread(
                                                                        eval as *mut ::core::ffi::c_void,
                                                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                        CGlobals::Num_KS_states_CWF as size_t,
                                                                        fp_eval,
                                                                    );
                                                                    'port_c_scope_14386: {
                                                                        m = 0 as ::core::ffi::c_int;
                                                                        while m < CGlobals::Num_KS_states_CWF
                                                                        {
                                                                            'port_c_scope_14397: {
                                                                                fprintf(
                                                                                    fp,
                                                                                    b"%5d %5d %22.14f\n\0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    m + 1 as ::core::ffi::c_int,
                                                                                    ik + 1 as ::core::ffi::c_int,
                                                                                    (*eval.offset(m as isize) - CGlobals::ChemP) * eV2Hartree,
                                                                                );
                                                                            }
                                                                            m += 1;
                                                                        }
                                                                    }
                                                                    fclose(fp_eval);
                                                                }
                                                            } else {
                                                                'port_c_scope_14366: {
                                                                    printf(
                                                                        b"Failure of reading %s\n\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        &raw mut fn_eval as *mut ::core::ffi::c_char,
                                                                    );
                                                                    fflush(CGlobals::stdout);
                                                                    CGlobals::error_counter += 1;
                                                                }
                                                            }
                                                            ik += 1;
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
                        fclose(fp);
                    }
                } else {
                    'port_c_scope_14313: {
                        printf(
                            b"Failure of saving %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut fname as *mut ::core::ffi::c_char,
                        );
                        fflush(CGlobals::stdout);
                        CGlobals::error_counter += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    free(eval as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Generate_eig_NC(
    mut k_op: *mut *mut *mut ::core::ffi::c_int,
    mut k2k: *mut *mut *mut ::core::ffi::c_int,
) {
    let mut m: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut jj: ::core::ffi::c_int = 0;
    let mut kk: ::core::ffi::c_int = 0;
    let mut ik_file: ::core::ffi::c_int = 0;
    let mut fname: [::core::ffi::c_char; 500] = [0; 500];
    let mut fn_eval: [::core::ffi::c_char; 500] = [0; 500];
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_eval: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    eval = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::Num_KS_states_CWF as size_t),
    ) as *mut ::core::ffi::c_double;
    sprintf(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"%s%s.eig\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
    );
    fp = fopen(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if !fp.is_null() {
        'port_c_scope_14011: {
            setvbuf(
                fp,
                &raw mut buf as *mut ::core::ffi::c_char,
                _IOFBF,
                fp_bsize as size_t,
            );
            ik = 0 as ::core::ffi::c_int;
            'port_c_scope_14033: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_14044: {
                        'port_c_scope_14045: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_14049: {
                                    'port_c_scope_14050: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::Kspace_grid3 {
                                            'port_c_scope_14054: {
                                                ik_file = *(*(*k2k.offset(i as isize))
                                                    .offset(j as isize))
                                                .offset(k as isize);
                                                sprintf(
                                                    &raw mut fn_eval as *mut ::core::ffi::c_char,
                                                    b"%s%s_evec/eval_%d\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut CGlobals::filepath
                                                        as *mut ::core::ffi::c_char,
                                                    &raw mut CGlobals::filename
                                                        as *mut ::core::ffi::c_char,
                                                    ik_file,
                                                );
                                                fp_eval = fopen(
                                                    &raw mut fn_eval as *mut ::core::ffi::c_char,
                                                    b"rb\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                )
                                                    as *mut FILE;
                                                if !fp_eval.is_null() {
                                                    'port_c_scope_14063: {
                                                        fread(
                                                            eval as *mut ::core::ffi::c_void,
                                                            ::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t,
                                                            CGlobals::Num_KS_states_CWF as size_t,
                                                            fp_eval,
                                                        );
                                                        'port_c_scope_14085: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::Num_KS_states_CWF {
                                                                'port_c_scope_14096: {
                                                                    fprintf(
                                                                        fp,
                                                                        b"%5d %5d %22.14f\n\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        m + 1 as ::core::ffi::c_int,
                                                                        ik + 1 as ::core::ffi::c_int,
                                                                        (*eval.offset(m as isize) - CGlobals::ChemP) * eV2Hartree,
                                                                    );
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                        fclose(fp_eval);
                                                    }
                                                } else {
                                                    'port_c_scope_14064: {
                                                        printf(
                                                            b"Failure of reading %s\n\0"
                                                                as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut fn_eval
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                        fflush(CGlobals::stdout);
                                                        CGlobals::error_counter += 1;
                                                    }
                                                }
                                                ik += 1;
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
            fclose(fp);
        }
    } else {
        'port_c_scope_14012: {
            printf(
                b"Failure of saving %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname as *mut ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            CGlobals::error_counter += 1;
        }
    }
    free(eval as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Generate_mmn_Col(
    mut OLPexp_1D: *mut *mut dcomplex,
    mut k_op: *mut *mut *mut ::core::ffi::c_int,
    mut k2k: *mut *mut *mut ::core::ffi::c_int,
    mut T_KGrids1: *mut ::core::ffi::c_double,
    mut T_KGrids2: *mut ::core::ffi::c_double,
    mut T_KGrids3: *mut ::core::ffi::c_double,
    mut order_GA: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut ika: ::core::ffi::c_int = 0;
    let mut ikb: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut jj: ::core::ffi::c_int = 0;
    let mut kk: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;
    let mut Tknum: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut M: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut K: ::core::ffi::c_int = 0;
    let mut sign1: ::core::ffi::c_int = 0;
    let mut sign2: ::core::ffi::c_int = 0;
    let mut ia: ::core::ffi::c_int = 0;
    let mut ja: ::core::ffi::c_int = 0;
    let mut ka: ::core::ffi::c_int = 0;
    let mut ib: ::core::ffi::c_int = 0;
    let mut jb: ::core::ffi::c_int = 0;
    let mut kb: ::core::ffi::c_int = 0;
    let mut iorb: ::core::ffi::c_int = 0;
    let mut jorb: ::core::ffi::c_int = 0;
    let mut idx: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut ik_s: ::core::ffi::c_int = 0;
    let mut ik_e: ::core::ffi::c_int = 0;
    let mut g1: ::core::ffi::c_int = 0;
    let mut g2: ::core::ffi::c_int = 0;
    let mut g3: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut b1: ::core::ffi::c_double = 0.;
    let mut b2: ::core::ffi::c_double = 0.;
    let mut b3: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut Ca: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Cb: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut S: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WORK: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Mbin: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut alpha: dcomplex = dcomplex {
        r: 1.0f64,
        i: 0.0f64,
    };
    let mut beta: dcomplex = dcomplex {
        r: 0.0f64,
        i: 0.0f64,
    };
    let mut fname_bin: [::core::ffi::c_char; 500] = [0; 500];
    let mut fna: [::core::ffi::c_char; 500] = [0; 500];
    let mut fnb: [::core::ffi::c_char; 500] = [0; 500];
    let mut fname: [::core::ffi::c_char; 500] = [0; 500];
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_bin: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fpa: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fpb: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    Ca = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::TNum_PAOs as size_t)
            .wrapping_mul(CGlobals::TNum_PAOs as size_t),
    ) as *mut dcomplex;
    Cb = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::TNum_PAOs as size_t)
            .wrapping_mul(CGlobals::TNum_PAOs as size_t),
    ) as *mut dcomplex;
    S = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::TNum_PAOs as size_t)
            .wrapping_mul(CGlobals::TNum_PAOs as size_t),
    ) as *mut dcomplex;
    WORK = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::TNum_PAOs as size_t)
            .wrapping_mul(CGlobals::TNum_PAOs as size_t),
    ) as *mut dcomplex;
    Tknum = CGlobals::Kspace_grid1 * CGlobals::Kspace_grid2 * CGlobals::Kspace_grid3;
    ik_s = (myid as ::core::ffi::c_longlong * Tknum as ::core::ffi::c_longlong
        / numprocs as ::core::ffi::c_longlong) as ::core::ffi::c_int;
    ik_e = ((myid + 1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
        * Tknum as ::core::ffi::c_longlong
        / numprocs as ::core::ffi::c_longlong) as ::core::ffi::c_int;
    'port_c_scope_16581: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_17198: {
                if myid == Host_ID {
                    'port_c_scope_18427: {
                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fflush(CGlobals::stdout);
                    }
                }
                'port_c_scope_17200: {
                    ik = ik_s;
                    while ik < ik_e {
                        'port_c_scope_17204: {
                            if myid == Host_ID {
                                'port_c_scope_18387: {
                                    printf(
                                        b"  Calculating Mmnk spin=%2d %2d/%d\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        spin,
                                        ik,
                                        ik_e - ik_s - 1 as ::core::ffi::c_int,
                                    );
                                    fflush(CGlobals::stdout);
                                }
                            }
                            sprintf(
                                &raw mut fname_bin as *mut ::core::ffi::c_char,
                                b"%s%s_evec/mmnbin_%d_%d\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                spin,
                                ik,
                            );
                            fp_bin = fopen(
                                &raw mut fname_bin as *mut ::core::ffi::c_char,
                                b"wb\0" as *const u8 as *const ::core::ffi::c_char,
                            ) as *mut FILE;
                            if !fp_bin.is_null() {
                                'port_c_scope_17209: {
                                    i = ik / (CGlobals::Kspace_grid2 * CGlobals::Kspace_grid3);
                                    j = (ik - i * CGlobals::Kspace_grid2 * CGlobals::Kspace_grid3)
                                        / CGlobals::Kspace_grid3;
                                    k = ik
                                        - i * CGlobals::Kspace_grid2 * CGlobals::Kspace_grid3
                                        - j * CGlobals::Kspace_grid3;
                                    representative_ijk(
                                        i,
                                        j,
                                        k,
                                        CGlobals::Kspace_grid1,
                                        CGlobals::Kspace_grid2,
                                        CGlobals::Kspace_grid3,
                                        k_op,
                                        &raw mut ia,
                                        &raw mut ja,
                                        &raw mut ka,
                                    );
                                    ika = *(*(*k2k.offset(ia as isize)).offset(ja as isize))
                                        .offset(ka as isize);
                                    if *(*(*k_op.offset(i as isize)).offset(j as isize))
                                        .offset(k as isize)
                                        == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_18241: {
                                            sign1 = -(1 as ::core::ffi::c_int);
                                        }
                                    } else {
                                        'port_c_scope_18242: {
                                            sign1 = 1 as ::core::ffi::c_int;
                                        }
                                    }
                                    k1 = sign1 as ::core::ffi::c_double
                                        * *T_KGrids1.offset(ika as isize);
                                    k2 = sign1 as ::core::ffi::c_double
                                        * *T_KGrids2.offset(ika as isize);
                                    k3 = sign1 as ::core::ffi::c_double
                                        * *T_KGrids3.offset(ika as isize);
                                    sprintf(
                                        &raw mut fna as *mut ::core::ffi::c_char,
                                        b"%s%s_evec/evec_%d_%d\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                        spin,
                                        ika,
                                    );
                                    fpa = fopen(
                                        &raw mut fna as *mut ::core::ffi::c_char,
                                        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) as *mut FILE;
                                    if !fpa.is_null() {
                                        'port_c_scope_17246: {
                                            fread(
                                                Ca as *mut ::core::ffi::c_void,
                                                ::core::mem::size_of::<dcomplex>() as size_t,
                                                (CGlobals::Num_KS_states_CWF * CGlobals::TNum_PAOs)
                                                    as size_t,
                                                fpa,
                                            );
                                            if sign1 == 1 as ::core::ffi::c_int {
                                                'port_c_scope_18122: {
                                                    'port_c_scope_18123: {
                                                        p = 0 as ::core::ffi::c_int;
                                                        while p < CGlobals::Num_KS_states_CWF
                                                            * CGlobals::TNum_PAOs
                                                        {
                                                            (*Ca.offset(p as isize)).i =
                                                                -(*Ca.offset(p as isize)).i;
                                                            p += 1;
                                                        }
                                                    }
                                                }
                                            }
                                            'port_c_scope_17268: {
                                                b = 0 as ::core::ffi::c_int;
                                                while b < CGlobals::tot_bvector {
                                                    'port_c_scope_17279: {
                                                        b1 = *(*CGlobals::frac_bv
                                                            .offset(b as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize);
                                                        b2 = *(*CGlobals::frac_bv
                                                            .offset(b as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                                        b3 = *(*CGlobals::frac_bv
                                                            .offset(b as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                                        ii = ((i + *(*CGlobals::frac_bv_int
                                                            .offset(b as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                            % CGlobals::Kspace_grid1
                                                            + CGlobals::Kspace_grid1)
                                                            % CGlobals::Kspace_grid1;
                                                        jj = ((j + *(*CGlobals::frac_bv_int
                                                            .offset(b as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                            % CGlobals::Kspace_grid2
                                                            + CGlobals::Kspace_grid2)
                                                            % CGlobals::Kspace_grid2;
                                                        kk = ((k + *(*CGlobals::frac_bv_int
                                                            .offset(b as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                            % CGlobals::Kspace_grid3
                                                            + CGlobals::Kspace_grid3)
                                                            % CGlobals::Kspace_grid3;
                                                        representative_ijk(
                                                            ii,
                                                            jj,
                                                            kk,
                                                            CGlobals::Kspace_grid1,
                                                            CGlobals::Kspace_grid2,
                                                            CGlobals::Kspace_grid3,
                                                            k_op,
                                                            &raw mut ib,
                                                            &raw mut jb,
                                                            &raw mut kb,
                                                        );
                                                        ikb = *(*(*k2k.offset(ib as isize))
                                                            .offset(jb as isize))
                                                        .offset(kb as isize);
                                                        if *(*(*k_op.offset(ii as isize))
                                                            .offset(jj as isize))
                                                        .offset(kk as isize)
                                                            == 0 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_17937: {
                                                                sign2 = -(1 as ::core::ffi::c_int);
                                                            }
                                                        } else {
                                                            'port_c_scope_17938: {
                                                                sign2 = 1 as ::core::ffi::c_int;
                                                            }
                                                        }
                                                        sprintf(
                                                            &raw mut fnb
                                                                as *mut ::core::ffi::c_char,
                                                            b"%s%s_evec/evec_%d_%d\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut CGlobals::filepath
                                                                as *mut ::core::ffi::c_char,
                                                            &raw mut CGlobals::filename
                                                                as *mut ::core::ffi::c_char,
                                                            spin,
                                                            ikb,
                                                        );
                                                        fpb = fopen(
                                                            &raw mut fnb
                                                                as *mut ::core::ffi::c_char,
                                                            b"rb\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        )
                                                            as *mut FILE;
                                                        if !fpb.is_null() {
                                                            'port_c_scope_17292: {
                                                                fread(
                                                                    Cb as *mut ::core::ffi::c_void,
                                                                    ::core::mem::size_of::<dcomplex>(
                                                                    )
                                                                        as size_t,
                                                                    (CGlobals::Num_KS_states_CWF
                                                                        * CGlobals::TNum_PAOs)
                                                                        as size_t,
                                                                    fpb,
                                                                );
                                                                if sign2
                                                                    == -(1 as ::core::ffi::c_int)
                                                                {
                                                                    'port_c_scope_17854: {
                                                                        'port_c_scope_17855: {
                                                                            p = 0 as ::core::ffi::c_int;
                                                                            while p
                                                                                < CGlobals::Num_KS_states_CWF
                                                                                    * CGlobals::TNum_PAOs
                                                                            {
                                                                                (*Cb.offset(
                                                                                    p as isize,
                                                                                ))
                                                                                .i = -(*Cb.offset(
                                                                                    p as isize,
                                                                                ))
                                                                                .i;
                                                                                p += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                'port_c_scope_17314: {
                                                                    p = 0 as ::core::ffi::c_int;
                                                                    while p < CGlobals::TNum_PAOs
                                                                        * CGlobals::TNum_PAOs
                                                                    {
                                                                        *S.offset(p as isize) =
                                                                            Complex(0.0f64, 0.0f64);
                                                                        p += 1;
                                                                    }
                                                                }
                                                                idx = 0 as ::core::ffi::c_int;
                                                                'port_c_scope_17316: {
                                                                    AN = 1 as ::core::ffi::c_int;
                                                                    while AN <= CGlobals::atomnum {
                                                                        'port_c_scope_17451: {
                                                                            GA_AN = *order_GA
                                                                                .offset(
                                                                                    AN as isize,
                                                                                );
                                                                            wanA = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    GA_AN as isize,
                                                                                );
                                                                            tnoA = *CGlobals::Spe_Total_CNO
                                                                                .offset(
                                                                                    wanA as isize,
                                                                                );
                                                                            Anum = *MP.offset(GA_AN as isize) - 1 as ::core::ffi::c_int;
                                                                            'port_c_scope_17456: {
                                                                                LB_AN = 0 as ::core::ffi::c_int;
                                                                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                                                    'port_c_scope_17460: {
                                                                                        GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                                                                            .offset(LB_AN as isize);
                                                                                        Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                                                                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                                                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                                                        Bnum = *MP.offset(GB_AN as isize) - 1 as ::core::ffi::c_int;
                                                                                        l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize);
                                                                                        l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize);
                                                                                        l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                                                            .offset(3 as ::core::ffi::c_int as isize);
                                                                                        kRn = (k1 + b1) * l1 as ::core::ffi::c_double
                                                                                            + (k2 + b2) * l2 as ::core::ffi::c_double
                                                                                            + (k3 + b3) * l3 as ::core::ffi::c_double;
                                                                                        si = sin(2.0f64 * PI * kRn);
                                                                                        co = cos(2.0f64 * PI * kRn);
                                                                                        'port_c_scope_17472: {
                                                                                            iorb = 0 as ::core::ffi::c_int;
                                                                                            while iorb < tnoA {
                                                                                                'port_c_scope_17476: {
                                                                                                    ig = Anum + iorb;
                                                                                                    'port_c_scope_17478: {
                                                                                                        jorb = 0 as ::core::ffi::c_int;
                                                                                                        while jorb < tnoB {
                                                                                                            'port_c_scope_17482: {
                                                                                                                jg = Bnum + jorb;
                                                                                                                (*S.offset((jg * CGlobals::TNum_PAOs + ig) as isize)).r
                                                                                                                    += (*(*OLPexp_1D.offset(b as isize)).offset(idx as isize)).r
                                                                                                                        * co
                                                                                                                        - (*(*OLPexp_1D.offset(b as isize)).offset(idx as isize)).i
                                                                                                                            * si;
                                                                                                                (*S.offset((jg * CGlobals::TNum_PAOs + ig) as isize)).i
                                                                                                                    += (*(*OLPexp_1D.offset(b as isize)).offset(idx as isize)).r
                                                                                                                        * si
                                                                                                                        + (*(*OLPexp_1D.offset(b as isize)).offset(idx as isize)).i
                                                                                                                            * co;
                                                                                                                idx += 1;
                                                                                                            }
                                                                                                            jorb += 1;
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                                iorb += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    LB_AN += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        AN += 1;
                                                                    }
                                                                }
                                                                M = CGlobals::Num_KS_states_CWF;
                                                                N = CGlobals::TNum_PAOs;
                                                                K = CGlobals::TNum_PAOs;
                                                                zgemm_(
                                                                    b"T\0" as *const u8 as *const ::core::ffi::c_char
                                                                        as *mut ::core::ffi::c_char,
                                                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                        as *mut ::core::ffi::c_char,
                                                                    &raw mut M,
                                                                    &raw mut N,
                                                                    &raw mut K,
                                                                    &raw mut alpha,
                                                                    Ca,
                                                                    &raw mut K,
                                                                    S,
                                                                    &raw mut K,
                                                                    &raw mut beta,
                                                                    WORK,
                                                                    &raw mut M,
                                                                );
                                                                M = CGlobals::Num_KS_states_CWF;
                                                                N = CGlobals::Num_KS_states_CWF;
                                                                K = CGlobals::TNum_PAOs;
                                                                zgemm_(
                                                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                        as *mut ::core::ffi::c_char,
                                                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                        as *mut ::core::ffi::c_char,
                                                                    &raw mut M,
                                                                    &raw mut N,
                                                                    &raw mut K,
                                                                    &raw mut alpha,
                                                                    WORK,
                                                                    &raw mut M,
                                                                    Cb,
                                                                    &raw mut K,
                                                                    &raw mut beta,
                                                                    S,
                                                                    &raw mut M,
                                                                );
                                                                fwrite(
                                                                    S as *const ::core::ffi::c_void,
                                                                    ::core::mem::size_of::<dcomplex>() as size_t,
                                                                    (CGlobals::Num_KS_states_CWF * CGlobals::Num_KS_states_CWF) as size_t,
                                                                    fp_bin,
                                                                );
                                                                fclose(fpb);
                                                            }
                                                        } else {
                                                            'port_c_scope_17293: {
                                                                printf(
                                                                    b"Failure of reading %s\n\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    &raw mut fnb as *mut ::core::ffi::c_char,
                                                                );
                                                                fflush(CGlobals::stdout);
                                                                CGlobals::error_counter += 1;
                                                            }
                                                        }
                                                    }
                                                    b += 1;
                                                }
                                            }
                                            fclose(fpa);
                                        }
                                    } else {
                                        'port_c_scope_17247: {
                                            printf(
                                                b"Failure of reading %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut fna as *mut ::core::ffi::c_char,
                                            );
                                            fflush(CGlobals::stdout);
                                            CGlobals::error_counter += 1;
                                        }
                                    }
                                    fclose(fp_bin);
                                }
                            } else {
                                'port_c_scope_17210: {
                                    printf(
                                        b"Failure of saving %s\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut fname_bin as *mut ::core::ffi::c_char,
                                    );
                                    fflush(CGlobals::stdout);
                                    CGlobals::error_counter += 1;
                                }
                            }
                        }
                        ik += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    free(Ca as *mut ::core::ffi::c_void);
    free(Cb as *mut ::core::ffi::c_void);
    free(S as *mut ::core::ffi::c_void);
    free(WORK as *mut ::core::ffi::c_void);
    Mbin = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::tot_bvector as size_t)
            .wrapping_mul(CGlobals::Num_KS_states_CWF as size_t)
            .wrapping_mul(CGlobals::Num_KS_states_CWF as size_t),
    ) as *mut dcomplex;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == Host_ID {
        'port_c_scope_16598: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"  Merging all files to a single .mmn file.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            'port_c_scope_16602: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_16606: {
                        sprintf(
                            &raw mut fname as *mut ::core::ffi::c_char,
                            b"%s%s_%d.mmn\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                            spin,
                        );
                        fp = fopen(
                            &raw mut fname as *mut ::core::ffi::c_char,
                            b"w\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        if !fp.is_null() {
                            'port_c_scope_16610: {
                                setvbuf(
                                    fp,
                                    &raw mut buf as *mut ::core::ffi::c_char,
                                    _IOFBF,
                                    fp_bsize as size_t,
                                );
                                fprintf(
                                    fp,
                                    b"2nd line: BANDNUM, KPTNUM, NUMB, Nexts: KPTNUM x NUMBband elements block\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                                fprintf(
                                    fp,
                                    b"%d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    CGlobals::Num_KS_states_CWF,
                                    Tknum,
                                    CGlobals::tot_bvector,
                                );
                                'port_c_scope_16633: {
                                    ik = 0 as ::core::ffi::c_int;
                                    while ik < Tknum {
                                        'port_c_scope_16644: {
                                            i = ik
                                                / (CGlobals::Kspace_grid2 * CGlobals::Kspace_grid3);
                                            j = (ik
                                                - i * CGlobals::Kspace_grid2
                                                    * CGlobals::Kspace_grid3)
                                                / CGlobals::Kspace_grid3;
                                            k = ik
                                                - i * CGlobals::Kspace_grid2
                                                    * CGlobals::Kspace_grid3
                                                - j * CGlobals::Kspace_grid3;
                                            sprintf(
                                                &raw mut fname_bin as *mut ::core::ffi::c_char,
                                                b"%s%s_evec/mmnbin_%d_%d\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut CGlobals::filepath
                                                    as *mut ::core::ffi::c_char,
                                                &raw mut CGlobals::filename
                                                    as *mut ::core::ffi::c_char,
                                                spin,
                                                ik,
                                            );
                                            fp_bin = fopen(
                                                &raw mut fname_bin as *mut ::core::ffi::c_char,
                                                b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                                            )
                                                as *mut FILE;
                                            if !fp_bin.is_null() {
                                                'port_c_scope_16651: {
                                                    fread(
                                                        Mbin as *mut ::core::ffi::c_void,
                                                        ::core::mem::size_of::<dcomplex>()
                                                            as size_t,
                                                        (CGlobals::tot_bvector
                                                            * CGlobals::Num_KS_states_CWF
                                                            * CGlobals::Num_KS_states_CWF)
                                                            as size_t,
                                                        fp_bin,
                                                    );
                                                    p = 0 as ::core::ffi::c_int;
                                                    'port_c_scope_16673: {
                                                        b = 0 as ::core::ffi::c_int;
                                                        while b < CGlobals::tot_bvector {
                                                            'port_c_scope_16684: {
                                                                ii = ((i
                                                                    + *(*CGlobals::frac_bv_int
                                                                        .offset(b as isize))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    % CGlobals::Kspace_grid1
                                                                    + CGlobals::Kspace_grid1)
                                                                    % CGlobals::Kspace_grid1;
                                                                jj = ((j
                                                                    + *(*CGlobals::frac_bv_int
                                                                        .offset(b as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    % CGlobals::Kspace_grid2
                                                                    + CGlobals::Kspace_grid2)
                                                                    % CGlobals::Kspace_grid2;
                                                                kk = ((k
                                                                    + *(*CGlobals::frac_bv_int
                                                                        .offset(b as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    % CGlobals::Kspace_grid3
                                                                    + CGlobals::Kspace_grid3)
                                                                    % CGlobals::Kspace_grid3;
                                                                ikb = ii
                                                                    * CGlobals::Kspace_grid2
                                                                    * CGlobals::Kspace_grid3
                                                                    + jj * CGlobals::Kspace_grid3
                                                                    + kk;
                                                                g1 =
                                                                    (i + *(*CGlobals::frac_bv_int
                                                                        .offset(b as isize))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) - ii)
                                                                        / CGlobals::Kspace_grid1;
                                                                g2 =
                                                                    (j + *(*CGlobals::frac_bv_int
                                                                        .offset(b as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) - jj)
                                                                        / CGlobals::Kspace_grid2;
                                                                g3 =
                                                                    (k + *(*CGlobals::frac_bv_int
                                                                        .offset(b as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) - kk)
                                                                        / CGlobals::Kspace_grid3;
                                                                fprintf(
                                                                    fp,
                                                                    b"%d %d  %d %d %d\n\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    ik + 1 as ::core::ffi::c_int,
                                                                    ikb + 1 as ::core::ffi::c_int,
                                                                    g1,
                                                                    g2,
                                                                    g3,
                                                                );
                                                                'port_c_scope_16693: {
                                                                    n = 0 as ::core::ffi::c_int;
                                                                    while n < CGlobals::Num_KS_states_CWF {
                                                                        'port_c_scope_16697: {
                                                                            'port_c_scope_16698: {
                                                                                m = 0 as ::core::ffi::c_int;
                                                                                while m < CGlobals::Num_KS_states_CWF {
                                                                                    'port_c_scope_16702: {
                                                                                        fprintf(
                                                                                            fp,
                                                                                            b" %22.14f %22.14f\n\0" as *const u8
                                                                                                as *const ::core::ffi::c_char,
                                                                                            (*Mbin.offset(p as isize)).r,
                                                                                            (*Mbin.offset(p as isize)).i,
                                                                                        );
                                                                                        p += 1;
                                                                                    }
                                                                                    m += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        n += 1;
                                                                    }
                                                                }
                                                            }
                                                            b += 1;
                                                        }
                                                    }
                                                    fclose(fp_bin);
                                                }
                                            } else {
                                                'port_c_scope_16652: {
                                                    printf(
                                                        b"Failure of reading %s\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        &raw mut fname_bin
                                                            as *mut ::core::ffi::c_char,
                                                    );
                                                    fflush(CGlobals::stdout);
                                                    CGlobals::error_counter += 1;
                                                }
                                            }
                                        }
                                        ik += 1;
                                    }
                                }
                                fclose(fp);
                            }
                        } else {
                            'port_c_scope_16611: {
                                printf(
                                    b"Failure of saving %s\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut fname as *mut ::core::ffi::c_char,
                                );
                                fflush(CGlobals::stdout);
                                CGlobals::error_counter += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
        }
    }
    free(Mbin as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Generate_mmn_NC(
    mut OLPexp_1D: *mut *mut dcomplex,
    mut k_op: *mut *mut *mut ::core::ffi::c_int,
    mut k2k: *mut *mut *mut ::core::ffi::c_int,
    mut T_KGrids1: *mut ::core::ffi::c_double,
    mut T_KGrids2: *mut ::core::ffi::c_double,
    mut T_KGrids3: *mut ::core::ffi::c_double,
    mut order_GA: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
) {
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut ika: ::core::ffi::c_int = 0;
    let mut ikb: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut jj: ::core::ffi::c_int = 0;
    let mut kk: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;
    let mut Tknum: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut M: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut K: ::core::ffi::c_int = 0;
    let mut ib: ::core::ffi::c_int = 0;
    let mut jb: ::core::ffi::c_int = 0;
    let mut kb: ::core::ffi::c_int = 0;
    let mut iorb: ::core::ffi::c_int = 0;
    let mut jorb: ::core::ffi::c_int = 0;
    let mut idx: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut ik_s: ::core::ffi::c_int = 0;
    let mut ik_e: ::core::ffi::c_int = 0;
    let mut g1: ::core::ffi::c_int = 0;
    let mut g2: ::core::ffi::c_int = 0;
    let mut g3: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut b1: ::core::ffi::c_double = 0.;
    let mut b2: ::core::ffi::c_double = 0.;
    let mut b3: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut Ca: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Cb: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut S: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WORK: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Mbin: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut alpha: dcomplex = dcomplex {
        r: 1.0f64,
        i: 0.0f64,
    };
    let mut beta: dcomplex = dcomplex {
        r: 0.0f64,
        i: 0.0f64,
    };
    let mut fname_bin: [::core::ffi::c_char; 500] = [0; 500];
    let mut fna: [::core::ffi::c_char; 500] = [0; 500];
    let mut fnb: [::core::ffi::c_char; 500] = [0; 500];
    let mut fname: [::core::ffi::c_char; 500] = [0; 500];
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_bin: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fpa: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fpb: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    Ca = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::TNum_PAOs2 as size_t)
            .wrapping_mul(CGlobals::TNum_PAOs2 as size_t),
    ) as *mut dcomplex;
    Cb = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::TNum_PAOs2 as size_t)
            .wrapping_mul(CGlobals::TNum_PAOs2 as size_t),
    ) as *mut dcomplex;
    S = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::TNum_PAOs2 as size_t)
            .wrapping_mul(CGlobals::TNum_PAOs2 as size_t),
    ) as *mut dcomplex;
    WORK = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::TNum_PAOs2 as size_t)
            .wrapping_mul(CGlobals::TNum_PAOs2 as size_t),
    ) as *mut dcomplex;
    Tknum = CGlobals::Kspace_grid1 * CGlobals::Kspace_grid2 * CGlobals::Kspace_grid3;
    ik_s = (myid as ::core::ffi::c_longlong * Tknum as ::core::ffi::c_longlong
        / numprocs as ::core::ffi::c_longlong) as ::core::ffi::c_int;
    ik_e = ((myid + 1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
        * Tknum as ::core::ffi::c_longlong
        / numprocs as ::core::ffi::c_longlong) as ::core::ffi::c_int;
    'port_c_scope_14674: {
        ik = ik_s;
        while ik < ik_e {
            'port_c_scope_15275: {
                if myid == Host_ID {
                    'port_c_scope_16366: {
                        printf(
                            b"  Calculating Mmnk %2d/%d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            ik,
                            ik_e - ik_s - 1 as ::core::ffi::c_int,
                        );
                        fflush(CGlobals::stdout);
                    }
                }
                sprintf(
                    &raw mut fname_bin as *mut ::core::ffi::c_char,
                    b"%s%s_evec/mmnbin_%d\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    ik,
                );
                fp_bin = fopen(
                    &raw mut fname_bin as *mut ::core::ffi::c_char,
                    b"wb\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if !fp_bin.is_null() {
                    'port_c_scope_15280: {
                        i = ik / (CGlobals::Kspace_grid2 * CGlobals::Kspace_grid3);
                        j = (ik - i * CGlobals::Kspace_grid2 * CGlobals::Kspace_grid3)
                            / CGlobals::Kspace_grid3;
                        k = ik
                            - i * CGlobals::Kspace_grid2 * CGlobals::Kspace_grid3
                            - j * CGlobals::Kspace_grid3;
                        ika = *(*(*k2k.offset(i as isize)).offset(j as isize)).offset(k as isize);
                        k1 = *T_KGrids1.offset(ika as isize);
                        k2 = *T_KGrids2.offset(ika as isize);
                        k3 = *T_KGrids3.offset(ika as isize);
                        sprintf(
                            &raw mut fna as *mut ::core::ffi::c_char,
                            b"%s%s_evec/evec_%d\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                            ika,
                        );
                        fpa = fopen(
                            &raw mut fna as *mut ::core::ffi::c_char,
                            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        if !fpa.is_null() {
                            'port_c_scope_15315: {
                                fread(
                                    Ca as *mut ::core::ffi::c_void,
                                    ::core::mem::size_of::<dcomplex>() as size_t,
                                    (CGlobals::Num_KS_states_CWF * CGlobals::TNum_PAOs2) as size_t,
                                    fpa,
                                );
                                'port_c_scope_15336: {
                                    p = 0 as ::core::ffi::c_int;
                                    while p < CGlobals::Num_KS_states_CWF * CGlobals::TNum_PAOs2 {
                                        (*Ca.offset(p as isize)).i = -(*Ca.offset(p as isize)).i;
                                        p += 1;
                                    }
                                }
                                'port_c_scope_15337: {
                                    b = 0 as ::core::ffi::c_int;
                                    while b < CGlobals::tot_bvector {
                                        'port_c_scope_15348: {
                                            b1 = *(*CGlobals::frac_bv.offset(b as isize))
                                                .offset(0 as ::core::ffi::c_int as isize);
                                            b2 = *(*CGlobals::frac_bv.offset(b as isize))
                                                .offset(1 as ::core::ffi::c_int as isize);
                                            b3 = *(*CGlobals::frac_bv.offset(b as isize))
                                                .offset(2 as ::core::ffi::c_int as isize);
                                            ii = ((i + *(*CGlobals::frac_bv_int
                                                .offset(b as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                                % CGlobals::Kspace_grid1
                                                + CGlobals::Kspace_grid1)
                                                % CGlobals::Kspace_grid1;
                                            jj = ((j + *(*CGlobals::frac_bv_int
                                                .offset(b as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                                % CGlobals::Kspace_grid2
                                                + CGlobals::Kspace_grid2)
                                                % CGlobals::Kspace_grid2;
                                            kk = ((k + *(*CGlobals::frac_bv_int
                                                .offset(b as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                                % CGlobals::Kspace_grid3
                                                + CGlobals::Kspace_grid3)
                                                % CGlobals::Kspace_grid3;
                                            ikb = *(*(*k2k.offset(ii as isize))
                                                .offset(jj as isize))
                                            .offset(kk as isize);
                                            sprintf(
                                                &raw mut fnb as *mut ::core::ffi::c_char,
                                                b"%s%s_evec/evec_%d\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut CGlobals::filepath
                                                    as *mut ::core::ffi::c_char,
                                                &raw mut CGlobals::filename
                                                    as *mut ::core::ffi::c_char,
                                                ikb,
                                            );
                                            fpb = fopen(
                                                &raw mut fnb as *mut ::core::ffi::c_char,
                                                b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                                            )
                                                as *mut FILE;
                                            if !fpb.is_null() {
                                                'port_c_scope_15359: {
                                                    fread(
                                                        Cb as *mut ::core::ffi::c_void,
                                                        ::core::mem::size_of::<dcomplex>()
                                                            as size_t,
                                                        (CGlobals::Num_KS_states_CWF
                                                            * CGlobals::TNum_PAOs2)
                                                            as size_t,
                                                        fpb,
                                                    );
                                                    'port_c_scope_15380: {
                                                        p = 0 as ::core::ffi::c_int;
                                                        while p < CGlobals::TNum_PAOs2
                                                            * CGlobals::TNum_PAOs2
                                                        {
                                                            *S.offset(p as isize) =
                                                                Complex(0.0f64, 0.0f64);
                                                            p += 1;
                                                        }
                                                    }
                                                    idx = 0 as ::core::ffi::c_int;
                                                    'port_c_scope_15382: {
                                                        AN = 1 as ::core::ffi::c_int;
                                                        while AN <= CGlobals::atomnum {
                                                            'port_c_scope_15595: {
                                                                GA_AN =
                                                                    *order_GA.offset(AN as isize);
                                                                wanA = *CGlobals::WhatSpecies
                                                                    .offset(GA_AN as isize);
                                                                tnoA = *CGlobals::Spe_Total_CNO
                                                                    .offset(wanA as isize);
                                                                Anum = *MP.offset(GA_AN as isize)
                                                                    - 1 as ::core::ffi::c_int;
                                                                'port_c_scope_15600: {
                                                                    LB_AN = 0 as ::core::ffi::c_int;
                                                                    while LB_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(GA_AN as isize)
                                                                    {
                                                                        'port_c_scope_15604: {
                                                                            GB_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    GA_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    LB_AN as isize,
                                                                                );
                                                                            Rn = *(*CGlobals::ncn
                                                                                .offset(
                                                                                    GA_AN as isize,
                                                                                ))
                                                                            .offset(LB_AN as isize);
                                                                            wanB = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    GB_AN as isize,
                                                                                );
                                                                            tnoB = *CGlobals::Spe_Total_CNO
                                                                                .offset(
                                                                                    wanB as isize,
                                                                                );
                                                                            Bnum = *MP.offset(GB_AN as isize) - 1 as ::core::ffi::c_int;
                                                                            l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize);
                                                                            l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize);
                                                                            l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                                                .offset(3 as ::core::ffi::c_int as isize);
                                                                            kRn = (k1 + b1) * l1 as ::core::ffi::c_double
                                                                                + (k2 + b2) * l2 as ::core::ffi::c_double
                                                                                + (k3 + b3) * l3 as ::core::ffi::c_double;
                                                                            si = sin(2.0f64
                                                                                * PI
                                                                                * kRn);
                                                                            co = cos(2.0f64
                                                                                * PI
                                                                                * kRn);
                                                                            'port_c_scope_15616: {
                                                                                iorb = 0 as ::core::ffi::c_int;
                                                                                while iorb < tnoA {
                                                                                    'port_c_scope_15620: {
                                                                                        ig = Anum
                                                                                            + iorb;
                                                                                        'port_c_scope_15622: {
                                                                                            jorb = 0 as ::core::ffi::c_int;
                                                                                            while jorb < tnoB {
                                                                                                'port_c_scope_15626: {
                                                                                                    jg = Bnum + jorb;
                                                                                                    (*S.offset((jg * CGlobals::TNum_PAOs2 + ig) as isize)).r
                                                                                                        += (*(*OLPexp_1D.offset(b as isize)).offset(idx as isize)).r
                                                                                                            * co
                                                                                                            - (*(*OLPexp_1D.offset(b as isize)).offset(idx as isize)).i
                                                                                                                * si;
                                                                                                    (*S.offset((jg * CGlobals::TNum_PAOs2 + ig) as isize)).i
                                                                                                        += (*(*OLPexp_1D.offset(b as isize)).offset(idx as isize)).r
                                                                                                            * si
                                                                                                            + (*(*OLPexp_1D.offset(b as isize)).offset(idx as isize)).i
                                                                                                                * co;
                                                                                                    idx += 1;
                                                                                                }
                                                                                                jorb += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    iorb += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        LB_AN += 1;
                                                                    }
                                                                }
                                                            }
                                                            AN += 1;
                                                        }
                                                    }
                                                    'port_c_scope_15383: {
                                                        jorb = 0 as ::core::ffi::c_int;
                                                        while jorb < CGlobals::TNum_PAOs {
                                                            'port_c_scope_15536: {
                                                                'port_c_scope_15537: {
                                                                    iorb = 0 as ::core::ffi::c_int;
                                                                    while iorb < CGlobals::TNum_PAOs
                                                                    {
                                                                        'port_c_scope_15541: {
                                                                            *S.offset(
                                                                                ((jorb + CGlobals::TNum_PAOs)
                                                                                    * CGlobals::TNum_PAOs2
                                                                                    + iorb
                                                                                    + CGlobals::TNum_PAOs)
                                                                                    as isize,
                                                                            ) = *S.offset(
                                                                                (jorb * CGlobals::TNum_PAOs2
                                                                                    + iorb)
                                                                                    as isize,
                                                                            );
                                                                        }
                                                                        iorb += 1;
                                                                    }
                                                                }
                                                            }
                                                            jorb += 1;
                                                        }
                                                    }
                                                    M = CGlobals::Num_KS_states_CWF;
                                                    N = CGlobals::TNum_PAOs2;
                                                    K = CGlobals::TNum_PAOs2;
                                                    zgemm_(
                                                        b"T\0" as *const u8
                                                            as *const ::core::ffi::c_char
                                                            as *mut ::core::ffi::c_char,
                                                        b"N\0" as *const u8
                                                            as *const ::core::ffi::c_char
                                                            as *mut ::core::ffi::c_char,
                                                        &raw mut M,
                                                        &raw mut N,
                                                        &raw mut K,
                                                        &raw mut alpha,
                                                        Ca,
                                                        &raw mut K,
                                                        S,
                                                        &raw mut K,
                                                        &raw mut beta,
                                                        WORK,
                                                        &raw mut M,
                                                    );
                                                    M = CGlobals::Num_KS_states_CWF;
                                                    N = CGlobals::Num_KS_states_CWF;
                                                    K = CGlobals::TNum_PAOs2;
                                                    zgemm_(
                                                        b"N\0" as *const u8
                                                            as *const ::core::ffi::c_char
                                                            as *mut ::core::ffi::c_char,
                                                        b"N\0" as *const u8
                                                            as *const ::core::ffi::c_char
                                                            as *mut ::core::ffi::c_char,
                                                        &raw mut M,
                                                        &raw mut N,
                                                        &raw mut K,
                                                        &raw mut alpha,
                                                        WORK,
                                                        &raw mut M,
                                                        Cb,
                                                        &raw mut K,
                                                        &raw mut beta,
                                                        S,
                                                        &raw mut M,
                                                    );
                                                    fwrite(
                                                        S as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<dcomplex>()
                                                            as size_t,
                                                        (CGlobals::Num_KS_states_CWF
                                                            * CGlobals::Num_KS_states_CWF)
                                                            as size_t,
                                                        fp_bin,
                                                    );
                                                    fclose(fpb);
                                                }
                                            } else {
                                                'port_c_scope_15360: {
                                                    printf(
                                                        b"Failure of reading %s\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        &raw mut fnb as *mut ::core::ffi::c_char,
                                                    );
                                                    fflush(CGlobals::stdout);
                                                    CGlobals::error_counter += 1;
                                                }
                                            }
                                        }
                                        b += 1;
                                    }
                                }
                                fclose(fpa);
                            }
                        } else {
                            'port_c_scope_15316: {
                                printf(
                                    b"Failure of reading %s\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut fna as *mut ::core::ffi::c_char,
                                );
                                fflush(CGlobals::stdout);
                                CGlobals::error_counter += 1;
                            }
                        }
                        fclose(fp_bin);
                    }
                } else {
                    'port_c_scope_15281: {
                        printf(
                            b"Failure of saving %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut fname_bin as *mut ::core::ffi::c_char,
                        );
                        fflush(CGlobals::stdout);
                        CGlobals::error_counter += 1;
                    }
                }
            }
            ik += 1;
        }
    }
    free(Ca as *mut ::core::ffi::c_void);
    free(Cb as *mut ::core::ffi::c_void);
    free(S as *mut ::core::ffi::c_void);
    free(WORK as *mut ::core::ffi::c_void);
    Mbin = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::tot_bvector as size_t)
            .wrapping_mul(CGlobals::Num_KS_states_CWF as size_t)
            .wrapping_mul(CGlobals::Num_KS_states_CWF as size_t),
    ) as *mut dcomplex;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == Host_ID {
        'port_c_scope_14691: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"  Merging all files to a single .mmn file.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            sprintf(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"%s%s.mmn\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp = fopen(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp.is_null() {
                'port_c_scope_14698: {
                    setvbuf(
                        fp,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    fprintf(
                        fp,
                        b"2nd line: BANDNUM, KPTNUM, NUMB, Nexts: KPTNUM x NUMBband elements block\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"%d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::Num_KS_states_CWF,
                        Tknum,
                        CGlobals::tot_bvector,
                    );
                    'port_c_scope_14721: {
                        ik = 0 as ::core::ffi::c_int;
                        while ik < Tknum {
                            'port_c_scope_14732: {
                                i = ik / (CGlobals::Kspace_grid2 * CGlobals::Kspace_grid3);
                                j = (ik - i * CGlobals::Kspace_grid2 * CGlobals::Kspace_grid3)
                                    / CGlobals::Kspace_grid3;
                                k = ik
                                    - i * CGlobals::Kspace_grid2 * CGlobals::Kspace_grid3
                                    - j * CGlobals::Kspace_grid3;
                                sprintf(
                                    &raw mut fname_bin as *mut ::core::ffi::c_char,
                                    b"%s%s_evec/mmnbin_%d\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                    ik,
                                );
                                fp_bin = fopen(
                                    &raw mut fname_bin as *mut ::core::ffi::c_char,
                                    b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                if !fp_bin.is_null() {
                                    'port_c_scope_14739: {
                                        fread(
                                            Mbin as *mut ::core::ffi::c_void,
                                            ::core::mem::size_of::<dcomplex>() as size_t,
                                            (CGlobals::tot_bvector
                                                * CGlobals::Num_KS_states_CWF
                                                * CGlobals::Num_KS_states_CWF)
                                                as size_t,
                                            fp_bin,
                                        );
                                        p = 0 as ::core::ffi::c_int;
                                        'port_c_scope_14761: {
                                            b = 0 as ::core::ffi::c_int;
                                            while b < CGlobals::tot_bvector {
                                                'port_c_scope_14772: {
                                                    ii = ((i + *(*CGlobals::frac_bv_int
                                                        .offset(b as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                        % CGlobals::Kspace_grid1
                                                        + CGlobals::Kspace_grid1)
                                                        % CGlobals::Kspace_grid1;
                                                    jj = ((j + *(*CGlobals::frac_bv_int
                                                        .offset(b as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                        % CGlobals::Kspace_grid2
                                                        + CGlobals::Kspace_grid2)
                                                        % CGlobals::Kspace_grid2;
                                                    kk = ((k + *(*CGlobals::frac_bv_int
                                                        .offset(b as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                        % CGlobals::Kspace_grid3
                                                        + CGlobals::Kspace_grid3)
                                                        % CGlobals::Kspace_grid3;
                                                    ikb = ii
                                                        * CGlobals::Kspace_grid2
                                                        * CGlobals::Kspace_grid3
                                                        + jj * CGlobals::Kspace_grid3
                                                        + kk;
                                                    g1 = (i + *(*CGlobals::frac_bv_int
                                                        .offset(b as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                        - ii)
                                                        / CGlobals::Kspace_grid1;
                                                    g2 = (j + *(*CGlobals::frac_bv_int
                                                        .offset(b as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                        - jj)
                                                        / CGlobals::Kspace_grid2;
                                                    g3 = (k + *(*CGlobals::frac_bv_int
                                                        .offset(b as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                        - kk)
                                                        / CGlobals::Kspace_grid3;
                                                    fprintf(
                                                        fp,
                                                        b"%d %d  %d %d %d\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        ik + 1 as ::core::ffi::c_int,
                                                        ikb + 1 as ::core::ffi::c_int,
                                                        g1,
                                                        g2,
                                                        g3,
                                                    );
                                                    'port_c_scope_14781: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < CGlobals::Num_KS_states_CWF {
                                                            'port_c_scope_14785: {
                                                                'port_c_scope_14786: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < CGlobals::Num_KS_states_CWF {
                                                                        'port_c_scope_14790: {
                                                                            fprintf(
                                                                                fp,
                                                                                b" %22.14f %22.14f\n\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                (*Mbin.offset(p as isize)).r,
                                                                                (*Mbin.offset(p as isize)).i,
                                                                            );
                                                                            p += 1;
                                                                        }
                                                                        m += 1;
                                                                    }
                                                                }
                                                            }
                                                            n += 1;
                                                        }
                                                    }
                                                }
                                                b += 1;
                                            }
                                        }
                                        fclose(fp_bin);
                                    }
                                } else {
                                    'port_c_scope_14740: {
                                        printf(
                                            b"Failure of reading %s\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            &raw mut fname_bin as *mut ::core::ffi::c_char,
                                        );
                                        fflush(CGlobals::stdout);
                                        CGlobals::error_counter += 1;
                                    }
                                }
                            }
                            ik += 1;
                        }
                    }
                    fclose(fp);
                }
            } else {
                'port_c_scope_14699: {
                    printf(
                        b"Failure of saving %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut fname as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    CGlobals::error_counter += 1;
                }
            }
        }
    }
    free(Mbin as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Generate_amn_Col(
    mut k_op: *mut *mut *mut ::core::ffi::c_int,
    mut k2k: *mut *mut *mut ::core::ffi::c_int,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut jj: ::core::ffi::c_int = 0;
    let mut kk: ::core::ffi::c_int = 0;
    let mut ik_file: ::core::ffi::c_int = 0;
    let mut Tknum: ::core::ffi::c_int = 0;
    let mut sign: ::core::ffi::c_double = 0.;
    let mut fname: [::core::ffi::c_char; 500] = [0; 500];
    let mut fn_pm: [::core::ffi::c_char; 500] = [0; 500];
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut Amnk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_pm: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_21375: {
            printf(b"  Making the .amn file\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
        }
    }
    Tknum = CGlobals::Kspace_grid1 * CGlobals::Kspace_grid2 * CGlobals::Kspace_grid3;
    Amnk = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::Num_KS_states_CWF as size_t)
            .wrapping_mul(CGlobals::TNum_CWFs as size_t),
    ) as *mut dcomplex;
    'port_c_scope_20957: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_20969: {
                sprintf(
                    &raw mut fname as *mut ::core::ffi::c_char,
                    b"%s%s_%d.amn\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    spin,
                );
                fp = fopen(
                    &raw mut fname as *mut ::core::ffi::c_char,
                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if !fp.is_null() {
                    'port_c_scope_20973: {
                        setvbuf(
                            fp,
                            &raw mut buf as *mut ::core::ffi::c_char,
                            _IOFBF,
                            fp_bsize as size_t,
                        );
                        fprintf(
                            fp,
                            b"2nd line: BANDNUM, KPTNUM, WANNUM, Nexts: band, wan, k, ReAmn, ImAmn\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp,
                            b"%d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            CGlobals::Num_KS_states_CWF,
                            Tknum,
                            CGlobals::TNum_CWFs,
                        );
                        ik = 0 as ::core::ffi::c_int;
                        'port_c_scope_20997: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::Kspace_grid1 {
                                'port_c_scope_21008: {
                                    'port_c_scope_21009: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::Kspace_grid2 {
                                            'port_c_scope_21013: {
                                                'port_c_scope_21014: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < CGlobals::Kspace_grid3 {
                                                        'port_c_scope_21018: {
                                                            representative_ijk(
                                                                i,
                                                                j,
                                                                k,
                                                                CGlobals::Kspace_grid1,
                                                                CGlobals::Kspace_grid2,
                                                                CGlobals::Kspace_grid3,
                                                                k_op,
                                                                &raw mut ii,
                                                                &raw mut jj,
                                                                &raw mut kk,
                                                            );
                                                            ik_file = *(*(*k2k
                                                                .offset(ii as isize))
                                                            .offset(jj as isize))
                                                            .offset(kk as isize);
                                                            if *(*(*k_op.offset(i as isize))
                                                                .offset(j as isize))
                                                            .offset(k as isize)
                                                                == 0 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_21183: {
                                                                    sign = -1.0f64;
                                                                }
                                                            } else {
                                                                'port_c_scope_21184: {
                                                                    sign = 1.0f64;
                                                                }
                                                            }
                                                            sprintf(
                                                                &raw mut fn_pm
                                                                    as *mut ::core::ffi::c_char,
                                                                b"%s%s_evec/pm_%d_%d\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                &raw mut CGlobals::filepath
                                                                    as *mut ::core::ffi::c_char,
                                                                &raw mut CGlobals::filename
                                                                    as *mut ::core::ffi::c_char,
                                                                spin,
                                                                ik_file,
                                                            );
                                                            fp_pm = fopen(
                                                                &raw mut fn_pm
                                                                    as *mut ::core::ffi::c_char,
                                                                b"rb\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                            )
                                                                as *mut FILE;
                                                            if !fp_pm.is_null() {
                                                                'port_c_scope_21029: {
                                                                    fread(
                                                                        Amnk as *mut ::core::ffi::c_void,
                                                                        ::core::mem::size_of::<dcomplex>() as size_t,
                                                                        (CGlobals::Num_KS_states_CWF * CGlobals::TNum_CWFs) as size_t,
                                                                        fp_pm,
                                                                    );
                                                                    'port_c_scope_21050: {
                                                                        n = 0 as ::core::ffi::c_int;
                                                                        while n
                                                                            < CGlobals::TNum_CWFs
                                                                        {
                                                                            'port_c_scope_21061: {
                                                                                'port_c_scope_21062: {
                                                                                    m = 0 as ::core::ffi::c_int;
                                                                                    while m < CGlobals::Num_KS_states_CWF {
                                                                                        'port_c_scope_21066: {
                                                                                            fprintf(
                                                                                                fp,
                                                                                                b"%5d %5d %5d %22.14f %22.14f\n\0" as *const u8
                                                                                                    as *const ::core::ffi::c_char,
                                                                                                m + 1 as ::core::ffi::c_int,
                                                                                                n + 1 as ::core::ffi::c_int,
                                                                                                ik + 1 as ::core::ffi::c_int,
                                                                                                (*Amnk.offset((m * CGlobals::TNum_CWFs + n) as isize)).r,
                                                                                                sign * (*Amnk.offset((m * CGlobals::TNum_CWFs + n) as isize)).i,
                                                                                            );
                                                                                        }
                                                                                        m += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            n += 1;
                                                                        }
                                                                    }
                                                                    fclose(fp_pm);
                                                                }
                                                            } else {
                                                                'port_c_scope_21030: {
                                                                    printf(
                                                                        b"Failure of reading %s\n\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        &raw mut fn_pm as *mut ::core::ffi::c_char,
                                                                    );
                                                                    fflush(CGlobals::stdout);
                                                                    CGlobals::error_counter += 1;
                                                                }
                                                            }
                                                            ik += 1;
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
                        fclose(fp);
                    }
                } else {
                    'port_c_scope_20974: {
                        printf(
                            b"Failure of saving %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut fname as *mut ::core::ffi::c_char,
                        );
                        fflush(CGlobals::stdout);
                        CGlobals::error_counter += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    free(Amnk as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Generate_amn_NC(
    mut k_op: *mut *mut *mut ::core::ffi::c_int,
    mut k2k: *mut *mut *mut ::core::ffi::c_int,
) {
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ik_file: ::core::ffi::c_int = 0;
    let mut Tknum: ::core::ffi::c_int = 0;
    let mut fname: [::core::ffi::c_char; 500] = [0; 500];
    let mut fn_pm: [::core::ffi::c_char; 500] = [0; 500];
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut Amnk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_pm: *mut FILE = ::core::ptr::null_mut::<FILE>();
    Tknum = CGlobals::Kspace_grid1 * CGlobals::Kspace_grid2 * CGlobals::Kspace_grid3;
    Amnk = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::Num_KS_states_CWF as size_t)
            .wrapping_mul(CGlobals::TNum_CWFs as size_t),
    ) as *mut dcomplex;
    sprintf(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"%s%s.amn\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
    );
    fp = fopen(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if !fp.is_null() {
        'port_c_scope_20600: {
            setvbuf(
                fp,
                &raw mut buf as *mut ::core::ffi::c_char,
                _IOFBF,
                fp_bsize as size_t,
            );
            fprintf(
                fp,
                b"2nd line: BANDNUM, KPTNUM, WANNUM, Nexts: band, wan, k, ReAmn, ImAmn\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"%d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Num_KS_states_CWF,
                Tknum,
                CGlobals::TNum_CWFs,
            );
            ik = 0 as ::core::ffi::c_int;
            'port_c_scope_20624: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_20635: {
                        'port_c_scope_20636: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_20640: {
                                    'port_c_scope_20641: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::Kspace_grid3 {
                                            'port_c_scope_20645: {
                                                ik_file = *(*(*k2k.offset(i as isize))
                                                    .offset(j as isize))
                                                .offset(k as isize);
                                                sprintf(
                                                    &raw mut fn_pm as *mut ::core::ffi::c_char,
                                                    b"%s%s_evec/pm_%d\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut CGlobals::filepath
                                                        as *mut ::core::ffi::c_char,
                                                    &raw mut CGlobals::filename
                                                        as *mut ::core::ffi::c_char,
                                                    ik_file,
                                                );
                                                fp_pm = fopen(
                                                    &raw mut fn_pm as *mut ::core::ffi::c_char,
                                                    b"rb\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                )
                                                    as *mut FILE;
                                                if !fp_pm.is_null() {
                                                    'port_c_scope_20654: {
                                                        fread(
                                                            Amnk as *mut ::core::ffi::c_void,
                                                            ::core::mem::size_of::<dcomplex>()
                                                                as size_t,
                                                            (CGlobals::Num_KS_states_CWF
                                                                * CGlobals::TNum_CWFs)
                                                                as size_t,
                                                            fp_pm,
                                                        );
                                                        'port_c_scope_20675: {
                                                            n = 0 as ::core::ffi::c_int;
                                                            while n < CGlobals::TNum_CWFs {
                                                                'port_c_scope_20686: {
                                                                    'port_c_scope_20687: {
                                                                        m = 0 as ::core::ffi::c_int;
                                                                        while m < CGlobals::Num_KS_states_CWF
                                                                        {
                                                                            'port_c_scope_20691: {
                                                                                fprintf(
                                                                                    fp,
                                                                                    b"%5d %5d %5d %22.14f %22.14f\n\0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    m + 1 as ::core::ffi::c_int,
                                                                                    n + 1 as ::core::ffi::c_int,
                                                                                    ik + 1 as ::core::ffi::c_int,
                                                                                    (*Amnk.offset((m * CGlobals::TNum_CWFs + n) as isize)).r,
                                                                                    (*Amnk.offset((m * CGlobals::TNum_CWFs + n) as isize)).i,
                                                                                );
                                                                            }
                                                                            m += 1;
                                                                        }
                                                                    }
                                                                }
                                                                n += 1;
                                                            }
                                                        }
                                                        fclose(fp_pm);
                                                    }
                                                } else {
                                                    'port_c_scope_20655: {
                                                        printf(
                                                            b"Failure of reading %s\n\0"
                                                                as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut fn_pm
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                        fflush(CGlobals::stdout);
                                                        CGlobals::error_counter += 1;
                                                    }
                                                }
                                                ik += 1;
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
            fclose(fp);
        }
    } else {
        'port_c_scope_20601: {
            printf(
                b"Failure of saving %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname as *mut ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            CGlobals::error_counter += 1;
        }
    }
    free(Amnk as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn representative_ijk(
    mut i0: ::core::ffi::c_int,
    mut j0: ::core::ffi::c_int,
    mut k0: ::core::ffi::c_int,
    mut Ni: ::core::ffi::c_int,
    mut Nj: ::core::ffi::c_int,
    mut Nk: ::core::ffi::c_int,
    mut k_op: *mut *mut *mut ::core::ffi::c_int,
    mut i: *mut ::core::ffi::c_int,
    mut j: *mut ::core::ffi::c_int,
    mut k: *mut ::core::ffi::c_int,
) {
    if *(*(*k_op.offset(i0 as isize)).offset(j0 as isize)).offset(k0 as isize)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_12825: {
            *i = mirror_index(i0, Ni);
            *j = mirror_index(j0, Nj);
            *k = mirror_index(k0, Nk);
        }
    } else {
        'port_c_scope_12826: {
            *i = i0;
            *j = j0;
            *k = k0;
        }
    };
}
unsafe extern "C" fn mirror_index(
    mut a: ::core::ffi::c_int,
    mut N: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return if a == 0 as ::core::ffi::c_int || 2 as ::core::ffi::c_int * a == N {
        a
    } else {
        N - a
    };
}
unsafe extern "C" fn Calc_OLPexp(
    mut OLPexp: *mut *mut *mut *mut *mut dcomplex,
    mut OLPexp_1D: *mut *mut dcomplex,
    mut MP: *mut ::core::ffi::c_int,
    mut order_GA: *mut ::core::ffi::c_int,
    mut My_NZeros: *mut ::core::ffi::c_int,
    mut SP_NZeros: *mut ::core::ffi::c_int,
    mut SP_Atoms: *mut ::core::ffi::c_int,
) {
    let mut time0: ::core::ffi::c_double = 0.;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut NO0: ::core::ffi::c_int = 0;
    let mut NO1: ::core::ffi::c_int = 0;
    let mut size_OLPexp: ::core::ffi::c_int = 0;
    let mut TNO1: ::core::ffi::c_int = 0;
    let mut TNO2: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut Rnh: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut NumC: [::core::ffi::c_int; 4] = [0; 4];
    let mut Nc: ::core::ffi::c_int = 0;
    let mut GNc: ::core::ffi::c_int = 0;
    let mut GRc: ::core::ffi::c_int = 0;
    let mut Nog: ::core::ffi::c_int = 0;
    let mut Nh: ::core::ffi::c_int = 0;
    let mut MN: ::core::ffi::c_int = 0;
    let mut XC_P_switch: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut mbdotr: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Tmp_Vec: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_Orbs_Grid: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ctmp: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ChiV: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut tmp_ChiV: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut tmp_OLPexp: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    Tmp_Vec = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[8 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    ChiV = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_18623: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_20453: {
                let fresh9 = &raw mut *ChiV.offset(i as isize);
                *fresh9 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[11 as ::core::ffi::c_int as usize] as size_t,
                )) as *mut dcomplex;
            }
            i += 1;
        }
    }
    tmp_ChiV = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    tmp_Orbs_Grid = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_OLPexp = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_18627: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_20377: {
                let fresh10 = &raw mut *tmp_OLPexp.offset(i as isize);
                *fresh10 =
                    malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    )) as *mut dcomplex;
            }
            i += 1;
        }
    }
    'port_c_scope_18628: {
        b = 0 as ::core::ffi::c_int;
        while b < CGlobals::tot_bvector {
            'port_c_scope_19591: {
                'port_c_scope_19592: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_19596: {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            NO0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                            'port_c_scope_19600: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NO0 {
                                    'port_c_scope_20085: {
                                        'port_c_scope_20086: {
                                            Nc = 0 as ::core::ffi::c_int;
                                            while Nc < *CGlobals::GridN_Atom.offset(Gc_AN as isize)
                                            {
                                                'port_c_scope_20090: {
                                                    GNc = *(*CGlobals::GridListAtom
                                                        .offset(Mc_AN as isize))
                                                    .offset(Nc as isize);
                                                    GRc = *(*CGlobals::CellListAtom
                                                        .offset(Mc_AN as isize))
                                                    .offset(Nc as isize);
                                                    Get_Grid_XYZ(
                                                        GNc,
                                                        &raw mut Cxyz as *mut ::core::ffi::c_double,
                                                    );
                                                    x = Cxyz[1 as ::core::ffi::c_int as usize]
                                                        + *(*CGlobals::atv.offset(GRc as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            );
                                                    y = Cxyz[2 as ::core::ffi::c_int as usize]
                                                        + *(*CGlobals::atv.offset(GRc as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            );
                                                    z = Cxyz[3 as ::core::ffi::c_int as usize]
                                                        + *(*CGlobals::atv.offset(GRc as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            );
                                                    mbdotr = -(*(*CGlobals::bvector
                                                        .offset(b as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                        * x
                                                        + *(*CGlobals::bvector.offset(b as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                            * y
                                                        + *(*CGlobals::bvector.offset(b as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                            * z);
                                                    co = cos(mbdotr);
                                                    si = sin(mbdotr);
                                                    (*(*ChiV.offset(i as isize))
                                                        .offset(Nc as isize))
                                                    .r = co
                                                        * *(*(*CGlobals::Orbs_Grid
                                                            .offset(Mc_AN as isize))
                                                        .offset(Nc as isize))
                                                        .offset(i as isize)
                                                            as ::core::ffi::c_double;
                                                    (*(*ChiV.offset(i as isize))
                                                        .offset(Nc as isize))
                                                    .i = si
                                                        * *(*(*CGlobals::Orbs_Grid
                                                            .offset(Mc_AN as isize))
                                                        .offset(Nc as isize))
                                                        .offset(i as isize)
                                                            as ::core::ffi::c_double;
                                                }
                                                Nc += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_19601: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_19605: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        Mh_AN = *CGlobals::F_G2M.offset(Gh_AN as isize);
                                        Rnh = *(*CGlobals::ncn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        NO1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                        'port_c_scope_19611: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < NO0 {
                                                'port_c_scope_19980: {
                                                    'port_c_scope_19981: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < NO1 {
                                                            'port_c_scope_19985: {
                                                                *(*tmp_OLPexp.offset(i as isize))
                                                                    .offset(j as isize) =
                                                                    Complex(0.0f64, 0.0f64);
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                        'port_c_scope_19612: {
                                            Nog = 0 as ::core::ffi::c_int;
                                            while Nog
                                                < *(*CGlobals::NumOLG.offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                            {
                                                'port_c_scope_19723: {
                                                    Nc = *(*(*CGlobals::GListTAtoms1
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(Nog as isize);
                                                    Nh = *(*(*CGlobals::GListTAtoms2
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(Nog as isize);
                                                    'port_c_scope_19726: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < NO0 {
                                                            'port_c_scope_19902: {
                                                                *tmp_ChiV.offset(i as isize) =
                                                                    *(*ChiV.offset(i as isize))
                                                                        .offset(Nc as isize);
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    if *CGlobals::G2ID.offset(Gh_AN as isize)
                                                        == myid
                                                    {
                                                        'port_c_scope_19809: {
                                                            'port_c_scope_19851: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < NO1 {
                                                                    'port_c_scope_19855: {
                                                                        *tmp_Orbs_Grid.offset(j as isize) = *(*(*CGlobals::Orbs_Grid
                                                                            .offset(Mh_AN as isize))
                                                                            .offset(Nh as isize))
                                                                            .offset(j as isize) as ::core::ffi::c_double;
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                    } else {
                                                        'port_c_scope_19810: {
                                                            'port_c_scope_19811: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < NO1 {
                                                                    'port_c_scope_19815: {
                                                                        *tmp_Orbs_Grid.offset(j as isize) = *(*(*(*CGlobals::Orbs_Grid_FNAN
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(Nog as isize))
                                                                            .offset(j as isize) as ::core::ffi::c_double;
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    'port_c_scope_19728: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < NO0 {
                                                            'port_c_scope_19732: {
                                                                ctmp = *tmp_ChiV.offset(i as isize);
                                                                'port_c_scope_19734: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < NO1 {
                                                                        'port_c_scope_19738: {
                                                                            (*(*tmp_OLPexp
                                                                                .offset(
                                                                                    i as isize,
                                                                                ))
                                                                            .offset(j as isize))
                                                                            .r += ctmp.r
                                                                                * *tmp_Orbs_Grid
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    );
                                                                            (*(*tmp_OLPexp
                                                                                .offset(
                                                                                    i as isize,
                                                                                ))
                                                                            .offset(j as isize))
                                                                            .i += ctmp.i
                                                                                * *tmp_Orbs_Grid
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    );
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                Nog += 1;
                                            }
                                        }
                                        'port_c_scope_19613: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < NO0 {
                                                'port_c_scope_19617: {
                                                    'port_c_scope_19618: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < NO1 {
                                                            'port_c_scope_19622: {
                                                                (*(*(*(*(*OLPexp
                                                                    .offset(b as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .r = (*(*tmp_OLPexp
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .r * CGlobals::GridVol;
                                                                (*(*(*(*(*OLPexp
                                                                    .offset(b as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .i = (*(*tmp_OLPexp
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .i * CGlobals::GridVol;
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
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
            }
            b += 1;
        }
    }
    'port_c_scope_18629: {
        b = 0 as ::core::ffi::c_int;
        while b < CGlobals::tot_bvector {
            'port_c_scope_18728: {
                size_OLPexp = Get_OneD_OLPexp_Col(
                    1 as ::core::ffi::c_int,
                    *OLPexp.offset(b as isize),
                    *OLPexp_1D.offset(b as isize),
                    MP,
                    order_GA,
                    My_NZeros,
                    SP_NZeros,
                    SP_Atoms,
                );
            }
            b += 1;
        }
    }
    free(Tmp_Vec as *mut ::core::ffi::c_void);
    'port_c_scope_18631: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_18695: {
                free(*ChiV.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ChiV as *mut ::core::ffi::c_void);
    free(tmp_ChiV as *mut ::core::ffi::c_void);
    free(tmp_Orbs_Grid as *mut ::core::ffi::c_void);
    'port_c_scope_18635: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_18647: {
                free(*tmp_OLPexp.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_OLPexp as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Get_OneD_OLPexp_Col(
    mut set_flag: ::core::ffi::c_int,
    mut RH: *mut *mut *mut *mut dcomplex,
    mut H1: *mut dcomplex,
    mut MP: *mut ::core::ffi::c_int,
    mut order_GA: *mut ::core::ffi::c_int,
    mut My_NZeros: *mut ::core::ffi::c_int,
    mut is1: *mut ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut NUM: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut tnum: ::core::ffi::c_int = 0;
    let mut num_orbitals: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut My_Matomnum: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut sum: ::core::ffi::c_double = 0.;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    My_Matomnum = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    *My_NZeros.offset(myid as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_18789: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_19417: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                num = 0 as ::core::ffi::c_int;
                'port_c_scope_19422: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_19439: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                            num += tnoB;
                        }
                        LB_AN += 1;
                    }
                }
                *My_NZeros.offset(myid as isize) += tnoA * num;
            }
            MA_AN += 1;
        }
    }
    'port_c_scope_18790: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_19382: {
                MPI_Bcast(
                    My_NZeros.offset(ID as isize) as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    tnum = 0 as ::core::ffi::c_int;
    'port_c_scope_18792: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_19358: {
                tnum += *My_NZeros.offset(ID as isize);
            }
            ID += 1;
        }
    }
    *is1.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    *ie1.offset(0 as ::core::ffi::c_int as isize) =
        *My_NZeros.offset(0 as ::core::ffi::c_int as isize) - 1 as ::core::ffi::c_int;
    'port_c_scope_18795: {
        ID = 1 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_19289: {
                *is1.offset(ID as isize) =
                    *ie1.offset((ID - 1 as ::core::ffi::c_int) as isize) + 1 as ::core::ffi::c_int;
                *ie1.offset(ID as isize) = *is1.offset(ID as isize)
                    + *My_NZeros.offset(ID as isize)
                    - 1 as ::core::ffi::c_int;
            }
            ID += 1;
        }
    }
    *My_Matomnum.offset(myid as isize) = CGlobals::Matomnum;
    'port_c_scope_18797: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_19246: {
                MPI_Bcast(
                    My_Matomnum.offset(ID as isize) as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    *is2.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
    'port_c_scope_18799: {
        ID = 1 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_19204: {
                *is2.offset(ID as isize) = *is2.offset((ID - 1 as ::core::ffi::c_int) as isize)
                    + *My_Matomnum.offset((ID - 1 as ::core::ffi::c_int) as isize);
            }
            ID += 1;
        }
    }
    'port_c_scope_18800: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_19170: {
                *order_GA.offset(
                    (*is2.offset(myid as isize) + MA_AN - 1 as ::core::ffi::c_int) as isize,
                ) = *CGlobals::M2G.offset(MA_AN as isize);
            }
            MA_AN += 1;
        }
    }
    'port_c_scope_18801: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_19123: {
                MPI_Bcast(
                    order_GA.offset(*is2.offset(ID as isize) as isize) as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_void,
                    *My_Matomnum.offset(ID as isize),
                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    Anum = 1 as ::core::ffi::c_int;
    'port_c_scope_18803: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_19081: {
                *MP.offset(i as isize) = Anum;
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                Anum += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    NUM = Anum - 1 as ::core::ffi::c_int;
    if set_flag != 0 {
        'port_c_scope_18827: {
            'port_c_scope_18828: {
                i = 0 as ::core::ffi::c_int;
                while i < tnum {
                    *H1.offset(i as isize) = Complex(0.0f64, 0.0f64);
                    i += 1;
                }
            }
            k = *is1.offset(myid as isize);
            'port_c_scope_18830: {
                MA_AN = 1 as ::core::ffi::c_int;
                while MA_AN <= CGlobals::Matomnum {
                    'port_c_scope_18888: {
                        GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        'port_c_scope_18892: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_18896: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    'port_c_scope_18900: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_18904: {
                                                'port_c_scope_18905: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_18909: {
                                                            *H1.offset(k as isize) = *(*(*(*RH
                                                                .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            k += 1;
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                LB_AN += 1;
                            }
                        }
                    }
                    MA_AN += 1;
                }
            }
            dtime(&raw mut Stime);
            MPI_Allreduce(
                MPI_IN_PLACE,
                H1.offset(0 as ::core::ffi::c_int as isize) as *mut dcomplex
                    as *mut ::core::ffi::c_void,
                2 as ::core::ffi::c_int * tnum,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            dtime(&raw mut Etime);
        }
    }
    free(ie1 as *mut ::core::ffi::c_void);
    free(My_Matomnum as *mut ::core::ffi::c_void);
    return tnum;
}
unsafe extern "C" fn Cal_Weight_of_Shell(
    mut klatt: *mut *mut ::core::ffi::c_double,
    mut M_s: *mut ::core::ffi::c_int,
    mut bvector: *mut *mut ::core::ffi::c_int,
    mut num_shell: *mut ::core::ffi::c_int,
    mut wb: *mut ::core::ffi::c_double,
    mut Reject_Shell: *mut ::core::ffi::c_int,
    mut searched_shell: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut find_w: ::core::ffi::c_int = 0;
    let mut qvector: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Amatrix: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut copy_Amatrix: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Umatrix: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Dmatrix: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut dsing: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut VTmatrix: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut jobu: ::core::ffi::c_char = 0;
    let mut jobvt: ::core::ffi::c_char = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut da: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut du: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut dvt: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum: ::core::ffi::c_double = 0.;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut reject_indx: ::core::ffi::c_int = 0;
    let mut flag: ::core::ffi::c_int = 0;
    let mut current_shell: ::core::ffi::c_int = 0;
    let mut bvindx: ::core::ffi::c_int = 0;
    let mut shellindx: ::core::ffi::c_int = 0;
    let mut startbv: ::core::ffi::c_int = 0;
    let mut endbv: ::core::ffi::c_int = 0;
    let mut realshellindx: ::core::ffi::c_int = 0;
    let mut shell_size: ::core::ffi::c_int = 0;
    let mut old_shell_size: ::core::ffi::c_int = 0;
    let mut bx: ::core::ffi::c_double = 0.;
    let mut by: ::core::ffi::c_double = 0.;
    let mut bz: ::core::ffi::c_double = 0.;
    let mut work: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut c: ::core::ffi::c_char = 0;
    let mut shell_num: ::core::ffi::c_int = 0;
    let mut ROW: ::core::ffi::c_int = 0;
    let mut COL: ::core::ffi::c_int = 0;
    let mut lda: ::core::ffi::c_int = 0;
    let mut lwork: ::core::ffi::c_int = 0;
    shell_num = *num_shell;
    qvector = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(6 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_24501: {
        i = 0 as ::core::ffi::c_int;
        while i < 6 as ::core::ffi::c_int {
            'port_c_scope_27317: {
                *qvector.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    *qvector.offset(0 as ::core::ffi::c_int as isize) = 1.0f64;
    *qvector.offset(3 as ::core::ffi::c_int as isize) = 1.0f64;
    *qvector.offset(5 as ::core::ffi::c_int as isize) = 1.0f64;
    'port_c_scope_24505: {
        i = 0 as ::core::ffi::c_int;
        while i < shell_num {
            'port_c_scope_27279: {
                *Reject_Shell.offset(i as isize) = 0 as ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    jobu = 'A' as i32 as ::core::ffi::c_char;
    jobvt = 'A' as i32 as ::core::ffi::c_char;
    find_w = 0 as ::core::ffi::c_int;
    current_shell = 1 as ::core::ffi::c_int;
    shell_size = 1 as ::core::ffi::c_int;
    if debug6 == 1 as ::core::ffi::c_int {
        'port_c_scope_27221: {
            printf(b"Shell structure:\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_27223: {
                shellindx = 0 as ::core::ffi::c_int;
                while shellindx < shell_num {
                    'port_c_scope_27227: {
                        printf(
                            b"In shell %2d, there are %2d vectors.\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            shellindx + 1 as ::core::ffi::c_int,
                            *M_s.offset(shellindx as isize),
                        );
                    }
                    shellindx += 1;
                }
            }
        }
    }
    while find_w == 0 as ::core::ffi::c_int && current_shell <= shell_num {
        'port_c_scope_24526: {
            old_shell_size = shell_size;
            if debug6 == 1 as ::core::ffi::c_int {
                'port_c_scope_27203: {}
            }
            Amatrix = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(6 as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_24530: {
                i = 0 as ::core::ffi::c_int;
                while i < 6 as ::core::ffi::c_int {
                    'port_c_scope_27168: {
                        let fresh20 = &raw mut *Amatrix.offset(i as isize);
                        *fresh20 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(shell_size as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            copy_Amatrix = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(6 as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_24532: {
                i = 0 as ::core::ffi::c_int;
                while i < 6 as ::core::ffi::c_int {
                    'port_c_scope_27131: {
                        let fresh21 = &raw mut *copy_Amatrix.offset(i as isize);
                        *fresh21 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(shell_size as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            Dmatrix = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(6 as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_24534: {
                i = 0 as ::core::ffi::c_int;
                while i < 6 as ::core::ffi::c_int {
                    'port_c_scope_27094: {
                        let fresh22 = &raw mut *Dmatrix.offset(i as isize);
                        *fresh22 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(shell_size as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            Umatrix = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(6 as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_24536: {
                i = 0 as ::core::ffi::c_int;
                while i < 6 as ::core::ffi::c_int {
                    'port_c_scope_27058: {
                        let fresh23 = &raw mut *Umatrix.offset(i as isize);
                        *fresh23 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(6 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            VTmatrix = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(shell_size as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_24538: {
                i = 0 as ::core::ffi::c_int;
                while i < shell_size {
                    'port_c_scope_27019: {
                        let fresh24 = &raw mut *VTmatrix.offset(i as isize);
                        *fresh24 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(shell_size as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            if shell_size > 6 as ::core::ffi::c_int {
                'port_c_scope_26947: {
                    dsing = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(6 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    'port_c_scope_26983: {
                        i = 0 as ::core::ffi::c_int;
                        while i < 6 as ::core::ffi::c_int {
                            'port_c_scope_26987: {
                                *dsing.offset(i as isize) = 0.0f64;
                            }
                            i += 1;
                        }
                    }
                }
            } else {
                'port_c_scope_26948: {
                    dsing = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(shell_size as size_t),
                    ) as *mut ::core::ffi::c_double;
                    'port_c_scope_26950: {
                        i = 0 as ::core::ffi::c_int;
                        while i < shell_size {
                            'port_c_scope_26954: {
                                *dsing.offset(i as isize) = 0.0f64;
                            }
                            i += 1;
                        }
                    }
                }
            }
            'port_c_scope_24540: {
                i = 0 as ::core::ffi::c_int;
                while i < shell_size {
                    'port_c_scope_26929: {
                        *wb.offset(i as isize) = 0.0f64;
                    }
                    i += 1;
                }
            }
            realshellindx = -(1 as ::core::ffi::c_int);
            'port_c_scope_24542: {
                shellindx = 0 as ::core::ffi::c_int;
                while shellindx < current_shell {
                    if *Reject_Shell.offset(shellindx as isize) == 1 as ::core::ffi::c_int {
                        printf(
                            b"Shell %d is rejected.\n\0" as *const u8 as *const ::core::ffi::c_char,
                            shellindx + 1 as ::core::ffi::c_int,
                        );
                    } else {
                        realshellindx += 1;
                        if debug6 == 1 as ::core::ffi::c_int {
                            'port_c_scope_26889: {}
                        }
                        'port_c_scope_26256: {
                            i = 0 as ::core::ffi::c_int;
                            while i < 6 as ::core::ffi::c_int {
                                'port_c_scope_26868: {
                                    *(*Amatrix.offset(i as isize)).offset(realshellindx as isize) =
                                        0.0f64;
                                }
                                i += 1;
                            }
                        }
                        startbv = 0 as ::core::ffi::c_int;
                        if shellindx == 0 as ::core::ffi::c_int {
                            'port_c_scope_26828: {
                                startbv = 0 as ::core::ffi::c_int;
                            }
                        } else {
                            'port_c_scope_26829: {
                                'port_c_scope_26830: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < shellindx {
                                        'port_c_scope_26834: {
                                            startbv = startbv + *M_s.offset(i as isize);
                                        }
                                        i += 1;
                                    }
                                }
                            }
                        }
                        if debug6 == 1 as ::core::ffi::c_int {
                            'port_c_scope_26807: {
                                printf(
                                    b"In shell %2d, there are %2d b vectors:\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    shellindx + 1 as ::core::ffi::c_int,
                                    *M_s.offset(shellindx as isize),
                                );
                            }
                        }
                        'port_c_scope_26260: {
                            bvindx = startbv;
                            while bvindx < *M_s.offset(shellindx as isize) + startbv {
                                'port_c_scope_26378: {
                                    bx = *(*bvector.offset(bvindx as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_double
                                        * *(*klatt.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                        + *(*bvector.offset(bvindx as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_double
                                            * *(*klatt.offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                        + *(*bvector.offset(bvindx as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_double
                                            * *(*klatt.offset(2 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize);
                                    by = *(*bvector.offset(bvindx as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_double
                                        * *(*klatt.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                        + *(*bvector.offset(bvindx as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_double
                                            * *(*klatt.offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                        + *(*bvector.offset(bvindx as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_double
                                            * *(*klatt.offset(2 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize);
                                    bz = *(*bvector.offset(bvindx as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_double
                                        * *(*klatt.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                        + *(*bvector.offset(bvindx as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_double
                                            * *(*klatt.offset(1 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize)
                                        + *(*bvector.offset(bvindx as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_double
                                            * *(*klatt.offset(2 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize);
                                    *(*Amatrix.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(realshellindx as isize) = *(*Amatrix
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(realshellindx as isize)
                                        + bx * bx;
                                    *(*Amatrix.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(realshellindx as isize) = *(*Amatrix
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(realshellindx as isize)
                                        + by * bx;
                                    *(*Amatrix.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(realshellindx as isize) = *(*Amatrix
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(realshellindx as isize)
                                        + bz * bx;
                                    *(*Amatrix.offset(3 as ::core::ffi::c_int as isize))
                                        .offset(realshellindx as isize) = *(*Amatrix
                                        .offset(3 as ::core::ffi::c_int as isize))
                                    .offset(realshellindx as isize)
                                        + by * by;
                                    *(*Amatrix.offset(4 as ::core::ffi::c_int as isize))
                                        .offset(realshellindx as isize) = *(*Amatrix
                                        .offset(4 as ::core::ffi::c_int as isize))
                                    .offset(realshellindx as isize)
                                        + bz * by;
                                    *(*Amatrix.offset(5 as ::core::ffi::c_int as isize))
                                        .offset(realshellindx as isize) = *(*Amatrix
                                        .offset(5 as ::core::ffi::c_int as isize))
                                    .offset(realshellindx as isize)
                                        + bz * bz;
                                    if debug6 == 1 as ::core::ffi::c_int {
                                        'port_c_scope_26390: {
                                            printf(
                                                b"bvector%2d (%2d,%2d,%2d) Cart(%10.5f,%10.5f,%10.5f) |b|=%10.5f\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                bvindx,
                                                *(*bvector.offset(bvindx as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *(*bvector.offset(bvindx as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*bvector.offset(bvindx as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                                bx,
                                                by,
                                                bz,
                                                sqrt(fabs(bx * bx + by * by + bz * bz)),
                                            );
                                        }
                                    }
                                }
                                bvindx += 1;
                            }
                        }
                        *(*copy_Amatrix.offset(0 as ::core::ffi::c_int as isize))
                            .offset(realshellindx as isize) = *(*Amatrix
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(realshellindx as isize);
                        *(*copy_Amatrix.offset(1 as ::core::ffi::c_int as isize))
                            .offset(realshellindx as isize) = *(*Amatrix
                            .offset(1 as ::core::ffi::c_int as isize))
                        .offset(realshellindx as isize);
                        *(*copy_Amatrix.offset(2 as ::core::ffi::c_int as isize))
                            .offset(realshellindx as isize) = *(*Amatrix
                            .offset(2 as ::core::ffi::c_int as isize))
                        .offset(realshellindx as isize);
                        *(*copy_Amatrix.offset(3 as ::core::ffi::c_int as isize))
                            .offset(realshellindx as isize) = *(*Amatrix
                            .offset(3 as ::core::ffi::c_int as isize))
                        .offset(realshellindx as isize);
                        *(*copy_Amatrix.offset(4 as ::core::ffi::c_int as isize))
                            .offset(realshellindx as isize) = *(*Amatrix
                            .offset(4 as ::core::ffi::c_int as isize))
                        .offset(realshellindx as isize);
                        *(*copy_Amatrix.offset(5 as ::core::ffi::c_int as isize))
                            .offset(realshellindx as isize) = *(*Amatrix
                            .offset(5 as ::core::ffi::c_int as isize))
                        .offset(realshellindx as isize);
                    }
                    shellindx += 1;
                }
            }
            if debug6 == 1 as ::core::ffi::c_int {
                'port_c_scope_26180: {
                    printf(b"A matrix are:\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_26182: {
                        i = 0 as ::core::ffi::c_int;
                        while i < 6 as ::core::ffi::c_int {
                            'port_c_scope_26186: {
                                printf(
                                    b"%2d \0" as *const u8 as *const ::core::ffi::c_char,
                                    i + 1 as ::core::ffi::c_int,
                                );
                                'port_c_scope_26188: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < realshellindx + 1 as ::core::ffi::c_int {
                                        'port_c_scope_26198: {
                                            printf(
                                                b"%10.5f \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*Amatrix.offset(i as isize)).offset(j as isize),
                                            );
                                        }
                                        j += 1;
                                    }
                                }
                                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            }
                            i += 1;
                        }
                    }
                }
            }
            da = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(6 as size_t)
                    .wrapping_mul(shell_size as size_t),
            ) as *mut ::core::ffi::c_double;
            du = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(6 as size_t)
                    .wrapping_mul(6 as size_t),
            ) as *mut ::core::ffi::c_double;
            dvt = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(shell_size as size_t)
                    .wrapping_mul(shell_size as size_t),
            ) as *mut ::core::ffi::c_double;
            lwork = shell_size * shell_size;
            if 6 as ::core::ffi::c_int > shell_size {
                'port_c_scope_26120: {
                    lwork = 6 as ::core::ffi::c_int * 6 as ::core::ffi::c_int;
                }
            }
            work = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(lwork as size_t),
            ) as *mut ::core::ffi::c_double;
            k = 0 as ::core::ffi::c_int;
            'port_c_scope_24551: {
                j = 0 as ::core::ffi::c_int;
                while j < shell_size {
                    'port_c_scope_26064: {
                        'port_c_scope_26065: {
                            i = 0 as ::core::ffi::c_int;
                            while i < 6 as ::core::ffi::c_int {
                                'port_c_scope_26069: {
                                    *da.offset(k as isize) =
                                        *(*Amatrix.offset(i as isize)).offset(j as isize);
                                    k += 1;
                                }
                                i += 1;
                            }
                        }
                    }
                    j += 1;
                }
            }
            k = 0 as ::core::ffi::c_int;
            'port_c_scope_24553: {
                j = 0 as ::core::ffi::c_int;
                while j < 6 as ::core::ffi::c_int {
                    'port_c_scope_26027: {
                        'port_c_scope_26028: {
                            i = 0 as ::core::ffi::c_int;
                            while i < 6 as ::core::ffi::c_int {
                                'port_c_scope_26032: {
                                    *du.offset(k as isize) = 0.0f64;
                                    k += 1;
                                }
                                i += 1;
                            }
                        }
                    }
                    j += 1;
                }
            }
            k = 0 as ::core::ffi::c_int;
            'port_c_scope_24555: {
                j = 0 as ::core::ffi::c_int;
                while j < shell_size {
                    'port_c_scope_25988: {
                        'port_c_scope_25989: {
                            i = 0 as ::core::ffi::c_int;
                            while i < shell_size {
                                'port_c_scope_25993: {
                                    *dvt.offset(k as isize) = 0.0f64;
                                    k += 1;
                                }
                                i += 1;
                            }
                        }
                    }
                    j += 1;
                }
            }
            ROW = 6 as ::core::ffi::c_int;
            COL = shell_size;
            lda = 6 as ::core::ffi::c_int;
            dgesvd_(
                &raw mut jobu,
                &raw mut jobvt,
                &raw mut ROW,
                &raw mut COL,
                da,
                &raw mut lda,
                dsing,
                du,
                &raw mut lda,
                dvt,
                &raw mut COL,
                work,
                &raw mut lwork,
                &raw mut info,
            );
            if info == 0 as ::core::ffi::c_int {
                'port_c_scope_25840: {}
            } else if info < 0 as ::core::ffi::c_int {
                'port_c_scope_25843: {
                    printf(
                        b"!!!!!!!!!!!!!!!!!!!ERROR!!!!!!!!!!!!!!!!!!!!\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"! In subroutine Cal_Weight_of_Shell:       !\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"! When calling dgesvd, the %2dth argument  !\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        -info,
                    );
                    printf(
                        b"! had an illegal value.                    !\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    CGlobals::error_counter += 1;
                    return 0 as ::core::ffi::c_int;
                }
            } else {
                'port_c_scope_25844: {
                    printf(
                        b"!!!!!!!!!!!!!!!!!!!ERROR!!!!!!!!!!!!!!!!!!!!\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"! In subroutine Cal_Weight_of_Shell:       !\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"! Calling Dgesvd failed in convergence.    !\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    return 0 as ::core::ffi::c_int;
                }
            }
            if debug6 == 1 as ::core::ffi::c_int {
                'port_c_scope_25774: {
                    printf(b"Singular value are:\n\0" as *const u8 as *const ::core::ffi::c_char);
                    if shell_size < 6 as ::core::ffi::c_int {
                        'port_c_scope_25778: {
                            'port_c_scope_25804: {
                                i = 0 as ::core::ffi::c_int;
                                while i < shell_size {
                                    'port_c_scope_25808: {
                                        printf(
                                            b"%10.5f\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            *dsing.offset(i as isize),
                                        );
                                    }
                                    i += 1;
                                }
                            }
                        }
                    } else {
                        'port_c_scope_25779: {
                            'port_c_scope_25780: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 6 as ::core::ffi::c_int {
                                    'port_c_scope_25784: {
                                        printf(
                                            b"%10.5f\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            *dsing.offset(i as isize),
                                        );
                                    }
                                    i += 1;
                                }
                            }
                        }
                    }
                }
            }
            if shell_size < 6 as ::core::ffi::c_int {
                'port_c_scope_25668: {
                    'port_c_scope_25720: {
                        i = 0 as ::core::ffi::c_int;
                        while i < shell_size {
                            if fabs(*dsing.offset(i as isize)) < smallvalue {
                                *Reject_Shell
                                    .offset((current_shell - 1 as ::core::ffi::c_int) as isize) =
                                    1 as ::core::ffi::c_int;
                                if debug6 == 1 as ::core::ffi::c_int {
                                    'port_c_scope_25732: {
                                        printf(
                                            b"current shell %d is to be rejected.\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            current_shell,
                                        );
                                    }
                                }
                                break;
                            } else {
                                i += 1;
                            }
                        }
                    }
                }
            } else {
                'port_c_scope_25669: {
                    'port_c_scope_25670: {
                        i = 0 as ::core::ffi::c_int;
                        while i < 6 as ::core::ffi::c_int {
                            if fabs(*dsing.offset(i as isize)) < smallvalue {
                                *Reject_Shell
                                    .offset((current_shell - 1 as ::core::ffi::c_int) as isize) =
                                    1 as ::core::ffi::c_int;
                                if debug6 == 1 as ::core::ffi::c_int {
                                    'port_c_scope_25682: {
                                        printf(
                                            b"current shell %d is to be rejected.\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            current_shell,
                                        );
                                    }
                                }
                                break;
                            } else {
                                i += 1;
                            }
                        }
                    }
                }
            }
            if *Reject_Shell.offset((current_shell - 1 as ::core::ffi::c_int) as isize)
                == 0 as ::core::ffi::c_int
            {
                'port_c_scope_24786: {
                    'port_c_scope_24787: {
                        j = 0 as ::core::ffi::c_int;
                        while j < shell_size {
                            'port_c_scope_25625: {
                                'port_c_scope_25626: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 6 as ::core::ffi::c_int {
                                        'port_c_scope_25630: {
                                            *(*Dmatrix.offset(i as isize)).offset(j as isize) =
                                                0.0f64;
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            j += 1;
                        }
                    }
                    if shell_size < 6 as ::core::ffi::c_int {
                        'port_c_scope_25554: {
                            'port_c_scope_25587: {
                                i = 0 as ::core::ffi::c_int;
                                while i < shell_size {
                                    'port_c_scope_25591: {
                                        *(*Dmatrix.offset(i as isize)).offset(i as isize) =
                                            1.0f64 / *dsing.offset(i as isize);
                                    }
                                    i += 1;
                                }
                            }
                        }
                    } else {
                        'port_c_scope_25555: {
                            'port_c_scope_25556: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 6 as ::core::ffi::c_int {
                                    'port_c_scope_25560: {
                                        *(*Dmatrix.offset(i as isize)).offset(i as isize) =
                                            1.0f64 / *dsing.offset(i as isize);
                                    }
                                    i += 1;
                                }
                            }
                        }
                    }
                    k = 0 as ::core::ffi::c_int;
                    'port_c_scope_24790: {
                        j = 0 as ::core::ffi::c_int;
                        while j < 6 as ::core::ffi::c_int {
                            'port_c_scope_25510: {
                                'port_c_scope_25511: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 6 as ::core::ffi::c_int {
                                        'port_c_scope_25515: {
                                            *(*Umatrix.offset(i as isize)).offset(j as isize) =
                                                *du.offset(k as isize);
                                            k += 1;
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            j += 1;
                        }
                    }
                    if debug6 == 1 as ::core::ffi::c_int {
                        'port_c_scope_25426: {
                            printf(b"U matrix is:\n\0" as *const u8 as *const ::core::ffi::c_char);
                            'port_c_scope_25428: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 6 as ::core::ffi::c_int {
                                    'port_c_scope_25432: {
                                        printf(
                                            b"%10.5f %10.5f %10.5f %10.5f %10.5f %10.5f\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            *(*Umatrix.offset(i as isize))
                                                .offset(0 as ::core::ffi::c_int as isize),
                                            *(*Umatrix.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                            *(*Umatrix.offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize),
                                            *(*Umatrix.offset(i as isize))
                                                .offset(3 as ::core::ffi::c_int as isize),
                                            *(*Umatrix.offset(i as isize))
                                                .offset(4 as ::core::ffi::c_int as isize),
                                            *(*Umatrix.offset(i as isize))
                                                .offset(5 as ::core::ffi::c_int as isize),
                                        );
                                    }
                                    i += 1;
                                }
                            }
                        }
                    }
                    k = 0 as ::core::ffi::c_int;
                    'port_c_scope_24793: {
                        j = 0 as ::core::ffi::c_int;
                        while j < shell_size {
                            'port_c_scope_25380: {
                                'port_c_scope_25381: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < shell_size {
                                        'port_c_scope_25385: {
                                            *(*VTmatrix.offset(i as isize)).offset(j as isize) =
                                                *dvt.offset(k as isize);
                                            k += 1;
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            j += 1;
                        }
                    }
                    if debug6 == 1 as ::core::ffi::c_int {
                        'port_c_scope_25320: {
                            printf(b"VT matrix is:\n\0" as *const u8 as *const ::core::ffi::c_char);
                            'port_c_scope_25322: {
                                i = 0 as ::core::ffi::c_int;
                                while i < shell_size {
                                    'port_c_scope_25326: {
                                        'port_c_scope_25327: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < shell_size {
                                                'port_c_scope_25337: {
                                                    printf(
                                                        b"%10.5f \0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        *(*VTmatrix.offset(i as isize))
                                                            .offset(j as isize),
                                                    );
                                                }
                                                j += 1;
                                            }
                                        }
                                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                                    }
                                    i += 1;
                                }
                            }
                        }
                    }
                    'port_c_scope_24795: {
                        i = 0 as ::core::ffi::c_int;
                        while i < shell_size {
                            'port_c_scope_25241: {
                                'port_c_scope_25242: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 6 as ::core::ffi::c_int {
                                        'port_c_scope_25246: {
                                            sum = 0.0f64;
                                            'port_c_scope_25248: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < shell_size {
                                                    'port_c_scope_25265: {
                                                        sum = sum
                                                            + *(*VTmatrix.offset(k as isize))
                                                                .offset(i as isize)
                                                                * *(*Dmatrix.offset(j as isize))
                                                                    .offset(k as isize);
                                                    }
                                                    k += 1;
                                                }
                                            }
                                            *(*Amatrix.offset(j as isize)).offset(i as isize) = sum;
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if debug6 == 1 as ::core::ffi::c_int {
                        'port_c_scope_25181: {
                            printf(
                                b"VxD^{-1} (shell_sizexshell_size)x(shell_sizex6) is:\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            'port_c_scope_25183: {
                                i = 0 as ::core::ffi::c_int;
                                while i < shell_size {
                                    'port_c_scope_25187: {
                                        'port_c_scope_25188: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < 6 as ::core::ffi::c_int {
                                                'port_c_scope_25198: {
                                                    printf(
                                                        b"%10.5f \0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        *(*Amatrix.offset(j as isize))
                                                            .offset(i as isize),
                                                    );
                                                }
                                                j += 1;
                                            }
                                        }
                                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                                    }
                                    i += 1;
                                }
                            }
                        }
                    }
                    'port_c_scope_24797: {
                        i = 0 as ::core::ffi::c_int;
                        while i < shell_size {
                            'port_c_scope_25103: {
                                'port_c_scope_25104: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 6 as ::core::ffi::c_int {
                                        'port_c_scope_25108: {
                                            sum = 0.0f64;
                                            'port_c_scope_25110: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < 6 as ::core::ffi::c_int {
                                                    'port_c_scope_25127: {
                                                        sum = sum
                                                            + *(*Amatrix.offset(k as isize))
                                                                .offset(i as isize)
                                                                * *(*Umatrix.offset(j as isize))
                                                                    .offset(k as isize);
                                                    }
                                                    k += 1;
                                                }
                                            }
                                            *(*Dmatrix.offset(j as isize)).offset(i as isize) = sum;
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if debug6 == 1 as ::core::ffi::c_int {
                        'port_c_scope_25042: {
                            printf(
                                b"VxD^{-1}*UT (shell_sizex6)x(6x6) is:\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            'port_c_scope_25044: {
                                i = 0 as ::core::ffi::c_int;
                                while i < shell_size {
                                    'port_c_scope_25048: {
                                        'port_c_scope_25049: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < 6 as ::core::ffi::c_int {
                                                'port_c_scope_25059: {
                                                    printf(
                                                        b"%10.5f \0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        *(*Dmatrix.offset(j as isize))
                                                            .offset(i as isize),
                                                    );
                                                }
                                                j += 1;
                                            }
                                        }
                                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                                    }
                                    i += 1;
                                }
                            }
                        }
                    }
                    'port_c_scope_24799: {
                        i = 0 as ::core::ffi::c_int;
                        while i < shell_size {
                            'port_c_scope_24962: {
                                sum = 0.0f64;
                                'port_c_scope_24964: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 6 as ::core::ffi::c_int {
                                        'port_c_scope_24998: {
                                            sum = sum
                                                + *(*Dmatrix.offset(k as isize)).offset(i as isize)
                                                    * *qvector.offset(k as isize);
                                        }
                                        k += 1;
                                    }
                                }
                                *wb.offset(i as isize) = sum;
                                if debug6 == 1 as ::core::ffi::c_int {
                                    'port_c_scope_24968: {
                                        printf(
                                            b"wb %2d is %10.5f\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            i + 1 as ::core::ffi::c_int,
                                            *wb.offset(i as isize),
                                        );
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    flag = 0 as ::core::ffi::c_int;
                    'port_c_scope_24801: {
                        j = 0 as ::core::ffi::c_int;
                        while j < 6 as ::core::ffi::c_int {
                            'port_c_scope_24875: {
                                sum = 0.0f64;
                                'port_c_scope_24877: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < shell_size {
                                        'port_c_scope_24914: {
                                            sum = sum
                                                + *wb.offset(i as isize)
                                                    * *(*copy_Amatrix.offset(j as isize))
                                                        .offset(i as isize);
                                        }
                                        i += 1;
                                    }
                                }
                                if fabs(sum - *qvector.offset(j as isize)) > smallvalue {
                                    'port_c_scope_24880: {
                                        flag = 1 as ::core::ffi::c_int;
                                        if debug6 == 1 as ::core::ffi::c_int {
                                            'port_c_scope_24884: {
                                                printf(
                                                    b"Sorry, this weight is not acceptable.\n\0"
                                                        as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                            j += 1;
                        }
                    }
                    if flag == 0 as ::core::ffi::c_int {
                        'port_c_scope_24804: {
                            find_w = 1 as ::core::ffi::c_int;
                            *num_shell = shell_size;
                            *searched_shell = current_shell;
                            if debug6 == 1 as ::core::ffi::c_int {
                                'port_c_scope_24815: {
                                    printf(
                                        b"Haha! I find them.\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    'port_c_scope_24817: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < shell_size {
                                            'port_c_scope_24821: {
                                                printf(
                                                    b"wb[%2d]=%10.5f\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    i + 1 as ::core::ffi::c_int,
                                                    *wb.offset(i as isize),
                                                );
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        'port_c_scope_24805: {
                            shell_size += 1;
                        }
                    }
                }
            }
            if debug6 == 1 as ::core::ffi::c_int {
                'port_c_scope_24782: {}
            }
            current_shell += 1;
            if debug6 == 1 as ::core::ffi::c_int {
                'port_c_scope_24766: {
                    printf(
                        b"Current Shell=%2d.\n\0" as *const u8 as *const ::core::ffi::c_char,
                        current_shell,
                    );
                }
            }
            free(work as *mut ::core::ffi::c_void);
            free(dvt as *mut ::core::ffi::c_void);
            free(du as *mut ::core::ffi::c_void);
            free(da as *mut ::core::ffi::c_void);
            free(dsing as *mut ::core::ffi::c_void);
            'port_c_scope_24572: {
                i = 0 as ::core::ffi::c_int;
                while i < old_shell_size {
                    'port_c_scope_24709: {
                        free(*VTmatrix.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(VTmatrix as *mut ::core::ffi::c_void);
            'port_c_scope_24574: {
                i = 0 as ::core::ffi::c_int;
                while i < 6 as ::core::ffi::c_int {
                    'port_c_scope_24680: {
                        free(*Umatrix.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(Umatrix as *mut ::core::ffi::c_void);
            'port_c_scope_24576: {
                i = 0 as ::core::ffi::c_int;
                while i < 6 as ::core::ffi::c_int {
                    'port_c_scope_24651: {
                        free(*Dmatrix.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(Dmatrix as *mut ::core::ffi::c_void);
            'port_c_scope_24578: {
                i = 0 as ::core::ffi::c_int;
                while i < 6 as ::core::ffi::c_int {
                    'port_c_scope_24622: {
                        free(*copy_Amatrix.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(copy_Amatrix as *mut ::core::ffi::c_void);
            'port_c_scope_24580: {
                i = 0 as ::core::ffi::c_int;
                while i < 6 as ::core::ffi::c_int {
                    'port_c_scope_24592: {
                        free(*Amatrix.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(Amatrix as *mut ::core::ffi::c_void);
        }
    }
    free(qvector as *mut ::core::ffi::c_void);
    return find_w;
}
unsafe extern "C" fn Shell_Structure(
    mut klatt: *mut *mut ::core::ffi::c_double,
    mut M_s: *mut ::core::ffi::c_int,
    mut bvector: *mut *mut ::core::ffi::c_int,
    mut shell_num: *mut ::core::ffi::c_int,
    mut MAXSHELL: ::core::ffi::c_int,
) {
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut current_shell: ::core::ffi::c_int = 0;
    let mut distance: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut dx: ::core::ffi::c_double = 0.;
    let mut dy: ::core::ffi::c_double = 0.;
    let mut dz: ::core::ffi::c_double = 0.;
    let mut wb: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut kindx: ::core::ffi::c_int = 0;
    let mut ordering: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut tot_kpt: ::core::ffi::c_int = 0;
    let mut tot_shell: ::core::ffi::c_int = 0;
    let mut tot_vectors: ::core::ffi::c_int = 0;
    let mut combination: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut ordered_com: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut c: ::core::ffi::c_char = 0;
    current_shell = 0 as ::core::ffi::c_int;
    kindx = 0 as ::core::ffi::c_int;
    combination = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((8 as ::core::ffi::c_int * MAXSHELL * MAXSHELL * MAXSHELL) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    ordered_com = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((8 as ::core::ffi::c_int * MAXSHELL * MAXSHELL * MAXSHELL) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    distance = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((8 as ::core::ffi::c_int * MAXSHELL * MAXSHELL * MAXSHELL) as size_t),
    ) as *mut ::core::ffi::c_double;
    ordering = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((8 as ::core::ffi::c_int * MAXSHELL * MAXSHELL * MAXSHELL) as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_27696: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < 8 as ::core::ffi::c_int * MAXSHELL * MAXSHELL * MAXSHELL {
            'port_c_scope_29115: {
                let fresh25 = &raw mut *combination.offset(i1 as isize);
                *fresh25 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
                let fresh26 = &raw mut *ordered_com.offset(i1 as isize);
                *fresh26 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
                *distance.offset(i1 as isize) = 0.0f64;
            }
            i1 += 1;
        }
    }
    'port_c_scope_27697: {
        i1 = -MAXSHELL + 1 as ::core::ffi::c_int;
        while i1 < MAXSHELL {
            'port_c_scope_28864: {
                'port_c_scope_28865: {
                    i2 = -MAXSHELL + 1 as ::core::ffi::c_int;
                    while i2 < MAXSHELL {
                        'port_c_scope_28869: {
                            'port_c_scope_28870: {
                                i3 = -MAXSHELL + 1 as ::core::ffi::c_int;
                                while i3 < MAXSHELL {
                                    'port_c_scope_28874: {
                                        dx = i1 as ::core::ffi::c_double
                                            * *(*klatt.offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                            + i2 as ::core::ffi::c_double
                                                * *(*klatt
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                            + i3 as ::core::ffi::c_double
                                                * *(*klatt
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize);
                                        dy = i1 as ::core::ffi::c_double
                                            * *(*klatt.offset(0 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                            + i2 as ::core::ffi::c_double
                                                * *(*klatt
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                            + i3 as ::core::ffi::c_double
                                                * *(*klatt
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize);
                                        dz = i1 as ::core::ffi::c_double
                                            * *(*klatt.offset(0 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize)
                                            + i2 as ::core::ffi::c_double
                                                * *(*klatt
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize)
                                            + i3 as ::core::ffi::c_double
                                                * *(*klatt
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize);
                                        *distance.offset(kindx as isize) =
                                            sqrt(fabs(dx * dx + dy * dy + dz * dz));
                                        *(*combination.offset(kindx as isize))
                                            .offset(0 as ::core::ffi::c_int as isize) = i1;
                                        *(*combination.offset(kindx as isize))
                                            .offset(1 as ::core::ffi::c_int as isize) = i2;
                                        *(*combination.offset(kindx as isize))
                                            .offset(2 as ::core::ffi::c_int as isize) = i3;
                                        *ordering.offset(kindx as isize) = kindx;
                                        kindx += 1;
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
    tot_kpt = kindx;
    if debug6 == 1 as ::core::ffi::c_int {
        'port_c_scope_28615: {
            printf(
                b"total kpoint number is %2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                tot_kpt,
            );
            printf(b"before ordering, distance is\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_28618: {
                kindx = 0 as ::core::ffi::c_int;
                while kindx < tot_kpt {
                    'port_c_scope_28622: {
                        i1 = *(*combination.offset(kindx as isize))
                            .offset(0 as ::core::ffi::c_int as isize);
                        i2 = *(*combination.offset(kindx as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        i3 = *(*combination.offset(kindx as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                        dx = i1 as ::core::ffi::c_double
                            * *(*klatt.offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                            + i2 as ::core::ffi::c_double
                                * *(*klatt.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                            + i3 as ::core::ffi::c_double
                                * *(*klatt.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize);
                        dy = i1 as ::core::ffi::c_double
                            * *(*klatt.offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                            + i2 as ::core::ffi::c_double
                                * *(*klatt.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                            + i3 as ::core::ffi::c_double
                                * *(*klatt.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                        dz = i1 as ::core::ffi::c_double
                            * *(*klatt.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                            + i2 as ::core::ffi::c_double
                                * *(*klatt.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                            + i3 as ::core::ffi::c_double
                                * *(*klatt.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                        printf(
                            b"(%2d,%2d,%2d)(%10.5f%10.5f%10.5f)%10.5f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *(*combination.offset(kindx as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            *(*combination.offset(kindx as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*combination.offset(kindx as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                            dx / BohrR,
                            dy / BohrR,
                            dz / BohrR,
                            *distance.offset(kindx as isize) / BohrR,
                        );
                    }
                    kindx += 1;
                }
            }
        }
    }
    Ascend_Ordering(distance, ordering, tot_kpt);
    'port_c_scope_27701: {
        kindx = 0 as ::core::ffi::c_int;
        while kindx < tot_kpt {
            'port_c_scope_28367: {
                *(*ordered_com.offset(kindx as isize)).offset(0 as ::core::ffi::c_int as isize) =
                    *(*combination.offset(*ordering.offset(kindx as isize) as isize))
                        .offset(0 as ::core::ffi::c_int as isize);
                *(*ordered_com.offset(kindx as isize)).offset(1 as ::core::ffi::c_int as isize) =
                    *(*combination.offset(*ordering.offset(kindx as isize) as isize))
                        .offset(1 as ::core::ffi::c_int as isize);
                *(*ordered_com.offset(kindx as isize)).offset(2 as ::core::ffi::c_int as isize) =
                    *(*combination.offset(*ordering.offset(kindx as isize) as isize))
                        .offset(2 as ::core::ffi::c_int as isize);
            }
            kindx += 1;
        }
    }
    if debug6 == 1 as ::core::ffi::c_int {
        'port_c_scope_28126: {
            printf(b"After ordering, distance is\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_28128: {
                kindx = 0 as ::core::ffi::c_int;
                while kindx < tot_kpt {
                    'port_c_scope_28132: {
                        i1 = *(*ordered_com.offset(kindx as isize))
                            .offset(0 as ::core::ffi::c_int as isize);
                        i2 = *(*ordered_com.offset(kindx as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        i3 = *(*ordered_com.offset(kindx as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                        dx = i1 as ::core::ffi::c_double
                            * *(*klatt.offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                            + i2 as ::core::ffi::c_double
                                * *(*klatt.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                            + i3 as ::core::ffi::c_double
                                * *(*klatt.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize);
                        dy = i1 as ::core::ffi::c_double
                            * *(*klatt.offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                            + i2 as ::core::ffi::c_double
                                * *(*klatt.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                            + i3 as ::core::ffi::c_double
                                * *(*klatt.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                        dz = i1 as ::core::ffi::c_double
                            * *(*klatt.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                            + i2 as ::core::ffi::c_double
                                * *(*klatt.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                            + i3 as ::core::ffi::c_double
                                * *(*klatt.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                        printf(
                            b"(%2d,%2d,%2d) %10.5f%10.5f%10.5f %10.5f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *(*ordered_com.offset(kindx as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            *(*ordered_com.offset(kindx as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*ordered_com.offset(kindx as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                            dx / BohrR,
                            dy / BohrR,
                            dz / BohrR,
                            *distance.offset(kindx as isize) / BohrR,
                        );
                    }
                    kindx += 1;
                }
            }
        }
    }
    i = 0 as ::core::ffi::c_int;
    dx = *distance.offset(0 as ::core::ffi::c_int as isize);
    current_shell = 0 as ::core::ffi::c_int;
    'port_c_scope_27706: {
        kindx = 0 as ::core::ffi::c_int;
        while kindx < tot_kpt {
            'port_c_scope_28056: {
                if fabs(dx - *distance.offset(kindx as isize)) > smallvalue {
                    'port_c_scope_28059: {
                        *ordering.offset(current_shell as isize) = i;
                        i = 1 as ::core::ffi::c_int;
                        current_shell += 1;
                        dx = *distance.offset(kindx as isize);
                    }
                } else {
                    'port_c_scope_28060: {
                        i += 1;
                    }
                }
            }
            kindx += 1;
        }
    }
    if debug6 == 1 as ::core::ffi::c_int {
        'port_c_scope_28012: {
            printf(
                b"totally, there are %2d shells.\n\0" as *const u8 as *const ::core::ffi::c_char,
                current_shell - 1 as ::core::ffi::c_int,
            );
            'port_c_scope_28014: {
                i = 1 as ::core::ffi::c_int;
                while i < current_shell {
                    'port_c_scope_28018: {
                        printf(
                            b"%2d shell has %3d k points.\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i,
                            *ordering.offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    if current_shell - 1 as ::core::ffi::c_int > MAXSHELL {
        'port_c_scope_27992: {
            tot_shell = MAXSHELL;
        }
    } else {
        'port_c_scope_27993: {
            tot_shell = 0 as ::core::ffi::c_int;
        }
    }
    tot_vectors = 0 as ::core::ffi::c_int;
    'port_c_scope_27710: {
        i = 1 as ::core::ffi::c_int;
        while i <= tot_shell {
            'port_c_scope_27950: {
                *M_s.offset((i - 1 as ::core::ffi::c_int) as isize) = *ordering.offset(i as isize);
                tot_vectors = tot_vectors + *M_s.offset((i - 1 as ::core::ffi::c_int) as isize);
            }
            i += 1;
        }
    }
    'port_c_scope_27711: {
        i = 0 as ::core::ffi::c_int;
        while i < tot_vectors {
            'port_c_scope_27902: {
                'port_c_scope_27903: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_27907: {
                            *(*bvector.offset(i as isize)).offset(j as isize) = *(*ordered_com
                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if debug6 == 1 as ::core::ffi::c_int {
        'port_c_scope_27799: {
            kindx = 0 as ::core::ffi::c_int;
            'port_c_scope_27801: {
                i = 0 as ::core::ffi::c_int;
                while i < tot_shell {
                    'port_c_scope_27805: {
                        printf(
                            b"In shell %2d, there are %2d b vectors.\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *M_s.offset(i as isize),
                        );
                        'port_c_scope_27807: {
                            j = 0 as ::core::ffi::c_int;
                            while j < *M_s.offset(i as isize) {
                                'port_c_scope_27811: {
                                    printf(
                                        b"(%2d,%2d,%2d) %10.5f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        *(*bvector.offset(kindx as isize))
                                            .offset(0 as ::core::ffi::c_int as isize),
                                        *(*bvector.offset(kindx as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                        *(*bvector.offset(kindx as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                                        *distance
                                            .offset((kindx + 1 as ::core::ffi::c_int) as isize),
                                    );
                                    kindx += 1;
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
    *shell_num = tot_shell;
    'port_c_scope_27714: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < 8 as ::core::ffi::c_int * MAXSHELL * MAXSHELL * MAXSHELL {
            'port_c_scope_27750: {
                free(*ordered_com.offset(i1 as isize) as *mut ::core::ffi::c_void);
                free(*combination.offset(i1 as isize) as *mut ::core::ffi::c_void);
            }
            i1 += 1;
        }
    }
    free(ordering as *mut ::core::ffi::c_void);
    free(distance as *mut ::core::ffi::c_void);
    free(ordered_com as *mut ::core::ffi::c_void);
    free(combination as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Ascend_Ordering(
    mut xyz_value: *mut ::core::ffi::c_double,
    mut ordering: *mut ::core::ffi::c_int,
    mut tot_atom: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut tmp_order: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tmp_xyz: ::core::ffi::c_double = 0.;
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    'port_c_scope_28468: {
        qsort_double_int(tot_atom as ::core::ffi::c_long, xyz_value, ordering);
    };
}
unsafe extern "C" fn Set_bvector(
    mut knum_i: ::core::ffi::c_int,
    mut knum_j: ::core::ffi::c_int,
    mut knum_k: ::core::ffi::c_int,
    mut MAXSHELL: ::core::ffi::c_int,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut b: [::core::ffi::c_double; 4] = [0.; 4];
    let mut ktp: [::core::ffi::c_double; 4] = [0.; 4];
    let mut sumr: ::core::ffi::c_double = 0.;
    let mut kg: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut fpkpt: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fname: [::core::ffi::c_char; 300] = [0; 300];
    let mut kpt_num: ::core::ffi::c_int = 0;
    let mut ki: ::core::ffi::c_int = 0;
    let mut kj: ::core::ffi::c_int = 0;
    let mut kk: ::core::ffi::c_int = 0;
    let mut wb: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_wb: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut wbtot: ::core::ffi::c_double = 0.;
    let mut dkx: ::core::ffi::c_double = 0.;
    let mut dky: ::core::ffi::c_double = 0.;
    let mut dkz: ::core::ffi::c_double = 0.;
    let mut klatt: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut kplusb: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut M_s: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut shell_num: ::core::ffi::c_int = 0;
    let mut tmp_M_s: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut tmp_bvector: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut Reject_Shell: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut bdirection: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut nbdir: ::core::ffi::c_int = 0;
    let mut bindx: ::core::ffi::c_int = 0;
    let mut nindx: ::core::ffi::c_int = 0;
    let mut startbv: ::core::ffi::c_int = 0;
    let mut find_w: ::core::ffi::c_int = 0;
    let mut tmp_shellnum: ::core::ffi::c_int = 0;
    let mut searched_shell: ::core::ffi::c_int = 0;
    let mut r_num: ::core::ffi::c_int = 0;
    let mut ndegen: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut rvect: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut metric: [[::core::ffi::c_double; 3]; 3] = [[0.; 3]; 3];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_30915: {
            printf(
                b"\n r-space primitive vector (Bohr)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  tv1=%10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            printf(
                b"  tv2=%10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            printf(
                b"  tv3=%10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            printf(
                b" k-space primitive vector (Bohr^-1)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  rtv1=%10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            printf(
                b"  rtv2=%10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            printf(
                b"  rtv3=%10.6f %10.6f %10.6f\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            CGlobals::rtv[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                sqrt(
                    CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                        * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                        + CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                        + CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize],
                );
            CGlobals::rtv[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                sqrt(
                    CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                        + CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                            * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                        + CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                            * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize],
                );
            CGlobals::rtv[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                sqrt(
                    CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                        + CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                            * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                        + CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                            * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize],
                );
        }
    }
    'port_c_scope_22106: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_30868: {
                'port_c_scope_30869: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        'port_c_scope_30873: {
                            CGlobals::r_latt[(i - 1 as ::core::ffi::c_int) as usize]
                                [(j - 1 as ::core::ffi::c_int) as usize] =
                                CGlobals::tv[i as usize][j as usize];
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_22107: {
        j = 0 as ::core::ffi::c_int;
        while j < 3 as ::core::ffi::c_int {
            'port_c_scope_30750: {
                'port_c_scope_30751: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= j {
                        'port_c_scope_30755: {
                            sumr = 0.0f64;
                            'port_c_scope_30757: {
                                l = 0 as ::core::ffi::c_int;
                                while l < 3 as ::core::ffi::c_int {
                                    'port_c_scope_30803: {
                                        sumr = sumr
                                            + CGlobals::tv[(i + 1 as ::core::ffi::c_int) as usize]
                                                [(l + 1 as ::core::ffi::c_int) as usize]
                                                * CGlobals::tv
                                                    [(j + 1 as ::core::ffi::c_int) as usize]
                                                    [(l + 1 as ::core::ffi::c_int) as usize];
                                    }
                                    l += 1;
                                }
                            }
                            metric[i as usize][j as usize] = sumr;
                            if i < j {
                                'port_c_scope_30761: {
                                    metric[j as usize][i as usize] = metric[i as usize][j as usize];
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    r_num = 1 as ::core::ffi::c_int;
    rvect = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_22110: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_30710: {
                let fresh11 = &raw mut *rvect.offset(i as isize);
                *fresh11 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(r_num as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    ndegen = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(r_num as size_t),
    ) as *mut ::core::ffi::c_int;
    r_num = -(1 as ::core::ffi::c_int);
    Wigner_Seitz_Vectors(
        &raw mut metric as *mut [::core::ffi::c_double; 3],
        &raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4],
        knum_i,
        knum_j,
        knum_k,
        &raw mut r_num,
        rvect,
        ndegen,
    );
    free(ndegen as *mut ::core::ffi::c_void);
    'port_c_scope_22115: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_30648: {
                free(*rvect.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(rvect as *mut ::core::ffi::c_void);
    rvect = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_22118: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_30605: {
                let fresh12 = &raw mut *rvect.offset(i as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(r_num as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    ndegen = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(r_num as size_t),
    ) as *mut ::core::ffi::c_int;
    r_num = 0 as ::core::ffi::c_int;
    Wigner_Seitz_Vectors(
        &raw mut metric as *mut [::core::ffi::c_double; 3],
        &raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4],
        knum_i,
        knum_j,
        knum_k,
        &raw mut r_num,
        rvect,
        ndegen,
    );
    kpt_num = knum_i * knum_j * knum_k;
    kg = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(kpt_num as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_22124: {
        i = 0 as ::core::ffi::c_int;
        while i < kpt_num {
            'port_c_scope_29703: {
                let fresh13 = &raw mut *kg.offset(i as isize);
                *fresh13 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    kpt_num = 0 as ::core::ffi::c_int;
    'port_c_scope_22126: {
        i = knum_i;
        while i >= 1 as ::core::ffi::c_int {
            'port_c_scope_29590: {
                'port_c_scope_29591: {
                    j = knum_j;
                    while j >= 1 as ::core::ffi::c_int {
                        'port_c_scope_29595: {
                            'port_c_scope_29596: {
                                k = knum_k;
                                while k >= 1 as ::core::ffi::c_int {
                                    'port_c_scope_29600: {
                                        *(*kg.offset(kpt_num as isize))
                                            .offset(0 as ::core::ffi::c_int as isize) = (knum_i - i)
                                            as ::core::ffi::c_double
                                            / knum_i as ::core::ffi::c_double
                                            + 1E-12f64;
                                        *(*kg.offset(kpt_num as isize))
                                            .offset(1 as ::core::ffi::c_int as isize) = (knum_j - j)
                                            as ::core::ffi::c_double
                                            / knum_j as ::core::ffi::c_double
                                            + 1E-12f64;
                                        *(*kg.offset(kpt_num as isize))
                                            .offset(2 as ::core::ffi::c_int as isize) = (knum_k - k)
                                            as ::core::ffi::c_double
                                            / knum_k as ::core::ffi::c_double
                                            + 1E-12f64;
                                        kpt_num += 1;
                                    }
                                    k -= 1;
                                }
                            }
                        }
                        j -= 1;
                    }
                }
            }
            i -= 1;
        }
    }
    tmp_M_s = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(MAXSHELL as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_22128: {
        i = 0 as ::core::ffi::c_int;
        while i < MAXSHELL {
            'port_c_scope_29559: {
                *tmp_M_s.offset(i as isize) = 0 as ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    tmp_bvector = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((8 as ::core::ffi::c_int * MAXSHELL * MAXSHELL * MAXSHELL) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_22130: {
        i = 0 as ::core::ffi::c_int;
        while i < 8 as ::core::ffi::c_int * MAXSHELL * MAXSHELL * MAXSHELL {
            'port_c_scope_29479: {
                let fresh14 = &raw mut *tmp_bvector.offset(i as isize);
                *fresh14 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_29481: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_29485: {
                            *(*tmp_bvector.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    klatt = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_22132: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_29443: {
                let fresh15 = &raw mut *klatt.offset(i as isize);
                *fresh15 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    *(*klatt.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            / knum_i as ::core::ffi::c_double;
    *(*klatt.offset(0 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            / knum_i as ::core::ffi::c_double;
    *(*klatt.offset(0 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            / knum_i as ::core::ffi::c_double;
    *(*klatt.offset(1 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            / knum_j as ::core::ffi::c_double;
    *(*klatt.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            / knum_j as ::core::ffi::c_double;
    *(*klatt.offset(1 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            / knum_j as ::core::ffi::c_double;
    *(*klatt.offset(2 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            / knum_k as ::core::ffi::c_double;
    *(*klatt.offset(2 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            / knum_k as ::core::ffi::c_double;
    *(*klatt.offset(2 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            / knum_k as ::core::ffi::c_double;
    Shell_Structure(klatt, tmp_M_s, tmp_bvector, &raw mut shell_num, MAXSHELL);
    if shell_num == 0 as ::core::ffi::c_int {
        'port_c_scope_27432: {
            if myid == Host_ID {
                'port_c_scope_27524: {
                    printf(
                        b"******************************Error********************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"*    Can not find proper b vectors, please increase parameter     *\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"*    MAXSHELL OR change Wannier.Kgrids.                           *\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"******************************Error********************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"***********************************INFO**************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Reciprocal Lattices lengths are:%10.6f %10.6f %10.6f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                            [0 as ::core::ffi::c_int as usize],
                        CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize],
                        CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize],
                    );
                    printf(
                        b"The ratio among them are: b1:b2=%10.6f b1:b3=%10.6f b2:b3=%10.6f\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                            [0 as ::core::ffi::c_int as usize]
                            / CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize],
                        CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                            [0 as ::core::ffi::c_int as usize]
                            / CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize],
                        CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                            / CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize],
                    );
                    printf(
                        b"Message: Please try to set Wannier.Kgrid has the similar ratio as above.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"************************************INFO*************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            CGlobals::error_counter += 1;
            'port_c_scope_27435: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_27502: {
                        free(*klatt.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(klatt as *mut ::core::ffi::c_void);
            'port_c_scope_27437: {
                i = 0 as ::core::ffi::c_int;
                while i < 8 as ::core::ffi::c_int * MAXSHELL * MAXSHELL * MAXSHELL {
                    'port_c_scope_27464: {
                        free(*tmp_bvector.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(tmp_bvector as *mut ::core::ffi::c_void);
            free(tmp_M_s as *mut ::core::ffi::c_void);
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    CGlobals::tot_bvector = 0 as ::core::ffi::c_int;
    'port_c_scope_22145: {
        i = 0 as ::core::ffi::c_int;
        while i < shell_num {
            'port_c_scope_27407: {
                CGlobals::tot_bvector = CGlobals::tot_bvector + *tmp_M_s.offset(i as isize);
            }
            i += 1;
        }
    }
    Reject_Shell = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(shell_num as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_22147: {
        i = 0 as ::core::ffi::c_int;
        while i < shell_num {
            'port_c_scope_27376: {
                *Reject_Shell.offset(i as isize) = 0 as ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    tmp_wb = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(shell_num as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_shellnum = shell_num;
    searched_shell = 0 as ::core::ffi::c_int;
    find_w = 0 as ::core::ffi::c_int;
    find_w = Cal_Weight_of_Shell(
        klatt,
        tmp_M_s,
        tmp_bvector,
        &raw mut shell_num,
        tmp_wb,
        Reject_Shell,
        &raw mut searched_shell,
    );
    if find_w == 0 as ::core::ffi::c_int {
        'port_c_scope_23134: {
            if myid == Host_ID {
                'port_c_scope_24301: {
                    printf(
                        b"*************************** Error ****************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"*    Weights for b vectors (totally %3d) are not found.      *\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        tmp_shellnum,
                    );
                    printf(
                        b"*    Please increase MAXSHELL (presently it is %3d) OR       *\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        MAXSHELL,
                    );
                    printf(
                        b"*    change Wannier.Kgrids and try again                     *\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"*************************** Error ****************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"***********************************INFO**************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Reciprocal Lattices lengths are:%10.6f %10.6f %10.6f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                            [0 as ::core::ffi::c_int as usize],
                        CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize],
                        CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize],
                    );
                    printf(
                        b"The ratio among them are: b1:b2=%10.6f b1:b3=%10.6f b2:b3=%10.6f\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                            [0 as ::core::ffi::c_int as usize]
                            / CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize],
                        CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                            [0 as ::core::ffi::c_int as usize]
                            / CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize],
                        CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                            / CGlobals::rtv[0 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize],
                    );
                    printf(
                        b"Message: Please try to set Wannier.Kgrid has the similar ratio as above.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"************************************INFO*************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            CGlobals::error_counter += 1;
            free(tmp_wb as *mut ::core::ffi::c_void);
            free(Reject_Shell as *mut ::core::ffi::c_void);
            'port_c_scope_24200: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_24267: {
                        free(*klatt.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(klatt as *mut ::core::ffi::c_void);
            'port_c_scope_24202: {
                i = 0 as ::core::ffi::c_int;
                while i < 8 as ::core::ffi::c_int * MAXSHELL * MAXSHELL * MAXSHELL {
                    'port_c_scope_24229: {
                        free(*tmp_bvector.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(tmp_bvector as *mut ::core::ffi::c_void);
            free(tmp_M_s as *mut ::core::ffi::c_void);
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    } else {
        'port_c_scope_23135: {
            CGlobals::tot_bvector = 0 as ::core::ffi::c_int;
            M_s = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(shell_num as size_t),
            ) as *mut ::core::ffi::c_int;
            j = 0 as ::core::ffi::c_int;
            'port_c_scope_23139: {
                i = 0 as ::core::ffi::c_int;
                while i < searched_shell {
                    'port_c_scope_24132: {
                        if *Reject_Shell.offset(i as isize) == 0 as ::core::ffi::c_int {
                            'port_c_scope_24135: {
                                *M_s.offset(j as isize) = *tmp_M_s.offset(i as isize);
                                CGlobals::tot_bvector =
                                    CGlobals::tot_bvector + *M_s.offset(j as isize);
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            wb = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::tot_bvector as size_t),
            ) as *mut ::core::ffi::c_double;
            k = 0 as ::core::ffi::c_int;
            'port_c_scope_23142: {
                i = 0 as ::core::ffi::c_int;
                while i < shell_num {
                    'port_c_scope_24073: {
                        'port_c_scope_24074: {
                            j = 0 as ::core::ffi::c_int;
                            while j < *M_s.offset(i as isize) {
                                'port_c_scope_24078: {
                                    *wb.offset(k as isize) = *tmp_wb.offset(i as isize);
                                    k += 1;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::bvector = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::tot_bvector as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_23144: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::tot_bvector {
                    'port_c_scope_24011: {
                        let fresh16 = &raw mut *CGlobals::bvector.offset(i as isize);
                        *fresh16 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_24013: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_24017: {
                                    *(*CGlobals::bvector.offset(i as isize)).offset(j as isize) =
                                        0.0f64;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::frac_bv_int = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::tot_bvector as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_23146: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::tot_bvector {
                    'port_c_scope_23949: {
                        let fresh17 = &raw mut *CGlobals::frac_bv_int.offset(i as isize);
                        *fresh17 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_23951: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_23955: {
                                    *(*CGlobals::frac_bv_int.offset(i as isize))
                                        .offset(j as isize) = 0 as ::core::ffi::c_int;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            k = 0 as ::core::ffi::c_int;
            'port_c_scope_23148: {
                i = 0 as ::core::ffi::c_int;
                while i < searched_shell {
                    'port_c_scope_23729: {
                        if *Reject_Shell.offset(i as isize) == 0 as ::core::ffi::c_int {
                            'port_c_scope_23732: {
                                startbv = 0 as ::core::ffi::c_int;
                                if i == 0 as ::core::ffi::c_int {
                                    'port_c_scope_23890: {
                                        startbv = 0 as ::core::ffi::c_int;
                                    }
                                } else {
                                    'port_c_scope_23891: {
                                        'port_c_scope_23892: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < i {
                                                'port_c_scope_23896: {
                                                    startbv = startbv + *tmp_M_s.offset(j as isize);
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                }
                                'port_c_scope_23735: {
                                    j = startbv;
                                    while j < startbv + *tmp_M_s.offset(i as isize) {
                                        'port_c_scope_23739: {
                                            *(*CGlobals::frac_bv_int.offset(k as isize))
                                                .offset(0 as ::core::ffi::c_int as isize) =
                                                *(*tmp_bvector.offset(j as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize);
                                            *(*CGlobals::frac_bv_int.offset(k as isize))
                                                .offset(1 as ::core::ffi::c_int as isize) =
                                                *(*tmp_bvector.offset(j as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize);
                                            *(*CGlobals::frac_bv_int.offset(k as isize))
                                                .offset(2 as ::core::ffi::c_int as isize) =
                                                *(*tmp_bvector.offset(j as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize);
                                            *(*CGlobals::bvector.offset(k as isize))
                                                .offset(0 as ::core::ffi::c_int as isize) =
                                                *(*tmp_bvector.offset(j as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                    as ::core::ffi::c_double
                                                    / knum_i as ::core::ffi::c_double;
                                            *(*CGlobals::bvector.offset(k as isize))
                                                .offset(1 as ::core::ffi::c_int as isize) =
                                                *(*tmp_bvector.offset(j as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                    as ::core::ffi::c_double
                                                    / knum_j as ::core::ffi::c_double;
                                            *(*CGlobals::bvector.offset(k as isize))
                                                .offset(2 as ::core::ffi::c_int as isize) =
                                                *(*tmp_bvector.offset(j as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    as ::core::ffi::c_double
                                                    / knum_k as ::core::ffi::c_double;
                                            k += 1;
                                        }
                                        j += 1;
                                    }
                                }
                            }
                        }
                    }
                    i += 1;
                }
            }
            free(tmp_wb as *mut ::core::ffi::c_void);
            free(Reject_Shell as *mut ::core::ffi::c_void);
            'port_c_scope_23151: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_23693: {
                        free(*klatt.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(klatt as *mut ::core::ffi::c_void);
            'port_c_scope_23153: {
                i = 0 as ::core::ffi::c_int;
                while i < 8 as ::core::ffi::c_int * MAXSHELL * MAXSHELL * MAXSHELL {
                    'port_c_scope_23654: {
                        free(*tmp_bvector.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(tmp_bvector as *mut ::core::ffi::c_void);
            free(tmp_M_s as *mut ::core::ffi::c_void);
            if myid == Host_ID {
                'port_c_scope_23617: {
                    printf(
                        b"There are %2d shells and total number of b vectors is %3d\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        shell_num,
                        CGlobals::tot_bvector,
                    );
                    fflush(::core::ptr::null_mut::<FILE>());
                }
            }
            CGlobals::frac_bv = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::tot_bvector as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_23158: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::tot_bvector {
                    'port_c_scope_23581: {
                        let fresh18 = &raw mut *CGlobals::frac_bv.offset(i as isize);
                        *fresh18 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::tot_bvector = 0 as ::core::ffi::c_int;
            wbtot = 0.0f64;
            'port_c_scope_23161: {
                i = 0 as ::core::ffi::c_int;
                while i < shell_num {
                    'port_c_scope_23165: {
                        if myid == Host_ID {
                            'port_c_scope_23536: {
                                printf(
                                    b"Shell %2d has %2d b vectors:\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    i + 1 as ::core::ffi::c_int,
                                    *M_s.offset(i as isize),
                                );
                                printf(
                                    b"No.|      Fractional Coordinate     || Cartesian Coordinate (Angs^-1)||Weight_b(Angs^2)||\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        }
                        'port_c_scope_23167: {
                            j = 0 as ::core::ffi::c_int;
                            while j < *M_s.offset(i as isize) {
                                'port_c_scope_23171: {
                                    *(*CGlobals::frac_bv.offset(CGlobals::tot_bvector as isize))
                                        .offset(0 as ::core::ffi::c_int as isize) =
                                        *(*CGlobals::bvector
                                            .offset(CGlobals::tot_bvector as isize))
                                        .offset(0 as ::core::ffi::c_int as isize);
                                    *(*CGlobals::frac_bv.offset(CGlobals::tot_bvector as isize))
                                        .offset(1 as ::core::ffi::c_int as isize) =
                                        *(*CGlobals::bvector
                                            .offset(CGlobals::tot_bvector as isize))
                                        .offset(1 as ::core::ffi::c_int as isize);
                                    *(*CGlobals::frac_bv.offset(CGlobals::tot_bvector as isize))
                                        .offset(2 as ::core::ffi::c_int as isize) =
                                        *(*CGlobals::bvector
                                            .offset(CGlobals::tot_bvector as isize))
                                        .offset(2 as ::core::ffi::c_int as isize);
                                    dkx = *(*CGlobals::bvector
                                        .offset(CGlobals::tot_bvector as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                        * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                        + *(*CGlobals::bvector
                                            .offset(CGlobals::tot_bvector as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                            * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize]
                                        + *(*CGlobals::bvector
                                            .offset(CGlobals::tot_bvector as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                            * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize];
                                    dky = *(*CGlobals::bvector
                                        .offset(CGlobals::tot_bvector as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                        * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                            [2 as ::core::ffi::c_int as usize]
                                        + *(*CGlobals::bvector
                                            .offset(CGlobals::tot_bvector as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                            * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize]
                                        + *(*CGlobals::bvector
                                            .offset(CGlobals::tot_bvector as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                            * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize];
                                    dkz = *(*CGlobals::bvector
                                        .offset(CGlobals::tot_bvector as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                        * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                            [3 as ::core::ffi::c_int as usize]
                                        + *(*CGlobals::bvector
                                            .offset(CGlobals::tot_bvector as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                            * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                                [3 as ::core::ffi::c_int as usize]
                                        + *(*CGlobals::bvector
                                            .offset(CGlobals::tot_bvector as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                            * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                                [3 as ::core::ffi::c_int as usize];
                                    if myid == Host_ID {
                                        'port_c_scope_23232: {
                                            printf(
                                                b" %2d|  (%8.5f,%8.5f,%8.5f)  ||  (%8.5f,%8.5f,%8.5f) || %13.5f  ||\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                j + 1 as ::core::ffi::c_int,
                                                *(*CGlobals::bvector.offset(CGlobals::tot_bvector as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *(*CGlobals::bvector.offset(CGlobals::tot_bvector as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*CGlobals::bvector.offset(CGlobals::tot_bvector as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                                dkx / BohrR,
                                                dky / BohrR,
                                                dkz / BohrR,
                                                *wb.offset(CGlobals::tot_bvector as isize) * BohrR * BohrR,
                                            );
                                        }
                                    }
                                    *(*CGlobals::bvector.offset(CGlobals::tot_bvector as isize))
                                        .offset(0 as ::core::ffi::c_int as isize) = dkx;
                                    *(*CGlobals::bvector.offset(CGlobals::tot_bvector as isize))
                                        .offset(1 as ::core::ffi::c_int as isize) = dky;
                                    *(*CGlobals::bvector.offset(CGlobals::tot_bvector as isize))
                                        .offset(2 as ::core::ffi::c_int as isize) = dkz;
                                    wbtot = wbtot + *wb.offset(CGlobals::tot_bvector as isize);
                                    CGlobals::tot_bvector += 1;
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
    bdirection = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::tot_bvector as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_22155: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::tot_bvector {
            'port_c_scope_23104: {
                *bdirection.offset(i as isize) = -(1 as ::core::ffi::c_int);
            }
            i += 1;
        }
    }
    nbdir = 0 as ::core::ffi::c_int;
    'port_c_scope_22157: {
        bindx = 0 as ::core::ffi::c_int;
        while bindx < CGlobals::tot_bvector {
            'port_c_scope_22892: {
                k = 0 as ::core::ffi::c_int;
                if nbdir == 0 as ::core::ffi::c_int {
                    'port_c_scope_22896: {
                        *bdirection.offset(nbdir as isize) = bindx;
                        nbdir += 1;
                    }
                } else {
                    'port_c_scope_22897: {
                        'port_c_scope_22898: {
                            i = 0 as ::core::ffi::c_int;
                            while i < nbdir {
                                'port_c_scope_22920: {
                                    j = *bdirection.offset(i as isize);
                                    if (*(*CGlobals::frac_bv.offset(bindx as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        + *(*CGlobals::frac_bv.offset(j as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        * (*(*CGlobals::frac_bv.offset(bindx as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            + *(*CGlobals::frac_bv.offset(j as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                        + (*(*CGlobals::frac_bv.offset(bindx as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            + *(*CGlobals::frac_bv.offset(j as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            * (*(*CGlobals::frac_bv.offset(bindx as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                                + *(*CGlobals::frac_bv.offset(j as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                        + (*(*CGlobals::frac_bv.offset(bindx as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            + *(*CGlobals::frac_bv.offset(j as isize))
                                                .offset(2 as ::core::ffi::c_int as isize))
                                            * (*(*CGlobals::frac_bv.offset(bindx as isize))
                                                .offset(2 as ::core::ffi::c_int as isize)
                                                + *(*CGlobals::frac_bv.offset(j as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                        < 1.0e-8f64
                                    {
                                        'port_c_scope_22924: {
                                            k = 1 as ::core::ffi::c_int;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        if k == 0 as ::core::ffi::c_int {
                            'port_c_scope_22901: {
                                *bdirection.offset(nbdir as isize) = bindx;
                                nbdir += 1;
                            }
                        }
                    }
                }
            }
            bindx += 1;
        }
    }
    'port_c_scope_22158: {
        i = 0 as ::core::ffi::c_int;
        while i < nbdir {
            'port_c_scope_22783: {
                k = *bdirection.offset(i as isize);
                if myid == Host_ID && 0 as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
                    'port_c_scope_22787: {
                        printf(
                            b" %2d|  (%8.5f,%8.5f,%8.5f)  ||  (%8.5f,%8.5f,%8.5f) || %10.5f  ||\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *(*CGlobals::frac_bv.offset(k as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            *(*CGlobals::frac_bv.offset(k as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*CGlobals::frac_bv.offset(k as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                            *(*CGlobals::bvector.offset(k as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            *(*CGlobals::bvector.offset(k as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*CGlobals::bvector.offset(k as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                            *wb.offset(k as isize),
                        );
                        fflush(::core::ptr::null_mut::<FILE>());
                    }
                }
            }
            i += 1;
        }
    }
    kplusb = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(kpt_num as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_22160: {
        k = 0 as ::core::ffi::c_int;
        while k < kpt_num {
            'port_c_scope_22294: {
                let fresh19 = &raw mut *kplusb.offset(k as isize);
                *fresh19 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(CGlobals::tot_bvector as size_t),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_22296: {
                    bindx = 0 as ::core::ffi::c_int;
                    while bindx < CGlobals::tot_bvector {
                        'port_c_scope_22300: {
                            ktp[1 as ::core::ffi::c_int as usize] = *(*kg.offset(k as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                + *(*CGlobals::frac_bv.offset(bindx as isize))
                                    .offset(0 as ::core::ffi::c_int as isize);
                            ktp[2 as ::core::ffi::c_int as usize] = *(*kg.offset(k as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                + *(*CGlobals::frac_bv.offset(bindx as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                            ktp[3 as ::core::ffi::c_int as usize] = *(*kg.offset(k as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                + *(*CGlobals::frac_bv.offset(bindx as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                            'port_c_scope_22304: {
                                i = 1 as ::core::ffi::c_int;
                                while i <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_22594: {
                                        b[i as usize] = ktp[i as usize];
                                        if ktp[i as usize] >= 1.0f64 {
                                            'port_c_scope_22624: {
                                                b[i as usize] = ktp[i as usize] - 1.0f64;
                                            }
                                        }
                                        if ktp[i as usize] < 0.0f64 {
                                            'port_c_scope_22599: {
                                                b[i as usize] = ktp[i as usize] + 1.0f64;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            dkx = b[1 as ::core::ffi::c_int as usize];
                            dky = b[2 as ::core::ffi::c_int as usize];
                            dkz = b[3 as ::core::ffi::c_int as usize];
                            kj = 0 as ::core::ffi::c_int;
                            kk = -(1 as ::core::ffi::c_int);
                            'port_c_scope_22310: {
                                ki = 0 as ::core::ffi::c_int;
                                while ki < kpt_num {
                                    if fabs(
                                        dkx - *(*kg.offset(ki as isize))
                                            .offset(0 as ::core::ffi::c_int as isize),
                                    ) < smallvalue
                                        && fabs(
                                            dky - *(*kg.offset(ki as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                        ) < smallvalue
                                        && fabs(
                                            dkz - *(*kg.offset(ki as isize))
                                                .offset(2 as ::core::ffi::c_int as isize),
                                        ) < smallvalue
                                    {
                                        kj = 1 as ::core::ffi::c_int;
                                        kk = ki;
                                        break;
                                    } else {
                                        ki += 1;
                                    }
                                }
                            }
                            if kj == 0 as ::core::ffi::c_int {
                                'port_c_scope_22328: {
                                    if myid == Host_ID {
                                        'port_c_scope_22345: {
                                            printf(
                                                b"***************************** Error *********************************\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b"* Check Wannier.Kgrids, the equivalent k points for k+b not found.  *\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b"***************************** Error *********************************\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b"***********************************INFO**************************************\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b"Reciprocal Lattices lengths are:%10.6f %10.6f %10.6f\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                CGlobals::rtv[0 as ::core::ffi::c_int
                                                    as usize][0 as ::core::ffi::c_int as usize],
                                                CGlobals::rtv[0 as ::core::ffi::c_int
                                                    as usize][1 as ::core::ffi::c_int as usize],
                                                CGlobals::rtv[0 as ::core::ffi::c_int
                                                    as usize][2 as ::core::ffi::c_int as usize],
                                            );
                                            printf(
                                                b"The ratio among them are: b1:b2=%10.6f b1:b3=%10.6f b2:b3=%10.6f\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                CGlobals::rtv[0 as ::core::ffi::c_int
                                                    as usize][0 as ::core::ffi::c_int as usize]
                                                    / CGlobals::rtv[0 as ::core::ffi::c_int
                                                        as usize][1 as ::core::ffi::c_int as usize],
                                                CGlobals::rtv[0 as ::core::ffi::c_int
                                                    as usize][0 as ::core::ffi::c_int as usize]
                                                    / CGlobals::rtv[0 as ::core::ffi::c_int
                                                        as usize][2 as ::core::ffi::c_int as usize],
                                                CGlobals::rtv[0 as ::core::ffi::c_int
                                                    as usize][1 as ::core::ffi::c_int as usize]
                                                    / CGlobals::rtv[0 as ::core::ffi::c_int
                                                        as usize][2 as ::core::ffi::c_int as usize],
                                            );
                                            printf(
                                                b"Message: Please try to set Wannier.Kgrid has the similar ratio as above.\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b"************************************INFO*************************************\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                    }
                                    CGlobals::error_counter += 1;
                                    MPI_Finalize();
                                    exit(0 as ::core::ffi::c_int);
                                }
                            }
                            *(*kplusb.offset(k as isize)).offset(bindx as isize) = kk;
                        }
                        bindx += 1;
                    }
                }
            }
            k += 1;
        }
    }
    'port_c_scope_22161: {
        k = 0 as ::core::ffi::c_int;
        while k < kpt_num {
            'port_c_scope_22270: {
                free(*kplusb.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(kplusb as *mut ::core::ffi::c_void);
    free(bdirection as *mut ::core::ffi::c_void);
    free(wb as *mut ::core::ffi::c_void);
    free(M_s as *mut ::core::ffi::c_void);
    'port_c_scope_22166: {
        i = 0 as ::core::ffi::c_int;
        while i < kpt_num {
            'port_c_scope_22218: {
                free(*kg.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(kg as *mut ::core::ffi::c_void);
    free(ndegen as *mut ::core::ffi::c_void);
    'port_c_scope_22169: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_22181: {
                free(*rvect.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(rvect as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Wigner_Seitz_Vectors(
    mut metric: *mut [::core::ffi::c_double; 3],
    mut rtv: *mut [::core::ffi::c_double; 4],
    mut knum_i: ::core::ffi::c_int,
    mut knum_j: ::core::ffi::c_int,
    mut knum_k: ::core::ffi::c_int,
    mut r_num: *mut ::core::ffi::c_int,
    mut rvect: *mut *mut ::core::ffi::c_int,
    mut ndegen: *mut ::core::ffi::c_int,
) {
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut icnt: ::core::ffi::c_int = 0;
    let mut nd: [[::core::ffi::c_int; 125]; 3] = [[0; 125]; 3];
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut rnum: ::core::ffi::c_int = 0;
    let mut dist: [::core::ffi::c_double; 125] = [0.; 125];
    let mut dist_min: ::core::ffi::c_double = 0.;
    let mut rdotk: ::core::ffi::c_double = 0.;
    let mut nosym: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    nosym = 0 as ::core::ffi::c_int;
    if nosym == 1 as ::core::ffi::c_int && *r_num == -(1 as ::core::ffi::c_int) {
        'port_c_scope_30548: {
            *r_num = knum_i * knum_j * knum_k;
            return;
        }
    }
    if nosym == 1 as ::core::ffi::c_int && *r_num != -(1 as ::core::ffi::c_int) {
        'port_c_scope_30436: {
            rnum = 0 as ::core::ffi::c_int;
            'port_c_scope_30438: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < knum_i {
                    'port_c_scope_30450: {
                        'port_c_scope_30451: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < knum_j {
                                'port_c_scope_30455: {
                                    'port_c_scope_30456: {
                                        n3 = 0 as ::core::ffi::c_int;
                                        while n3 < knum_k {
                                            'port_c_scope_30460: {
                                                *(*rvect
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(rnum as isize) = n1;
                                                *(*rvect
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(rnum as isize) = n2;
                                                *(*rvect
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(rnum as isize) = n3;
                                                *ndegen.offset(rnum as isize) =
                                                    1 as ::core::ffi::c_int;
                                                rnum += 1;
                                            }
                                            n3 += 1;
                                        }
                                    }
                                }
                                n2 += 1;
                            }
                        }
                    }
                    n1 += 1;
                }
            }
            *r_num = rnum;
            return;
        }
    }
    rnum = 0 as ::core::ffi::c_int;
    'port_c_scope_29795: {
        n1 = -knum_i;
        while n1 < knum_i + 1 as ::core::ffi::c_int {
            'port_c_scope_30042: {
                'port_c_scope_30043: {
                    n2 = -knum_j;
                    while n2 < knum_j + 1 as ::core::ffi::c_int {
                        'port_c_scope_30047: {
                            'port_c_scope_30048: {
                                n3 = -knum_k;
                                while n3 < knum_k + 1 as ::core::ffi::c_int {
                                    'port_c_scope_30052: {
                                        icnt = 0 as ::core::ffi::c_int;
                                        'port_c_scope_30054: {
                                            i1 = -(2 as ::core::ffi::c_int);
                                            while i1 < 3 as ::core::ffi::c_int {
                                                'port_c_scope_30211: {
                                                    'port_c_scope_30212: {
                                                        i2 = -(2 as ::core::ffi::c_int);
                                                        while i2 < 3 as ::core::ffi::c_int {
                                                            'port_c_scope_30216: {
                                                                'port_c_scope_30217: {
                                                                    i3 = -(2 as ::core::ffi::c_int);
                                                                    while i3
                                                                        < 3 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_30221: {
                                                                            nd[0 as ::core::ffi::c_int as usize][icnt as usize] = n1
                                                                                - i1 * knum_i;
                                                                            nd[1 as ::core::ffi::c_int as usize][icnt as usize] = n2
                                                                                - i2 * knum_j;
                                                                            nd[2 as ::core::ffi::c_int as usize][icnt as usize] = n3
                                                                                - i3 * knum_k;
                                                                            dist[icnt as usize] =
                                                                                0.0f64;
                                                                            'port_c_scope_30226: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < 3 as ::core::ffi::c_int {
                                                                                    'port_c_scope_30233: {
                                                                                        'port_c_scope_30234: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < 3 as ::core::ffi::c_int {
                                                                                                'port_c_scope_30238: {
                                                                                                    dist[icnt as usize] = dist[icnt as usize]
                                                                                                        + nd[i as usize][icnt as usize] as ::core::ffi::c_double
                                                                                                            * (*metric.offset(i as isize))[j as usize]
                                                                                                            * nd[j as usize][icnt as usize] as ::core::ffi::c_double;
                                                                                                }
                                                                                                j += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    i += 1;
                                                                                }
                                                                            }
                                                                            icnt += 1;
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
                                        dist_min = dist[0 as ::core::ffi::c_int as usize];
                                        'port_c_scope_30056: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < icnt {
                                                'port_c_scope_30171: {
                                                    if dist_min > dist[i as usize] {
                                                        'port_c_scope_30174: {
                                                            dist_min = dist[i as usize];
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                        if fabs(dist[62 as ::core::ffi::c_int as usize] - dist_min)
                                            < 0.0000001f64
                                        {
                                            'port_c_scope_30059: {
                                                if *r_num != -(1 as ::core::ffi::c_int) {
                                                    'port_c_scope_30065: {
                                                        *ndegen.offset(rnum as isize) =
                                                            0 as ::core::ffi::c_int;
                                                        'port_c_scope_30067: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < 125 as ::core::ffi::c_int {
                                                                'port_c_scope_30110: {
                                                                    if fabs(
                                                                        dist[i as usize] - dist_min,
                                                                    ) < 0.0000001f64
                                                                    {
                                                                        'port_c_scope_30113: {
                                                                            let fresh27 =
                                                                                &raw mut *ndegen
                                                                                    .offset(
                                                                                    rnum as isize,
                                                                                );
                                                                            *fresh27 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        *(*rvect.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(rnum as isize) = n1;
                                                        *(*rvect.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(rnum as isize) = n2;
                                                        *(*rvect.offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(rnum as isize) = n3;
                                                    }
                                                }
                                                rnum += 1;
                                            }
                                        }
                                    }
                                    n3 += 1;
                                }
                            }
                        }
                        n2 += 1;
                    }
                }
            }
            n1 += 1;
        }
    }
    if *r_num == -(1 as ::core::ffi::c_int) {
        'port_c_scope_30024: {
            *r_num = rnum;
            return;
        }
    }
    *r_num = rnum;
    if myid == Host_ID {
        'port_c_scope_30004: {
            printf(
                b"There are %i lattice points found in Wigner-Seitz supercell.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                rnum,
            );
        }
    }
    dist_min = 0.0f64;
    'port_c_scope_29800: {
        i = 0 as ::core::ffi::c_int;
        while i < rnum {
            'port_c_scope_29974: {
                dist_min = dist_min + 1.0f64 / *ndegen.offset(i as isize) as ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    if fabs(
        dist_min
            - knum_i as ::core::ffi::c_double
                * knum_j as ::core::ffi::c_double
                * knum_k as ::core::ffi::c_double,
    ) > smallvalue
    {
        'port_c_scope_29803: {
            if myid == Host_ID {
                'port_c_scope_29818: {
                    printf(
                        b"**************************** Error **********************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"*   In Wigner_Seitz_Vectors subroutine, error happens.  *\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"*   Please change setting of Wannier.Kgrid.             *\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"**************************** Error **********************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"***********************************INFO**************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Reciprocal Lattices lengths are:%10.6f %10.6f %10.6f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*rtv.offset(0 as ::core::ffi::c_int as isize))
                            [0 as ::core::ffi::c_int as usize],
                        (*rtv.offset(0 as ::core::ffi::c_int as isize))
                            [1 as ::core::ffi::c_int as usize],
                        (*rtv.offset(0 as ::core::ffi::c_int as isize))
                            [2 as ::core::ffi::c_int as usize],
                    );
                    printf(
                        b"The ratio among them are: b1:b2=%10.6f b1:b3=%10.6f b2:b3=%10.6f\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*rtv.offset(0 as ::core::ffi::c_int as isize))
                            [0 as ::core::ffi::c_int as usize]
                            / (*rtv.offset(0 as ::core::ffi::c_int as isize))
                                [1 as ::core::ffi::c_int as usize],
                        (*rtv.offset(0 as ::core::ffi::c_int as isize))
                            [0 as ::core::ffi::c_int as usize]
                            / (*rtv.offset(0 as ::core::ffi::c_int as isize))
                                [2 as ::core::ffi::c_int as usize],
                        (*rtv.offset(0 as ::core::ffi::c_int as isize))
                            [1 as ::core::ffi::c_int as usize]
                            / (*rtv.offset(0 as ::core::ffi::c_int as isize))
                                [2 as ::core::ffi::c_int as usize],
                    );
                    printf(
                        b"Message: Please try to set Wannier.Kgrid has the similar ratio as above.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"************************************INFO*************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            CGlobals::error_counter += 1;
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, ompi_predefined_op_t, EXX_t,
        MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_sum: ompi_predefined_op_t;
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
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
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
        pub(super) static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Rp: *mut dcomplex;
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
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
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
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele1: ::core::ffi::c_double;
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
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele0: ::core::ffi::c_double;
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
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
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
        pub(super) static mut Total_OrbitalMomentz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomenty: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle0: ::core::ffi::c_double;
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
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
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
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Ecut: ::core::ffi::c_double;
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
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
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
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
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
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q3_GB: ::core::ffi::c_double;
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
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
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
        pub(super) static mut unitvector_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut coordinates_unit: ::core::ffi::c_int;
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
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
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
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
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
        pub(super) static mut XC_switch: ::core::ffi::c_int;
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
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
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
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PreNum: ::core::ffi::c_int;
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
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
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
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Extrapolated_Charge_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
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
        pub(super) static mut empty_states_orbitals_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_orbitals_sidx: ::core::ffi::c_int;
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
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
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
        pub(super) static mut Mag_Field_Spin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mag_Field_Orbital: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut scf_fixed_origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dVHart_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dftD_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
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
        pub(super) static mut Core_Hole_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Orbital: [::core::ffi::c_char; 40];
    }
    unsafe extern "C" {
        pub(super) static mut Shortest_CellVec: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut base_core_hole_penalty_value: ::core::ffi::c_double;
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
        pub(super) static mut Wannier_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid3: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Readin_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_kmesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Readin_Overlap_Matrix: ::core::ffi::c_int;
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
        pub(super) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut orderN_SNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MSpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGrid1: ::core::ffi::c_int;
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
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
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
        pub(super) static mut ESM_wall_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_switch: ::core::ffi::c_int;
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
        pub(super) static mut nblk: ::core::ffi::c_int;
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
        pub(super) static mut bhandle2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut ictxt1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF3: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid3: ::core::ffi::c_int;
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
        pub(super) static mut iH_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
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
    #[no_mangle]
    pub static mut error_counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    #[no_mangle]
    pub static mut tot_bvector: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut bvector: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut frac_bv: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut frac_bv_int: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    unsafe extern "C" {
        pub(super) static mut r_latt: [[::core::ffi::c_double; 3]; 3];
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
pub struct __dirstream {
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
pub struct ompi_request_t {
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
