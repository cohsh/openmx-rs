// Original source: source/jx_LNO.c.
// /**********************************************************************
//   LNO.c:
//
//    LNO.c is a subroutine to calculate strictly localized non-orthogonal
//    natural orbitals.
//
//   Log of LNO.c:
//
//      06/March/2018  Released by T. Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn dgeev_(
        jobvl: *mut ::core::ffi::c_char,
        jobvr: *mut ::core::ffi::c_char,
        n: *mut INTEGER,
        a: *mut ::core::ffi::c_double,
        lda: *mut INTEGER,
        wr: *mut ::core::ffi::c_double,
        wi: *mut ::core::ffi::c_double,
        vl: *mut ::core::ffi::c_double,
        ldvl: *mut INTEGER,
        vr: *mut ::core::ffi::c_double,
        ldvr: *mut INTEGER,
        work: *mut ::core::ffi::c_double,
        lwork: *mut INTEGER,
        info: *mut INTEGER,
    ) -> ::core::ffi::c_int;
    fn qsort_double_int2(
        n: ::core::ffi::c_long,
        a: *mut ::core::ffi::c_double,
        b: *mut ::core::ffi::c_int,
    );
    fn dtime(t: *mut ::core::ffi::c_double);
    fn matinv_double_lapack(A: *mut *mut ::core::ffi::c_double, N: ::core::ffi::c_int);
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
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
pub type INTEGER = ::core::ffi::c_int;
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
pub unsafe extern "C" fn LNO_alloc(mut comm1: MPI_Comm) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut T_NumOrbs: ::core::ffi::c_int = 0;
    let mut NumOrbs_max: ::core::ffi::c_int = 0;
    T_NumOrbs = 0 as ::core::ffi::c_int;
    NumOrbs_max = 0 as ::core::ffi::c_int;
    'port_c_scope_10138: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            'port_c_scope_10549: {
                ct_AN = i + 1 as ::core::ffi::c_int;
                T_NumOrbs = T_NumOrbs + *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                if NumOrbs_max < *CGlobals::Total_NumOrbs.offset(ct_AN as isize) {
                    'port_c_scope_10554: {
                        NumOrbs_max = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                    }
                }
            }
            i += 1;
        }
    }
    CGlobals::LNO_coes = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_10140: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_10466: {
                let fresh0 = &raw mut *CGlobals::LNO_coes.offset(k as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_10468: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_10472: {
                            let fresh1 = &raw mut *(*CGlobals::LNO_coes.offset(k as isize))
                                .offset(Gc_AN as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(NumOrbs_max as size_t)
                                    .wrapping_mul(NumOrbs_max as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    CGlobals::LNO_pops = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_10142: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_10385: {
                let fresh2 = &raw mut *CGlobals::LNO_pops.offset(k as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_10387: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_10391: {
                            let fresh3 = &raw mut *(*CGlobals::LNO_pops.offset(k as isize))
                                .offset(Gc_AN as isize);
                            *fresh3 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(NumOrbs_max as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    CGlobals::LNO_Num = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::LNO_mat = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut dcomplex;
    'port_c_scope_10145: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_10325: {
                let fresh4 = &raw mut *CGlobals::LNO_mat.offset(spin as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut dcomplex;
            }
            spin += 1;
        }
    }
    'port_c_scope_10146: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_10150: {
                'port_c_scope_10151: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_10155: {
                            tno1 = *CGlobals::Total_NumOrbs.offset(Gc_AN as isize);
                            let fresh5 = &raw mut *(*CGlobals::LNO_mat.offset(spin as isize))
                                .offset(Gc_AN as isize);
                            *fresh5 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                    .wrapping_mul((tno1 + 1 as ::core::ffi::c_int) as size_t),
                            ) as *mut *mut dcomplex;
                            'port_c_scope_10158: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= tno1 {
                                    'port_c_scope_10239: {
                                        let fresh6 = &raw mut *(*(*CGlobals::LNO_mat
                                            .offset(spin as isize))
                                        .offset(Gc_AN as isize))
                                        .offset(i as isize);
                                        *fresh6 = malloc(
                                            (::core::mem::size_of::<dcomplex>() as size_t)
                                                .wrapping_mul(
                                                    (tno1 + 1 as ::core::ffi::c_int) as size_t,
                                                ),
                                        )
                                            as *mut dcomplex;
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_10159: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= tno1 {
                                    'port_c_scope_10163: {
                                        'port_c_scope_10164: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j <= tno1 {
                                                'port_c_scope_10168: {
                                                    (*(*(*(*CGlobals::LNO_mat
                                                        .offset(spin as isize))
                                                    .offset(Gc_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .r = 0.0f64;
                                                    (*(*(*(*CGlobals::LNO_mat
                                                        .offset(spin as isize))
                                                    .offset(Gc_AN as isize))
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
                        }
                        Gc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn LNO_free(mut comm1: MPI_Comm) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut T_NumOrbs: ::core::ffi::c_int = 0;
    let mut NumOrbs_max: ::core::ffi::c_int = 0;
    'port_c_scope_10618: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_10795: {
                'port_c_scope_10796: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_10811: {
                            free(
                                *(*CGlobals::LNO_coes.offset(k as isize)).offset(Gc_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        Gc_AN += 1;
                    }
                }
                free(*CGlobals::LNO_coes.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(CGlobals::LNO_coes as *mut ::core::ffi::c_void);
    'port_c_scope_10620: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_10737: {
                'port_c_scope_10738: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_10754: {
                            free(
                                *(*CGlobals::LNO_pops.offset(k as isize)).offset(Gc_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        Gc_AN += 1;
                    }
                }
                free(*CGlobals::LNO_pops.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(CGlobals::LNO_pops as *mut ::core::ffi::c_void);
    free(CGlobals::LNO_Num as *mut ::core::ffi::c_void);
    'port_c_scope_10623: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_10635: {
                'port_c_scope_10636: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_10652: {
                            'port_c_scope_10653: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= *CGlobals::Total_NumOrbs.offset(Gc_AN as isize) {
                                    'port_c_scope_10673: {
                                        free(
                                            *(*(*CGlobals::LNO_mat.offset(spin as isize))
                                                .offset(Gc_AN as isize))
                                            .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(
                                *(*CGlobals::LNO_mat.offset(spin as isize)).offset(Gc_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        Gc_AN += 1;
                    }
                }
                free(*CGlobals::LNO_mat.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(CGlobals::LNO_mat as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn LNO_Col_Diag(mut comm1: MPI_Comm) -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Nloop: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut JOBVL: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut JOBVR: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut N: ::core::ffi::c_int = 0;
    let mut A: ::core::ffi::c_int = 0;
    let mut LDA: ::core::ffi::c_int = 0;
    let mut LDVL: ::core::ffi::c_int = 0;
    let mut LDVR: ::core::ffi::c_int = 0;
    let mut SDIM: ::core::ffi::c_int = 0;
    let mut LWORK: ::core::ffi::c_int = 0;
    let mut INFO: ::core::ffi::c_int = 0;
    let mut IWORK: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut DMS: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut WR: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut WI: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut VL: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut VR: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut WORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut RCONDE: ::core::ffi::c_double = 0.;
    let mut RCONDV: ::core::ffi::c_double = 0.;
    let mut B: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut C: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IC: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut F: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut T_NumOrbs: ::core::ffi::c_int = 0;
    let mut NumOrbs_max: ::core::ffi::c_int = 0;
    dtime(&raw mut TStime);
    MPI_Comm_size(comm1, &raw mut numprocs);
    MPI_Comm_rank(comm1, &raw mut myid);
    T_NumOrbs = 0 as ::core::ffi::c_int;
    NumOrbs_max = 0 as ::core::ffi::c_int;
    'port_c_scope_10876: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            'port_c_scope_12254: {
                ct_AN = i + 1 as ::core::ffi::c_int;
                T_NumOrbs = T_NumOrbs + *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                if NumOrbs_max < *CGlobals::Total_NumOrbs.offset(ct_AN as isize) {
                    'port_c_scope_12259: {
                        NumOrbs_max = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                    }
                }
            }
            i += 1;
        }
    }
    DMS = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_10878: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_12137: {
                let fresh7 = &raw mut *DMS.offset(spin as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_12139: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_12143: {
                            let fresh8 =
                                &raw mut *(*DMS.offset(spin as isize)).offset(Gc_AN as isize);
                            *fresh8 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(NumOrbs_max as size_t)
                                    .wrapping_mul(NumOrbs_max as size_t),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_12145: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NumOrbs_max * NumOrbs_max {
                                    'port_c_scope_12149: {
                                        *(*(*DMS.offset(spin as isize)).offset(Gc_AN as isize))
                                            .offset(i as isize) = 0.0f64;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        Gc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    WR = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(NumOrbs_max as size_t),
    ) as *mut ::core::ffi::c_double;
    WI = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(NumOrbs_max as size_t),
    ) as *mut ::core::ffi::c_double;
    VL = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(NumOrbs_max as size_t)
            .wrapping_mul(NumOrbs_max as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut ::core::ffi::c_double;
    VR = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(NumOrbs_max as size_t)
            .wrapping_mul(NumOrbs_max as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut ::core::ffi::c_double;
    WORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(NumOrbs_max as size_t)
            .wrapping_mul(10 as size_t),
    ) as *mut ::core::ffi::c_double;
    IWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(NumOrbs_max as size_t),
    ) as *mut ::core::ffi::c_int;
    B = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(NumOrbs_max as size_t)
            .wrapping_mul(NumOrbs_max as size_t),
    ) as *mut ::core::ffi::c_double;
    C = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(NumOrbs_max as size_t)
            .wrapping_mul(NumOrbs_max as size_t),
    ) as *mut ::core::ffi::c_double;
    IC = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(NumOrbs_max as size_t)
            .wrapping_mul(NumOrbs_max as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_10888: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_11822: {
                'port_c_scope_11823: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_11827: {
                            tno1 = *CGlobals::Total_NumOrbs.offset(Gc_AN as isize);
                            'port_c_scope_11829: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_11833: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        tno2 = *CGlobals::Total_NumOrbs.offset(Gh_AN as isize);
                                        'port_c_scope_11836: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_11840: {
                                                    'port_c_scope_11841: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno1 {
                                                            'port_c_scope_11845: {
                                                                sum = 0.0f64;
                                                                'port_c_scope_11847: {
                                                                    k = 0 as ::core::ffi::c_int;
                                                                    while k < tno2 {
                                                                        'port_c_scope_11874: {
                                                                            sum
                                                                                += *(*(*(*(*CGlobals::DM.offset(spin as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(k as isize)
                                                                                    * *(*(*(*CGlobals::OLP.offset(Gc_AN as isize)).offset(h_AN as isize))
                                                                                        .offset(j as isize))
                                                                                        .offset(k as isize);
                                                                        }
                                                                        k += 1;
                                                                    }
                                                                }
                                                                *(*(*DMS.offset(spin as isize))
                                                                    .offset(Gc_AN as isize))
                                                                .offset((tno1 * j + i) as isize) +=
                                                                    sum;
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
                        Gc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_10889: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_11050: {
                'port_c_scope_11051: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_11055: {
                            tno1 = *CGlobals::Total_NumOrbs.offset(Gc_AN as isize);
                            JOBVL = b"V\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                            JOBVR = b"V\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                            N = tno1;
                            LDA = tno1;
                            LDVL = tno1 * 2 as ::core::ffi::c_int;
                            LDVR = tno1 * 2 as ::core::ffi::c_int;
                            LWORK = tno1 * 10 as ::core::ffi::c_int;
                            'port_c_scope_11064: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno1 * tno1 {
                                    *B.offset(i as isize) = *(*(*DMS.offset(spin as isize))
                                        .offset(Gc_AN as isize))
                                    .offset(i as isize);
                                    i += 1;
                                }
                            }
                            dgeev_(
                                JOBVL,
                                JOBVR,
                                &raw mut N,
                                B,
                                &raw mut LDA,
                                WR,
                                WI,
                                VL,
                                &raw mut LDVL,
                                VR,
                                &raw mut LDVR,
                                WORK,
                                &raw mut LWORK,
                                &raw mut INFO,
                            );
                            if INFO != 0 as ::core::ffi::c_int {
                                'port_c_scope_11673: {
                                    printf(
                                        b"warning: INFO=%2d in calling dgeev in a function 'LNO'\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        INFO,
                                    );
                                }
                            }
                            'port_c_scope_11067: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno1 {
                                    *IWORK.offset(i as isize) = i;
                                    i += 1;
                                }
                            }
                            qsort_double_int2(tno1 as ::core::ffi::c_long, WR, IWORK);
                            if 0 as ::core::ffi::c_int != 0 && myid == 0 as ::core::ffi::c_int {
                                'port_c_scope_11368: {
                                    'port_c_scope_11369: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tno1 {
                                            'port_c_scope_11593: {
                                                'port_c_scope_11594: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tno1 {
                                                        'port_c_scope_11598: {
                                                            *B.offset((j * tno1 + i) as isize) =
                                                                0.0f64;
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                    'port_c_scope_11370: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < tno1 {
                                            'port_c_scope_11499: {
                                                l = *IWORK.offset(k as isize);
                                                'port_c_scope_11501: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_11505: {
                                                            'port_c_scope_11506: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno1 {
                                                                    'port_c_scope_11510: {
                                                                        *B.offset(
                                                                            (j * tno1 + i) as isize,
                                                                        ) += *VR.offset(
                                                                            (LDVR * l + i) as isize,
                                                                        ) * *WR
                                                                            .offset(k as isize)
                                                                            * *VL.offset(
                                                                                (LDVL * l + j)
                                                                                    as isize,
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
                                            k += 1;
                                        }
                                    }
                                    printf(b"DMS\n\0" as *const u8 as *const ::core::ffi::c_char);
                                    'port_c_scope_11372: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tno1 {
                                            'port_c_scope_11436: {
                                                'port_c_scope_11437: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tno1 {
                                                        'port_c_scope_11447: {
                                                            printf(
                                                                b"%10.6f \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                *(*(*DMS.offset(spin as isize))
                                                                    .offset(Gc_AN as isize))
                                                                .offset((tno1 * j + i) as isize),
                                                            );
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                                printf(
                                                    b"\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                            }
                                            i += 1;
                                        }
                                    }
                                    printf(b"B\n\0" as *const u8 as *const ::core::ffi::c_char);
                                    'port_c_scope_11374: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tno1 {
                                            'port_c_scope_11378: {
                                                'port_c_scope_11379: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tno1 {
                                                        'port_c_scope_11391: {
                                                            printf(
                                                                b"%10.6f \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                *B.offset((tno1 * j + i) as isize),
                                                            );
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                                printf(
                                                    b"\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                            }
                            'port_c_scope_11070: {
                                j = 0 as ::core::ffi::c_int;
                                while j < tno1 {
                                    'port_c_scope_11191: {
                                        k = *IWORK.offset(j as isize);
                                        'port_c_scope_11193: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_11307: {
                                                    *(*(*CGlobals::LNO_coes
                                                        .offset(spin as isize))
                                                    .offset(Gc_AN as isize))
                                                    .offset((tno1 * j + i) as isize) =
                                                        *VR.offset((LDVR * k + i) as isize);
                                                }
                                                i += 1;
                                            }
                                        }
                                        sum = 0.0f64;
                                        'port_c_scope_11195: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_11248: {
                                                    sum += *(*(*CGlobals::LNO_coes
                                                        .offset(spin as isize))
                                                    .offset(Gc_AN as isize))
                                                    .offset((tno1 * j + i) as isize)
                                                        * *(*(*CGlobals::LNO_coes
                                                            .offset(spin as isize))
                                                        .offset(Gc_AN as isize))
                                                        .offset((tno1 * j + i) as isize);
                                                }
                                                i += 1;
                                            }
                                        }
                                        sum = 1.0f64 / sqrt(sum);
                                        'port_c_scope_11197: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_11201: {
                                                    *(*(*CGlobals::LNO_coes
                                                        .offset(spin as isize))
                                                    .offset(Gc_AN as isize))
                                                    .offset((tno1 * j + i) as isize) *= sum;
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    j += 1;
                                }
                            }
                            'port_c_scope_11071: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno1 {
                                    'port_c_scope_11158: {
                                        *(*(*CGlobals::LNO_pops.offset(spin as isize))
                                            .offset(Gc_AN as isize))
                                        .offset(i as isize) = *WR.offset(i as isize);
                                    }
                                    i += 1;
                                }
                            }
                            if spin == 0 as ::core::ffi::c_int {
                                *CGlobals::LNO_Num.offset(Gc_AN as isize) = 0 as ::core::ffi::c_int;
                            }
                            'port_c_scope_11073: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno1 {
                                    if *(*(*CGlobals::LNO_pops.offset(spin as isize))
                                        .offset(Gc_AN as isize))
                                    .offset(i as isize)
                                        < CGlobals::LNO_Occ_Cutoff
                                        && *CGlobals::LNO_Num.offset(Gc_AN as isize) <= i
                                    {
                                        *CGlobals::LNO_Num.offset(Gc_AN as isize) = i;
                                        break;
                                    } else {
                                        i += 1;
                                    }
                                }
                            }
                            if i == tno1 {
                                'port_c_scope_11076: {
                                    *CGlobals::LNO_Num.offset(Gc_AN as isize) = tno1;
                                }
                            }
                        }
                        Gc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_10890: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_10994: {
                'port_c_scope_10995: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_11011: {
                            free(*(*DMS.offset(spin as isize)).offset(Gc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Gc_AN += 1;
                    }
                }
                free(*DMS.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(DMS as *mut ::core::ffi::c_void);
    free(WR as *mut ::core::ffi::c_void);
    free(WI as *mut ::core::ffi::c_void);
    free(VL as *mut ::core::ffi::c_void);
    free(VR as *mut ::core::ffi::c_void);
    free(WORK as *mut ::core::ffi::c_void);
    free(IWORK as *mut ::core::ffi::c_void);
    free(B as *mut ::core::ffi::c_void);
    free(C as *mut ::core::ffi::c_void);
    free(IC as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    return TEtime - TStime;
}
#[no_mangle]
pub unsafe extern "C" fn LNO_occ_trns_mat(mut comm1: MPI_Comm) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Vmat: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut inv_Vmat: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    'port_c_scope_12361: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_12365: {
                'port_c_scope_12366: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_12370: {
                            tno1 = *CGlobals::Total_NumOrbs.offset(Gc_AN as isize);
                            'port_c_scope_12372: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno1 {
                                    'port_c_scope_12729: {
                                        'port_c_scope_12730: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                'port_c_scope_12734: {
                                                    (*(*(*(*CGlobals::LNO_mat.offset(spin as isize))
                                                        .offset(Gc_AN as isize))
                                                        .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                        .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                        .r = 0.0f64;
                                                    (*(*(*(*CGlobals::LNO_mat.offset(spin as isize))
                                                        .offset(Gc_AN as isize))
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
                            Vmat = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul((tno1 + 1 as ::core::ffi::c_int) as size_t),
                            ) as *mut *mut ::core::ffi::c_double;
                            inv_Vmat = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul((tno1 + 1 as ::core::ffi::c_int) as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_12375: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= tno1 {
                                    'port_c_scope_12651: {
                                        let fresh9 = &raw mut *Vmat.offset(i as isize);
                                        *fresh9 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (tno1 + 1 as ::core::ffi::c_int) as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        let fresh10 = &raw mut *inv_Vmat.offset(i as isize);
                                        *fresh10 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (tno1 + 1 as ::core::ffi::c_int) as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_12376: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno1 {
                                    'port_c_scope_12562: {
                                        'port_c_scope_12563: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                'port_c_scope_12567: {
                                                    *(*Vmat.offset((i + 1 as ::core::ffi::c_int) as isize))
                                                        .offset((j + 1 as ::core::ffi::c_int) as isize) = *(*(*CGlobals::LNO_coes
                                                        .offset(spin as isize))
                                                        .offset(Gc_AN as isize))
                                                        .offset((tno1 * j + i) as isize);
                                                    *(*inv_Vmat.offset((i + 1 as ::core::ffi::c_int) as isize))
                                                        .offset((j + 1 as ::core::ffi::c_int) as isize) = *(*Vmat
                                                        .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                        .offset((j + 1 as ::core::ffi::c_int) as isize);
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            matinv_double_lapack(inv_Vmat, tno1);
                            'port_c_scope_12378: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno1 {
                                    'port_c_scope_12435: {
                                        'port_c_scope_12436: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                'port_c_scope_12440: {
                                                    'port_c_scope_12441: {
                                                        k = 0 as ::core::ffi::c_int;
                                                        while k < tno1 {
                                                            'port_c_scope_12445: {
                                                                if *(*(*CGlobals::LNO_pops
                                                                    .offset(spin as isize))
                                                                .offset(Gc_AN as isize))
                                                                .offset(k as isize)
                                                                    > CGlobals::LNO_Occ_Cutoff
                                                                {
                                                                    'port_c_scope_12448: {
                                                                        (*(*(*(*CGlobals::LNO_mat.offset(spin as isize))
                                                                            .offset(Gc_AN as isize))
                                                                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                            .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                                            .r
                                                                            += *(*Vmat.offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                .offset((k + 1 as ::core::ffi::c_int) as isize)
                                                                                * *(*inv_Vmat
                                                                                    .offset((k + 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset((j + 1 as ::core::ffi::c_int) as isize);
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
                            'port_c_scope_12379: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= tno1 {
                                    'port_c_scope_12399: {
                                        free(*Vmat.offset(i as isize) as *mut ::core::ffi::c_void);
                                        free(*inv_Vmat.offset(i as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    i += 1;
                                }
                            }
                            free(Vmat as *mut ::core::ffi::c_void);
                            free(inv_Vmat as *mut ::core::ffi::c_void);
                        }
                        Gc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    };
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::dcomplex;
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
    #[no_mangle]
    pub static mut LNO_coes: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut LNO_pops: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut LNO_mat: *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut dcomplex>() as *mut *mut *mut *mut dcomplex;
    #[no_mangle]
    pub static mut LNO_Num: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
}

#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_request_t {
    _private: [u8; 0],
}

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
