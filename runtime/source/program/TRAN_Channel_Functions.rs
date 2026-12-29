// Original source: source/TRAN_Channel_Functions.c.
// /**********************************************************************
// TRAN_Channel_Functions.c:
//
//  Routines used in MTRAN_EigenChannel.
//
// Log of TRAN_Channel_Functions.c:
//
//   xx/Xxx/2015  Released by M. Kawamura
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;

    fn MPI_Abort(comm: MPI_Comm, errorcode: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn zheev_(
        JOBZ: *mut ::core::ffi::c_char,
        UPLO: *mut ::core::ffi::c_char,
        N: *mut INTEGER,
        A: *mut dcomplex,
        LDA: *mut INTEGER,
        W: *mut ::core::ffi::c_double,
        WORK: *mut dcomplex,
        LWORK: *mut INTEGER,
        RWORK: *mut ::core::ffi::c_double,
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
    fn zcopy_(
        n: *mut ::core::ffi::c_int,
        zx: *mut dcomplex,
        incx: *mut ::core::ffi::c_int,
        zy: *mut dcomplex,
        incy: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type MPI_Comm = *mut ompi_communicator_t;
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
pub unsafe extern "C" fn TRAN_Calc_Diagonalize(
    mut n: ::core::ffi::c_int,
    mut evec: *mut dcomplex,
    mut eval: *mut ::core::ffi::c_double,
    mut lscale: ::core::ffi::c_int,
) {
    let mut LWORK: INTEGER = 0;
    let mut WORK: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut RWORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut INFO: INTEGER = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut sortmp: ::core::ffi::c_double = 0.;
    LWORK = (3 as ::core::ffi::c_int * n) as INTEGER;
    WORK = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(LWORK as size_t))
        as *mut dcomplex;
    RWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((3 as ::core::ffi::c_int * n - 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    zheev_(
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"U\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut n,
        evec,
        &raw mut n,
        eval,
        WORK,
        &raw mut LWORK,
        RWORK,
        &raw mut INFO,
    );
    i = 1 as ::core::ffi::c_int;
    'port_c_scope_8901: {
        j = 0 as ::core::ffi::c_int;
        while j < n / 2 as ::core::ffi::c_int {
            'port_c_scope_9090: {
                sortmp = *eval.offset(j as isize);
                *eval.offset(j as isize) = *eval.offset((n - 1 as ::core::ffi::c_int - j) as isize);
                *eval.offset((n - 1 as ::core::ffi::c_int - j) as isize) = sortmp;
                zcopy_(
                    &raw mut n,
                    evec.offset((n * j + 0 as ::core::ffi::c_int) as isize) as *mut dcomplex,
                    &raw mut i,
                    WORK,
                    &raw mut i,
                );
                zcopy_(
                    &raw mut n,
                    evec.offset(
                        (n * (n - 1 as ::core::ffi::c_int - j) + 0 as ::core::ffi::c_int) as isize,
                    ) as *mut dcomplex,
                    &raw mut i,
                    evec.offset((n * j + 0 as ::core::ffi::c_int) as isize) as *mut dcomplex,
                    &raw mut i,
                );
                zcopy_(
                    &raw mut n,
                    WORK,
                    &raw mut i,
                    evec.offset(
                        (n * (n - 1 as ::core::ffi::c_int - j) + 0 as ::core::ffi::c_int) as isize,
                    ) as *mut dcomplex,
                    &raw mut i,
                );
            }
            j += 1;
        }
    }
    if INFO != 0 as ::core::ffi::c_int {
        'port_c_scope_9045: {
            printf(
                b"Zheev error in TRAN_Calc_Diagonalization. info = %d, \n\0" as *const u8
                    as *const ::core::ffi::c_char,
                INFO,
            );
            MPI_Abort(
                &raw mut CGlobals::ompi_mpi_comm_world as *mut ::core::ffi::c_void as MPI_Comm,
                1 as ::core::ffi::c_int,
            );
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if lscale == 1 as ::core::ffi::c_int {
        'port_c_scope_8922: {
            'port_c_scope_8923: {
                j = 0 as ::core::ffi::c_int;
                while j < n {
                    'port_c_scope_8927: {
                        'port_c_scope_8928: {
                            i = 0 as ::core::ffi::c_int;
                            while i < n {
                                'port_c_scope_8932: {
                                    (*evec.offset((n * j + i) as isize)).r =
                                        (*evec.offset((n * j + i) as isize)).r
                                            * sqrt(fabs(*eval.offset(j as isize)));
                                    (*evec.offset((n * j + i) as isize)).i =
                                        (*evec.offset((n * j + i) as isize)).i
                                            * sqrt(fabs(*eval.offset(j as isize)));
                                }
                                i += 1;
                            }
                        }
                    }
                    j += 1;
                }
            }
        }
    }
    free(WORK as *mut ::core::ffi::c_void);
    free(RWORK as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Calc_OrtSpace(
    mut NUM_c: ::core::ffi::c_int,
    mut SCC: *mut dcomplex,
    mut rtS: *mut dcomplex,
    mut rtSinv: *mut dcomplex,
) -> ::core::ffi::c_int {
    let mut NUM_cs: ::core::ffi::c_int = 0;
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Sevec: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut one: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut NUM_c2: ::core::ffi::c_int = 0;
    eval = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(NUM_c as size_t),
    ) as *mut ::core::ffi::c_double;
    Sevec = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    one = 1 as ::core::ffi::c_int;
    NUM_c2 = NUM_c * NUM_c;
    zcopy_(&raw mut NUM_c2, SCC, &raw mut one, Sevec, &raw mut one);
    TRAN_Calc_Diagonalize(NUM_c, Sevec, eval, 0 as ::core::ffi::c_int);
    NUM_cs = NUM_c;
    'port_c_scope_9326: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c {
            if *eval.offset(i as isize) < 0.000001f64 {
                NUM_cs = i;
                break;
            } else {
                'port_c_scope_9537: {
                    *eval.offset(i as isize) = sqrt(*eval.offset(i as isize));
                }
                i += 1;
            }
        }
    }
    'port_c_scope_9327: {
        j = 0 as ::core::ffi::c_int;
        while j < NUM_cs {
            'port_c_scope_9351: {
                'port_c_scope_9352: {
                    i = 0 as ::core::ffi::c_int;
                    while i < NUM_c {
                        'port_c_scope_9356: {
                            (*rtS.offset((NUM_c * j + i) as isize)).r =
                                (*Sevec.offset((NUM_c * j + i) as isize)).r
                                    * *eval.offset(j as isize);
                            (*rtS.offset((NUM_c * j + i) as isize)).i =
                                (*Sevec.offset((NUM_c * j + i) as isize)).i
                                    * *eval.offset(j as isize);
                            (*rtSinv.offset((NUM_c * j + i) as isize)).r =
                                (*Sevec.offset((NUM_c * j + i) as isize)).r
                                    / *eval.offset(j as isize);
                            (*rtSinv.offset((NUM_c * j + i) as isize)).i =
                                (*Sevec.offset((NUM_c * j + i) as isize)).i
                                    / *eval.offset(j as isize);
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    free(Sevec as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
    return NUM_cs;
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Calc_Linewidth(
    mut NUM_c: ::core::ffi::c_int,
    mut SigmaL_R: *mut dcomplex,
    mut SigmaR_R: *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut gammar: ::core::ffi::c_double = 0.;
    let mut gammai: ::core::ffi::c_double = 0.;
    'port_c_scope_9650: {
        j = 0 as ::core::ffi::c_int;
        while j < NUM_c {
            'port_c_scope_9654: {
                'port_c_scope_9655: {
                    i = 0 as ::core::ffi::c_int;
                    while i < j {
                        'port_c_scope_9764: {
                            gammar = -(*SigmaL_R.offset((NUM_c * j + i) as isize)).i
                                - (*SigmaL_R.offset((NUM_c * i + j) as isize)).i;
                            gammai = (*SigmaL_R.offset((NUM_c * j + i) as isize)).r
                                - (*SigmaL_R.offset((NUM_c * i + j) as isize)).r;
                            (*SigmaL_R.offset((NUM_c * j + i) as isize)).r = gammar;
                            (*SigmaL_R.offset((NUM_c * j + i) as isize)).i = gammai;
                            (*SigmaL_R.offset((NUM_c * i + j) as isize)).r = gammar;
                            (*SigmaL_R.offset((NUM_c * i + j) as isize)).i = -gammai;
                            gammar = -(*SigmaR_R.offset((NUM_c * j + i) as isize)).i
                                - (*SigmaR_R.offset((NUM_c * i + j) as isize)).i;
                            gammai = (*SigmaR_R.offset((NUM_c * j + i) as isize)).r
                                - (*SigmaR_R.offset((NUM_c * i + j) as isize)).r;
                            (*SigmaR_R.offset((NUM_c * j + i) as isize)).r = gammar;
                            (*SigmaR_R.offset((NUM_c * j + i) as isize)).i = gammai;
                            (*SigmaR_R.offset((NUM_c * i + j) as isize)).r = gammar;
                            (*SigmaR_R.offset((NUM_c * i + j) as isize)).i = -gammai;
                        }
                        i += 1;
                    }
                }
                (*SigmaL_R.offset((NUM_c * j + j) as isize)).r =
                    -2.0f64 * (*SigmaL_R.offset((NUM_c * j + j) as isize)).i;
                (*SigmaL_R.offset((NUM_c * j + j) as isize)).i = 0.0f64;
                (*SigmaR_R.offset((NUM_c * j + j) as isize)).r =
                    -2.0f64 * (*SigmaR_R.offset((NUM_c * j + j) as isize)).i;
                (*SigmaR_R.offset((NUM_c * j + j) as isize)).i = 0.0f64;
            }
            j += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Calc_MatTrans(
    mut NUM_c: ::core::ffi::c_int,
    mut SigmaL_R: *mut dcomplex,
    mut GC_R: *mut dcomplex,
    mut trans1: *mut ::core::ffi::c_char,
    mut trans2: *mut ::core::ffi::c_char,
) {
    let mut alpha: dcomplex = dcomplex { r: 0., i: 0. };
    let mut beta: dcomplex = dcomplex { r: 0., i: 0. };
    let mut v1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    alpha.r = 1.0f64;
    alpha.i = 0.0f64;
    beta.r = 0.0f64;
    beta.i = 0.0f64;
    v1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    zgemm_(
        trans1,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut alpha,
        GC_R,
        &raw mut NUM_c,
        SigmaL_R,
        &raw mut NUM_c,
        &raw mut beta,
        v1,
        &raw mut NUM_c,
    );
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        trans2,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut alpha,
        v1,
        &raw mut NUM_c,
        GC_R,
        &raw mut NUM_c,
        &raw mut beta,
        SigmaL_R,
        &raw mut NUM_c,
    );
    free(v1 as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Calc_LowdinOrt(
    mut NUM_c: ::core::ffi::c_int,
    mut SigmaL_R: *mut dcomplex,
    mut SigmaR_R: *mut dcomplex,
    mut NUM_cs: ::core::ffi::c_int,
    mut rtS: *mut dcomplex,
    mut rtSinv: *mut dcomplex,
    mut ALbar: *mut dcomplex,
    mut GamRbar: *mut dcomplex,
) {
    let mut alpha: dcomplex = dcomplex { r: 0., i: 0. };
    let mut beta: dcomplex = dcomplex { r: 0., i: 0. };
    let mut v1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    alpha.r = 1.0f64;
    alpha.i = 0.0f64;
    beta.r = 0.0f64;
    beta.i = 0.0f64;
    v1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_cs as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    zgemm_(
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut NUM_cs,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut alpha,
        rtS,
        &raw mut NUM_c,
        SigmaL_R,
        &raw mut NUM_c,
        &raw mut beta,
        v1,
        &raw mut NUM_cs,
    );
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut NUM_cs,
        &raw mut NUM_cs,
        &raw mut NUM_c,
        &raw mut alpha,
        v1,
        &raw mut NUM_cs,
        rtS,
        &raw mut NUM_c,
        &raw mut beta,
        ALbar,
        &raw mut NUM_cs,
    );
    zgemm_(
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut NUM_cs,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut alpha,
        rtSinv,
        &raw mut NUM_c,
        SigmaR_R,
        &raw mut NUM_c,
        &raw mut beta,
        v1,
        &raw mut NUM_cs,
    );
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut NUM_cs,
        &raw mut NUM_cs,
        &raw mut NUM_c,
        &raw mut alpha,
        v1,
        &raw mut NUM_cs,
        rtSinv,
        &raw mut NUM_c,
        &raw mut beta,
        GamRbar,
        &raw mut NUM_cs,
    );
    free(v1 as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Calc_ChannelLCAO(
    mut NUM_c: ::core::ffi::c_int,
    mut NUM_cs: ::core::ffi::c_int,
    mut rtSinv: *mut dcomplex,
    mut ALbar: *mut dcomplex,
    mut GamRbar: *mut dcomplex,
    mut eval: *mut ::core::ffi::c_double,
    mut GC_R: *mut dcomplex,
    mut TRAN_Channel_Num: ::core::ffi::c_int,
    mut EChannel: *mut *mut dcomplex,
    mut eigentrans: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut alpha: dcomplex = dcomplex { r: 0., i: 0. };
    let mut beta: dcomplex = dcomplex { r: 0., i: 0. };
    let mut v1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut ecabs: ::core::ffi::c_double = 0.;
    let mut ecphase: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ec0: dcomplex = dcomplex { r: 0., i: 0. };
    alpha.r = 1.0f64;
    alpha.i = 0.0f64;
    beta.r = 0.0f64;
    beta.i = 0.0f64;
    v1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_cs as size_t)
            .wrapping_mul(NUM_cs as size_t),
    ) as *mut dcomplex;
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut NUM_cs,
        &raw mut NUM_cs,
        &raw mut NUM_cs,
        &raw mut alpha,
        ALbar,
        &raw mut NUM_cs,
        GamRbar,
        &raw mut NUM_cs,
        &raw mut beta,
        v1,
        &raw mut NUM_cs,
    );
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut NUM_c,
        &raw mut NUM_cs,
        &raw mut NUM_cs,
        &raw mut alpha,
        rtSinv,
        &raw mut NUM_c,
        v1,
        &raw mut NUM_cs,
        &raw mut beta,
        GC_R,
        &raw mut NUM_c,
    );
    'port_c_scope_10403: {
        j = 0 as ::core::ffi::c_int;
        while j < NUM_cs {
            'port_c_scope_10580: {
                ecphase.r = 0.0f64;
                ecphase.i = 0.0f64;
                'port_c_scope_10583: {
                    i = 0 as ::core::ffi::c_int;
                    while i < NUM_c {
                        'port_c_scope_10737: {
                            if (*GC_R.offset((NUM_c * j + i) as isize)).i > 0.0f64 {
                                'port_c_scope_10740: {
                                    ecphase.r += (*GC_R.offset((NUM_c * j + i) as isize)).r;
                                    ecphase.i += (*GC_R.offset((NUM_c * j + i) as isize)).i;
                                }
                            } else {
                                'port_c_scope_10741: {
                                    ecphase.r -= (*GC_R.offset((NUM_c * j + i) as isize)).r;
                                    ecphase.i -= (*GC_R.offset((NUM_c * j + i) as isize)).i;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                ecabs = sqrt(ecphase.r * ecphase.r + ecphase.i * ecphase.i);
                ecphase.r /= ecabs;
                ecphase.i /= ecabs;
                'port_c_scope_10587: {
                    i = 0 as ::core::ffi::c_int;
                    while i < NUM_c {
                        'port_c_scope_10591: {
                            ec0.r = (*GC_R.offset((NUM_c * j + i) as isize)).r;
                            ec0.i = (*GC_R.offset((NUM_c * j + i) as isize)).i;
                            (*GC_R.offset((NUM_c * j + i) as isize)).r =
                                ec0.r * ecphase.r + ec0.i * ecphase.i;
                            (*GC_R.offset((NUM_c * j + i) as isize)).i =
                                -ec0.r * ecphase.i + ec0.i * ecphase.r;
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    'port_c_scope_10404: {
        j = NUM_cs;
        while j < NUM_c {
            'port_c_scope_10512: {
                *eval.offset(j as isize) = 0.0f64;
                'port_c_scope_10514: {
                    i = 0 as ::core::ffi::c_int;
                    while i < NUM_c {
                        'port_c_scope_10518: {
                            (*GC_R.offset((NUM_c * j + i) as isize)).r = 0.0f64;
                            (*GC_R.offset((NUM_c * j + i) as isize)).i = 0.0f64;
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    'port_c_scope_10405: {
        j = 0 as ::core::ffi::c_int;
        while j < TRAN_Channel_Num {
            'port_c_scope_10417: {
                *eigentrans.offset(j as isize) = *eval.offset(j as isize);
                'port_c_scope_10419: {
                    i = 0 as ::core::ffi::c_int;
                    while i < NUM_c {
                        'port_c_scope_10423: {
                            (*(*EChannel.offset(j as isize)).offset(i as isize)).r =
                                (*GC_R.offset((NUM_c * j + i) as isize)).r;
                            (*(*EChannel.offset(j as isize)).offset(i as isize)).i =
                                (*GC_R.offset((NUM_c * j + i) as isize)).i;
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    free(v1 as *mut ::core::ffi::c_void);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::ompi_predefined_communicator_t;
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_comm_world: ompi_predefined_communicator_t;
    }
}

#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_communicator_t {
    _private: [u8; 0],
}
