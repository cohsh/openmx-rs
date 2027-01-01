// Original source: source/RestartFileDFT.c.
// /**********************************************************************
//   RestartFileDFT.c:
//
//    RestartFileDFT.c is a subroutine to make a set of restart files whose
//    file name is 'filename', and to read a set of restart files whose file
//    name is 'restart_filename'.
//
//   Log of RestartFileDFT.c:
//
//    22/Nov/2001  Released by T. Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn remove(__filename: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn rename(
        __old: *const ::core::ffi::c_char,
        __new: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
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
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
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
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn mkdir(__path: *const ::core::ffi::c_char, __mode: __mode_t) -> ::core::ffi::c_int;
    fn Density_Grid_Copy_B2D(Density_Grid_B0: *mut *mut ::core::ffi::c_double);
    fn Eigen_lapack(
        a: *mut *mut ::core::ffi::c_double,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EVmax: ::core::ffi::c_int,
    );
    fn rnd(width: ::core::ffi::c_double) -> ::core::ffi::c_double;
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    #[link_name = "port_MPI_Barrier"]
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn Port_c(_: ::core::ffi::c_double, _: ::core::ffi::c_double) -> dcomplex;
    fn Port_cadd(_: dcomplex, _: dcomplex) -> dcomplex;
    fn Port_cmul(_: dcomplex, _: dcomplex) -> dcomplex;
    fn Port_crmul(_: dcomplex, _: ::core::ffi::c_double) -> dcomplex;
    fn Port_rcadd(_: ::core::ffi::c_double, _: dcomplex) -> dcomplex;
    fn Port_rcsub(_: ::core::ffi::c_double, _: dcomplex) -> dcomplex;
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __mode_t = ::core::ffi::c_uint;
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
pub const fp_bsize: ::core::ffi::c_int = 2097152 as ::core::ffi::c_int;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn RestartFileDFT(
    mut mode: *mut ::core::ffi::c_char,
    mut MD_iter: ::core::ffi::c_int,
    mut Uele: *mut ::core::ffi::c_double,
    mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntH: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut etime: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let mut ret1: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut extpln_coes: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    *etime = 0.0f64;
    dtime(&raw mut Stime);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if CGlobals::ML_flag != 0 {
        return 0 as ::core::ffi::c_int;
    }
    ret = 1 as ::core::ffi::c_int;
    if strcasecmp(mode, b"write\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11282: {
            MPI_Barrier(CGlobals::mpi_comm_level1);
            if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                Output_HKS(MD_iter, Uele, H);
            } else if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
                Output_HKS(MD_iter, Uele, CntH);
            }
            MPI_Barrier(CGlobals::mpi_comm_level1);
            Output_Charge_Density(MD_iter);
        }
    } else if strcasecmp(mode, b"read\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11285: {
            extpln_coes = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                    (CGlobals::Extrapolated_Charge_History + 2 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut ::core::ffi::c_double;
            Extp_Charge(MD_iter, extpln_coes);
            if CGlobals::Use_of_Collinear_Restart == 0 as ::core::ffi::c_int {
                'port_c_scope_12696: {
                    if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                        ret = Input_HKS(MD_iter, Uele, H);
                    } else if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
                        ret = Input_HKS(MD_iter, Uele, CntH);
                    }
                }
            }
            ret1 = Input_Charge_Density(MD_iter, extpln_coes);
            if CGlobals::Use_of_Collinear_Restart == 0 as ::core::ffi::c_int {
                'port_c_scope_11301: {
                    ret *= ret1;
                }
            } else if CGlobals::Use_of_Collinear_Restart == 1 as ::core::ffi::c_int {
                'port_c_scope_11304: {
                    ret = ret1;
                }
            }
            free(extpln_coes as *mut ::core::ffi::c_void);
        }
    }
    dtime(&raw mut Etime);
    *etime = Etime - Stime;
    return ret;
}
unsafe extern "C" fn Extp_Charge(
    mut MD_iter: ::core::ffi::c_int,
    mut extpln_coes: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut flag_nan: ::core::ffi::c_int = 0;
    let mut flag_improper: ::core::ffi::c_int = 0;
    let mut NumHis: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut A: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut IA: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut B: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut nanchar: [::core::ffi::c_char; 300] = [0; 300];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    'port_c_scope_14461: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Extrapolated_Charge_History {
            'port_c_scope_15749: {
                *extpln_coes.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    *extpln_coes.offset(0 as ::core::ffi::c_int as isize) = 1.0f64;
    if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
        return;
    }
    if CGlobals::Extrapolated_Charge_History < MD_iter
        && (1 as ::core::ffi::c_int) < CGlobals::Extrapolated_Charge_History
    {
        'port_c_scope_14605: {
            A = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    (CGlobals::Extrapolated_Charge_History + 2 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_14607: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Extrapolated_Charge_History + 2 as ::core::ffi::c_int {
                    'port_c_scope_15681: {
                        let fresh0 = &raw mut *A.offset(i as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::Extrapolated_Charge_History
                                        + 2 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            IA = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    (CGlobals::Extrapolated_Charge_History + 2 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_14609: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Extrapolated_Charge_History + 2 as ::core::ffi::c_int {
                    'port_c_scope_15633: {
                        let fresh1 = &raw mut *IA.offset(i as isize);
                        *fresh1 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::Extrapolated_Charge_History
                                        + 2 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            B = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                    (CGlobals::Extrapolated_Charge_History + 2 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut ::core::ffi::c_double;
            NumHis = MD_iter - 1 as ::core::ffi::c_int;
            if CGlobals::Extrapolated_Charge_History < NumHis {
                'port_c_scope_15600: {
                    NumHis = CGlobals::Extrapolated_Charge_History;
                }
            }
            'port_c_scope_14613: {
                i = 0 as ::core::ffi::c_int;
                while i < NumHis {
                    'port_c_scope_15502: {
                        'port_c_scope_15503: {
                            j = i;
                            while j < NumHis {
                                'port_c_scope_15507: {
                                    sum = rnd(1.0e-16f64);
                                    'port_c_scope_15509: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < 3 as ::core::ffi::c_int * CGlobals::atomnum {
                                            'port_c_scope_15539: {
                                                sum += *(*CGlobals::His_Gxyz.offset(i as isize))
                                                    .offset(k as isize)
                                                    * *(*CGlobals::His_Gxyz.offset(j as isize))
                                                        .offset(k as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                    *(*A.offset(i as isize)).offset(j as isize) = sum;
                                    *(*A.offset(j as isize)).offset(i as isize) = sum;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_14614: {
                i = 0 as ::core::ffi::c_int;
                while i < NumHis {
                    'port_c_scope_15382: {
                        sum = 0.0f64;
                        k = 0 as ::core::ffi::c_int;
                        'port_c_scope_15385: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= CGlobals::atomnum {
                                'port_c_scope_15398: {
                                    sum += *(*CGlobals::His_Gxyz.offset(i as isize))
                                        .offset(k as isize)
                                        * *(*CGlobals::Gxyz.offset(j as isize))
                                            .offset(1 as ::core::ffi::c_int as isize);
                                    k += 1;
                                    sum += *(*CGlobals::His_Gxyz.offset(i as isize))
                                        .offset(k as isize)
                                        * *(*CGlobals::Gxyz.offset(j as isize))
                                            .offset(2 as ::core::ffi::c_int as isize);
                                    k += 1;
                                    sum += *(*CGlobals::His_Gxyz.offset(i as isize))
                                        .offset(k as isize)
                                        * *(*CGlobals::Gxyz.offset(j as isize))
                                            .offset(3 as ::core::ffi::c_int as isize);
                                    k += 1;
                                }
                                j += 1;
                            }
                        }
                        *B.offset(i as isize) = sum;
                    }
                    i += 1;
                }
            }
            Inverse(NumHis - 1 as ::core::ffi::c_int, A, IA);
            'port_c_scope_14616: {
                i = 0 as ::core::ffi::c_int;
                while i < NumHis {
                    'port_c_scope_14940: {
                        sum = 0.0f64;
                        'port_c_scope_14942: {
                            j = 0 as ::core::ffi::c_int;
                            while j < NumHis {
                                'port_c_scope_14955: {
                                    sum += *(*IA.offset(i as isize)).offset(j as isize)
                                        * *B.offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                        *extpln_coes.offset(i as isize) = sum;
                    }
                    i += 1;
                }
            }
            flag_nan = 0 as ::core::ffi::c_int;
            'port_c_scope_14618: {
                i = 0 as ::core::ffi::c_int;
                while i < NumHis {
                    'port_c_scope_14845: {
                        sprintf(
                            &raw mut nanchar as *mut ::core::ffi::c_char,
                            b"%8.4f\0" as *const u8 as *const ::core::ffi::c_char,
                            *extpln_coes.offset(i as isize),
                        );
                        if !strstr(
                            &raw mut nanchar as *mut ::core::ffi::c_char,
                            b"nan\0" as *const u8 as *const ::core::ffi::c_char,
                        )
                        .is_null()
                            || !strstr(
                                &raw mut nanchar as *mut ::core::ffi::c_char,
                                b"NaN\0" as *const u8 as *const ::core::ffi::c_char,
                            )
                            .is_null()
                            || !strstr(
                                &raw mut nanchar as *mut ::core::ffi::c_char,
                                b"inf\0" as *const u8 as *const ::core::ffi::c_char,
                            )
                            .is_null()
                            || !strstr(
                                &raw mut nanchar as *mut ::core::ffi::c_char,
                                b"Inf\0" as *const u8 as *const ::core::ffi::c_char,
                            )
                            .is_null()
                        {
                            'port_c_scope_14849: {
                                flag_nan = 1 as ::core::ffi::c_int;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if flag_nan == 1 as ::core::ffi::c_int {
                'port_c_scope_14809: {
                    'port_c_scope_14810: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::Extrapolated_Charge_History {
                            'port_c_scope_14821: {
                                *extpln_coes.offset(i as isize) = 0.0f64;
                            }
                            i += 1;
                        }
                    }
                    *extpln_coes.offset(0 as ::core::ffi::c_int as isize) = 1.0f64;
                }
            }
            flag_improper = 0 as ::core::ffi::c_int;
            'port_c_scope_14621: {
                i = 0 as ::core::ffi::c_int;
                while i < NumHis {
                    'port_c_scope_14780: {
                        if 10.0f64 < fabs(*extpln_coes.offset(i as isize)) {
                            flag_improper = 1 as ::core::ffi::c_int;
                        }
                    }
                    i += 1;
                }
            }
            sum = 0.0f64;
            'port_c_scope_14623: {
                i = 0 as ::core::ffi::c_int;
                while i < NumHis {
                    'port_c_scope_14755: {
                        sum += *extpln_coes.offset(i as isize);
                    }
                    i += 1;
                }
            }
            if 0.001f64 < fabs(sum - 1.0f64) {
                flag_improper = 1 as ::core::ffi::c_int;
            }
            if flag_improper == 1 as ::core::ffi::c_int {
                'port_c_scope_14705: {
                    'port_c_scope_14706: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::Extrapolated_Charge_History {
                            'port_c_scope_14717: {
                                *extpln_coes.offset(i as isize) = 0.0f64;
                            }
                            i += 1;
                        }
                    }
                    *extpln_coes.offset(0 as ::core::ffi::c_int as isize) = 1.0f64;
                }
            }
            'port_c_scope_14626: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Extrapolated_Charge_History + 2 as ::core::ffi::c_int {
                    'port_c_scope_14681: {
                        free(*A.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(A as *mut ::core::ffi::c_void);
            'port_c_scope_14628: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Extrapolated_Charge_History + 2 as ::core::ffi::c_int {
                    'port_c_scope_14648: {
                        free(*IA.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(IA as *mut ::core::ffi::c_void);
            free(B as *mut ::core::ffi::c_void);
        }
    }
    'port_c_scope_14465: {
        i = CGlobals::Extrapolated_Charge_History - 2 as ::core::ffi::c_int;
        while 0 as ::core::ffi::c_int <= i {
            'port_c_scope_14554: {
                'port_c_scope_14555: {
                    k = 0 as ::core::ffi::c_int;
                    while k < 3 as ::core::ffi::c_int * CGlobals::atomnum {
                        'port_c_scope_14559: {
                            *(*CGlobals::His_Gxyz.offset((i + 1 as ::core::ffi::c_int) as isize))
                                .offset(k as isize) =
                                *(*CGlobals::His_Gxyz.offset(i as isize)).offset(k as isize);
                        }
                        k += 1;
                    }
                }
            }
            i -= 1;
        }
    }
    k = 0 as ::core::ffi::c_int;
    'port_c_scope_14467: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_14471: {
                *(*CGlobals::His_Gxyz.offset(0 as ::core::ffi::c_int as isize))
                    .offset(k as isize) =
                    *(*CGlobals::Gxyz.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize);
                k += 1;
                *(*CGlobals::His_Gxyz.offset(0 as ::core::ffi::c_int as isize))
                    .offset(k as isize) =
                    *(*CGlobals::Gxyz.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize);
                k += 1;
                *(*CGlobals::His_Gxyz.offset(0 as ::core::ffi::c_int as isize))
                    .offset(k as isize) =
                    *(*CGlobals::Gxyz.offset(i as isize)).offset(3 as ::core::ffi::c_int as isize);
                k += 1;
            }
            i += 1;
        }
    };
}
unsafe extern "C" fn Inverse(
    mut n: ::core::ffi::c_int,
    mut a: *mut *mut ::core::ffi::c_double,
    mut ia: *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut a0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut iko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    a0 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
            (CGlobals::Extrapolated_Charge_History + 3 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_15019: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Extrapolated_Charge_History + 3 as ::core::ffi::c_int {
            'port_c_scope_15334: {
                let fresh2 = &raw mut *a0.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        (CGlobals::Extrapolated_Charge_History + 3 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
                (*fresh2).write_bytes(0, if i == 0 { (n + 2) as usize } else { 1 });
            }
            i += 1;
        }
    }
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
            (CGlobals::Extrapolated_Charge_History + 3 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut ::core::ffi::c_double;
    iko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
            (CGlobals::Extrapolated_Charge_History + 3 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_15022: {
        i = 0 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_15256: {
                'port_c_scope_15257: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_15261: {
                            *(*a0.offset((i + 1 as ::core::ffi::c_int) as isize))
                                .offset((j + 1 as ::core::ffi::c_int) as isize) =
                                *(*a.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    Eigen_lapack(
        a0,
        ko,
        n + 1 as ::core::ffi::c_int,
        n + 1 as ::core::ffi::c_int,
    );
    'port_c_scope_15024: {
        i = 1 as ::core::ffi::c_int;
        while i <= n + 1 as ::core::ffi::c_int {
            'port_c_scope_15183: {
                if fabs(*ko.offset(i as isize)) < 1.0e-15f64 {
                    *iko.offset(i as isize) = 0.0f64;
                } else {
                    *iko.offset(i as isize) = 1.0f64 / *ko.offset(i as isize);
                }
            }
            i += 1;
        }
    }
    'port_c_scope_15025: {
        i = 1 as ::core::ffi::c_int;
        while i <= n + 1 as ::core::ffi::c_int {
            'port_c_scope_15081: {
                'port_c_scope_15082: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n + 1 as ::core::ffi::c_int {
                        'port_c_scope_15086: {
                            sum = 0.0f64;
                            'port_c_scope_15088: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= n + 1 as ::core::ffi::c_int {
                                    'port_c_scope_15111: {
                                        sum += *(*a0.offset(i as isize)).offset(k as isize)
                                            * *iko.offset(k as isize)
                                            * *(*a0.offset(j as isize)).offset(k as isize);
                                    }
                                    k += 1;
                                }
                            }
                            *(*ia.offset((i - 1 as ::core::ffi::c_int) as isize))
                                .offset((j - 1 as ::core::ffi::c_int) as isize) = sum;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_15026: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Extrapolated_Charge_History + 3 as ::core::ffi::c_int {
            'port_c_scope_15054: {
                free(*a0.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(a0 as *mut ::core::ffi::c_void);
    free(ko as *mut ::core::ffi::c_void);
    free(iko as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Input_HKS(
    mut MD_iter: ::core::ffi::c_int,
    mut Uele: *mut ::core::ffi::c_double,
    mut CH: *mut *mut *mut *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut can: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut pSCF: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut TNO1: ::core::ffi::c_int = 0;
    let mut TNO2: ::core::ffi::c_int = 0;
    let mut h_AN0: ::core::ffi::c_int = 0;
    let mut Gh_AN0: ::core::ffi::c_int = 0;
    let mut Rn0: ::core::ffi::c_int = 0;
    let mut wan20: ::core::ffi::c_int = 0;
    let mut TNO20: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut p_vec: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut po: ::core::ffi::c_int = 0;
    let mut my_check: ::core::ffi::c_int = 0;
    let mut exit_flag: ::core::ffi::c_int = 0;
    let mut pFNAN: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut l10: ::core::ffi::c_int = 0;
    let mut l20: ::core::ffi::c_int = 0;
    let mut l30: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut fileHKS: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut tmpvec: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    tmpvec = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    my_check = 1 as ::core::ffi::c_int;
    'port_c_scope_12739: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_12755: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                TNO1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                sprintf(
                    &raw mut fileHKS as *mut ::core::ffi::c_char,
                    b"%s%s_rst/%s.rst%i\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
                    Gc_AN,
                );
                fp = fopen(
                    &raw mut fileHKS as *mut ::core::ffi::c_char,
                    b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if !fp.is_null() {
                    'port_c_scope_12762: {
                        setvbuf(
                            fp,
                            &raw mut buf as *mut ::core::ffi::c_char,
                            _IOFBF,
                            fp_bsize as size_t,
                        );
                        fread(
                            &raw mut i_vec as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            10 as size_t,
                            fp,
                        );
                        pFNAN = i_vec[8 as ::core::ffi::c_int as usize];
                        if i_vec[0 as ::core::ffi::c_int as usize] != CGlobals::SpinP_switch
                            || i_vec[1 as ::core::ffi::c_int as usize]
                                != CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize]
                            || i_vec[2 as ::core::ffi::c_int as usize]
                                != CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize]
                            || i_vec[4 as ::core::ffi::c_int as usize]
                                != CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                            || i_vec[5 as ::core::ffi::c_int as usize] != CGlobals::atomnum
                            || i_vec[6 as ::core::ffi::c_int as usize] != wan1
                            || i_vec[7 as ::core::ffi::c_int as usize] != TNO1
                        {
                            'port_c_scope_14109: {
                                if CGlobals::core_hole_state_flag == 0 as ::core::ffi::c_int {
                                    'port_c_scope_14112: {
                                        printf(
                                            b"Failed (1) in reading the restart file %s\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            &raw mut fileHKS as *mut ::core::ffi::c_char,
                                        );
                                        fflush(CGlobals::stdout);
                                        my_check = 0 as ::core::ffi::c_int;
                                    }
                                } else if CGlobals::core_hole_state_flag == 1 as ::core::ffi::c_int
                                    && i_vec[0 as ::core::ffi::c_int as usize]
                                        == CGlobals::SpinP_switch
                                    && i_vec[1 as ::core::ffi::c_int as usize]
                                        == CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize]
                                    && i_vec[2 as ::core::ffi::c_int as usize]
                                        == CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize]
                                    && i_vec[4 as ::core::ffi::c_int as usize]
                                        == CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                    && i_vec[5 as ::core::ffi::c_int as usize] == CGlobals::atomnum
                                {
                                    'port_c_scope_14115: {}
                                } else {
                                    'port_c_scope_14116: {
                                        printf(
                                            b"Failed (1) in reading the restart file %s\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            &raw mut fileHKS as *mut ::core::ffi::c_char,
                                        );
                                        fflush(CGlobals::stdout);
                                        my_check = 0 as ::core::ffi::c_int;
                                    }
                                }
                            }
                        }
                        if my_check != 0 as ::core::ffi::c_int {
                            'port_c_scope_12797: {
                                p_vec = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                        .wrapping_mul((pFNAN + 1 as ::core::ffi::c_int) as size_t)
                                        .wrapping_mul(6 as size_t),
                                )
                                    as *mut ::core::ffi::c_int;
                                fread(
                                    p_vec as *mut ::core::ffi::c_void,
                                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                    ((pFNAN + 1 as ::core::ffi::c_int) * 6 as ::core::ffi::c_int)
                                        as size_t,
                                    fp,
                                );
                                fread(
                                    Uele as *mut ::core::ffi::c_void,
                                    ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                    1 as size_t,
                                    fp,
                                );
                                'port_c_scope_12801: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_13628: {
                                            'port_c_scope_13629: {
                                                h_AN0 = 0 as ::core::ffi::c_int;
                                                while h_AN0 <= pFNAN {
                                                    'port_c_scope_13633: {
                                                        Gh_AN0 = *p_vec.offset(h_AN0 as isize);
                                                        l10 = *p_vec.offset(
                                                            ((pFNAN + 1 as ::core::ffi::c_int)
                                                                * 1 as ::core::ffi::c_int
                                                                + h_AN0)
                                                                as isize,
                                                        );
                                                        l20 = *p_vec.offset(
                                                            ((pFNAN + 1 as ::core::ffi::c_int)
                                                                * 2 as ::core::ffi::c_int
                                                                + h_AN0)
                                                                as isize,
                                                        );
                                                        l30 = *p_vec.offset(
                                                            ((pFNAN + 1 as ::core::ffi::c_int)
                                                                * 3 as ::core::ffi::c_int
                                                                + h_AN0)
                                                                as isize,
                                                        );
                                                        wan20 = *p_vec.offset(
                                                            ((pFNAN + 1 as ::core::ffi::c_int)
                                                                * 4 as ::core::ffi::c_int
                                                                + h_AN0)
                                                                as isize,
                                                        );
                                                        TNO20 = *p_vec.offset(
                                                            ((pFNAN + 1 as ::core::ffi::c_int)
                                                                * 5 as ::core::ffi::c_int
                                                                + h_AN0)
                                                                as isize,
                                                        );
                                                        exit_flag = 0 as ::core::ffi::c_int;
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        loop {
                                                            'port_c_scope_13678: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Rn = *(*CGlobals::ncn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                l1 = *(*CGlobals::atv_ijk
                                                                    .offset(Rn as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                l2 = *(*CGlobals::atv_ijk
                                                                    .offset(Rn as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                l3 = *(*CGlobals::atv_ijk
                                                                    .offset(Rn as isize))
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                wan2 = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                TNO2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(wan2 as isize);
                                                                if Gh_AN == Gh_AN0
                                                                    && l1 == l10
                                                                    && l2 == l20
                                                                    && l3 == l30
                                                                    && wan2 == wan20
                                                                    && TNO2 == TNO20
                                                                {
                                                                    'port_c_scope_13705: {
                                                                        'port_c_scope_13706: {
                                                                            i = 0 as ::core::ffi::c_int;
                                                                            while i < TNO1 {
                                                                                'port_c_scope_13802: {
                                                                                    fread(
                                                                                        (*(*(*(*CH.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize)
                                                                                            as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                                                                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                                        TNO2 as size_t,
                                                                                        fp,
                                                                                    );
                                                                                }
                                                                                i += 1;
                                                                            }
                                                                        }
                                                                        if i_vec[9 as ::core::ffi::c_int as usize]
                                                                            == 0 as ::core::ffi::c_int
                                                                            && CGlobals::SO_switch == 1 as ::core::ffi::c_int
                                                                            && spin == 2 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_13713: {
                                                                                'port_c_scope_13714: {
                                                                                    i = 0 as ::core::ffi::c_int;
                                                                                    while i < TNO1 {
                                                                                        'port_c_scope_13718: {
                                                                                            'port_c_scope_13719: {
                                                                                                j = 0 as ::core::ffi::c_int;
                                                                                                while j < TNO2 {
                                                                                                    'port_c_scope_13723: {
                                                                                                        *(*(*(*(*CH.offset(2 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(h_AN as isize))
                                                                                                            .offset(i as isize))
                                                                                                            .offset(j as isize)
                                                                                                            += *(*(*(*(*CGlobals::HNL.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset(i as isize))
                                                                                                                .offset(j as isize);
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
                                                                        exit_flag =
                                                                            1 as ::core::ffi::c_int;
                                                                    }
                                                                }
                                                                h_AN += 1;
                                                            }
                                                            if !(h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                                && exit_flag
                                                                    == 0 as ::core::ffi::c_int)
                                                            {
                                                                break;
                                                            }
                                                        }
                                                        if exit_flag == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_13645: {
                                                                'port_c_scope_13646: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < TNO1 {
                                                                        'port_c_scope_13650: {
                                                                            fread(
                                                                                tmpvec.offset(0 as ::core::ffi::c_int as isize)
                                                                                    as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                                                                                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                                TNO20 as size_t,
                                                                                fp,
                                                                            );
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    h_AN0 += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                    'port_c_scope_13185: {
                                        'port_c_scope_13186: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin < CGlobals::SpinP_switch {
                                                'port_c_scope_13190: {
                                                    'port_c_scope_13191: {
                                                        h_AN0 = 0 as ::core::ffi::c_int;
                                                        while h_AN0 <= pFNAN {
                                                            'port_c_scope_13195: {
                                                                Gh_AN0 =
                                                                    *p_vec.offset(h_AN0 as isize);
                                                                l10 = *p_vec.offset(
                                                                    ((pFNAN
                                                                        + 1 as ::core::ffi::c_int)
                                                                        * 1 as ::core::ffi::c_int
                                                                        + h_AN0)
                                                                        as isize,
                                                                );
                                                                l20 = *p_vec.offset(
                                                                    ((pFNAN
                                                                        + 1 as ::core::ffi::c_int)
                                                                        * 2 as ::core::ffi::c_int
                                                                        + h_AN0)
                                                                        as isize,
                                                                );
                                                                l30 = *p_vec.offset(
                                                                    ((pFNAN
                                                                        + 1 as ::core::ffi::c_int)
                                                                        * 3 as ::core::ffi::c_int
                                                                        + h_AN0)
                                                                        as isize,
                                                                );
                                                                wan20 = *p_vec.offset(
                                                                    ((pFNAN
                                                                        + 1 as ::core::ffi::c_int)
                                                                        * 4 as ::core::ffi::c_int
                                                                        + h_AN0)
                                                                        as isize,
                                                                );
                                                                TNO20 = *p_vec.offset(
                                                                    ((pFNAN
                                                                        + 1 as ::core::ffi::c_int)
                                                                        * 5 as ::core::ffi::c_int
                                                                        + h_AN0)
                                                                        as isize,
                                                                );
                                                                exit_flag = 0 as ::core::ffi::c_int;
                                                                h_AN = 0 as ::core::ffi::c_int;
                                                                loop {
                                                                    'port_c_scope_13240: {
                                                                        Gh_AN = *(*CGlobals::natn
                                                                            .offset(
                                                                                Gc_AN as isize,
                                                                            ))
                                                                        .offset(h_AN as isize);
                                                                        Rn = *(*CGlobals::ncn
                                                                            .offset(
                                                                                Gc_AN as isize,
                                                                            ))
                                                                        .offset(h_AN as isize);
                                                                        l1 = *(*CGlobals::atv_ijk
                                                                            .offset(Rn as isize))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        l2 = *(*CGlobals::atv_ijk
                                                                            .offset(Rn as isize))
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        l3 = *(*CGlobals::atv_ijk
                                                                            .offset(Rn as isize))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        wan2 =
                                                                            *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                        TNO2 = *CGlobals::Spe_Total_CNO
                                                                            .offset(wan2 as isize);
                                                                        if Gh_AN == Gh_AN0
                                                                            && l1 == l10
                                                                            && l2 == l20
                                                                            && l3 == l30
                                                                            && wan2 == wan20
                                                                            && TNO2 == TNO20
                                                                        {
                                                                            'port_c_scope_13267: {
                                                                                'port_c_scope_13268: {
                                                                                    i = 0 as ::core::ffi::c_int;
                                                                                    while i < TNO1 {
                                                                                        'port_c_scope_13364: {
                                                                                            fread(
                                                                                                (*(*(*(*CGlobals::iHNL.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset(i as isize))
                                                                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                                                                    as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                                                                                                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                                                TNO2 as size_t,
                                                                                                fp,
                                                                                            );
                                                                                        }
                                                                                        i += 1;
                                                                                    }
                                                                                }
                                                                                if i_vec[9 as ::core::ffi::c_int as usize]
                                                                                    == 0 as ::core::ffi::c_int
                                                                                    && CGlobals::SO_switch == 1 as ::core::ffi::c_int
                                                                                {
                                                                                    'port_c_scope_13275: {
                                                                                        'port_c_scope_13276: {
                                                                                            i = 0 as ::core::ffi::c_int;
                                                                                            while i < TNO1 {
                                                                                                'port_c_scope_13280: {
                                                                                                    'port_c_scope_13281: {
                                                                                                        j = 0 as ::core::ffi::c_int;
                                                                                                        while j < TNO2 {
                                                                                                            'port_c_scope_13285: {
                                                                                                                *(*(*(*(*CGlobals::iHNL.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                                                    .offset(h_AN as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(j as isize)
                                                                                                                    += *(*(*(*(*CGlobals::iHNL0.offset(spin as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset(h_AN as isize))
                                                                                                                        .offset(i as isize))
                                                                                                                        .offset(j as isize);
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
                                                                                exit_flag = 1 as ::core::ffi::c_int;
                                                                            }
                                                                        }
                                                                        h_AN += 1;
                                                                    }
                                                                    if !(h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                                        && exit_flag == 0 as ::core::ffi::c_int)
                                                                    {
                                                                        break;
                                                                    }
                                                                }
                                                                if exit_flag
                                                                    == 0 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_13207: {
                                                                        'port_c_scope_13208: {
                                                                            i = 0 as ::core::ffi::c_int;
                                                                            while i < TNO1 {
                                                                                'port_c_scope_13212: {
                                                                                    fread(
                                                                                        tmpvec.offset(0 as ::core::ffi::c_int as isize)
                                                                                            as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                                                                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                                        TNO20 as size_t,
                                                                                        fp,
                                                                                    );
                                                                                }
                                                                                i += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            h_AN0 += 1;
                                                        }
                                                    }
                                                }
                                                spin += 1;
                                            }
                                        }
                                    }
                                }
                                'port_c_scope_12803: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_12815: {
                                            'port_c_scope_12816: {
                                                h_AN0 = 0 as ::core::ffi::c_int;
                                                while h_AN0 <= pFNAN {
                                                    'port_c_scope_12820: {
                                                        Gh_AN0 = *p_vec.offset(h_AN0 as isize);
                                                        l10 = *p_vec.offset(
                                                            ((pFNAN + 1 as ::core::ffi::c_int)
                                                                * 1 as ::core::ffi::c_int
                                                                + h_AN0)
                                                                as isize,
                                                        );
                                                        l20 = *p_vec.offset(
                                                            ((pFNAN + 1 as ::core::ffi::c_int)
                                                                * 2 as ::core::ffi::c_int
                                                                + h_AN0)
                                                                as isize,
                                                        );
                                                        l30 = *p_vec.offset(
                                                            ((pFNAN + 1 as ::core::ffi::c_int)
                                                                * 3 as ::core::ffi::c_int
                                                                + h_AN0)
                                                                as isize,
                                                        );
                                                        wan20 = *p_vec.offset(
                                                            ((pFNAN + 1 as ::core::ffi::c_int)
                                                                * 4 as ::core::ffi::c_int
                                                                + h_AN0)
                                                                as isize,
                                                        );
                                                        TNO20 = *p_vec.offset(
                                                            ((pFNAN + 1 as ::core::ffi::c_int)
                                                                * 5 as ::core::ffi::c_int
                                                                + h_AN0)
                                                                as isize,
                                                        );
                                                        exit_flag = 0 as ::core::ffi::c_int;
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        loop {
                                                            'port_c_scope_12869: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Rn = *(*CGlobals::ncn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                l1 = *(*CGlobals::atv_ijk
                                                                    .offset(Rn as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                l2 = *(*CGlobals::atv_ijk
                                                                    .offset(Rn as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                l3 = *(*CGlobals::atv_ijk
                                                                    .offset(Rn as isize))
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                wan2 = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                TNO2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(wan2 as isize);
                                                                if Gh_AN == Gh_AN0
                                                                    && l1 == l10
                                                                    && l2 == l20
                                                                    && l3 == l30
                                                                    && wan2 == wan20
                                                                    && TNO2 == TNO20
                                                                {
                                                                    'port_c_scope_12898: {
                                                                        'port_c_scope_12899: {
                                                                            i = 0 as ::core::ffi::c_int;
                                                                            while i < TNO1 {
                                                                                'port_c_scope_12907: {
                                                                                    fread(
                                                                                        (*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(spin as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize)
                                                                                            as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                                                                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                                        TNO2 as size_t,
                                                                                        fp,
                                                                                    );
                                                                                }
                                                                                i += 1;
                                                                            }
                                                                        }
                                                                        exit_flag =
                                                                            1 as ::core::ffi::c_int;
                                                                    }
                                                                }
                                                                h_AN += 1;
                                                            }
                                                            if !(h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                                && exit_flag
                                                                    == 0 as ::core::ffi::c_int)
                                                            {
                                                                break;
                                                            }
                                                        }
                                                        if exit_flag == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_12832: {
                                                                'port_c_scope_12833: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < TNO1 {
                                                                        'port_c_scope_12837: {
                                                                            fread(
                                                                                tmpvec.offset(0 as ::core::ffi::c_int as isize)
                                                                                    as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                                                                                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                                TNO20 as size_t,
                                                                                fp,
                                                                            );
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    h_AN0 += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                free(p_vec as *mut ::core::ffi::c_void);
                            }
                        }
                        fclose(fp);
                    }
                } else {
                    'port_c_scope_12763: {
                        printf(
                            b"Failed (2) in reading the restart file %s\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut fileHKS as *mut ::core::ffi::c_char,
                        );
                        fflush(CGlobals::stdout);
                        my_check = 0 as ::core::ffi::c_int;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    free(tmpvec as *mut ::core::ffi::c_void);
    return my_check;
}
unsafe extern "C" fn Output_HKS(
    mut MD_iter: ::core::ffi::c_int,
    mut Uele: *mut ::core::ffi::c_double,
    mut CH: *mut *mut *mut *mut *mut ::core::ffi::c_double,
) {
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut can: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut TNO1: ::core::ffi::c_int = 0;
    let mut TNO2: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut p_vec: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut operate: [::core::ffi::c_char; 1000] = [0; 1000];
    let mut fileHKS: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_17269: {
            if MD_iter == 1 as ::core::ffi::c_int {
                'port_c_scope_17311: {
                    sprintf(
                        &raw mut operate as *mut ::core::ffi::c_char,
                        b"%s%s_rst\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    mkdir(
                        &raw mut operate as *mut ::core::ffi::c_char,
                        0o775 as __mode_t,
                    );
                }
            }
            'port_c_scope_17271: {
                Gc_AN = 1 as ::core::ffi::c_int;
                while Gc_AN <= CGlobals::atomnum {
                    'port_c_scope_17275: {
                        sprintf(
                            &raw mut operate as *mut ::core::ffi::c_char,
                            b"%s%s_rst/%s.rst%i\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                            Gc_AN,
                        );
                        remove(&raw mut operate as *mut ::core::ffi::c_char);
                    }
                    Gc_AN += 1;
                }
            }
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    'port_c_scope_16297: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_16449: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                TNO1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                sprintf(
                    &raw mut fileHKS as *mut ::core::ffi::c_char,
                    b"%s%s_rst/%s.rst%i\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    Gc_AN,
                );
                po = 0 as ::core::ffi::c_int;
                loop {
                    'port_c_scope_16456: {
                        fp = fopen(
                            &raw mut fileHKS as *mut ::core::ffi::c_char,
                            b"wb\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        if !fp.is_null() {
                            'port_c_scope_16464: {
                                setvbuf(
                                    fp,
                                    &raw mut buf as *mut ::core::ffi::c_char,
                                    _IOFBF,
                                    fp_bsize as size_t,
                                );
                                i_vec[0 as ::core::ffi::c_int as usize] = CGlobals::SpinP_switch;
                                i_vec[1 as ::core::ffi::c_int as usize] =
                                    CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize];
                                i_vec[2 as ::core::ffi::c_int as usize] =
                                    CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize];
                                i_vec[3 as ::core::ffi::c_int as usize] =
                                    CGlobals::List_YOUSO[8 as ::core::ffi::c_int as usize];
                                i_vec[4 as ::core::ffi::c_int as usize] =
                                    CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize];
                                i_vec[5 as ::core::ffi::c_int as usize] = CGlobals::atomnum;
                                i_vec[6 as ::core::ffi::c_int as usize] = wan1;
                                i_vec[7 as ::core::ffi::c_int as usize] = TNO1;
                                i_vec[8 as ::core::ffi::c_int as usize] =
                                    *CGlobals::FNAN.offset(Gc_AN as isize);
                                i_vec[9 as ::core::ffi::c_int as usize] = CGlobals::SO_switch;
                                fwrite(
                                    &raw mut i_vec as *mut ::core::ffi::c_int
                                        as *const ::core::ffi::c_void,
                                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                    10 as size_t,
                                    fp,
                                );
                                p_vec = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                        .wrapping_mul(
                                            (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        )
                                        .wrapping_mul(6 as size_t),
                                )
                                    as *mut ::core::ffi::c_int;
                                'port_c_scope_16492: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_16874: {
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            Rn = *(*CGlobals::ncn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                            TNO2 = *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                            *p_vec.offset(h_AN as isize) = Gh_AN;
                                            *p_vec.offset(
                                                ((*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    * 1 as ::core::ffi::c_int
                                                    + h_AN)
                                                    as isize,
                                            ) = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                .offset(1 as ::core::ffi::c_int as isize);
                                            *p_vec.offset(
                                                ((*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    * 2 as ::core::ffi::c_int
                                                    + h_AN)
                                                    as isize,
                                            ) = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                .offset(2 as ::core::ffi::c_int as isize);
                                            *p_vec.offset(
                                                ((*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    * 3 as ::core::ffi::c_int
                                                    + h_AN)
                                                    as isize,
                                            ) = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                .offset(3 as ::core::ffi::c_int as isize);
                                            *p_vec.offset(
                                                ((*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    * 4 as ::core::ffi::c_int
                                                    + h_AN)
                                                    as isize,
                                            ) = wan2;
                                            *p_vec.offset(
                                                ((*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    * 5 as ::core::ffi::c_int
                                                    + h_AN)
                                                    as isize,
                                            ) = TNO2;
                                        }
                                        h_AN += 1;
                                    }
                                }
                                fwrite(
                                    p_vec as *const ::core::ffi::c_void,
                                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                    ((*CGlobals::FNAN.offset(Gc_AN as isize)
                                        + 1 as ::core::ffi::c_int)
                                        * 6 as ::core::ffi::c_int)
                                        as size_t,
                                    fp,
                                );
                                free(p_vec as *mut ::core::ffi::c_void);
                                fwrite(
                                    Uele as *const ::core::ffi::c_void,
                                    ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                    1 as size_t,
                                    fp,
                                );
                                'port_c_scope_16496: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_16733: {
                                            'port_c_scope_16734: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_16738: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        wan2 = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        TNO2 = *CGlobals::Spe_Total_CNO
                                                            .offset(wan2 as isize);
                                                        'port_c_scope_16742: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < TNO1 {
                                                                'port_c_scope_16746: {
                                                                    fwrite(
                                                                        *(*(*(*CH.offset(spin as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *const ::core::ffi::c_void,
                                                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                        TNO2 as size_t,
                                                                        fp,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                    'port_c_scope_16623: {
                                        'port_c_scope_16624: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin < CGlobals::SpinP_switch {
                                                'port_c_scope_16628: {
                                                    'port_c_scope_16629: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_16633: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                wan2 = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                TNO2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(wan2 as isize);
                                                                'port_c_scope_16637: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < TNO1 {
                                                                        'port_c_scope_16641: {
                                                                            fwrite(
                                                                                *(*(*(*CGlobals::iHNL.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize) as *const ::core::ffi::c_void,
                                                                                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                                TNO2 as size_t,
                                                                                fp,
                                                                            );
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                            h_AN += 1;
                                                        }
                                                    }
                                                }
                                                spin += 1;
                                            }
                                        }
                                    }
                                }
                                'port_c_scope_16498: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_16512: {
                                            'port_c_scope_16513: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_16517: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        wan2 = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        TNO2 = *CGlobals::Spe_Total_CNO
                                                            .offset(wan2 as isize);
                                                        'port_c_scope_16521: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < TNO1 {
                                                                'port_c_scope_16525: {
                                                                    fwrite(
                                                                        *(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(spin as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *const ::core::ffi::c_void,
                                                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                        TNO2 as size_t,
                                                                        fp,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                fclose(fp);
                                po = 1 as ::core::ffi::c_int;
                            }
                        } else {
                            'port_c_scope_16465: {
                                printf(
                                    b"Failed in saving the restart file %s\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut fileHKS as *mut ::core::ffi::c_char,
                                );
                                po = 1 as ::core::ffi::c_int;
                            }
                        }
                    }
                    if !(po == 0 as ::core::ffi::c_int) {
                        break;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_16300: {
            let mut Cwan: ::core::ffi::c_int = 0;
            let mut d_vec: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut Zc: ::core::ffi::c_double = 0.;
            d_vec = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            sprintf(
                &raw mut fileHKS as *mut ::core::ffi::c_char,
                b"%s%s_rst/%s.cc\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp = fopen(
                &raw mut fileHKS as *mut ::core::ffi::c_char,
                b"wb\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp.is_null() {
                'port_c_scope_16315: {
                    *d_vec.offset(0 as ::core::ffi::c_int as isize) = CGlobals::system_charge;
                    'port_c_scope_16328: {
                        Gc_AN = 1 as ::core::ffi::c_int;
                        while Gc_AN <= CGlobals::atomnum {
                            'port_c_scope_16354: {
                                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                Zc = *CGlobals::Spe_Core_Charge.offset(Cwan as isize);
                                *d_vec.offset(Gc_AN as isize) = Zc;
                            }
                            Gc_AN += 1;
                        }
                    }
                    fwrite(
                        d_vec as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                        fp,
                    );
                    fclose(fp);
                }
            } else {
                'port_c_scope_16316: {
                    printf(
                        b"Failed in saving the cc file %s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut fileHKS as *mut ::core::ffi::c_char,
                    );
                }
            }
            free(d_vec as *mut ::core::ffi::c_void);
        }
    }
}
unsafe extern "C" fn Output_Charge_Density(mut MD_iter: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut BN: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut TmpRho: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut file_check: [::core::ffi::c_char; 500] = [0; 500];
    let mut fileCD0: [::core::ffi::c_char; 500] = [0; 500];
    let mut fileCD1: [::core::ffi::c_char; 500] = [0; 500];
    let mut fileCD2: [::core::ffi::c_char; 500] = [0; 500];
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    TmpRho = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::My_NumGridB_AB as size_t),
    ) as *mut ::core::ffi::c_double;
    if myid == Host_ID {
        'port_c_scope_16158: {
            sprintf(
                &raw mut file_check as *mut ::core::ffi::c_char,
                b"%s%s_rst/%s.crst_check\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp = fopen(
                &raw mut file_check as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp.is_null() {
                'port_c_scope_16162: {
                    fprintf(
                        fp,
                        b"%d %d %d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
                        numprocs,
                        CGlobals::Ngrid1,
                        CGlobals::Ngrid2,
                        CGlobals::Ngrid3,
                        CGlobals::SpinP_switch,
                    );
                    fclose(fp);
                }
            } else {
                'port_c_scope_16163: {
                    printf(
                        b"Failure of saving %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_check as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    'port_c_scope_15832: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_15912: {
                if spin <= 1 as ::core::ffi::c_int {
                    'port_c_scope_16076: {
                        'port_c_scope_16109: {
                            BN = 0 as ::core::ffi::c_int;
                            while BN < CGlobals::My_NumGridB_AB {
                                'port_c_scope_16113: {
                                    *TmpRho.offset(BN as isize) = *(*CGlobals::Density_Grid_B
                                        .offset(spin as isize))
                                    .offset(BN as isize)
                                        - *CGlobals::ADensity_Grid_B.offset(BN as isize);
                                }
                                BN += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_16077: {
                        'port_c_scope_16078: {
                            BN = 0 as ::core::ffi::c_int;
                            while BN < CGlobals::My_NumGridB_AB {
                                'port_c_scope_16082: {
                                    *TmpRho.offset(BN as isize) = *(*CGlobals::Density_Grid_B
                                        .offset(spin as isize))
                                    .offset(BN as isize);
                                }
                                BN += 1;
                            }
                        }
                    }
                }
                'port_c_scope_15914: {
                    i = CGlobals::Extrapolated_Charge_History - 2 as ::core::ffi::c_int;
                    while 0 as ::core::ffi::c_int <= i {
                        'port_c_scope_15984: {
                            sprintf(
                                &raw mut fileCD1 as *mut ::core::ffi::c_char,
                                b"%s%s_rst/%s.crst%i_%i_%i\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                spin,
                                myid,
                                i,
                            );
                            sprintf(
                                &raw mut fileCD2 as *mut ::core::ffi::c_char,
                                b"%s%s_rst/%s.crst%i_%i_%i\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                spin,
                                myid,
                                i + 1 as ::core::ffi::c_int,
                            );
                            fp = fopen(
                                &raw mut fileCD1 as *mut ::core::ffi::c_char,
                                b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                            ) as *mut FILE;
                            if !fp.is_null() {
                                'port_c_scope_15989: {
                                    fclose(fp);
                                    rename(
                                        &raw mut fileCD1 as *mut ::core::ffi::c_char,
                                        &raw mut fileCD2 as *mut ::core::ffi::c_char,
                                    );
                                }
                            }
                        }
                        i -= 1;
                    }
                }
                sprintf(
                    &raw mut fileCD0 as *mut ::core::ffi::c_char,
                    b"%s%s_rst/%s.crst%i_%i_0\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    spin,
                    myid,
                );
                fp = fopen(
                    &raw mut fileCD0 as *mut ::core::ffi::c_char,
                    b"wb\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if !fp.is_null() {
                    'port_c_scope_15918: {
                        fwrite(
                            TmpRho as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            CGlobals::My_NumGridB_AB as size_t,
                            fp,
                        );
                        fclose(fp);
                    }
                } else {
                    'port_c_scope_15919: {
                        printf(
                            b"Could not open a file %s\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut fileCD0 as *mut ::core::ffi::c_char,
                        );
                    }
                }
            }
            spin += 1;
        }
    }
    sprintf(
        &raw mut fileCD0 as *mut ::core::ffi::c_char,
        b"%s%s_rst/%s.adrst%i\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        myid,
    );
    fp = fopen(
        &raw mut fileCD0 as *mut ::core::ffi::c_char,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if !fp.is_null() {
        'port_c_scope_15844: {
            fwrite(
                CGlobals::ADensity_Grid_B as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                CGlobals::My_NumGridB_AB as size_t,
                fp,
            );
            fclose(fp);
        }
    } else {
        'port_c_scope_15845: {
            printf(
                b"Could not open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut fileCD0 as *mut ::core::ffi::c_char,
            );
        }
    }
    free(TmpRho as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Input_Charge_Density(
    mut MD_iter: ::core::ffi::c_int,
    mut extpln_coes: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut phi: [::core::ffi::c_double; 2] = [0.; 2];
    let mut theta: [::core::ffi::c_double; 2] = [0.; 2];
    let mut si_sq: ::core::ffi::c_double = 0.;
    let mut co_sq: ::core::ffi::c_double = 0.;
    let mut sc: ::core::ffi::c_double = 0.;
    let mut Qx: ::core::ffi::c_double = 0.;
    let mut Re11: ::core::ffi::c_double = 0.;
    let mut Re22: ::core::ffi::c_double = 0.;
    let mut Re12: ::core::ffi::c_double = 0.;
    let mut Im12: ::core::ffi::c_double = 0.;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut rest_col: ::core::ffi::c_int = 0;
    let mut z: dcomplex = dcomplex { r: 0., i: 0. };
    let mut N_spin_rot: [[dcomplex; 2]; 2] = [[dcomplex { r: 0., i: 0. }; 2]; 2];
    let mut U_nQx: [[dcomplex; 2]; 2] = [[dcomplex { r: 0., i: 0. }; 2]; 2];
    let mut U_nQx_h: [[dcomplex; 2]; 2] = [[dcomplex { r: 0., i: 0. }; 2]; 2];
    let mut N_spin: [[dcomplex; 2]; 2] = [[dcomplex { r: 0., i: 0. }; 2]; 2];
    let mut n_r: [::core::ffi::c_double; 3] = [0.; 3];
    let mut Nu: ::core::ffi::c_double = 0.;
    let mut Nd: ::core::ffi::c_double = 0.;
    let mut t: ::core::ffi::c_double = 0.;
    let mut p: ::core::ffi::c_double = 0.;
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut BN: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fileCD: [::core::ffi::c_char; 500] = [0; 500];
    let mut file_check: [::core::ffi::c_char; 500] = [0; 500];
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    sprintf(
        &raw mut file_check as *mut ::core::ffi::c_char,
        b"%s%s_rst/%s.crst_check\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
        &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
    );
    i_vec[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[3 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    fp = fopen(
        &raw mut file_check as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if !fp.is_null() {
        'port_c_scope_12577: {
            fscanf(
                fp,
                b"%d %d %d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
                (&raw mut i_vec as *mut ::core::ffi::c_int).offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_int,
                (&raw mut i_vec as *mut ::core::ffi::c_int).offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_int,
                (&raw mut i_vec as *mut ::core::ffi::c_int).offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_int,
                (&raw mut i_vec as *mut ::core::ffi::c_int).offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_int,
                (&raw mut i_vec as *mut ::core::ffi::c_int).offset(4 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_int,
            );
            fclose(fp);
        }
    }
    if i_vec[1 as ::core::ffi::c_int as usize] == CGlobals::Ngrid1
        && i_vec[2 as ::core::ffi::c_int as usize] == CGlobals::Ngrid2
        && i_vec[3 as ::core::ffi::c_int as usize] == CGlobals::Ngrid3
    {
        'port_c_scope_11369: {
            tmp_array = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::My_NumGridB_AB as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_11398: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_12316: {
                        'port_c_scope_12317: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::Extrapolated_Charge_History {
                                'port_c_scope_12321: {
                                    sprintf(
                                        &raw mut fileCD as *mut ::core::ffi::c_char,
                                        b"%s%s_rst/%s.crst%i_%i_%i\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::restart_filename
                                            as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::restart_filename
                                            as *mut ::core::ffi::c_char,
                                        spin,
                                        myid,
                                        i,
                                    );
                                    fp = fopen(
                                        &raw mut fileCD as *mut ::core::ffi::c_char,
                                        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) as *mut FILE;
                                    if !fp.is_null() {
                                        'port_c_scope_12325: {
                                            fread(
                                                tmp_array as *mut ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                CGlobals::My_NumGridB_AB as size_t,
                                                fp,
                                            );
                                            fclose(fp);
                                            if i == 0 as ::core::ffi::c_int {
                                                'port_c_scope_12331: {
                                                    if spin <= 1 as ::core::ffi::c_int {
                                                        'port_c_scope_12374: {
                                                            'port_c_scope_12413: {
                                                                BN = 0 as ::core::ffi::c_int;
                                                                while BN < CGlobals::My_NumGridB_AB
                                                                {
                                                                    'port_c_scope_12417: {
                                                                        *(*CGlobals::Density_Grid_B
                                                                            .offset(
                                                                                spin as isize,
                                                                            ))
                                                                        .offset(BN as isize) =
                                                                            *CGlobals::ADensity_Grid_B
                                                                                .offset(
                                                                                    BN as isize,
                                                                                )
                                                                                + *extpln_coes
                                                                                    .offset(
                                                                                        i as isize,
                                                                                    )
                                                                                    * *tmp_array
                                                                                        .offset(
                                                                                        BN as isize,
                                                                                    );
                                                                    }
                                                                    BN += 1;
                                                                }
                                                            }
                                                        }
                                                    } else {
                                                        'port_c_scope_12375: {
                                                            'port_c_scope_12376: {
                                                                BN = 0 as ::core::ffi::c_int;
                                                                while BN < CGlobals::My_NumGridB_AB
                                                                {
                                                                    'port_c_scope_12380: {
                                                                        *(*CGlobals::Density_Grid_B
                                                                            .offset(
                                                                                spin as isize,
                                                                            ))
                                                                        .offset(BN as isize) =
                                                                            *extpln_coes
                                                                                .offset(i as isize)
                                                                                * *tmp_array
                                                                                    .offset(
                                                                                        BN as isize,
                                                                                    );
                                                                    }
                                                                    BN += 1;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            } else {
                                                'port_c_scope_12332: {
                                                    'port_c_scope_12333: {
                                                        BN = 0 as ::core::ffi::c_int;
                                                        while BN < CGlobals::My_NumGridB_AB {
                                                            'port_c_scope_12337: {
                                                                *(*CGlobals::Density_Grid_B
                                                                    .offset(spin as isize))
                                                                .offset(BN as isize) += *extpln_coes
                                                                    .offset(i as isize)
                                                                    * *tmp_array
                                                                        .offset(BN as isize);
                                                            }
                                                            BN += 1;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_12326: {}
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            if CGlobals::Use_of_Collinear_Restart == 1 as ::core::ffi::c_int {
                'port_c_scope_11508: {
                    if myid == 0 as ::core::ffi::c_int {
                        printf(
                            b"The collinear charge density is read for the non-collinear calculation.\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    fflush(CGlobals::stdout);
                    if CGlobals::SpinP_switch_RestartFiles == 0 as ::core::ffi::c_int {
                        'port_c_scope_12258: {
                            'port_c_scope_12259: {
                                BN = 0 as ::core::ffi::c_int;
                                while BN < CGlobals::My_NumGridB_AB {
                                    'port_c_scope_12263: {
                                        *(*CGlobals::Density_Grid_B
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(BN as isize) = *(*CGlobals::Density_Grid_B
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(BN as isize);
                                    }
                                    BN += 1;
                                }
                            }
                        }
                    }
                    t = CGlobals::Restart_Spin_Angle_Theta / 180.0f64 * PI * 0.5f64;
                    p = CGlobals::Restart_Spin_Angle_Phi / 180.0f64 * PI * 0.5f64;
                    U_nQx[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                        Port_rcadd(
                            cos(p) * cos(t),
                            Port_crmul(Port_crmul(Port_c(0.0f64, 1.0f64), sin(p)), cos(t)),
                        );
                    U_nQx[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                        Port_rcsub(
                            -cos(p) * sin(t),
                            Port_crmul(Port_crmul(Port_c(0.0f64, 1.0f64), sin(p)), sin(t)),
                        );
                    U_nQx[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                        Port_rcsub(
                            cos(p) * sin(t),
                            Port_crmul(Port_crmul(Port_c(0.0f64, 1.0f64), sin(p)), sin(t)),
                        );
                    U_nQx[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                        Port_rcsub(
                            cos(p) * cos(t),
                            Port_crmul(Port_crmul(Port_c(0.0f64, 1.0f64), sin(p)), cos(t)),
                        );
                    U_nQx_h[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                        Port_rcsub(
                            cos(p) * cos(t),
                            Port_crmul(Port_crmul(Port_c(0.0f64, 1.0f64), sin(p)), cos(t)),
                        );
                    U_nQx_h[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                        Port_rcadd(
                            cos(p) * sin(t),
                            Port_crmul(Port_crmul(Port_c(0.0f64, 1.0f64), sin(p)), sin(t)),
                        );
                    U_nQx_h[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                        Port_rcadd(
                            -cos(p) * sin(t),
                            Port_crmul(Port_crmul(Port_c(0.0f64, 1.0f64), sin(p)), sin(t)),
                        );
                    U_nQx_h[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                        Port_rcadd(
                            cos(p) * cos(t),
                            Port_crmul(Port_crmul(Port_c(0.0f64, 1.0f64), sin(p)), cos(t)),
                        );
                    'port_c_scope_11522: {
                        BN = 0 as ::core::ffi::c_int;
                        while BN < CGlobals::My_NumGridB_AB {
                            'port_c_scope_11526: {
                                N_spin[0 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize] = Port_c(
                                    *(*CGlobals::Density_Grid_B
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(BN as isize),
                                    0.0f64,
                                );
                                N_spin[1 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize] = Port_c(0.0f64, 0.0f64);
                                N_spin[0 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize] = Port_c(0.0f64, 0.0f64);
                                N_spin[1 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize] = Port_c(
                                    *(*CGlobals::Density_Grid_B
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(BN as isize),
                                    0.0f64,
                                );
                                'port_c_scope_11531: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int {
                                        'port_c_scope_11754: {
                                            'port_c_scope_11755: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < 2 as ::core::ffi::c_int {
                                                    'port_c_scope_11759: {
                                                        N_spin_rot[k as usize][j as usize] =
                                                            Port_c(0.0f64, 0.0f64);
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        k += 1;
                                    }
                                }
                                'port_c_scope_11532: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 2 as ::core::ffi::c_int {
                                        'port_c_scope_11644: {
                                            'port_c_scope_11645: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < 2 as ::core::ffi::c_int {
                                                    'port_c_scope_11649: {
                                                        'port_c_scope_11650: {
                                                            l = 0 as ::core::ffi::c_int;
                                                            while l < 2 as ::core::ffi::c_int {
                                                                'port_c_scope_11654: {
                                                                    N_spin_rot[j as usize]
                                                                        [l as usize] = Port_cadd(
                                                                        N_spin_rot[j as usize]
                                                                            [l as usize],
                                                                        Port_cmul(
                                                                            Port_cmul(
                                                                                U_nQx_h[j as usize]
                                                                                    [k as usize],
                                                                                N_spin[k as usize]
                                                                                    [k as usize],
                                                                            ),
                                                                            U_nQx[k as usize]
                                                                                [l as usize],
                                                                        ),
                                                                    );
                                                                }
                                                                l += 1;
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
                                Re11 = N_spin_rot[0 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize]
                                    .r;
                                Re22 = N_spin_rot[1 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                    .r;
                                Re12 = N_spin_rot[0 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                    .r;
                                Im12 = N_spin_rot[0 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                    .i;
                                *(*CGlobals::Density_Grid_B
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(BN as isize) = Re11;
                                *(*CGlobals::Density_Grid_B
                                    .offset(1 as ::core::ffi::c_int as isize))
                                .offset(BN as isize) = Re22;
                                *(*CGlobals::Density_Grid_B
                                    .offset(2 as ::core::ffi::c_int as isize))
                                .offset(BN as isize) = Re12;
                                *(*CGlobals::Density_Grid_B
                                    .offset(3 as ::core::ffi::c_int as isize))
                                .offset(BN as isize) = Im12;
                            }
                            BN += 1;
                        }
                    }
                }
            }
            Density_Grid_Copy_B2D(CGlobals::Density_Grid_B);
            if CGlobals::core_hole_state_flag != 0
                || CGlobals::scf_coulomb_cutoff_CoreHole == 1 as ::core::ffi::c_int
            {
                'port_c_scope_11415: {
                    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                        'port_c_scope_11418: {
                            'port_c_scope_11461: {
                                BN = 0 as ::core::ffi::c_int;
                                while BN < CGlobals::My_NumGridB_AB {
                                    'port_c_scope_11465: {
                                        *CGlobals::Density_Periodic_Grid_B.offset(BN as isize) =
                                            2.0f64
                                                * *(*CGlobals::Density_Grid_B
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(BN as isize);
                                    }
                                    BN += 1;
                                }
                            }
                        }
                    } else {
                        'port_c_scope_11419: {
                            'port_c_scope_11420: {
                                BN = 0 as ::core::ffi::c_int;
                                while BN < CGlobals::My_NumGridB_AB {
                                    'port_c_scope_11424: {
                                        *CGlobals::Density_Periodic_Grid_B.offset(BN as isize) =
                                            *(*CGlobals::Density_Grid_B
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(BN as isize)
                                                + *(*CGlobals::Density_Grid_B
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(BN as isize);
                                    }
                                    BN += 1;
                                }
                            }
                        }
                    }
                }
            }
            free(tmp_array as *mut ::core::ffi::c_void);
            ret = 1 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_11370: {
            if myid == 0 as ::core::ffi::c_int {
                printf(
                    b"Failed (3) in reading the restart files\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            fflush(CGlobals::stdout);
            ret = 0 as ::core::ffi::c_int;
        }
    }
    return ret;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, EXX_t, MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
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
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GL_Abscissae: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut GL_Weight: [::core::ffi::c_double; 302];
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
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut TempPara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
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
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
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
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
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
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T: ::core::ffi::c_double;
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
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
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
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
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
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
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
        pub(super) static mut Kerker_factor: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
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
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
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
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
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
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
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
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut alloc_first: [::core::ffi::c_int; 50];
    }
    unsafe extern "C" {
        pub(super) static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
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
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rediagonalize_flag_overlap_matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rediagonalize_flag_overlap_matrix_ELPA1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CntOrb_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CntOrb_fileout: ::core::ffi::c_int;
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
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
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
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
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
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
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
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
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
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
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
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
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
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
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
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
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
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_WindowF_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Energy_Decomposition: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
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
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut B_mul: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_spe: [::core::ffi::c_int; 30];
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
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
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
        pub(super) static mut My_NGrid2_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid1_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridD: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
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
pub struct EXX_Struct {
    _private: [u8; 0],
}
