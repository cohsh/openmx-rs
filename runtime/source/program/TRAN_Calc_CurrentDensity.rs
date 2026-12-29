// Original source: source/TRAN_Calc_CurrentDensity.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub type INTEGER = ::core::ffi::c_int;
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
#[no_mangle]
pub unsafe extern "C" fn TRAN_Calc_Sinv(
    mut NUM_c: ::core::ffi::c_int,
    mut SCC: *mut dcomplex,
    mut Sinv: *mut dcomplex,
) {
    let mut LWORK: INTEGER = 0;
    let mut WORK: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut RWORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut INFO: INTEGER = 0;
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut matrix1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut i_one: ::core::ffi::c_int = 0;
    let mut one: dcomplex = dcomplex { r: 0., i: 0. };
    let mut zero: dcomplex = dcomplex { r: 0., i: 0. };
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut NUM_c2: ::core::ffi::c_int = 0;
    eval = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(NUM_c as size_t),
    ) as *mut ::core::ffi::c_double;
    matrix1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    i_one = 1 as ::core::ffi::c_int;
    NUM_c2 = NUM_c * NUM_c;
    one.r = 1.0f64;
    one.i = 0.0f64;
    zero.r = 0.0f64;
    zero.i = 0.0f64;
    zcopy_(
        &raw mut NUM_c2,
        SCC,
        &raw mut i_one,
        matrix1,
        &raw mut i_one,
    );
    LWORK = (3 as ::core::ffi::c_int * NUM_c) as INTEGER;
    WORK = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(LWORK as size_t))
        as *mut dcomplex;
    RWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((3 as ::core::ffi::c_int * NUM_c - 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    zheev_(
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"U\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut NUM_c,
        matrix1,
        &raw mut NUM_c,
        eval,
        WORK,
        &raw mut LWORK,
        RWORK,
        &raw mut INFO,
    );
    'port_c_scope_9677: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c {
            'port_c_scope_9750: {
                if *eval.offset(i as isize) < 0.000001f64 {
                    'port_c_scope_9836: {
                        *eval.offset(i as isize) = 0.0f64;
                    }
                } else {
                    'port_c_scope_9837: {
                        *eval.offset(i as isize) = 1.0f64 / sqrt(*eval.offset(i as isize));
                    }
                }
                'port_c_scope_9752: {
                    j = 0 as ::core::ffi::c_int;
                    while j < NUM_c {
                        'port_c_scope_9756: {
                            (*matrix1.offset((j + NUM_c * i) as isize)).r = *eval
                                .offset(i as isize)
                                * (*matrix1.offset((j + NUM_c * i) as isize)).r;
                            (*matrix1.offset((j + NUM_c * i) as isize)).i = *eval
                                .offset(i as isize)
                                * (*matrix1.offset((j + NUM_c * i) as isize)).i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut one,
        matrix1,
        &raw mut NUM_c,
        matrix1,
        &raw mut NUM_c,
        &raw mut zero,
        Sinv,
        &raw mut NUM_c,
    );
    free(matrix1 as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
    free(WORK as *mut ::core::ffi::c_void);
    free(RWORK as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn TRAN_MatProds3(
    mut NUM_c: ::core::ffi::c_int,
    mut trans: *mut ::core::ffi::c_char,
    mut In1: *mut dcomplex,
    mut In2: *mut dcomplex,
    mut In3: *mut dcomplex,
    mut Buf: *mut dcomplex,
    mut Out1: *mut dcomplex,
) {
    let mut one: dcomplex = dcomplex { r: 0., i: 0. };
    let mut zero: dcomplex = dcomplex { r: 0., i: 0. };
    one.r = 1.0f64;
    one.i = 0.0f64;
    zero.r = 0.0f64;
    zero.i = 0.0f64;
    zgemm_(
        trans,
        trans,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut one,
        In2,
        &raw mut NUM_c,
        In3,
        &raw mut NUM_c,
        &raw mut zero,
        Buf,
        &raw mut NUM_c,
    );
    zgemm_(
        trans,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut one,
        In1,
        &raw mut NUM_c,
        Buf,
        &raw mut NUM_c,
        &raw mut zero,
        Out1,
        &raw mut NUM_c,
    );
}
unsafe extern "C" fn TRAN_MatProds5(
    mut NUM_c: ::core::ffi::c_int,
    mut trans: *mut ::core::ffi::c_char,
    mut In1: *mut dcomplex,
    mut In2: *mut dcomplex,
    mut In3: *mut dcomplex,
    mut In4: *mut dcomplex,
    mut In5: *mut dcomplex,
    mut Buf: *mut dcomplex,
    mut Out1: *mut dcomplex,
) {
    let mut one: dcomplex = dcomplex { r: 0., i: 0. };
    let mut zero: dcomplex = dcomplex { r: 0., i: 0. };
    one.r = 1.0f64;
    one.i = 0.0f64;
    zero.r = 0.0f64;
    zero.i = 0.0f64;
    zgemm_(
        trans,
        trans,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut one,
        In4,
        &raw mut NUM_c,
        In5,
        &raw mut NUM_c,
        &raw mut zero,
        Buf,
        &raw mut NUM_c,
    );
    zgemm_(
        trans,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut one,
        In3,
        &raw mut NUM_c,
        Buf,
        &raw mut NUM_c,
        &raw mut zero,
        Out1,
        &raw mut NUM_c,
    );
    zgemm_(
        trans,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut one,
        In2,
        &raw mut NUM_c,
        Out1,
        &raw mut NUM_c,
        &raw mut zero,
        Buf,
        &raw mut NUM_c,
    );
    zgemm_(
        trans,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut NUM_c,
        &raw mut one,
        In1,
        &raw mut NUM_c,
        Buf,
        &raw mut NUM_c,
        &raw mut zero,
        Out1,
        &raw mut NUM_c,
    );
}
unsafe extern "C" fn TRAN_Store_Matrix(
    mut NUM_c: ::core::ffi::c_int,
    mut fL: ::core::ffi::c_double,
    mut fR: ::core::ffi::c_double,
    mut Tran_current_energy_step: ::core::ffi::c_double,
    mut In: *mut dcomplex,
    mut Out: *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    'port_c_scope_10275: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c {
            'port_c_scope_10279: {
                'port_c_scope_10280: {
                    j = 0 as ::core::ffi::c_int;
                    while j < NUM_c {
                        'port_c_scope_10284: {
                            *(*Out.offset(j as isize)).offset(i as isize) += (*In
                                .offset((j + NUM_c * i) as isize))
                            .r * (fR - fL)
                                * Tran_current_energy_step
                                / (2.0f64 * PI);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Calc_CurrentDensity(
    mut NUM_c: ::core::ffi::c_int,
    mut GC: *mut dcomplex,
    mut GammaL: *mut dcomplex,
    mut GammaR: *mut dcomplex,
    mut VCC: *mut dcomplex,
    mut Sinv: *mut dcomplex,
    mut kvec: *mut ::core::ffi::c_double,
    mut fL: ::core::ffi::c_double,
    mut fR: ::core::ffi::c_double,
    mut Tran_current_energy_step: ::core::ffi::c_double,
    mut JLocSym: *mut *mut *mut ::core::ffi::c_double,
    mut JLocAsym: *mut *mut ::core::ffi::c_double,
    mut RhoNL: *mut *mut ::core::ffi::c_double,
    mut Jmat: *mut *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut iaxis: ::core::ffi::c_int = 0;
    let mut minusk: ::core::ffi::c_int = 0;
    let mut matrix1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut matrix2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut matrix3: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GCdag: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    matrix1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    matrix2 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    matrix3 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    GCdag = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    'port_c_scope_10367: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * NUM_c {
            'port_c_scope_11023: {
                (*matrix1.offset(i as isize)).r = 0.0f64;
                (*matrix1.offset(i as isize)).i = 0.0f64;
                (*matrix2.offset(i as isize)).r = 0.0f64;
                (*matrix2.offset(i as isize)).i = 0.0f64;
                (*matrix3.offset(i as isize)).r = 0.0f64;
                (*matrix3.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_10368: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c {
            'port_c_scope_10942: {
                'port_c_scope_10943: {
                    j = 0 as ::core::ffi::c_int;
                    while j < NUM_c {
                        'port_c_scope_10947: {
                            (*GCdag.offset((i + NUM_c * j) as isize)).r =
                                (*GC.offset((j + NUM_c * i) as isize)).r;
                            (*GCdag.offset((i + NUM_c * j) as isize)).i =
                                -(*GC.offset((j + NUM_c * i) as isize)).i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if fabs(*kvec.offset(0 as ::core::ffi::c_int as isize)) > 0.000001f64
        && fabs(*kvec.offset(1 as ::core::ffi::c_int as isize)) > 0.000001f64
    {
        minusk = 1 as ::core::ffi::c_int;
    } else {
        minusk = 0 as ::core::ffi::c_int;
    }
    TRAN_MatProds3(
        NUM_c,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        GC,
        GammaR,
        GCdag,
        matrix1,
        matrix2,
    );
    if minusk == 1 as ::core::ffi::c_int {
        TRAN_MatProds3(
            NUM_c,
            b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            GC,
            GammaR,
            GCdag,
            matrix1,
            matrix3,
        );
    }
    'port_c_scope_10372: {
        iaxis = 0 as ::core::ffi::c_int;
        while iaxis < 2 as ::core::ffi::c_int {
            'port_c_scope_10791: {
                'port_c_scope_10792: {
                    i = 0 as ::core::ffi::c_int;
                    while i < NUM_c * NUM_c {
                        (*matrix1.offset(i as isize)).r = 2.0f64
                            * *kvec.offset(iaxis as isize)
                            * ((*matrix2.offset(i as isize)).r - (*matrix3.offset(i as isize)).r);
                        i += 1;
                    }
                }
                TRAN_Store_Matrix(
                    NUM_c,
                    fL,
                    fR,
                    Tran_current_energy_step,
                    matrix1,
                    *JLocSym.offset(iaxis as isize),
                );
            }
            iaxis += 1;
        }
    }
    'port_c_scope_10373: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * NUM_c {
            (*matrix1.offset(i as isize)).r =
                (*matrix2.offset(i as isize)).i + (*matrix3.offset(i as isize)).i;
            i += 1;
        }
    }
    TRAN_Store_Matrix(NUM_c, fL, fR, Tran_current_energy_step, matrix1, JLocAsym);
    TRAN_MatProds5(
        NUM_c,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Sinv,
        VCC,
        GC,
        GammaR,
        GCdag,
        matrix1,
        matrix2,
    );
    if minusk == 1 as ::core::ffi::c_int {
        TRAN_MatProds5(
            NUM_c,
            b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            Sinv,
            VCC,
            GC,
            GammaR,
            GCdag,
            matrix1,
            matrix3,
        );
    }
    'port_c_scope_10377: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * NUM_c {
            (*matrix1.offset(i as isize)).r =
                -2.0f64 * ((*matrix2.offset(i as isize)).i + (*matrix3.offset(i as isize)).i);
            i += 1;
        }
    }
    TRAN_Store_Matrix(NUM_c, fL, fR, Tran_current_energy_step, matrix1, RhoNL);
    TRAN_MatProds5(
        NUM_c,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        GC,
        GammaR,
        GCdag,
        GammaL,
        Sinv,
        matrix1,
        matrix2,
    );
    if minusk == 1 as ::core::ffi::c_int {
        TRAN_MatProds5(
            NUM_c,
            b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            GC,
            GammaR,
            GCdag,
            GammaL,
            Sinv,
            matrix1,
            matrix3,
        );
    }
    'port_c_scope_10381: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * NUM_c {
            (*matrix1.offset(i as isize)).r =
                (*matrix2.offset(i as isize)).r + (*matrix3.offset(i as isize)).r;
            i += 1;
        }
    }
    TRAN_Store_Matrix(
        NUM_c,
        fL,
        fR,
        Tran_current_energy_step,
        matrix1,
        *Jmat.offset(0 as ::core::ffi::c_int as isize),
    );
    TRAN_MatProds5(
        NUM_c,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        GC,
        GammaL,
        GCdag,
        GammaR,
        Sinv,
        matrix1,
        matrix2,
    );
    if minusk == 1 as ::core::ffi::c_int {
        TRAN_MatProds5(
            NUM_c,
            b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            GC,
            GammaL,
            GCdag,
            GammaR,
            Sinv,
            matrix1,
            matrix3,
        );
    }
    'port_c_scope_10385: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * NUM_c {
            (*matrix1.offset(i as isize)).r =
                (*matrix2.offset(i as isize)).r + (*matrix3.offset(i as isize)).r;
            i += 1;
        }
    }
    TRAN_Store_Matrix(
        NUM_c,
        fL,
        fR,
        Tran_current_energy_step,
        matrix1,
        *Jmat.offset(1 as ::core::ffi::c_int as isize),
    );
    free(matrix1 as *mut ::core::ffi::c_void);
    free(matrix2 as *mut ::core::ffi::c_void);
    free(matrix3 as *mut ::core::ffi::c_void);
    free(GCdag as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn TRAN_Store_Matrix_NC(
    mut NUM_cs: ::core::ffi::c_int,
    mut fL: ::core::ffi::c_double,
    mut fR: ::core::ffi::c_double,
    mut Tran_current_energy_step: ::core::ffi::c_double,
    mut In: *mut dcomplex,
    mut Out: *mut *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut ispin: ::core::ffi::c_int = 0;
    'port_c_scope_11160: {
        ispin = 0 as ::core::ffi::c_int;
        while ispin < 2 as ::core::ffi::c_int {
            'port_c_scope_11288: {
                'port_c_scope_11289: {
                    i = 0 as ::core::ffi::c_int;
                    while i < NUM_cs {
                        'port_c_scope_11293: {
                            'port_c_scope_11294: {
                                j = 0 as ::core::ffi::c_int;
                                while j < NUM_cs {
                                    'port_c_scope_11298: {
                                        *(*(*Out.offset(ispin as isize)).offset(j as isize))
                                            .offset(i as isize) += (*In.offset(
                                            (NUM_cs * ispin
                                                + j
                                                + NUM_cs
                                                    * 2 as ::core::ffi::c_int
                                                    * (NUM_cs * ispin + i))
                                                as isize,
                                        ))
                                        .r * (fR - fL)
                                            * Tran_current_energy_step
                                            / (2.0f64 * PI);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            ispin += 1;
        }
    }
    'port_c_scope_11161: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_cs {
            'port_c_scope_11165: {
                'port_c_scope_11166: {
                    j = 0 as ::core::ffi::c_int;
                    while j < NUM_cs {
                        'port_c_scope_11170: {
                            *(*(*Out.offset(2 as ::core::ffi::c_int as isize))
                                .offset(j as isize))
                            .offset(i as isize) += (*In.offset(
                                (NUM_cs + j + NUM_cs * 2 as ::core::ffi::c_int * i) as isize,
                            ))
                            .r * (fR - fL)
                                * Tran_current_energy_step
                                / (2.0f64 * PI);
                            *(*(*Out.offset(3 as ::core::ffi::c_int as isize))
                                .offset(j as isize))
                            .offset(i as isize) += (*In.offset(
                                (NUM_cs + j + NUM_cs * 2 as ::core::ffi::c_int * i) as isize,
                            ))
                            .i * (fR - fL)
                                * Tran_current_energy_step
                                / (2.0f64 * PI);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    };
}
unsafe extern "C" fn TRAN_Store_Matrix_NC_vec(
    mut NUM_cs: ::core::ffi::c_int,
    mut fL: ::core::ffi::c_double,
    mut fR: ::core::ffi::c_double,
    mut Tran_current_energy_step: ::core::ffi::c_double,
    mut In: *mut dcomplex,
    mut Out: *mut *mut *mut *mut ::core::ffi::c_double,
    mut iaxis: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut ispin: ::core::ffi::c_int = 0;
    'port_c_scope_11394: {
        ispin = 0 as ::core::ffi::c_int;
        while ispin < 2 as ::core::ffi::c_int {
            'port_c_scope_11530: {
                'port_c_scope_11531: {
                    i = 0 as ::core::ffi::c_int;
                    while i < NUM_cs {
                        'port_c_scope_11535: {
                            'port_c_scope_11536: {
                                j = 0 as ::core::ffi::c_int;
                                while j < NUM_cs {
                                    'port_c_scope_11540: {
                                        *(*(*(*Out.offset(ispin as isize))
                                            .offset(iaxis as isize))
                                        .offset(j as isize))
                                        .offset(i as isize) += (*In.offset(
                                            (NUM_cs * ispin
                                                + j
                                                + NUM_cs
                                                    * 2 as ::core::ffi::c_int
                                                    * (NUM_cs * ispin + i))
                                                as isize,
                                        ))
                                        .r * (fR - fL)
                                            * Tran_current_energy_step
                                            / (2.0f64 * PI);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            ispin += 1;
        }
    }
    'port_c_scope_11395: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_cs {
            'port_c_scope_11399: {
                'port_c_scope_11400: {
                    j = 0 as ::core::ffi::c_int;
                    while j < NUM_cs {
                        'port_c_scope_11404: {
                            *(*(*(*Out.offset(2 as ::core::ffi::c_int as isize))
                                .offset(iaxis as isize))
                            .offset(j as isize))
                            .offset(i as isize) += (*In.offset(
                                (NUM_cs + j + NUM_cs * 2 as ::core::ffi::c_int * i) as isize,
                            ))
                            .r * (fR - fL)
                                * Tran_current_energy_step
                                / (2.0f64 * PI);
                            *(*(*(*Out.offset(3 as ::core::ffi::c_int as isize))
                                .offset(iaxis as isize))
                            .offset(j as isize))
                            .offset(i as isize) += (*In.offset(
                                (NUM_cs + j + NUM_cs * 2 as ::core::ffi::c_int * i) as isize,
                            ))
                            .i * (fR - fL)
                                * Tran_current_energy_step
                                / (2.0f64 * PI);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Calc_CurrentDensity_NC(
    mut NUM_c: ::core::ffi::c_int,
    mut GC: *mut dcomplex,
    mut GammaL: *mut dcomplex,
    mut GammaR: *mut dcomplex,
    mut VCC: *mut dcomplex,
    mut Sinv: *mut dcomplex,
    mut kvec: *mut ::core::ffi::c_double,
    mut fL: ::core::ffi::c_double,
    mut fR: ::core::ffi::c_double,
    mut Tran_current_energy_step: ::core::ffi::c_double,
    mut JLocSym: *mut *mut *mut *mut ::core::ffi::c_double,
    mut JLocAsym: *mut *mut *mut ::core::ffi::c_double,
    mut RhoNL: *mut *mut *mut ::core::ffi::c_double,
    mut Jmat: *mut *mut *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut iaxis: ::core::ffi::c_int = 0;
    let mut NUM_cs: ::core::ffi::c_int = 0;
    let mut matrix1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut matrix2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GCdag: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    NUM_cs = NUM_c / 2 as ::core::ffi::c_int;
    matrix1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    matrix2 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    GCdag = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    'port_c_scope_11652: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * NUM_c {
            'port_c_scope_12205: {
                (*matrix1.offset(i as isize)).r = 0.0f64;
                (*matrix1.offset(i as isize)).i = 0.0f64;
                (*matrix2.offset(i as isize)).r = 0.0f64;
                (*matrix2.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_11653: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c {
            'port_c_scope_12124: {
                'port_c_scope_12125: {
                    j = 0 as ::core::ffi::c_int;
                    while j < NUM_c {
                        'port_c_scope_12129: {
                            (*GCdag.offset((i + NUM_c * j) as isize)).r =
                                (*GC.offset((j + NUM_c * i) as isize)).r;
                            (*GCdag.offset((i + NUM_c * j) as isize)).i =
                                -(*GC.offset((j + NUM_c * i) as isize)).i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    TRAN_MatProds3(
        NUM_c,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        GC,
        GammaR,
        GCdag,
        matrix1,
        matrix2,
    );
    'port_c_scope_11655: {
        iaxis = 0 as ::core::ffi::c_int;
        while iaxis < 2 as ::core::ffi::c_int {
            'port_c_scope_12012: {
                'port_c_scope_12013: {
                    i = 0 as ::core::ffi::c_int;
                    while i < NUM_c * NUM_c {
                        'port_c_scope_12036: {
                            (*matrix1.offset(i as isize)).r = 2.0f64
                                * *kvec.offset(iaxis as isize)
                                * (*matrix2.offset(i as isize)).r;
                            (*matrix1.offset(i as isize)).i = 2.0f64
                                * *kvec.offset(iaxis as isize)
                                * (*matrix2.offset(i as isize)).i;
                        }
                        i += 1;
                    }
                }
                TRAN_Store_Matrix_NC_vec(
                    NUM_cs,
                    fL,
                    fR,
                    Tran_current_energy_step,
                    matrix1,
                    JLocSym,
                    iaxis,
                );
            }
            iaxis += 1;
        }
    }
    'port_c_scope_11656: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * NUM_c {
            'port_c_scope_11966: {
                (*matrix1.offset(i as isize)).r = (*matrix2.offset(i as isize)).i;
                (*matrix1.offset(i as isize)).i = -(*matrix2.offset(i as isize)).r;
            }
            i += 1;
        }
    }
    TRAN_Store_Matrix_NC(NUM_cs, fL, fR, Tran_current_energy_step, matrix1, JLocAsym);
    TRAN_MatProds5(
        NUM_c,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        Sinv,
        VCC,
        GC,
        GammaR,
        GCdag,
        matrix1,
        matrix2,
    );
    'port_c_scope_11659: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * NUM_c {
            'port_c_scope_11879: {
                (*matrix1.offset(i as isize)).r = -2.0f64 * (*matrix2.offset(i as isize)).i;
                (*matrix1.offset(i as isize)).i = 2.0f64 * (*matrix2.offset(i as isize)).r;
            }
            i += 1;
        }
    }
    TRAN_Store_Matrix_NC(NUM_cs, fL, fR, Tran_current_energy_step, matrix1, RhoNL);
    TRAN_MatProds5(
        NUM_c,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        GC,
        GammaR,
        GCdag,
        GammaL,
        Sinv,
        matrix1,
        matrix2,
    );
    'port_c_scope_11662: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * NUM_c {
            'port_c_scope_11796: {
                (*matrix1.offset(i as isize)).r = (*matrix2.offset(i as isize)).r;
                (*matrix1.offset(i as isize)).i = (*matrix2.offset(i as isize)).i;
            }
            i += 1;
        }
    }
    TRAN_Store_Matrix_NC_vec(
        NUM_cs,
        fL,
        fR,
        Tran_current_energy_step,
        matrix1,
        Jmat,
        0 as ::core::ffi::c_int,
    );
    TRAN_MatProds5(
        NUM_c,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        GC,
        GammaL,
        GCdag,
        GammaR,
        Sinv,
        matrix1,
        matrix2,
    );
    'port_c_scope_11665: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM_c * NUM_c {
            'port_c_scope_11712: {
                (*matrix1.offset(i as isize)).r = (*matrix2.offset(i as isize)).r;
                (*matrix1.offset(i as isize)).i = (*matrix2.offset(i as isize)).i;
            }
            i += 1;
        }
    }
    TRAN_Store_Matrix_NC_vec(
        NUM_cs,
        fL,
        fR,
        Tran_current_energy_step,
        matrix1,
        Jmat,
        1 as ::core::ffi::c_int,
    );
    free(matrix1 as *mut ::core::ffi::c_void);
    free(matrix2 as *mut ::core::ffi::c_void);
    free(GCdag as *mut ::core::ffi::c_void);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
