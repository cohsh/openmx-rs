// Original source: source/jx_cluster.c.
// /**********************************************************************
//
// jx.c:
//
// This program code calculates spin-spin interaction
// coupling constant J between the selected two atoms
//
// Log of jx.c:
//    30/Aug/2003  Released by Myung Joon Han (supervised by Prof. J. Yu)
//     7/Dec/2003  Modified by Taisuke Ozaki
//    03/Mar/2011  Modified by Fumiyuki Ishii for MPI
//    02/May/2018  Modified by Asako Terasawa for blas
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn matmul_double_lapack(
        typeA: *mut ::core::ffi::c_char,
        typeB: *mut ::core::ffi::c_char,
        m: ::core::ffi::c_int,
        n: ::core::ffi::c_int,
        k: ::core::ffi::c_int,
        A_2d: *mut *mut ::core::ffi::c_double,
        B_2d: *mut *mut ::core::ffi::c_double,
        C_2d: *mut *mut ::core::ffi::c_double,
    );
    fn Eigen_lapack(
        a: *mut *mut ::core::ffi::c_double,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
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

pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn Jij_cluster(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
    mut comm1: MPI_Comm,
) {
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut l: ::core::ffi::c_int = 0;
    static mut n: ::core::ffi::c_int = 0;
    static mut ct_AN: ::core::ffi::c_int = 0;
    static mut h_AN: ::core::ffi::c_int = 0;
    static mut Gh_AN: ::core::ffi::c_int = 0;
    static mut spin: ::core::ffi::c_int = 0;
    static mut Rn: ::core::ffi::c_int = 0;
    let mut II: ::core::ffi::c_int = 0;
    let mut JJ: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut T_NumOrbs: ::core::ffi::c_int = 0;
    let mut optEV: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut end_switch: ::core::ffi::c_int = 0;
    let mut FullHks: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut FullOLP: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut id_ij: ::core::ffi::c_int = 0;
    static mut NumOrbs_1st: ::core::ffi::c_int = 0;
    static mut NumOrbs_2nd: ::core::ffi::c_int = 0;
    static mut MP_1st: ::core::ffi::c_int = 0;
    static mut MP_2nd: ::core::ffi::c_int = 0;
    static mut Hks_1st: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    static mut Hks_2nd: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    static mut Coes_1st: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    static mut Coes_2nd: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    static mut ko: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut M1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut B: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut C: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    static mut D: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut J_ij: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    MPI_Comm_size(comm1, &raw mut numprocs);
    MPI_Comm_rank(comm1, &raw mut myid);
    if (1 as ::core::ffi::c_int) < numprocs {
        'port_c_scope_14104: {
            if myid == Host_ID {
                'port_c_scope_14118: {
                    printf(
                        b"\n MPI parallelization is not supported for the cluster mode.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" Please try it again using a single core.\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    printf(
        b" \nEvaluation of J based on cluster calculation\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fflush(CGlobals::stdout);
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    T_NumOrbs = 0 as ::core::ffi::c_int;
    'port_c_scope_10221: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            'port_c_scope_14034: {
                ct_AN = i + 1 as ::core::ffi::c_int;
                *MP.offset((i + 1 as ::core::ffi::c_int) as isize) =
                    T_NumOrbs + 1 as ::core::ffi::c_int;
                T_NumOrbs = T_NumOrbs + *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
            }
            i += 1;
        }
    }
    FullHks = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_10223: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_13953: {
                let fresh0 = &raw mut *FullHks.offset(spin as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_13955: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= T_NumOrbs {
                        'port_c_scope_13959: {
                            let fresh1 =
                                &raw mut *(*FullHks.offset(spin as isize)).offset(i as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    FullOLP = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10225: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_13908: {
                let fresh2 = &raw mut *FullOLP.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    'port_c_scope_10226: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_13854: {
                'port_c_scope_13855: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= T_NumOrbs {
                        'port_c_scope_13859: {
                            'port_c_scope_13860: {
                                j = 0 as ::core::ffi::c_int;
                                while j <= T_NumOrbs {
                                    'port_c_scope_13864: {
                                        *(*(*FullHks.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize) = 0.0f64;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_10227: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_13817: {
                'port_c_scope_13818: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= T_NumOrbs {
                        'port_c_scope_13822: {
                            *(*FullOLP.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_10228: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_13595: {
                'port_c_scope_13596: {
                    II = 0 as ::core::ffi::c_int;
                    while II < CGlobals::atomnum {
                        'port_c_scope_13600: {
                            'port_c_scope_13601: {
                                JJ = 0 as ::core::ffi::c_int;
                                while JJ < CGlobals::atomnum {
                                    'port_c_scope_13605: {
                                        ct_AN = II + 1 as ::core::ffi::c_int;
                                        'port_c_scope_13607: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                                'port_c_scope_13611: {
                                                    Gh_AN = *(*CGlobals::natn
                                                        .offset(ct_AN as isize))
                                                    .offset(h_AN as isize);
                                                    if Gh_AN == JJ + 1 as ::core::ffi::c_int {
                                                        'port_c_scope_13615: {
                                                            'port_c_scope_13616: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < *CGlobals::Total_NumOrbs
                                                                    .offset(ct_AN as isize)
                                                                {
                                                                    'port_c_scope_13620: {
                                                                        'port_c_scope_13621: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < *CGlobals::Total_NumOrbs
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                )
                                                                            {
                                                                                'port_c_scope_13625: {
                                                                                    *(*(*FullHks.offset(spin as isize))
                                                                                        .offset(
                                                                                            (i + *MP.offset((II + 1 as ::core::ffi::c_int) as isize))
                                                                                                as isize,
                                                                                        ))
                                                                                        .offset(
                                                                                            (j + *MP.offset((JJ + 1 as ::core::ffi::c_int) as isize))
                                                                                                as isize,
                                                                                        ) = *(*(*(*(*CGlobals::Hks.offset(spin as isize))
                                                                                        .offset(ct_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize);
                                                                                    *(*FullOLP
                                                                                        .offset(
                                                                                            (i + *MP.offset((II + 1 as ::core::ffi::c_int) as isize))
                                                                                                as isize,
                                                                                        ))
                                                                                        .offset(
                                                                                            (j + *MP.offset((JJ + 1 as ::core::ffi::c_int) as isize))
                                                                                                as isize,
                                                                                        ) = *(*(*(*CGlobals::OLP.offset(ct_AN as isize))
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
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                    }
                                    JJ += 1;
                                }
                            }
                        }
                        II += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    ko = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10230: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_13550: {
                let fresh3 = &raw mut *ko.offset(spin as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    M1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    B = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10233: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_13491: {
                let fresh4 = &raw mut *B.offset(i as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    C = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_10235: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_13410: {
                let fresh5 = &raw mut *C.offset(spin as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_13412: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= T_NumOrbs {
                        'port_c_scope_13416: {
                            let fresh6 = &raw mut *(*C.offset(spin as isize)).offset(i as isize);
                            *fresh6 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    D = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10237: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_13365: {
                let fresh7 = &raw mut *D.offset(i as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    n = T_NumOrbs;
    Eigen_lapack(FullOLP, *ko.offset(0 as ::core::ffi::c_int as isize), n);
    'port_c_scope_10240: {
        l = 1 as ::core::ffi::c_int;
        while l <= T_NumOrbs {
            *M1.offset(l as isize) =
                1.0f64 / sqrt(*(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize));
            l += 1;
        }
    }
    'port_c_scope_10241: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_13081: {
                matmul_double_lapack(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    n,
                    n,
                    n,
                    *FullHks.offset(spin as isize),
                    FullOLP,
                    D,
                );
                matmul_double_lapack(
                    b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    n,
                    n,
                    n,
                    FullOLP,
                    D,
                    B,
                );
                'port_c_scope_13084: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_13203: {
                            'port_c_scope_13204: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= n {
                                    'port_c_scope_13208: {
                                        *(*D.offset(i as isize)).offset(j as isize) = *M1
                                            .offset(i as isize)
                                            * *(*B.offset(i as isize)).offset(j as isize)
                                            * *M1.offset(j as isize);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                Eigen_lapack(D, *ko.offset(spin as isize), n);
                'port_c_scope_13086: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_13090: {
                            'port_c_scope_13091: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= n {
                                    'port_c_scope_13095: {
                                        sum = 0.0f64;
                                        'port_c_scope_13097: {
                                            l = 1 as ::core::ffi::c_int;
                                            while l <= n {
                                                'port_c_scope_13119: {
                                                    sum += *(*FullOLP.offset(i as isize))
                                                        .offset(l as isize)
                                                        * *M1.offset(l as isize)
                                                        * *(*D.offset(l as isize))
                                                            .offset(j as isize);
                                                }
                                                l += 1;
                                            }
                                        }
                                        *(*(*C.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize) = sum;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_13035: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
            printf(
                b"    i     j            J [meV]            J [mRy]\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"-------------------------------------------------\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
        }
    }
    'port_c_scope_10243: {
        id_ij = 0 as ::core::ffi::c_int;
        while id_ij < CGlobals::num_ij_total {
            'port_c_scope_10515: {
                NumOrbs_1st = *CGlobals::Total_NumOrbs.offset(
                    *(*CGlobals::id_atom.offset(id_ij as isize))
                        .offset(0 as ::core::ffi::c_int as isize) as isize,
                );
                NumOrbs_2nd = *CGlobals::Total_NumOrbs.offset(
                    *(*CGlobals::id_atom.offset(id_ij as isize))
                        .offset(1 as ::core::ffi::c_int as isize) as isize,
                );
                Hks_1st = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_10519: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_12917: {
                            let fresh8 = &raw mut *Hks_1st.offset(spin as isize);
                            *fresh8 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        (NumOrbs_1st + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_12919: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= NumOrbs_1st {
                                    'port_c_scope_12923: {
                                        let fresh9 = &raw mut *(*Hks_1st.offset(spin as isize))
                                            .offset(i as isize);
                                        *fresh9 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (NumOrbs_1st + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
                Coes_1st = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_10521: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_12836: {
                            let fresh10 = &raw mut *Coes_1st.offset(spin as isize);
                            *fresh10 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        (NumOrbs_1st + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_12838: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= NumOrbs_1st {
                                    'port_c_scope_12842: {
                                        let fresh11 = &raw mut *(*Coes_1st.offset(spin as isize))
                                            .offset(i as isize);
                                        *fresh11 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (T_NumOrbs + 1 as ::core::ffi::c_int) as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
                Hks_2nd = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_10523: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_12755: {
                            let fresh12 = &raw mut *Hks_2nd.offset(spin as isize);
                            *fresh12 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        (NumOrbs_2nd + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_12757: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= NumOrbs_2nd {
                                    'port_c_scope_12761: {
                                        let fresh13 = &raw mut *(*Hks_2nd.offset(spin as isize))
                                            .offset(i as isize);
                                        *fresh13 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (NumOrbs_2nd + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
                Coes_2nd = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_10525: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_12674: {
                            let fresh14 = &raw mut *Coes_2nd.offset(spin as isize);
                            *fresh14 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        (NumOrbs_2nd + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_12676: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= NumOrbs_2nd {
                                    'port_c_scope_12680: {
                                        let fresh15 = &raw mut *(*Coes_2nd.offset(spin as isize))
                                            .offset(i as isize);
                                        *fresh15 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (T_NumOrbs + 1 as ::core::ffi::c_int) as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
                ct_AN = *(*CGlobals::id_atom.offset(id_ij as isize))
                    .offset(0 as ::core::ffi::c_int as isize);
                'port_c_scope_10527: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                        Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize)).offset(h_AN as isize);
                        Rn = *(*CGlobals::ncn.offset(ct_AN as isize)).offset(h_AN as isize);
                        if Gh_AN
                            == *(*CGlobals::id_atom.offset(id_ij as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                            && Rn == 0 as ::core::ffi::c_int
                        {
                            break;
                        }
                        h_AN += 1;
                    }
                }
                'port_c_scope_10528: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_12527: {
                            'port_c_scope_12528: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NumOrbs_1st {
                                    'port_c_scope_12532: {
                                        'port_c_scope_12533: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < NumOrbs_1st {
                                                'port_c_scope_12537: {
                                                    *(*(*Hks_1st.offset(spin as isize))
                                                        .offset(i as isize))
                                                    .offset(j as isize) =
                                                        *(*(*(*(*CGlobals::Hks
                                                            .offset(spin as isize))
                                                        .offset(ct_AN as isize))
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
                        spin += 1;
                    }
                }
                ct_AN = *(*CGlobals::id_atom.offset(id_ij as isize))
                    .offset(1 as ::core::ffi::c_int as isize);
                'port_c_scope_10530: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                        Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize)).offset(h_AN as isize);
                        Rn = *(*CGlobals::ncn.offset(ct_AN as isize)).offset(h_AN as isize);
                        if Gh_AN
                            == *(*CGlobals::id_atom.offset(id_ij as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                            && Rn == 0 as ::core::ffi::c_int
                        {
                            break;
                        }
                        h_AN += 1;
                    }
                }
                'port_c_scope_10531: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_12376: {
                            'port_c_scope_12377: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NumOrbs_2nd {
                                    'port_c_scope_12381: {
                                        'port_c_scope_12382: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < NumOrbs_2nd {
                                                'port_c_scope_12386: {
                                                    *(*(*Hks_2nd.offset(spin as isize))
                                                        .offset(i as isize))
                                                    .offset(j as isize) =
                                                        *(*(*(*(*CGlobals::Hks
                                                            .offset(spin as isize))
                                                        .offset(ct_AN as isize))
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
                        spin += 1;
                    }
                }
                MP_1st = *MP.offset(
                    *(*CGlobals::id_atom.offset(id_ij as isize))
                        .offset(0 as ::core::ffi::c_int as isize) as isize,
                );
                MP_2nd = *MP.offset(
                    *(*CGlobals::id_atom.offset(id_ij as isize))
                        .offset(1 as ::core::ffi::c_int as isize) as isize,
                );
                'port_c_scope_10534: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_12204: {
                            'port_c_scope_12205: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NumOrbs_1st {
                                    'port_c_scope_12274: {
                                        'port_c_scope_12275: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < T_NumOrbs {
                                                'port_c_scope_12279: {
                                                    *(*(*Coes_1st.offset(spin as isize))
                                                        .offset((1 as ::core::ffi::c_int + i) as isize))
                                                        .offset((1 as ::core::ffi::c_int + j) as isize) = *(*(*C
                                                        .offset(spin as isize))
                                                        .offset((MP_1st + i) as isize))
                                                        .offset((1 as ::core::ffi::c_int + j) as isize);
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_12206: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NumOrbs_2nd {
                                    'port_c_scope_12210: {
                                        'port_c_scope_12211: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < T_NumOrbs {
                                                'port_c_scope_12215: {
                                                    *(*(*Coes_2nd.offset(spin as isize))
                                                        .offset((1 as ::core::ffi::c_int + i) as isize))
                                                        .offset((1 as ::core::ffi::c_int + j) as isize) = *(*(*C
                                                        .offset(spin as isize))
                                                        .offset((MP_2nd + i) as isize))
                                                        .offset((1 as ::core::ffi::c_int + j) as isize);
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
                Jij_cluster_partial_mat_calc(
                    T_NumOrbs,
                    NumOrbs_1st,
                    NumOrbs_2nd,
                    Hks_1st,
                    Hks_2nd,
                    Coes_1st,
                    Coes_2nd,
                    ko,
                    &raw mut J_ij,
                );
                printf(
                    b"%5i %5i %19.12f %19.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    *(*CGlobals::id_atom.offset(id_ij as isize))
                        .offset(0 as ::core::ffi::c_int as isize),
                    *(*CGlobals::id_atom.offset(id_ij as isize))
                        .offset(1 as ::core::ffi::c_int as isize),
                    J_ij * 27.211386f64 * 1000 as ::core::ffi::c_int as ::core::ffi::c_double,
                    J_ij * 2 as ::core::ffi::c_int as ::core::ffi::c_double
                        * 1000 as ::core::ffi::c_int as ::core::ffi::c_double,
                );
                fflush(CGlobals::stdout);
                'port_c_scope_10538: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_10735: {
                            'port_c_scope_10736: {
                                j = 0 as ::core::ffi::c_int;
                                while j < NumOrbs_1st + 1 as ::core::ffi::c_int {
                                    'port_c_scope_10751: {
                                        free(*(*Hks_1st.offset(spin as isize)).offset(j as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    j += 1;
                                }
                            }
                            free(*Hks_1st.offset(spin as isize) as *mut ::core::ffi::c_void);
                        }
                        spin += 1;
                    }
                }
                free(Hks_1st as *mut ::core::ffi::c_void);
                'port_c_scope_10540: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_10675: {
                            'port_c_scope_10676: {
                                j = 0 as ::core::ffi::c_int;
                                while j < NumOrbs_2nd + 1 as ::core::ffi::c_int {
                                    'port_c_scope_10691: {
                                        free(*(*Hks_2nd.offset(spin as isize)).offset(j as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    j += 1;
                                }
                            }
                            free(*Hks_2nd.offset(spin as isize) as *mut ::core::ffi::c_void);
                        }
                        spin += 1;
                    }
                }
                free(Hks_2nd as *mut ::core::ffi::c_void);
                'port_c_scope_10542: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_10616: {
                            'port_c_scope_10617: {
                                j = 0 as ::core::ffi::c_int;
                                while j <= NumOrbs_1st {
                                    'port_c_scope_10632: {
                                        free(*(*Coes_1st.offset(spin as isize)).offset(j as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    j += 1;
                                }
                            }
                            free(*Coes_1st.offset(spin as isize) as *mut ::core::ffi::c_void);
                        }
                        spin += 1;
                    }
                }
                free(Coes_1st as *mut ::core::ffi::c_void);
                'port_c_scope_10544: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_10556: {
                            'port_c_scope_10557: {
                                j = 0 as ::core::ffi::c_int;
                                while j <= NumOrbs_2nd {
                                    'port_c_scope_10572: {
                                        free(*(*Coes_2nd.offset(spin as isize)).offset(j as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    j += 1;
                                }
                            }
                            free(*Coes_2nd.offset(spin as isize) as *mut ::core::ffi::c_void);
                        }
                        spin += 1;
                    }
                }
                free(Coes_2nd as *mut ::core::ffi::c_void);
            }
            id_ij += 1;
        }
    }
    free(MP as *mut ::core::ffi::c_void);
    'port_c_scope_10245: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_10457: {
                'port_c_scope_10458: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= T_NumOrbs {
                        'port_c_scope_10473: {
                            free(*(*FullHks.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*FullHks.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(FullHks as *mut ::core::ffi::c_void);
    'port_c_scope_10247: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_10427: {
                free(*FullOLP.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(FullOLP as *mut ::core::ffi::c_void);
    'port_c_scope_10249: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_10397: {
                free(*ko.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(ko as *mut ::core::ffi::c_void);
    free(M1 as *mut ::core::ffi::c_void);
    'port_c_scope_10252: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_10360: {
                free(*B.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(B as *mut ::core::ffi::c_void);
    'port_c_scope_10254: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_10301: {
                'port_c_scope_10302: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= T_NumOrbs {
                        'port_c_scope_10318: {
                            free(*(*C.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*C.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(C as *mut ::core::ffi::c_void);
    'port_c_scope_10256: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_10269: {
                free(*D.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(D as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Jij_cluster_partial_mat_calc(
    mut T_NumOrbs: ::core::ffi::c_int,
    mut NumOrbs_1st: ::core::ffi::c_int,
    mut NumOrbs_2nd: ::core::ffi::c_int,
    mut Hks_1st: *mut *mut *mut ::core::ffi::c_double,
    mut Hks_2nd: *mut *mut *mut ::core::ffi::c_double,
    mut Ci: *mut *mut *mut ::core::ffi::c_double,
    mut Cj: *mut *mut *mut ::core::ffi::c_double,
    mut ko: *mut *mut ::core::ffi::c_double,
    mut J_ij: *mut ::core::ffi::c_double,
) {
    static mut spin: ::core::ffi::c_int = 0;
    static mut spin1: ::core::ffi::c_int = 0;
    static mut spin2: ::core::ffi::c_int = 0;
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut Fftn: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut kB: ::core::ffi::c_double = 0.000003166813628f64;
    static mut dFftn: ::core::ffi::c_double = 0.;
    static mut dko: ::core::ffi::c_double = 0.;
    static mut mat_temp: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut Vi: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut Vj: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut VVi: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    static mut VVj: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    Vi = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((NumOrbs_1st + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10880: {
        i = 0 as ::core::ffi::c_int;
        while i <= NumOrbs_1st {
            'port_c_scope_12159: {
                let fresh16 = &raw mut *Vi.offset(i as isize);
                *fresh16 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((NumOrbs_1st + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    Vj = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((NumOrbs_2nd + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10882: {
        i = 0 as ::core::ffi::c_int;
        while i <= NumOrbs_2nd {
            'port_c_scope_12114: {
                let fresh17 = &raw mut *Vj.offset(i as isize);
                *fresh17 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((NumOrbs_2nd + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    'port_c_scope_10883: {
        i = 1 as ::core::ffi::c_int;
        while i <= NumOrbs_1st {
            'port_c_scope_12040: {
                'port_c_scope_12041: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NumOrbs_1st {
                        'port_c_scope_12045: {
                            *(*Vi.offset(i as isize)).offset(j as isize) = 0.5f64
                                * (*(*(*Hks_1st.offset(0 as ::core::ffi::c_int as isize))
                                    .offset((i - 1 as ::core::ffi::c_int) as isize))
                                .offset((j - 1 as ::core::ffi::c_int) as isize)
                                    - *(*(*Hks_1st.offset(1 as ::core::ffi::c_int as isize))
                                        .offset((i - 1 as ::core::ffi::c_int) as isize))
                                    .offset((j - 1 as ::core::ffi::c_int) as isize));
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_10884: {
        i = 1 as ::core::ffi::c_int;
        while i <= NumOrbs_2nd {
            'port_c_scope_11966: {
                'port_c_scope_11967: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NumOrbs_2nd {
                        'port_c_scope_11971: {
                            *(*Vj.offset(i as isize)).offset(j as isize) = 0.5f64
                                * (*(*(*Hks_2nd.offset(0 as ::core::ffi::c_int as isize))
                                    .offset((i - 1 as ::core::ffi::c_int) as isize))
                                .offset((j - 1 as ::core::ffi::c_int) as isize)
                                    - *(*(*Hks_2nd.offset(1 as ::core::ffi::c_int as isize))
                                        .offset((i - 1 as ::core::ffi::c_int) as isize))
                                    .offset((j - 1 as ::core::ffi::c_int) as isize));
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    VVi = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_10886: {
        spin1 = 0 as ::core::ffi::c_int;
        while spin1 <= CGlobals::SpinP_switch {
            'port_c_scope_11846: {
                let fresh18 = &raw mut *VVi.offset(spin1 as isize);
                *fresh18 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_11848: {
                    spin2 = 0 as ::core::ffi::c_int;
                    while spin2 <= 1 as ::core::ffi::c_int {
                        'port_c_scope_11852: {
                            let fresh19 =
                                &raw mut *(*VVi.offset(spin1 as isize)).offset(spin2 as isize);
                            *fresh19 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_11854: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= T_NumOrbs {
                                    'port_c_scope_11858: {
                                        let fresh20 = &raw mut *(*(*VVi.offset(spin1 as isize))
                                            .offset(spin2 as isize))
                                        .offset(i as isize);
                                        *fresh20 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (T_NumOrbs + 1 as ::core::ffi::c_int) as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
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
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_10888: {
        spin1 = 0 as ::core::ffi::c_int;
        while spin1 <= CGlobals::SpinP_switch {
            'port_c_scope_11725: {
                let fresh21 = &raw mut *VVj.offset(spin1 as isize);
                *fresh21 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_11727: {
                    spin2 = 0 as ::core::ffi::c_int;
                    while spin2 <= CGlobals::SpinP_switch {
                        'port_c_scope_11731: {
                            let fresh22 =
                                &raw mut *(*VVj.offset(spin1 as isize)).offset(spin2 as isize);
                            *fresh22 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_11733: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= T_NumOrbs {
                                    'port_c_scope_11737: {
                                        let fresh23 = &raw mut *(*(*VVj.offset(spin1 as isize))
                                            .offset(spin2 as isize))
                                        .offset(i as isize);
                                        *fresh23 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (T_NumOrbs + 1 as ::core::ffi::c_int) as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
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
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10890: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_11680: {
                let fresh24 = &raw mut *mat_temp.offset(i as isize);
                *fresh24 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((NumOrbs_1st + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    'port_c_scope_10891: {
        spin1 = 0 as ::core::ffi::c_int;
        while spin1 <= CGlobals::SpinP_switch {
            'port_c_scope_11595: {
                'port_c_scope_11596: {
                    spin2 = 0 as ::core::ffi::c_int;
                    while spin2 <= CGlobals::SpinP_switch {
                        'port_c_scope_11600: {
                            matmul_double_lapack(
                                b"T\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                T_NumOrbs,
                                NumOrbs_1st,
                                NumOrbs_1st,
                                *Ci.offset(spin1 as isize),
                                Vi,
                                mat_temp,
                            );
                            matmul_double_lapack(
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
    'port_c_scope_10892: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_11572: {
                free(*mat_temp.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(mat_temp as *mut ::core::ffi::c_void);
    mat_temp = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10895: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_11521: {
                let fresh25 = &raw mut *mat_temp.offset(i as isize);
                *fresh25 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((NumOrbs_2nd + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    'port_c_scope_10896: {
        spin1 = 0 as ::core::ffi::c_int;
        while spin1 <= CGlobals::SpinP_switch {
            'port_c_scope_11423: {
                'port_c_scope_11424: {
                    spin2 = 0 as ::core::ffi::c_int;
                    while spin2 <= CGlobals::SpinP_switch {
                        'port_c_scope_11428: {
                            matmul_double_lapack(
                                b"C\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                T_NumOrbs,
                                NumOrbs_2nd,
                                NumOrbs_2nd,
                                *Cj.offset(spin1 as isize),
                                Vj,
                                mat_temp,
                            );
                            matmul_double_lapack(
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
    'port_c_scope_10897: {
        i = 0 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_11400: {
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
    'port_c_scope_10900: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_11347: {
                let fresh26 = &raw mut *Fftn.offset(spin as isize);
                *fresh26 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((T_NumOrbs + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    'port_c_scope_10901: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_11279: {
                'port_c_scope_11280: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= T_NumOrbs {
                        'port_c_scope_11284: {
                            *(*Fftn.offset(spin as isize)).offset(i as isize) = 1.0f64
                                / (exp((*(*ko.offset(spin as isize)).offset(i as isize)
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
    *J_ij = 0.0f64;
    'port_c_scope_10903: {
        i = 1 as ::core::ffi::c_int;
        while i <= T_NumOrbs {
            'port_c_scope_11151: {
                'port_c_scope_11152: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= T_NumOrbs {
                        'port_c_scope_11156: {
                            dFftn = *(*Fftn.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize)
                                - *(*Fftn.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(j as isize);
                            dko = *(*ko.offset(1 as ::core::ffi::c_int as isize))
                                .offset(j as isize)
                                - *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize);
                            *J_ij = *J_ij
                                + 0.5f64
                                    * dFftn
                                    * *(*(*(*VVj.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(i as isize))
                                    .offset(j as isize)
                                    * *(*(*(*VVi.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(j as isize))
                                    .offset(i as isize)
                                    / dko;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_10904: {
        i = 0 as ::core::ffi::c_int;
        while i <= NumOrbs_1st {
            'port_c_scope_11128: {
                free(*Vi.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Vi as *mut ::core::ffi::c_void);
    'port_c_scope_10906: {
        i = 0 as ::core::ffi::c_int;
        while i <= NumOrbs_2nd {
            'port_c_scope_11098: {
                free(*Vj.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Vj as *mut ::core::ffi::c_void);
    'port_c_scope_10908: {
        spin1 = 0 as ::core::ffi::c_int;
        while spin1 <= CGlobals::SpinP_switch {
            'port_c_scope_10961: {
                'port_c_scope_10962: {
                    spin2 = 0 as ::core::ffi::c_int;
                    while spin2 <= 1 as ::core::ffi::c_int {
                        'port_c_scope_10989: {
                            'port_c_scope_10990: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= T_NumOrbs {
                                    'port_c_scope_11025: {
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
    'port_c_scope_10911: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_10923: {
                free(*Fftn.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Fftn as *mut ::core::ffi::c_void);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::FILE;
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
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
