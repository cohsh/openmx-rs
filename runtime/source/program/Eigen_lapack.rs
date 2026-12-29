// Original source: source/Eigen_lapack.c.
// /**********************************************************************
//     Eigen_lapack.c:
//
//     Eigen_lapack.c is a subroutine to solve a seqular equation without an
//     overlap matrix using lapack's routines.
//
//     Log of Eigen_lapack.c:
//
//        Dec/10/2002  Released by H.Kino
//        Nov/22/2004  Modified by T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn lapack_dstedc1(
        N: INTEGER,
        D: *mut ::core::ffi::c_double,
        E: *mut ::core::ffi::c_double,
        W: *mut ::core::ffi::c_double,
        ev: *mut *mut ::core::ffi::c_double,
    );
    fn lapack_dstegr1(
        N: INTEGER,
        EVmax: INTEGER,
        D: *mut ::core::ffi::c_double,
        E: *mut ::core::ffi::c_double,
        W: *mut ::core::ffi::c_double,
        ev: *mut *mut ::core::ffi::c_double,
    );
    fn lapack_dstevx1(
        N: INTEGER,
        EVmax: INTEGER,
        D: *mut ::core::ffi::c_double,
        E: *mut ::core::ffi::c_double,
        W: *mut ::core::ffi::c_double,
        ev: *mut *mut ::core::ffi::c_double,
    );
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    fn dsyevx_(
        JOBZ: *mut ::core::ffi::c_char,
        RANGE: *mut ::core::ffi::c_char,
        UPLO: *mut ::core::ffi::c_char,
        N: *mut INTEGER,
        A: *mut ::core::ffi::c_double,
        LDA: *mut INTEGER,
        VL: *mut ::core::ffi::c_double,
        VU: *mut ::core::ffi::c_double,
        IL: *mut INTEGER,
        IU: *mut INTEGER,
        ABSTOL: *mut ::core::ffi::c_double,
        M: *mut INTEGER,
        W: *mut ::core::ffi::c_double,
        Z: *mut ::core::ffi::c_double,
        LDZ: *mut INTEGER,
        WORK: *mut ::core::ffi::c_double,
        LWORK: *mut INTEGER,
        IWORK: *mut INTEGER,
        IFAIL: *mut INTEGER,
        INFO: *mut INTEGER,
    );
    fn dsyevd_(
        JOBZ: *mut ::core::ffi::c_char,
        UPLO: *mut ::core::ffi::c_char,
        N: *mut INTEGER,
        A: *mut ::core::ffi::c_double,
        LDA: *mut INTEGER,
        W: *mut ::core::ffi::c_double,
        WORK: *mut ::core::ffi::c_double,
        LWORK: *mut INTEGER,
        IWORK: *mut INTEGER,
        LIWORK: *mut INTEGER,
        INFO: *mut INTEGER,
    );
    fn dsyevr_(
        JOBZ: *mut ::core::ffi::c_char,
        RANGE: *mut ::core::ffi::c_char,
        UPLO: *mut ::core::ffi::c_char,
        N: *mut INTEGER,
        A: *mut ::core::ffi::c_double,
        LDA: *mut INTEGER,
        VL: *mut ::core::ffi::c_double,
        VU: *mut ::core::ffi::c_double,
        IL: *mut INTEGER,
        IU: *mut INTEGER,
        ABSTOL: *mut ::core::ffi::c_double,
        M: *mut INTEGER,
        W: *mut ::core::ffi::c_double,
        Z: *mut ::core::ffi::c_double,
        LDZ: *mut INTEGER,
        ISUPPZ: *mut INTEGER,
        WORK: *mut ::core::ffi::c_double,
        LWORK: *mut INTEGER,
        IWORK: *mut INTEGER,
        LIWORK: *mut INTEGER,
        INFO: *mut INTEGER,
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
pub const LAPACK_ABSTOL: ::core::ffi::c_double = 6.0e-15f64;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn Eigen_lapack(
    mut a: *mut *mut ::core::ffi::c_double,
    mut ko: *mut ::core::ffi::c_double,
    mut n: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
) {
    static mut solver_flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut okay_flag: ::core::ffi::c_int = 0;
    let mut iterN: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut b: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    b = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10968: {
        i = 0 as ::core::ffi::c_int;
        while i < n + 1 as ::core::ffi::c_int {
            'port_c_scope_15209: {
                let fresh0 = &raw mut *b.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    'port_c_scope_10969: {
        i = 0 as ::core::ffi::c_int;
        while i < n + 1 as ::core::ffi::c_int {
            'port_c_scope_15157: {
                'port_c_scope_15158: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n + 1 as ::core::ffi::c_int {
                        'port_c_scope_15162: {
                            *(*b.offset(i as isize)).offset(j as isize) =
                                *(*a.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    iterN = 1 as ::core::ffi::c_int;
    okay_flag = 0 as ::core::ffi::c_int;
    loop {
        'port_c_scope_11010: {
            'port_c_scope_11022: {
                i = 0 as ::core::ffi::c_int;
                while i < n + 1 as ::core::ffi::c_int {
                    'port_c_scope_15099: {
                        'port_c_scope_15100: {
                            j = 0 as ::core::ffi::c_int;
                            while j < n + 1 as ::core::ffi::c_int {
                                'port_c_scope_15104: {
                                    *(*a.offset(i as isize)).offset(j as isize) =
                                        *(*b.offset(i as isize)).offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if solver_flag == 0 as ::core::ffi::c_int {
                Eigen_lapack_x(a, ko, n, EVmax);
            } else if solver_flag == 1 as ::core::ffi::c_int {
                Eigen_HH(a, ko, n, EVmax);
            } else if solver_flag == 2 as ::core::ffi::c_int {
                Eigen_lapack_d(a, ko, n, EVmax);
            }
            po = 0 as ::core::ffi::c_int;
            i = 1 as ::core::ffi::c_int;
            loop {
                'port_c_scope_11054: {
                    j = 1 as ::core::ffi::c_int;
                    loop {
                        'port_c_scope_11074: {
                            sum = 0.0f64;
                            'port_c_scope_11087: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= n {
                                    'port_c_scope_11140: {
                                        sum += *(*a.offset(i as isize)).offset(k as isize)
                                            * *(*a.offset(j as isize)).offset(k as isize);
                                    }
                                    k += 1;
                                }
                            }
                            if i == j && 0.00001f64 < fabs(sum - 1.0f64) {
                                'port_c_scope_11097: {
                                    po = 1 as ::core::ffi::c_int;
                                }
                            } else if i != j && 0.00001f64 < fabs(sum) {
                                'port_c_scope_11100: {
                                    po = 1 as ::core::ffi::c_int;
                                }
                            }
                            j = j + 20 as ::core::ffi::c_int;
                        }
                        if !(po == 0 as ::core::ffi::c_int && j <= EVmax) {
                            break;
                        }
                    }
                    i = i + 20 as ::core::ffi::c_int;
                }
                if !(po == 0 as ::core::ffi::c_int && i <= EVmax) {
                    break;
                }
            }
            if po == 1 as ::core::ffi::c_int {
                'port_c_scope_11032: {
                    solver_flag += 1;
                    solver_flag = solver_flag % 3 as ::core::ffi::c_int;
                }
            } else {
                'port_c_scope_11033: {
                    okay_flag = 1 as ::core::ffi::c_int;
                }
            }
            iterN += 1;
        }
        if !(okay_flag == 0 as ::core::ffi::c_int && iterN < 4 as ::core::ffi::c_int) {
            break;
        }
    }
    'port_c_scope_10973: {
        i = 0 as ::core::ffi::c_int;
        while i < n + 1 as ::core::ffi::c_int {
            'port_c_scope_10986: {
                free(*b.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(b as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Eigen_lapack_x(
    mut a: *mut *mut ::core::ffi::c_double,
    mut ko: *mut ::core::ffi::c_double,
    mut n0: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
) {
    let mut name: *mut ::core::ffi::c_char =
        b"Eigen_lapack_x\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut JOBZ: *mut ::core::ffi::c_char =
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut RANGE: *mut ::core::ffi::c_char =
        b"I\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut UPLO: *mut ::core::ffi::c_char =
        b"L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut n: INTEGER = n0 as INTEGER;
    let mut LDA: INTEGER = n0 as INTEGER;
    let mut VL: ::core::ffi::c_double = 0.;
    let mut VU: ::core::ffi::c_double = 0.;
    let mut IL: INTEGER = 0;
    let mut IU: INTEGER = 0;
    let mut ABSTOL: ::core::ffi::c_double = LAPACK_ABSTOL;
    let mut M: INTEGER = 0;
    let mut A: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Z: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut LDZ: INTEGER = n;
    let mut LWORK: INTEGER = 0;
    let mut WORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IWORK: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut IFAIL: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut INFO: INTEGER = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    A = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    Z = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    LWORK = (n as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as INTEGER;
    WORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(LWORK as size_t),
    ) as *mut ::core::ffi::c_double;
    IWORK = malloc(
        (::core::mem::size_of::<INTEGER>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(5 as size_t),
    ) as *mut INTEGER;
    IFAIL = malloc((::core::mem::size_of::<INTEGER>() as size_t).wrapping_mul(n as size_t))
        as *mut INTEGER;
    IL = 1 as ::core::ffi::c_int as INTEGER;
    IU = EVmax as INTEGER;
    'port_c_scope_14715: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_14965: {
                'port_c_scope_14966: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_14970: {
                            *A.offset((i * n as ::core::ffi::c_int + j) as isize) = *(*a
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
    dsyevx_(
        JOBZ,
        RANGE,
        UPLO,
        &raw mut n,
        A,
        &raw mut LDA,
        &raw mut VL,
        &raw mut VU,
        &raw mut IL,
        &raw mut IU,
        &raw mut ABSTOL,
        &raw mut M,
        ko,
        Z,
        &raw mut LDZ,
        WORK,
        &raw mut LWORK,
        IWORK,
        IFAIL,
        &raw mut INFO,
    );
    'port_c_scope_14717: {
        i = 0 as ::core::ffi::c_int;
        while i < EVmax {
            'port_c_scope_14816: {
                'port_c_scope_14817: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_14821: {
                            *(*a.offset((j + 1 as ::core::ffi::c_int) as isize))
                                .offset((i + 1 as ::core::ffi::c_int) as isize) =
                                *Z.offset((i * n as ::core::ffi::c_int + j) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_14718: {
        i = EVmax;
        while i >= 1 as ::core::ffi::c_int {
            'port_c_scope_14788: {
                *ko.offset(i as isize) = *ko.offset((i - 1 as ::core::ffi::c_int) as isize);
            }
            i -= 1;
        }
    }
    if INFO < 0 as ::core::ffi::c_int {
        'port_c_scope_14761: {
            printf(
                b"%s: info=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                name,
                INFO,
            );
            exit(10 as ::core::ffi::c_int);
        }
    }
    free(IFAIL as *mut ::core::ffi::c_void);
    free(IWORK as *mut ::core::ffi::c_void);
    free(WORK as *mut ::core::ffi::c_void);
    free(Z as *mut ::core::ffi::c_void);
    free(A as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Eigen_lapack_d(
    mut a: *mut *mut ::core::ffi::c_double,
    mut ko: *mut ::core::ffi::c_double,
    mut n0: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
) {
    static mut name: *mut ::core::ffi::c_char =
        b"Eigen_lapack_d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut JOBZ: *mut ::core::ffi::c_char =
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut UPLO: *mut ::core::ffi::c_char =
        b"L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut n: INTEGER = n0 as INTEGER;
    let mut LDA: INTEGER = n;
    let mut VL: ::core::ffi::c_double = 0.;
    let mut VU: ::core::ffi::c_double = 0.;
    let mut IL: INTEGER = 0;
    let mut IU: INTEGER = 0;
    let mut ABSTOL: ::core::ffi::c_double = LAPACK_ABSTOL;
    let mut M: INTEGER = 0;
    let mut A: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut LDZ: INTEGER = n;
    let mut LWORK: INTEGER = 0;
    let mut LIWORK: INTEGER = 0;
    let mut WORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IWORK: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut INFO: INTEGER = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    A = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    LWORK = 1 as INTEGER + 6 as INTEGER * n + 2 as INTEGER * n * n;
    WORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(LWORK as size_t),
    ) as *mut ::core::ffi::c_double;
    LIWORK = 3 as INTEGER + 5 as INTEGER * n;
    IWORK = malloc((::core::mem::size_of::<INTEGER>() as size_t).wrapping_mul(LIWORK as size_t))
        as *mut INTEGER;
    IL = 1 as ::core::ffi::c_int as INTEGER;
    IU = EVmax as INTEGER;
    'port_c_scope_11236: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_11438: {
                'port_c_scope_11439: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_11443: {
                            *A.offset((i * n as ::core::ffi::c_int + j) as isize) = *(*a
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
    dsyevd_(
        JOBZ,
        UPLO,
        &raw mut n,
        A,
        &raw mut LDA,
        ko,
        WORK,
        &raw mut LWORK,
        IWORK,
        &raw mut LIWORK,
        &raw mut INFO,
    );
    'port_c_scope_11238: {
        i = 0 as ::core::ffi::c_int;
        while i < EVmax {
            'port_c_scope_11328: {
                'port_c_scope_11329: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_11333: {
                            *(*a.offset((j + 1 as ::core::ffi::c_int) as isize))
                                .offset((i + 1 as ::core::ffi::c_int) as isize) =
                                *A.offset((i * n as ::core::ffi::c_int + j) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_11239: {
        i = EVmax;
        while i >= 1 as ::core::ffi::c_int {
            'port_c_scope_11300: {
                *ko.offset(i as isize) = *ko.offset((i - 1 as ::core::ffi::c_int) as isize);
            }
            i -= 1;
        }
    }
    if INFO < 0 as ::core::ffi::c_int {
        'port_c_scope_11269: {
            printf(
                b"%s: info=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                name,
                INFO,
            );
            exit(10 as ::core::ffi::c_int);
        }
    }
    free(IWORK as *mut ::core::ffi::c_void);
    free(WORK as *mut ::core::ffi::c_void);
    free(A as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Eigen_lapack_r(
    mut a: *mut *mut ::core::ffi::c_double,
    mut ko: *mut ::core::ffi::c_double,
    mut n0: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
) {
    static mut name: *mut ::core::ffi::c_char =
        b"Eigen_lapack_r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut JOBZ: *mut ::core::ffi::c_char =
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut RANGE: *mut ::core::ffi::c_char =
        b"I\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut UPLO: *mut ::core::ffi::c_char =
        b"L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut n: INTEGER = n0 as INTEGER;
    let mut LDA: INTEGER = n;
    let mut VL: ::core::ffi::c_double = 0.;
    let mut VU: ::core::ffi::c_double = 0.;
    let mut IL: INTEGER = 0;
    let mut IU: INTEGER = 0;
    let mut ABSTOL: ::core::ffi::c_double = LAPACK_ABSTOL;
    let mut M: INTEGER = 0;
    let mut A: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Z: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut LDZ: INTEGER = n;
    let mut LWORK: INTEGER = 0;
    let mut LIWORK: INTEGER = 0;
    let mut WORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IWORK: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut ISUPPZ: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut INFO: INTEGER = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    A = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    Z = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    LWORK = (n + 16 as INTEGER) * n;
    WORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(LWORK as size_t),
    ) as *mut ::core::ffi::c_double;
    LIWORK = (n + 1 as INTEGER) * n;
    IWORK = malloc((::core::mem::size_of::<INTEGER>() as size_t).wrapping_mul(LIWORK as size_t))
        as *mut INTEGER;
    ISUPPZ = malloc(
        (::core::mem::size_of::<INTEGER>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut INTEGER;
    IL = 1 as ::core::ffi::c_int as INTEGER;
    IU = EVmax as INTEGER;
    'port_c_scope_16935: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_17165: {
                'port_c_scope_17166: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_17170: {
                            *A.offset((i * n as ::core::ffi::c_int + j) as isize) = *(*a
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
    dsyevr_(
        JOBZ,
        RANGE,
        UPLO,
        &raw mut n,
        A,
        &raw mut LDA,
        &raw mut VL,
        &raw mut VU,
        &raw mut IL,
        &raw mut IU,
        &raw mut ABSTOL,
        &raw mut M,
        ko,
        Z,
        &raw mut LDZ,
        ISUPPZ,
        WORK,
        &raw mut LWORK,
        IWORK,
        &raw mut LIWORK,
        &raw mut INFO,
    );
    'port_c_scope_16937: {
        i = 0 as ::core::ffi::c_int;
        while i < EVmax {
            'port_c_scope_17036: {
                'port_c_scope_17037: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_17041: {
                            *(*a.offset((j + 1 as ::core::ffi::c_int) as isize))
                                .offset((i + 1 as ::core::ffi::c_int) as isize) =
                                *Z.offset((i * n as ::core::ffi::c_int + j) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_16938: {
        i = EVmax;
        while i >= 1 as ::core::ffi::c_int {
            'port_c_scope_17008: {
                *ko.offset(i as isize) = *ko.offset((i - 1 as ::core::ffi::c_int) as isize);
            }
            i -= 1;
        }
    }
    if INFO < 0 as ::core::ffi::c_int {
        'port_c_scope_16981: {
            printf(
                b"%s: info=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                name,
                INFO,
            );
            exit(10 as ::core::ffi::c_int);
        }
    }
    free(ISUPPZ as *mut ::core::ffi::c_void);
    free(IWORK as *mut ::core::ffi::c_void);
    free(WORK as *mut ::core::ffi::c_void);
    free(Z as *mut ::core::ffi::c_void);
    free(A as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Eigen_HH(
    mut ac: *mut *mut ::core::ffi::c_double,
    mut ko: *mut ::core::ffi::c_double,
    mut n: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
) {
    let mut ABSTOL: ::core::ffi::c_double = LAPACK_ABSTOL;
    let mut ad: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut D: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut E: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut b1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut u: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut uu: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut p: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut q: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut s: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut c: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut s1: ::core::ffi::c_double = 0.;
    let mut s2: ::core::ffi::c_double = 0.;
    let mut s3: ::core::ffi::c_double = 0.;
    let mut ss: ::core::ffi::c_double = 0.;
    let mut u1: ::core::ffi::c_double = 0.;
    let mut u2: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut p1: ::core::ffi::c_double = 0.;
    let mut s20: ::core::ffi::c_double = 0.;
    let mut s21: ::core::ffi::c_double = 0.;
    let mut s22: ::core::ffi::c_double = 0.;
    let mut s23: ::core::ffi::c_double = 0.;
    let mut xsum: ::core::ffi::c_double = 0.;
    let mut bunbo: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut a1: ::core::ffi::c_double = 0.;
    let mut a2: ::core::ffi::c_double = 0.;
    let mut a3: ::core::ffi::c_double = 0.;
    let mut a4: ::core::ffi::c_double = 0.;
    let mut a5: ::core::ffi::c_double = 0.;
    let mut a6: ::core::ffi::c_double = 0.;
    let mut b7: ::core::ffi::c_double = 0.;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut xap: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut bb: ::core::ffi::c_double = 0.;
    let mut bb1: ::core::ffi::c_double = 0.;
    let mut ui: ::core::ffi::c_double = 0.;
    let mut uj: ::core::ffi::c_double = 0.;
    let mut uij: ::core::ffi::c_double = 0.;
    let mut ss0: ::core::ffi::c_double = 0.;
    let mut ss1: ::core::ffi::c_double = 0.;
    let mut ss2: ::core::ffi::c_double = 0.;
    let mut ss3: ::core::ffi::c_double = 0.;
    let mut r0: ::core::ffi::c_double = 0.;
    let mut r1: ::core::ffi::c_double = 0.;
    let mut r2: ::core::ffi::c_double = 0.;
    let mut r3: ::core::ffi::c_double = 0.;
    let mut p10: ::core::ffi::c_double = 0.;
    let mut p11: ::core::ffi::c_double = 0.;
    let mut p12: ::core::ffi::c_double = 0.;
    let mut p13: ::core::ffi::c_double = 0.;
    let mut tmp10: ::core::ffi::c_double = 0.;
    let mut tmp11: ::core::ffi::c_double = 0.;
    let mut tmp12: ::core::ffi::c_double = 0.;
    let mut tmp13: ::core::ffi::c_double = 0.;
    let mut tmp20: ::core::ffi::c_double = 0.;
    let mut tmp21: ::core::ffi::c_double = 0.;
    let mut tmp22: ::core::ffi::c_double = 0.;
    let mut tmp23: ::core::ffi::c_double = 0.;
    let mut jj: ::core::ffi::c_int = 0;
    let mut jj1: ::core::ffi::c_int = 0;
    let mut jj2: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut ll: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut j2: ::core::ffi::c_int = 0;
    let mut i1s: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut jk: ::core::ffi::c_int = 0;
    let mut po1: ::core::ffi::c_int = 0;
    let mut nn: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut ks: ::core::ffi::c_int = 0;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    let mut Stime1: ::core::ffi::c_double = 0.;
    let mut Etime1: ::core::ffi::c_double = 0.;
    let mut Stime2: ::core::ffi::c_double = 0.;
    let mut Etime2: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    n2 = n + 5 as ::core::ffi::c_int;
    ad = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11600: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_14590: {
                let fresh1 = &raw mut *ad.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    b1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    u = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    uu = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    p = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    q = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    s = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    c = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    D = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    E = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_11610: {
        i = 1 as ::core::ffi::c_int;
        while i <= n + 2 as ::core::ffi::c_int {
            'port_c_scope_14468: {
                *uu.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        printf(
            b"size n=%3d EVmax=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
            n,
            EVmax,
        );
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime);
    }
    'port_c_scope_11613: {
        i = 1 as ::core::ffi::c_int;
        while i <= n - 2 as ::core::ffi::c_int {
            'port_c_scope_12853: {
                s1 = *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize)
                    * *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize);
                *u.offset((i + 1 as ::core::ffi::c_int) as isize) =
                    *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize);
                s20 = 0.0f64;
                s21 = 0.0f64;
                s22 = 0.0f64;
                s23 = 0.0f64;
                'port_c_scope_12860: {
                    i1 = i + 2 as ::core::ffi::c_int;
                    while i1 <= n - 3 as ::core::ffi::c_int {
                        'port_c_scope_14160: {
                            s20 += *(*ac.offset(i as isize))
                                .offset((i1 + 0 as ::core::ffi::c_int) as isize)
                                * *(*ac.offset(i as isize))
                                    .offset((i1 + 0 as ::core::ffi::c_int) as isize);
                            s21 += *(*ac.offset(i as isize))
                                .offset((i1 + 1 as ::core::ffi::c_int) as isize)
                                * *(*ac.offset(i as isize))
                                    .offset((i1 + 1 as ::core::ffi::c_int) as isize);
                            s22 += *(*ac.offset(i as isize))
                                .offset((i1 + 2 as ::core::ffi::c_int) as isize)
                                * *(*ac.offset(i as isize))
                                    .offset((i1 + 2 as ::core::ffi::c_int) as isize);
                            s23 += *(*ac.offset(i as isize))
                                .offset((i1 + 3 as ::core::ffi::c_int) as isize)
                                * *(*ac.offset(i as isize))
                                    .offset((i1 + 3 as ::core::ffi::c_int) as isize);
                            *u.offset((i1 + 0 as ::core::ffi::c_int) as isize) = *(*ac
                                .offset(i as isize))
                            .offset((i1 + 0 as ::core::ffi::c_int) as isize);
                            *u.offset((i1 + 1 as ::core::ffi::c_int) as isize) = *(*ac
                                .offset(i as isize))
                            .offset((i1 + 1 as ::core::ffi::c_int) as isize);
                            *u.offset((i1 + 2 as ::core::ffi::c_int) as isize) = *(*ac
                                .offset(i as isize))
                            .offset((i1 + 2 as ::core::ffi::c_int) as isize);
                            *u.offset((i1 + 3 as ::core::ffi::c_int) as isize) = *(*ac
                                .offset(i as isize))
                            .offset((i1 + 3 as ::core::ffi::c_int) as isize);
                        }
                        i1 += 4 as ::core::ffi::c_int;
                    }
                }
                i1s = n + 1 as ::core::ffi::c_int
                    - (n + 1 as ::core::ffi::c_int - (i + 2 as ::core::ffi::c_int))
                        % 4 as ::core::ffi::c_int;
                'port_c_scope_12862: {
                    i1 = i1s;
                    while i + 2 as ::core::ffi::c_int <= i1 && i1 <= n {
                        'port_c_scope_14087: {
                            tmp1 = *(*ac.offset(i as isize)).offset(i1 as isize);
                            s20 += tmp1 * tmp1;
                            *u.offset(i1 as isize) = tmp1;
                        }
                        i1 += 1;
                    }
                }
                s2 = s20 + s21 + s22 + s23;
                s3 = fabs(s1 + s2);
                if ABSTOL
                    < fabs(*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize))
                {
                    'port_c_scope_13997: {
                        if *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize)
                            < 0.0f64
                        {
                            s3 = sqrt(s3);
                        } else {
                            s3 = -sqrt(s3);
                        }
                    }
                } else {
                    'port_c_scope_13998: {
                        s3 = sqrt(s3);
                    }
                }
                if ABSTOL < fabs(s2) {
                    'port_c_scope_12868: {
                        ss = *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize);
                        *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize) =
                            s3;
                        *(*ac.offset(i as isize)).offset((i + 1 as ::core::ffi::c_int) as isize) =
                            s3;
                        *u.offset((i + 1 as ::core::ffi::c_int) as isize) =
                            *u.offset((i + 1 as ::core::ffi::c_int) as isize) - s3;
                        u1 = s3 * s3 - ss * s3;
                        u2 = 2.0f64 * u1;
                        *uu.offset(i as isize) = u2;
                        *b1.offset(i as isize) = ss - s3;
                        r0 = 0.0f64;
                        r1 = 0.0f64;
                        r2 = 0.0f64;
                        r3 = 0.0f64;
                        'port_c_scope_12881: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n - 3 as ::core::ffi::c_int {
                                'port_c_scope_13600: {
                                    p10 = 0.0f64;
                                    p11 = 0.0f64;
                                    p12 = 0.0f64;
                                    p13 = 0.0f64;
                                    'port_c_scope_13605: {
                                        j = i + 1 as ::core::ffi::c_int;
                                        while j <= n {
                                            'port_c_scope_13749: {
                                                p10 += *(*ac.offset(
                                                    (i1 + 0 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(j as isize)
                                                    * *u.offset(j as isize);
                                                p11 += *(*ac.offset(
                                                    (i1 + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(j as isize)
                                                    * *u.offset(j as isize);
                                                p12 += *(*ac.offset(
                                                    (i1 + 2 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(j as isize)
                                                    * *u.offset(j as isize);
                                                p13 += *(*ac.offset(
                                                    (i1 + 3 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(j as isize)
                                                    * *u.offset(j as isize);
                                            }
                                            j += 1;
                                        }
                                    }
                                    *p.offset((i1 + 0 as ::core::ffi::c_int) as isize) = p10 / u1;
                                    *p.offset((i1 + 1 as ::core::ffi::c_int) as isize) = p11 / u1;
                                    *p.offset((i1 + 2 as ::core::ffi::c_int) as isize) = p12 / u1;
                                    *p.offset((i1 + 3 as ::core::ffi::c_int) as isize) = p13 / u1;
                                    r0 += *u.offset((i1 + 0 as ::core::ffi::c_int) as isize)
                                        * *p.offset((i1 + 0 as ::core::ffi::c_int) as isize);
                                    r1 += *u.offset((i1 + 1 as ::core::ffi::c_int) as isize)
                                        * *p.offset((i1 + 1 as ::core::ffi::c_int) as isize);
                                    r2 += *u.offset((i1 + 2 as ::core::ffi::c_int) as isize)
                                        * *p.offset((i1 + 2 as ::core::ffi::c_int) as isize);
                                    r3 += *u.offset((i1 + 3 as ::core::ffi::c_int) as isize)
                                        * *p.offset((i1 + 3 as ::core::ffi::c_int) as isize);
                                }
                                i1 += 4 as ::core::ffi::c_int;
                            }
                        }
                        i1s = n + 1 as ::core::ffi::c_int
                            - (n + 1 as ::core::ffi::c_int - (i + 1 as ::core::ffi::c_int))
                                % 4 as ::core::ffi::c_int;
                        'port_c_scope_12883: {
                            i1 = i1s;
                            while i + 1 as ::core::ffi::c_int <= i1 && i1 <= n {
                                'port_c_scope_13487: {
                                    p1 = 0.0f64;
                                    'port_c_scope_13489: {
                                        j = i + 1 as ::core::ffi::c_int;
                                        while j <= n {
                                            'port_c_scope_13523: {
                                                p1 += *(*ac.offset(i1 as isize)).offset(j as isize)
                                                    * *u.offset(j as isize);
                                            }
                                            j += 1;
                                        }
                                    }
                                    *p.offset(i1 as isize) = p1 / u1;
                                    r0 += *u.offset(i1 as isize) * *p.offset(i1 as isize);
                                }
                                i1 += 1;
                            }
                        }
                        r = (r0 + r1 + r2 + r3) / u2;
                        'port_c_scope_12885: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n - 3 as ::core::ffi::c_int {
                                'port_c_scope_13330: {
                                    *q.offset((i1 + 0 as ::core::ffi::c_int) as isize) = *p
                                        .offset((i1 + 0 as ::core::ffi::c_int) as isize)
                                        - r * *u.offset((i1 + 0 as ::core::ffi::c_int) as isize);
                                    *q.offset((i1 + 1 as ::core::ffi::c_int) as isize) = *p
                                        .offset((i1 + 1 as ::core::ffi::c_int) as isize)
                                        - r * *u.offset((i1 + 1 as ::core::ffi::c_int) as isize);
                                    *q.offset((i1 + 2 as ::core::ffi::c_int) as isize) = *p
                                        .offset((i1 + 2 as ::core::ffi::c_int) as isize)
                                        - r * *u.offset((i1 + 2 as ::core::ffi::c_int) as isize);
                                    *q.offset((i1 + 3 as ::core::ffi::c_int) as isize) = *p
                                        .offset((i1 + 3 as ::core::ffi::c_int) as isize)
                                        - r * *u.offset((i1 + 3 as ::core::ffi::c_int) as isize);
                                }
                                i1 += 4 as ::core::ffi::c_int;
                            }
                        }
                        i1s = n + 1 as ::core::ffi::c_int
                            - (n + 1 as ::core::ffi::c_int - (i + 1 as ::core::ffi::c_int))
                                % 4 as ::core::ffi::c_int;
                        'port_c_scope_12887: {
                            i1 = i1s;
                            while i + 1 as ::core::ffi::c_int <= i1 && i1 <= n {
                                'port_c_scope_13263: {
                                    *q.offset(i1 as isize) =
                                        *p.offset(i1 as isize) - r * *u.offset(i1 as isize);
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_12888: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n - 3 as ::core::ffi::c_int {
                                'port_c_scope_13004: {
                                    tmp10 = *u.offset((i1 + 0 as ::core::ffi::c_int) as isize);
                                    tmp11 = *u.offset((i1 + 1 as ::core::ffi::c_int) as isize);
                                    tmp12 = *u.offset((i1 + 2 as ::core::ffi::c_int) as isize);
                                    tmp13 = *u.offset((i1 + 3 as ::core::ffi::c_int) as isize);
                                    tmp20 = *q.offset((i1 + 0 as ::core::ffi::c_int) as isize);
                                    tmp21 = *q.offset((i1 + 1 as ::core::ffi::c_int) as isize);
                                    tmp22 = *q.offset((i1 + 2 as ::core::ffi::c_int) as isize);
                                    tmp23 = *q.offset((i1 + 3 as ::core::ffi::c_int) as isize);
                                    'port_c_scope_13013: {
                                        j1 = i + 1 as ::core::ffi::c_int;
                                        while j1 <= n {
                                            'port_c_scope_13017: {
                                                *(*ac.offset(
                                                    (i1 + 0 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(j1 as isize) -= tmp10
                                                    * *q.offset(j1 as isize)
                                                    + tmp20 * *u.offset(j1 as isize);
                                                *(*ac.offset(
                                                    (i1 + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(j1 as isize) -= tmp11
                                                    * *q.offset(j1 as isize)
                                                    + tmp21 * *u.offset(j1 as isize);
                                                *(*ac.offset(
                                                    (i1 + 2 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(j1 as isize) -= tmp12
                                                    * *q.offset(j1 as isize)
                                                    + tmp22 * *u.offset(j1 as isize);
                                                *(*ac.offset(
                                                    (i1 + 3 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(j1 as isize) -= tmp13
                                                    * *q.offset(j1 as isize)
                                                    + tmp23 * *u.offset(j1 as isize);
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 4 as ::core::ffi::c_int;
                            }
                        }
                        i1s = n + 1 as ::core::ffi::c_int
                            - (n + 1 as ::core::ffi::c_int - (i + 1 as ::core::ffi::c_int))
                                % 4 as ::core::ffi::c_int;
                        'port_c_scope_12890: {
                            i1 = i1s;
                            while i + 1 as ::core::ffi::c_int <= i1 && i1 <= n {
                                'port_c_scope_12894: {
                                    tmp1 = *u.offset(i1 as isize);
                                    tmp2 = *q.offset(i1 as isize);
                                    'port_c_scope_12897: {
                                        j1 = i + 1 as ::core::ffi::c_int;
                                        while j1 <= n {
                                            'port_c_scope_12901: {
                                                *(*ac.offset(i1 as isize)).offset(j1 as isize) -=
                                                    tmp1 * *q.offset(j1 as isize)
                                                        + tmp2 * *u.offset(j1 as isize);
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
            i += 1;
        }
    }
    'port_c_scope_11614: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_12807: {
                'port_c_scope_12808: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_12812: {
                            *(*ad.offset(i as isize)).offset(j as isize) =
                                *(*ac.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_12784: {
            dtime(&raw mut Etime);
            printf(
                b"T1   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                Etime - Stime,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime);
    }
    'port_c_scope_11617: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_12725: {
                *D.offset((i - 1 as ::core::ffi::c_int) as isize) =
                    *(*ad.offset(i as isize)).offset(i as isize);
                *E.offset((i - 1 as ::core::ffi::c_int) as isize) =
                    *(*ad.offset(i as isize)).offset((i + 1 as ::core::ffi::c_int) as isize);
            }
            i += 1;
        }
    }
    if CGlobals::dste_flag == 0 as ::core::ffi::c_int {
        lapack_dstegr1(n as INTEGER, EVmax as INTEGER, D, E, ko, ac);
    } else if CGlobals::dste_flag == 1 as ::core::ffi::c_int {
        lapack_dstedc1(n as INTEGER, D, E, ko, ac);
    } else if CGlobals::dste_flag == 2 as ::core::ffi::c_int {
        lapack_dstevx1(n as INTEGER, EVmax as INTEGER, D, E, ko, ac);
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_12616: {
            dtime(&raw mut Etime);
            printf(
                b"T2   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                Etime - Stime,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime);
    }
    'port_c_scope_11621: {
        i = 2 as ::core::ffi::c_int;
        while i <= n - 1 as ::core::ffi::c_int {
            'port_c_scope_12574: {
                *(*ad.offset((i - 1 as ::core::ffi::c_int) as isize)).offset(i as isize) =
                    *b1.offset((i - 1 as ::core::ffi::c_int) as isize);
            }
            i += 1;
        }
    }
    'port_c_scope_11622: {
        k = 1 as ::core::ffi::c_int;
        while k <= EVmax - 3 as ::core::ffi::c_int {
            'port_c_scope_12165: {
                'port_c_scope_12166: {
                    nn = 2 as ::core::ffi::c_int;
                    while nn <= n - 1 as ::core::ffi::c_int {
                        'port_c_scope_12170: {
                            if 1.0e-3f64 * ABSTOL < fabs(*uu.offset((n - nn) as isize)) {
                                'port_c_scope_12173: {
                                    ss0 = 0.0f64;
                                    ss1 = 0.0f64;
                                    ss2 = 0.0f64;
                                    ss3 = 0.0f64;
                                    'port_c_scope_12178: {
                                        i = n - nn + 1 as ::core::ffi::c_int;
                                        while i <= n {
                                            'port_c_scope_12389: {
                                                ss0 += *(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize)
                                                    * *(*ac.offset(
                                                        (k + 0 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(i as isize);
                                                ss1 += *(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize)
                                                    * *(*ac.offset(
                                                        (k + 1 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(i as isize);
                                                ss2 += *(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize)
                                                    * *(*ac.offset(
                                                        (k + 2 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(i as isize);
                                                ss3 += *(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize)
                                                    * *(*ac.offset(
                                                        (k + 3 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(i as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                    ss0 = 2.0f64 * ss0 / *uu.offset((n - nn) as isize);
                                    ss1 = 2.0f64 * ss1 / *uu.offset((n - nn) as isize);
                                    ss2 = 2.0f64 * ss2 / *uu.offset((n - nn) as isize);
                                    ss3 = 2.0f64 * ss3 / *uu.offset((n - nn) as isize);
                                    'port_c_scope_12183: {
                                        i = n - nn + 1 as ::core::ffi::c_int;
                                        while i <= n {
                                            'port_c_scope_12187: {
                                                *(*ac.offset(
                                                    (k + 0 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(i as isize) -= ss0
                                                    * *(*ad.offset((n - nn) as isize))
                                                        .offset(i as isize);
                                                *(*ac.offset(
                                                    (k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(i as isize) -= ss1
                                                    * *(*ad.offset((n - nn) as isize))
                                                        .offset(i as isize);
                                                *(*ac.offset(
                                                    (k + 2 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(i as isize) -= ss2
                                                    * *(*ad.offset((n - nn) as isize))
                                                        .offset(i as isize);
                                                *(*ac.offset(
                                                    (k + 3 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(i as isize) -= ss3
                                                    * *(*ad.offset((n - nn) as isize))
                                                        .offset(i as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                            }
                        }
                        nn += 1;
                    }
                }
            }
            k += 4 as ::core::ffi::c_int;
        }
    }
    ks = EVmax - EVmax % 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    'port_c_scope_11624: {
        k = ks;
        while k <= EVmax {
            'port_c_scope_11987: {
                'port_c_scope_11988: {
                    nn = 2 as ::core::ffi::c_int;
                    while nn <= n - 1 as ::core::ffi::c_int {
                        'port_c_scope_11992: {
                            if 1.0e-3f64 * ABSTOL < fabs(*uu.offset((n - nn) as isize)) {
                                'port_c_scope_11995: {
                                    ss = 0.0f64;
                                    'port_c_scope_11997: {
                                        i = n - nn + 1 as ::core::ffi::c_int;
                                        while i <= n {
                                            'port_c_scope_12067: {
                                                ss += *(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize)
                                                    * *(*ac.offset(k as isize)).offset(i as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                    ss = 2.0f64 * ss / *uu.offset((n - nn) as isize);
                                    'port_c_scope_11999: {
                                        i = n - nn + 1 as ::core::ffi::c_int;
                                        while i <= n {
                                            'port_c_scope_12003: {
                                                *(*ac.offset(k as isize)).offset(i as isize) -= ss
                                                    * *(*ad.offset((n - nn) as isize))
                                                        .offset(i as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                            }
                        }
                        nn += 1;
                    }
                }
            }
            k += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_11964: {
            dtime(&raw mut Etime);
            printf(
                b"T4   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                Etime - Stime,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime);
    }
    'port_c_scope_11627: {
        j = 1 as ::core::ffi::c_int;
        while j <= EVmax {
            'port_c_scope_11853: {
                sum = 0.0f64;
                'port_c_scope_11855: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_11907: {
                            sum = sum
                                + *(*ac.offset(j as isize)).offset(i as isize)
                                    * *(*ac.offset(j as isize)).offset(i as isize);
                        }
                        i += 1;
                    }
                }
                sum = 1.0f64 / sqrt(sum);
                'port_c_scope_11857: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_11861: {
                            *(*ac.offset(j as isize)).offset(i as isize) =
                                *(*ac.offset(j as isize)).offset(i as isize) * sum;
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_11821: {
            dtime(&raw mut Etime);
            printf(
                b"T5   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                Etime - Stime,
            );
        }
    }
    'port_c_scope_11629: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_11739: {
                'port_c_scope_11740: {
                    j = i + 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_11744: {
                            tmp1 = *(*ac.offset(i as isize)).offset(j as isize);
                            tmp2 = *(*ac.offset(j as isize)).offset(i as isize);
                            *(*ac.offset(i as isize)).offset(j as isize) = tmp2;
                            *(*ac.offset(j as isize)).offset(i as isize) = tmp1;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(E as *mut ::core::ffi::c_void);
    free(D as *mut ::core::ffi::c_void);
    free(c as *mut ::core::ffi::c_void);
    free(s as *mut ::core::ffi::c_void);
    free(q as *mut ::core::ffi::c_void);
    free(p as *mut ::core::ffi::c_void);
    free(uu as *mut ::core::ffi::c_void);
    free(u as *mut ::core::ffi::c_void);
    free(b1 as *mut ::core::ffi::c_void);
    'port_c_scope_11639: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_11651: {
                free(*ad.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ad as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Eigen_HHQR(
    mut ac: *mut *mut ::core::ffi::c_double,
    mut ko: *mut ::core::ffi::c_double,
    mut n: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
) {
    let mut ABSTOL: ::core::ffi::c_double = LAPACK_ABSTOL;
    let mut ad: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut aq: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut b: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut b1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut u: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut uu: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut p: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut q: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut s: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut c: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ko1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut s1: ::core::ffi::c_double = 0.;
    let mut s2: ::core::ffi::c_double = 0.;
    let mut s3: ::core::ffi::c_double = 0.;
    let mut ss: ::core::ffi::c_double = 0.;
    let mut u1: ::core::ffi::c_double = 0.;
    let mut u2: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut p1: ::core::ffi::c_double = 0.;
    let mut xsum: ::core::ffi::c_double = 0.;
    let mut bunbo: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut a1: ::core::ffi::c_double = 0.;
    let mut a2: ::core::ffi::c_double = 0.;
    let mut a3: ::core::ffi::c_double = 0.;
    let mut a4: ::core::ffi::c_double = 0.;
    let mut a5: ::core::ffi::c_double = 0.;
    let mut a6: ::core::ffi::c_double = 0.;
    let mut b7: ::core::ffi::c_double = 0.;
    let mut r1: ::core::ffi::c_double = 0.;
    let mut r2: ::core::ffi::c_double = 0.;
    let mut r3: ::core::ffi::c_double = 0.;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut xap: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut bb: ::core::ffi::c_double = 0.;
    let mut bb1: ::core::ffi::c_double = 0.;
    let mut ui: ::core::ffi::c_double = 0.;
    let mut uj: ::core::ffi::c_double = 0.;
    let mut uij: ::core::ffi::c_double = 0.;
    let mut jj: ::core::ffi::c_int = 0;
    let mut jj1: ::core::ffi::c_int = 0;
    let mut jj2: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut ll: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut j2: ::core::ffi::c_int = 0;
    let mut jun: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut shuku: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut po: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut jk: ::core::ffi::c_int = 0;
    let mut po1: ::core::ffi::c_int = 0;
    let mut nn: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    let mut Stime1: ::core::ffi::c_double = 0.;
    let mut Etime1: ::core::ffi::c_double = 0.;
    let mut Stime2: ::core::ffi::c_double = 0.;
    let mut Etime2: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    n2 = n + 5 as ::core::ffi::c_int;
    jun =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(n2 as size_t))
            as *mut ::core::ffi::c_int;
    shuku =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(n2 as size_t))
            as *mut ::core::ffi::c_int;
    po = malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(n2 as size_t))
        as *mut ::core::ffi::c_int;
    ad = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_17325: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_22214: {
                let fresh2 = &raw mut *ad.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    aq = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_17327: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_22175: {
                let fresh3 = &raw mut *aq.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    b = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_17329: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_22136: {
                let fresh4 = &raw mut *b.offset(i as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    b1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    u = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    uu = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    p = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    q = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    s = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    c = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    ko1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_17338: {
        i = 1 as ::core::ffi::c_int;
        while i <= n + 2 as ::core::ffi::c_int {
            'port_c_scope_22017: {
                *uu.offset(i as isize) = 0.0f64;
                *ko1.offset(i as isize) = 1.0e+10f64;
            }
            i += 1;
        }
    }
    'port_c_scope_17339: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_21959: {
                'port_c_scope_21960: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_21964: {
                            *(*ad.offset(i as isize)).offset(j as isize) = 0.0f64;
                            *(*aq.offset(i as isize)).offset(j as isize) =
                                *(*ac.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    dtime(&raw mut Stime);
    'port_c_scope_17341: {
        i = 1 as ::core::ffi::c_int;
        while i <= n - 2 as ::core::ffi::c_int {
            'port_c_scope_21428: {
                s1 = *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize)
                    * *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize);
                s2 = 0.0f64;
                *u.offset((i + 1 as ::core::ffi::c_int) as isize) =
                    *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize);
                'port_c_scope_21432: {
                    i1 = i + 2 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_21848: {
                            tmp1 = *(*ac.offset(i1 as isize)).offset(i as isize);
                            s2 += tmp1 * tmp1;
                            *u.offset(i1 as isize) = tmp1;
                        }
                        i1 += 1;
                    }
                }
                s3 = fabs(s1 + s2);
                if ABSTOL
                    < fabs(*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize))
                {
                    'port_c_scope_21775: {
                        if *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize)
                            < 0.0f64
                        {
                            s3 = sqrt(s3);
                        } else {
                            s3 = -sqrt(s3);
                        }
                    }
                } else {
                    'port_c_scope_21776: {
                        s3 = sqrt(s3);
                    }
                }
                if ABSTOL < fabs(s2) {
                    'port_c_scope_21437: {
                        ss = *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize);
                        *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize) =
                            s3;
                        *(*ac.offset(i as isize)).offset((i + 1 as ::core::ffi::c_int) as isize) =
                            s3;
                        *u.offset((i + 1 as ::core::ffi::c_int) as isize) =
                            *u.offset((i + 1 as ::core::ffi::c_int) as isize) - s3;
                        u1 = s3 * s3 - ss * s3;
                        u2 = 2.0f64 * u1;
                        *uu.offset(i as isize) = u2;
                        *b1.offset(i as isize) = ss - s3;
                        r = 0.0f64;
                        'port_c_scope_21447: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_21582: {
                                    p1 = 0.0f64;
                                    'port_c_scope_21584: {
                                        j = i + 1 as ::core::ffi::c_int;
                                        while j <= n {
                                            'port_c_scope_21618: {
                                                p1 += *(*ac.offset(i1 as isize)).offset(j as isize)
                                                    * *u.offset(j as isize);
                                            }
                                            j += 1;
                                        }
                                    }
                                    *p.offset(i1 as isize) = p1 / u1;
                                    r += *u.offset(i1 as isize) * *p.offset(i1 as isize);
                                }
                                i1 += 1;
                            }
                        }
                        r = r / u2;
                        'port_c_scope_21449: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_21535: {
                                    *q.offset(i1 as isize) =
                                        *p.offset(i1 as isize) - r * *u.offset(i1 as isize);
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_21450: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_21454: {
                                    tmp1 = *u.offset(i1 as isize);
                                    tmp2 = *q.offset(i1 as isize);
                                    'port_c_scope_21457: {
                                        j1 = i + 1 as ::core::ffi::c_int;
                                        while j1 <= n {
                                            'port_c_scope_21461: {
                                                *(*ac.offset(i1 as isize)).offset(j1 as isize) -=
                                                    tmp1 * *q.offset(j1 as isize)
                                                        + tmp2 * *u.offset(j1 as isize);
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
            i += 1;
        }
    }
    'port_c_scope_17342: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_21370: {
                'port_c_scope_21371: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_21375: {
                            *(*ad.offset(i as isize)).offset(j as isize) =
                                *(*ac.offset(i as isize)).offset(j as isize);
                            *(*ac.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_17343: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_21319: {
                'port_c_scope_21320: {
                    j = i - 1 as ::core::ffi::c_int;
                    while j <= i + 1 as ::core::ffi::c_int {
                        'port_c_scope_21324: {
                            *(*ac.offset(i as isize)).offset(j as isize) =
                                *(*ad.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    dtime(&raw mut Etime);
    printf(
        b"T1 %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Etime - Stime,
    );
    dtime(&raw mut Stime);
    count = 0 as ::core::ffi::c_int;
    xsum = 0.0f64;
    n1 = n;
    loop {
        'port_c_scope_20389: {
            'port_c_scope_20395: {
                i = 1 as ::core::ffi::c_int;
                while i <= n1 - 1 as ::core::ffi::c_int {
                    'port_c_scope_20939: {
                        if ABSTOL
                            <= fabs(
                                *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                                    .offset(i as isize),
                            )
                        {
                            'port_c_scope_20942: {
                                bunbo = sqrt(
                                    *(*ac.offset(i as isize)).offset(i as isize)
                                        * *(*ac.offset(i as isize)).offset(i as isize)
                                        + *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                                            .offset(i as isize)
                                            * *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                                                .offset(i as isize),
                                );
                                si = *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                                    .offset(i as isize)
                                    / bunbo;
                                co = *(*ac.offset(i as isize)).offset(i as isize) / bunbo;
                                *s.offset(i as isize) = si;
                                *c.offset(i as isize) = co;
                                *(*ac.offset(i as isize)).offset(i as isize) = bunbo;
                                *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                                    .offset(i as isize) = 0.0f64;
                                a1 = *(*ac.offset(i as isize))
                                    .offset((i + 1 as ::core::ffi::c_int) as isize);
                                a2 = *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                                    .offset((i + 1 as ::core::ffi::c_int) as isize);
                                *(*ac.offset(i as isize))
                                    .offset((i + 1 as ::core::ffi::c_int) as isize) =
                                    a1 * co + a2 * si;
                                *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                                    .offset((i + 1 as ::core::ffi::c_int) as isize) =
                                    -a1 * si + a2 * co;
                                a3 = *(*ac.offset(i as isize))
                                    .offset((i + 2 as ::core::ffi::c_int) as isize);
                                a4 = *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                                    .offset((i + 2 as ::core::ffi::c_int) as isize);
                                *(*ac.offset(i as isize))
                                    .offset((i + 2 as ::core::ffi::c_int) as isize) =
                                    a3 * co + a4 * si;
                                *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                                    .offset((i + 2 as ::core::ffi::c_int) as isize) =
                                    -a3 * si + a4 * co;
                                *po.offset(i as isize) = 1 as ::core::ffi::c_int;
                            }
                        } else {
                            *po.offset(i as isize) = 0 as ::core::ffi::c_int;
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_20396: {
                j = 1 as ::core::ffi::c_int;
                while j <= n1 - 1 as ::core::ffi::c_int {
                    'port_c_scope_20660: {
                        if *po.offset(j as isize) == 1 as ::core::ffi::c_int {
                            'port_c_scope_20663: {
                                si = *s.offset(j as isize);
                                co = *c.offset(j as isize);
                                a1 = *(*ac.offset((j - 1 as ::core::ffi::c_int) as isize))
                                    .offset(j as isize);
                                a2 = *(*ac.offset((j - 1 as ::core::ffi::c_int) as isize))
                                    .offset((j + 1 as ::core::ffi::c_int) as isize);
                                *(*ac.offset((j - 1 as ::core::ffi::c_int) as isize))
                                    .offset(j as isize) = a1 * co + a2 * si;
                                *(*ac.offset((j - 1 as ::core::ffi::c_int) as isize))
                                    .offset((j + 1 as ::core::ffi::c_int) as isize) = 0.0f64;
                                a3 = *(*ac.offset(j as isize)).offset(j as isize);
                                a4 = *(*ac.offset(j as isize))
                                    .offset((j + 1 as ::core::ffi::c_int) as isize);
                                *(*ac.offset(j as isize)).offset(j as isize) = a3 * co + a4 * si;
                                *(*ac.offset(j as isize))
                                    .offset((j + 1 as ::core::ffi::c_int) as isize) =
                                    -a3 * si + a4 * co;
                                a5 = *(*ac.offset((j + 1 as ::core::ffi::c_int) as isize))
                                    .offset(j as isize);
                                a6 = *(*ac.offset((j + 1 as ::core::ffi::c_int) as isize))
                                    .offset((j + 1 as ::core::ffi::c_int) as isize);
                                *(*ac.offset((j + 1 as ::core::ffi::c_int) as isize))
                                    .offset(j as isize) = a5 * co + a6 * si;
                                *(*ac.offset((j + 1 as ::core::ffi::c_int) as isize))
                                    .offset((j + 1 as ::core::ffi::c_int) as isize) =
                                    -a5 * si + a6 * co;
                            }
                        }
                    }
                    j += 1;
                }
            }
            r1 = *(*ac.offset((n1 - 1 as ::core::ffi::c_int) as isize))
                .offset((n1 - 1 as ::core::ffi::c_int) as isize)
                + *(*ac.offset(n1 as isize)).offset(n1 as isize);
            r2 = *(*ac.offset((n1 - 1 as ::core::ffi::c_int) as isize))
                .offset((n1 - 1 as ::core::ffi::c_int) as isize)
                - *(*ac.offset(n1 as isize)).offset(n1 as isize);
            r3 = r2 * r2
                + 4.0f64
                    * *(*ac.offset((n1 - 1 as ::core::ffi::c_int) as isize)).offset(n1 as isize)
                    * *(*ac.offset(n1 as isize)).offset((n1 - 1 as ::core::ffi::c_int) as isize);
            if 0.0f64 <= r3 {
                r3 = sqrt(r3);
            } else {
                r3 = 0.0f64;
            }
            x1 = (r1 + r3) * 0.5000f64;
            x2 = (r1 - r3) * 0.5000f64;
            if fabs(x1) > fabs(x2) {
                xap = x1;
            } else {
                xap = x2;
            }
            'port_c_scope_20404: {
                i1 = 1 as ::core::ffi::c_int;
                while i1 <= n1 {
                    'port_c_scope_20473: {
                        *(*ac.offset(i1 as isize)).offset(i1 as isize) =
                            *(*ac.offset(i1 as isize)).offset(i1 as isize) - xap;
                    }
                    i1 += 1;
                }
            }
            xsum = xsum + xap;
            if fabs(*(*ac.offset(n1 as isize)).offset((n1 - 1 as ::core::ffi::c_int) as isize))
                < 1.0e-4f64
                || (30 as ::core::ffi::c_int) < count
            {
                'port_c_scope_20408: {
                    *ko.offset(n1 as isize) = *(*ac.offset(n1 as isize)).offset(n1 as isize) + xsum;
                    n1 -= 1;
                    count = 0 as ::core::ffi::c_int;
                }
            } else {
                'port_c_scope_20409: {
                    count += 1;
                }
            }
        }
        if !(n1 >= 1 as ::core::ffi::c_int) {
            break;
        }
    }
    dtime(&raw mut Etime);
    printf(
        b"T2 %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Etime - Stime,
    );
    *ko.offset(1 as ::core::ffi::c_int as isize) = *(*ac.offset(1 as ::core::ffi::c_int as isize))
        .offset(1 as ::core::ffi::c_int as isize)
        + xsum;
    'port_c_scope_17354: {
        ik = 1 as ::core::ffi::c_int;
        while ik <= n {
            'port_c_scope_20259: {
                po1 = 0 as ::core::ffi::c_int;
                jj = 1 as ::core::ffi::c_int;
                loop {
                    'port_c_scope_20263: {
                        if *ko.offset(ik as isize) < *ko1.offset(jj as isize) {
                            'port_c_scope_20280: {
                                'port_c_scope_20281: {
                                    jk = n;
                                    while jk >= jj + 1 as ::core::ffi::c_int {
                                        'port_c_scope_20303: {
                                            *ko1.offset(jk as isize) = *ko1
                                                .offset((jk - 1 as ::core::ffi::c_int) as isize);
                                        }
                                        jk -= 1;
                                    }
                                }
                                *ko1.offset(jj as isize) = *ko.offset(ik as isize);
                                po1 = 1 as ::core::ffi::c_int;
                            }
                        }
                        jj += 1;
                    }
                    if !(po1 == 0 as ::core::ffi::c_int && jj <= n) {
                        break;
                    }
                }
            }
            ik += 1;
        }
    }
    'port_c_scope_17355: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_20239: {
                *shuku.offset(i as isize) = 0 as ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_17356: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_20214: {
                *ko.offset(i as isize) = *ko1.offset(i as isize);
            }
            i += 1;
        }
    }
    'port_c_scope_17357: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_20116: {
                j = i;
                po1 = 0 as ::core::ffi::c_int;
                loop {
                    'port_c_scope_20158: {
                        if fabs(
                            *ko.offset(j as isize)
                                - *ko.offset((j + 1 as ::core::ffi::c_int) as isize),
                        ) < 0.000001f64
                        {
                            j = j + 1 as ::core::ffi::c_int;
                        } else {
                            po1 = 1 as ::core::ffi::c_int;
                        }
                    }
                    if !(po1 == 0 as ::core::ffi::c_int) {
                        break;
                    }
                }
                if j != i {
                    'port_c_scope_20122: {
                        'port_c_scope_20123: {
                            k = i;
                            while k <= j {
                                'port_c_scope_20132: {
                                    *shuku.offset(k as isize) = j - i;
                                }
                                k += 1;
                            }
                        }
                        i = j;
                    }
                }
            }
            i += 1;
        }
    }
    dtime(&raw mut Stime);
    time1 = 0.0f64;
    time2 = 0.0f64;
    k = 1 as ::core::ffi::c_int;
    loop {
        'port_c_scope_18495: {
            if *shuku.offset(k as isize) == 0 as ::core::ffi::c_int {
                'port_c_scope_18503: {
                    dtime(&raw mut Stime1);
                    'port_c_scope_19460: {
                        ii = 1 as ::core::ffi::c_int;
                        while ii <= n {
                            'port_c_scope_20065: {
                                *(*b.offset(k as isize)).offset(ii as isize) = 0.50f64;
                            }
                            ii += 1;
                        }
                    }
                    dtime(&raw mut Etime1);
                    time1 += Etime1 - Stime1;
                    dtime(&raw mut Stime2);
                    'port_c_scope_19464: {
                        ll = 1 as ::core::ffi::c_int;
                        while ll <= 2 as ::core::ffi::c_int {
                            'port_c_scope_19491: {
                                'port_c_scope_19492: {
                                    i = 1 as ::core::ffi::c_int;
                                    while i <= n {
                                        'port_c_scope_19973: {
                                            'port_c_scope_19974: {
                                                j = i - 1 as ::core::ffi::c_int;
                                                while j <= i + 1 as ::core::ffi::c_int {
                                                    'port_c_scope_19978: {
                                                        if j > 0 as ::core::ffi::c_int
                                                            && j < n + 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_19981: {
                                                                *(*ac.offset(i as isize))
                                                                    .offset(j as isize) = *(*ad
                                                                    .offset(i as isize))
                                                                .offset(j as isize);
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
                                'port_c_scope_19493: {
                                    i = 1 as ::core::ffi::c_int;
                                    while i <= n {
                                        'port_c_scope_19931: {
                                            *(*ac.offset(i as isize)).offset(i as isize) =
                                                *(*ac.offset(i as isize)).offset(i as isize)
                                                    - *ko.offset(k as isize)
                                                    + 0.00000001f64;
                                        }
                                        i += 1;
                                    }
                                }
                                'port_c_scope_19494: {
                                    i = 1 as ::core::ffi::c_int;
                                    while i <= n - 1 as ::core::ffi::c_int {
                                        'port_c_scope_19609: {
                                            if fabs(*(*ac.offset(i as isize)).offset(i as isize))
                                                < 1.0e-50f64
                                            {
                                                'port_c_scope_19743: {
                                                    printf(
                                                        b"division by Zero! \n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                    'port_c_scope_19745: {
                                                        i1 = i + 1 as ::core::ffi::c_int;
                                                        while i1 <= i + 1 as ::core::ffi::c_int {
                                                            'port_c_scope_19749: {
                                                                if ABSTOL
                                                                    < fabs(
                                                                        *(*ac.offset(i1 as isize))
                                                                            .offset(i as isize),
                                                                    )
                                                                {
                                                                    'port_c_scope_19752: {
                                                                        a1 = *(*b
                                                                            .offset(k as isize))
                                                                        .offset(i as isize);
                                                                        a2 = *(*b
                                                                            .offset(k as isize))
                                                                        .offset(i1 as isize);
                                                                        *(*b.offset(k as isize))
                                                                            .offset(i as isize) =
                                                                            a2;
                                                                        *(*b.offset(k as isize))
                                                                            .offset(i1 as isize) =
                                                                            a1;
                                                                        'port_c_scope_19757: {
                                                                            j1 = 1 as ::core::ffi::c_int;
                                                                            while j1 <= n {
                                                                                'port_c_scope_19761: {
                                                                                    a1 = *(*ac
                                                                                        .offset(
                                                                                        i as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        j1 as isize,
                                                                                    );
                                                                                    a2 = *(*ac
                                                                                        .offset(
                                                                                        i1 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        j1 as isize,
                                                                                    );
                                                                                    *(*ac
                                                                                        .offset(
                                                                                        i as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        j1 as isize,
                                                                                    ) = a2;
                                                                                    *(*ac
                                                                                        .offset(
                                                                                        i1 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        j1 as isize,
                                                                                    ) = a1;
                                                                                }
                                                                                j1 += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            i1 += 1;
                                                        }
                                                    }
                                                }
                                            }
                                            if ABSTOL
                                                < fabs(
                                                    *(*ac.offset(
                                                        (i + 1 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(i as isize),
                                                )
                                            {
                                                'port_c_scope_19613: {
                                                    bb = *(*ac.offset(
                                                        (i + 1 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(i as isize)
                                                        / *(*ac.offset(i as isize))
                                                            .offset(i as isize);
                                                    *(*ac.offset(
                                                        (i + 1 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(i as isize) = 0.0f64;
                                                    *(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                                                        .offset((i + 1 as ::core::ffi::c_int) as isize) = *(*ac
                                                        .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                        .offset((i + 1 as ::core::ffi::c_int) as isize)
                                                        - bb
                                                            * *(*ac.offset(i as isize))
                                                                .offset((i + 1 as ::core::ffi::c_int) as isize);
                                                    *(*b.offset(k as isize)).offset(
                                                        (i + 1 as ::core::ffi::c_int) as isize,
                                                    ) -= bb
                                                        * *(*b.offset(k as isize))
                                                            .offset(i as isize);
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                *(*b.offset(k as isize)).offset(n as isize) =
                                    *(*b.offset(k as isize)).offset(n as isize)
                                        / *(*ac.offset(n as isize)).offset(n as isize);
                                'port_c_scope_19496: {
                                    i = n - 1 as ::core::ffi::c_int;
                                    while i >= 1 as ::core::ffi::c_int {
                                        'port_c_scope_19500: {
                                            sum = *(*b.offset(k as isize))
                                                .offset((i + 1 as ::core::ffi::c_int) as isize)
                                                * *(*ac.offset(i as isize))
                                                    .offset((i + 1 as ::core::ffi::c_int) as isize);
                                            *(*b.offset(k as isize)).offset(i as isize) =
                                                (*(*b.offset(k as isize)).offset(i as isize) - sum)
                                                    / *(*ac.offset(i as isize)).offset(i as isize);
                                        }
                                        i -= 1;
                                    }
                                }
                            }
                            ll += 1;
                        }
                    }
                    dtime(&raw mut Etime2);
                    time2 += Etime2 - Stime2;
                    k = k + 1 as ::core::ffi::c_int;
                }
            } else {
                'port_c_scope_18504: {
                    printf(b"k=%2d\n\0" as *const u8 as *const ::core::ffi::c_char, k);
                    'port_c_scope_18506: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= n {
                            'port_c_scope_19433: {
                                *jun.offset(i as isize) = i;
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_18507: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= n {
                            'port_c_scope_19353: {
                                'port_c_scope_19354: {
                                    j = 1 as ::core::ffi::c_int;
                                    while j <= n {
                                        'port_c_scope_19358: {
                                            *(*ac.offset(i as isize)).offset(j as isize) =
                                                *(*aq.offset(i as isize)).offset(j as isize);
                                            if i == j {
                                                *(*ac.offset(i as isize)).offset(j as isize) =
                                                    *(*ac.offset(i as isize)).offset(j as isize)
                                                        - *ko.offset(k as isize);
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_18508: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= n - (*shuku.offset(k as isize) + 1 as ::core::ffi::c_int) {
                            'port_c_scope_18726: {
                                s3 = fabs(*(*ac.offset(i as isize)).offset(i as isize));
                                i3 = i;
                                'port_c_scope_18729: {
                                    i1 = i + 1 as ::core::ffi::c_int;
                                    while i1 <= n {
                                        'port_c_scope_19261: {
                                            if fabs(*(*ac.offset(i1 as isize)).offset(i as isize))
                                                > s3
                                            {
                                                'port_c_scope_19264: {
                                                    s3 = fabs(
                                                        *(*ac.offset(i1 as isize))
                                                            .offset(i as isize),
                                                    );
                                                    i3 = i1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                                if i3 != i {
                                    'port_c_scope_19186: {
                                        'port_c_scope_19187: {
                                            j1 = i;
                                            while j1 <= n {
                                                'port_c_scope_19191: {
                                                    a1 = *(*ac.offset(i as isize))
                                                        .offset(j1 as isize);
                                                    a2 = *(*ac.offset(i3 as isize))
                                                        .offset(j1 as isize);
                                                    *(*ac.offset(i as isize)).offset(j1 as isize) =
                                                        a2;
                                                    *(*ac.offset(i3 as isize))
                                                        .offset(j1 as isize) = a1;
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                }
                                if fabs(*(*ac.offset(i as isize)).offset(i as isize)) < 0.00001f64 {
                                    'port_c_scope_18883: {
                                        s3 = fabs(*(*ac.offset(i as isize)).offset(i as isize));
                                        i2 = i;
                                        j2 = i;
                                        'port_c_scope_18887: {
                                            i1 = i;
                                            while i1 <= n {
                                                'port_c_scope_19077: {
                                                    'port_c_scope_19078: {
                                                        j1 = i + 1 as ::core::ffi::c_int;
                                                        while j1 <= n {
                                                            'port_c_scope_19082: {
                                                                if fabs(
                                                                    *(*ac.offset(i1 as isize))
                                                                        .offset(j1 as isize),
                                                                ) > s3
                                                                {
                                                                    'port_c_scope_19085: {
                                                                        s3 = fabs(
                                                                            *(*ac.offset(
                                                                                i1 as isize,
                                                                            ))
                                                                            .offset(j1 as isize),
                                                                        );
                                                                        i2 = i1;
                                                                        j2 = j1;
                                                                    }
                                                                }
                                                            }
                                                            j1 += 1;
                                                        }
                                                    }
                                                }
                                                i1 += 1;
                                            }
                                        }
                                        if i2 != i {
                                            'port_c_scope_19002: {
                                                'port_c_scope_19003: {
                                                    j1 = i;
                                                    while j1 <= n {
                                                        'port_c_scope_19007: {
                                                            a1 = *(*ac.offset(i as isize))
                                                                .offset(j1 as isize);
                                                            a2 = *(*ac.offset(i2 as isize))
                                                                .offset(j1 as isize);
                                                            *(*ac.offset(i as isize))
                                                                .offset(j1 as isize) = a2;
                                                            *(*ac.offset(i2 as isize))
                                                                .offset(j1 as isize) = a1;
                                                        }
                                                        j1 += 1;
                                                    }
                                                }
                                            }
                                        }
                                        if j2 != i {
                                            'port_c_scope_18891: {
                                                'port_c_scope_18892: {
                                                    i1 = 1 as ::core::ffi::c_int;
                                                    while i1 <= n {
                                                        'port_c_scope_18934: {
                                                            a1 = *(*ac.offset(i1 as isize))
                                                                .offset(i as isize);
                                                            a2 = *(*ac.offset(i1 as isize))
                                                                .offset(j2 as isize);
                                                            *(*ac.offset(i1 as isize))
                                                                .offset(i as isize) = a2;
                                                            *(*ac.offset(i1 as isize))
                                                                .offset(j2 as isize) = a1;
                                                        }
                                                        i1 += 1;
                                                    }
                                                }
                                                jj1 = *jun.offset(j2 as isize);
                                                jj2 = *jun.offset(i as isize);
                                                *jun.offset(i as isize) = jj1;
                                                *jun.offset(j2 as isize) = jj2;
                                            }
                                        }
                                    }
                                }
                                bb = *(*ac.offset(i as isize)).offset(i as isize);
                                'port_c_scope_18733: {
                                    j1 = 1 as ::core::ffi::c_int;
                                    while j1 <= n {
                                        'port_c_scope_18837: {
                                            *(*ac.offset(i as isize)).offset(j1 as isize) =
                                                *(*ac.offset(i as isize)).offset(j1 as isize) / bb;
                                        }
                                        j1 += 1;
                                    }
                                }
                                'port_c_scope_18734: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= n {
                                        'port_c_scope_18738: {
                                            if i1 != i {
                                                'port_c_scope_18741: {
                                                    if 0.000000000001f64
                                                        < fabs(
                                                            *(*ac.offset(i1 as isize))
                                                                .offset(i as isize),
                                                        )
                                                    {
                                                        'port_c_scope_18744: {
                                                            bb = *(*ac.offset(i1 as isize))
                                                                .offset(i as isize);
                                                            'port_c_scope_18746: {
                                                                j = i;
                                                                while j <= n {
                                                                    'port_c_scope_18750: {
                                                                        *(*ac
                                                                            .offset(i1 as isize))
                                                                        .offset(j as isize) = *(*ac
                                                                            .offset(i1 as isize))
                                                                        .offset(j as isize)
                                                                            - bb * *(*ac.offset(
                                                                                i as isize,
                                                                            ))
                                                                            .offset(j as isize);
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_18509: {
                        j1 = 1 as ::core::ffi::c_int;
                        while j1 <= *shuku.offset(k as isize) + 1 as ::core::ffi::c_int {
                            'port_c_scope_18613: {
                                'port_c_scope_18614: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1
                                        <= n - (*shuku.offset(k as isize) + 1 as ::core::ffi::c_int)
                                    {
                                        'port_c_scope_18618: {
                                            *(*b.offset(
                                                (k + j1 - 1 as ::core::ffi::c_int) as isize,
                                            ))
                                            .offset(*jun.offset(i1 as isize) as isize) = 0.0f64;
                                            'port_c_scope_18620: {
                                                j2 = 1 as ::core::ffi::c_int;
                                                while j2 <= j1 {
                                                    'port_c_scope_18624: {
                                                        *(*b.offset((k + j1 - 1 as ::core::ffi::c_int) as isize))
                                                            .offset(*jun.offset(i1 as isize) as isize)
                                                            += *(*ac.offset(i1 as isize))
                                                                .offset((n - j2 + 1 as ::core::ffi::c_int) as isize);
                                                    }
                                                    j2 += 1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                            }
                            j1 += 1;
                        }
                    }
                    'port_c_scope_18510: {
                        i1 = 0 as ::core::ffi::c_int;
                        while i1 <= *shuku.offset(k as isize) {
                            'port_c_scope_18528: {
                                'port_c_scope_18529: {
                                    j1 = 0 as ::core::ffi::c_int;
                                    while j1 <= *shuku.offset(k as isize) {
                                        'port_c_scope_18533: {
                                            if j1 <= i1 {
                                                *(*b.offset((k + i1) as isize)).offset(
                                                    *jun.offset((n - j1) as isize) as isize,
                                                ) = -1.0f64;
                                            } else {
                                                *(*b.offset((k + i1) as isize)).offset(
                                                    *jun.offset((n - j1) as isize) as isize,
                                                ) = 0.0f64;
                                            }
                                        }
                                        j1 += 1;
                                    }
                                }
                            }
                            i1 += 1;
                        }
                    }
                    k = k + *shuku.offset(k as isize) + 1 as ::core::ffi::c_int;
                }
            }
        }
        if !(k <= n) {
            break;
        }
    }
    dtime(&raw mut Etime);
    printf(
        b"T3 %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Etime - Stime,
    );
    printf(
        b"time1 %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
        time1,
    );
    printf(
        b"time2 %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
        time2,
    );
    'port_c_scope_17367: {
        j = 1 as ::core::ffi::c_int;
        while j <= n {
            'port_c_scope_18364: {
                sum = 0.0f64;
                'port_c_scope_18366: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_18417: {
                            sum = sum
                                + *(*b.offset(j as isize)).offset(i as isize)
                                    * *(*b.offset(j as isize)).offset(i as isize);
                        }
                        i += 1;
                    }
                }
                sum = 1.0f64 / sqrt(sum);
                'port_c_scope_18368: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_18372: {
                            *(*b.offset(j as isize)).offset(i as isize) =
                                *(*b.offset(j as isize)).offset(i as isize) * sum;
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    printf(b"\n\n b\n\0" as *const u8 as *const ::core::ffi::c_char);
    'port_c_scope_17369: {
        j = 1 as ::core::ffi::c_int;
        while j <= n {
            'port_c_scope_18310: {
                'port_c_scope_18311: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_18321: {
                            printf(
                                b"%10.7f \0" as *const u8 as *const ::core::ffi::c_char,
                                *(*b.offset(i as isize)).offset(j as isize),
                            );
                        }
                        i += 1;
                    }
                }
                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            j += 1;
        }
    }
    dtime(&raw mut Stime);
    'port_c_scope_17371: {
        i = 2 as ::core::ffi::c_int;
        while i <= n - 1 as ::core::ffi::c_int {
            'port_c_scope_18270: {
                *(*ad.offset((i - 1 as ::core::ffi::c_int) as isize)).offset(i as isize) =
                    *b1.offset((i - 1 as ::core::ffi::c_int) as isize);
            }
            i += 1;
        }
    }
    'port_c_scope_17372: {
        k = 1 as ::core::ffi::c_int;
        while k <= n {
            'port_c_scope_18095: {
                if *shuku.offset(k as isize) == 0 as ::core::ffi::c_int {
                    'port_c_scope_18098: {
                        'port_c_scope_18099: {
                            nn = 2 as ::core::ffi::c_int;
                            while nn <= n - 1 as ::core::ffi::c_int {
                                'port_c_scope_18103: {
                                    if 1.0e-3f64 * ABSTOL < fabs(*uu.offset((n - nn) as isize)) {
                                        'port_c_scope_18106: {
                                            ss = 0.0f64;
                                            'port_c_scope_18108: {
                                                i = n - nn + 1 as ::core::ffi::c_int;
                                                while i <= n {
                                                    'port_c_scope_18178: {
                                                        ss += *(*ad.offset((n - nn) as isize))
                                                            .offset(i as isize)
                                                            * *(*b.offset(k as isize))
                                                                .offset(i as isize);
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            ss = 2.0f64 * ss / *uu.offset((n - nn) as isize);
                                            'port_c_scope_18110: {
                                                i = n - nn + 1 as ::core::ffi::c_int;
                                                while i <= n {
                                                    'port_c_scope_18114: {
                                                        *(*b.offset(k as isize))
                                                            .offset(i as isize) -= ss
                                                            * *(*ad.offset((n - nn) as isize))
                                                                .offset(i as isize);
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                nn += 1;
                            }
                        }
                    }
                }
            }
            k += 1;
        }
    }
    dtime(&raw mut Etime);
    printf(
        b"T4 %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Etime - Stime,
    );
    dtime(&raw mut Stime);
    'port_c_scope_17376: {
        j = 1 as ::core::ffi::c_int;
        while j <= n {
            'port_c_scope_17962: {
                if *shuku.offset(j as isize) == 0 as ::core::ffi::c_int {
                    'port_c_scope_17965: {
                        sum = 0.0f64;
                        'port_c_scope_17967: {
                            i = 1 as ::core::ffi::c_int;
                            while i <= n {
                                'port_c_scope_18018: {
                                    sum = sum
                                        + *(*b.offset(j as isize)).offset(i as isize)
                                            * *(*b.offset(j as isize)).offset(i as isize);
                                }
                                i += 1;
                            }
                        }
                        sum = 1.0f64 / sqrt(sum);
                        'port_c_scope_17969: {
                            i = 1 as ::core::ffi::c_int;
                            while i <= n {
                                'port_c_scope_17973: {
                                    *(*b.offset(j as isize)).offset(i as isize) =
                                        *(*b.offset(j as isize)).offset(i as isize) * sum;
                                }
                                i += 1;
                            }
                        }
                    }
                }
            }
            j += 1;
        }
    }
    'port_c_scope_17377: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_17925: {
                'port_c_scope_17926: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_17930: {
                            *(*ac.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_17378: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_17636: {
                if *shuku.offset(i as isize) != 0 as ::core::ffi::c_int {
                    'port_c_scope_17639: {
                        'port_c_scope_17640: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_17790: {
                                    if j != i
                                        && *shuku.offset(j as isize) == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_17793: {
                                            sum = 0.0f64;
                                            'port_c_scope_17795: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= n {
                                                    'port_c_scope_17847: {
                                                        sum = sum
                                                            + *(*b.offset(i as isize))
                                                                .offset(i1 as isize)
                                                                * *(*b.offset(j as isize))
                                                                    .offset(i1 as isize);
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                            'port_c_scope_17796: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= n {
                                                    'port_c_scope_17800: {
                                                        *(*ac.offset(i1 as isize))
                                                            .offset(i as isize) = *(*ac
                                                            .offset(i1 as isize))
                                                        .offset(i as isize)
                                                            + sum
                                                                * *(*b.offset(j as isize))
                                                                    .offset(i1 as isize);
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                        'port_c_scope_17641: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_17746: {
                                    *(*b.offset(i as isize)).offset(i1 as isize) =
                                        *(*b.offset(i as isize)).offset(i1 as isize)
                                            - *(*ac.offset(i1 as isize)).offset(i as isize);
                                }
                                i1 += 1;
                            }
                        }
                        sum = 0.0f64;
                        'port_c_scope_17643: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_17704: {
                                    sum = sum
                                        + *(*b.offset(i as isize)).offset(i1 as isize)
                                            * *(*b.offset(i as isize)).offset(i1 as isize);
                                }
                                i1 += 1;
                            }
                        }
                        sum = 1.0f64 / sqrt(sum);
                        'port_c_scope_17645: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_17657: {
                                    *(*b.offset(i as isize)).offset(i1 as isize) =
                                        *(*b.offset(i as isize)).offset(i1 as isize) * sum;
                                }
                                i1 += 1;
                            }
                        }
                        *shuku.offset(i as isize) = 0 as ::core::ffi::c_int;
                    }
                }
            }
            i += 1;
        }
    }
    dtime(&raw mut Etime);
    printf(
        b"T5 %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Etime - Stime,
    );
    'port_c_scope_17381: {
        j = 1 as ::core::ffi::c_int;
        while j <= n {
            'port_c_scope_17571: {
                'port_c_scope_17572: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_17576: {
                            *(*ac.offset(i as isize)).offset(j as isize) =
                                *(*b.offset(j as isize)).offset(i as isize);
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    free(jun as *mut ::core::ffi::c_void);
    free(shuku as *mut ::core::ffi::c_void);
    free(po as *mut ::core::ffi::c_void);
    'port_c_scope_17385: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_17527: {
                free(*ad.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ad as *mut ::core::ffi::c_void);
    'port_c_scope_17387: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_17497: {
                free(*aq.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(aq as *mut ::core::ffi::c_void);
    'port_c_scope_17389: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_17465: {
                free(*b.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(b as *mut ::core::ffi::c_void);
    free(b1 as *mut ::core::ffi::c_void);
    free(u as *mut ::core::ffi::c_void);
    free(uu as *mut ::core::ffi::c_void);
    free(p as *mut ::core::ffi::c_void);
    free(q as *mut ::core::ffi::c_void);
    free(s as *mut ::core::ffi::c_void);
    free(c as *mut ::core::ffi::c_void);
    free(ko1 as *mut ::core::ffi::c_void);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, EXX_t, MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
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
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dis: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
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
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GL_Abscissae: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut GL_Weight: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Abscissae: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Weight: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Abscissae: [::core::ffi::c_double; 152];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Weight: [::core::ffi::c_double; 152];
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
        pub(super) static mut Right_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Left_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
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
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele: ::core::ffi::c_double;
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
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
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
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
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
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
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
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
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
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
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
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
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
        pub(super) static mut RandomF: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FricFac: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GB_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q3_GB: ::core::ffi::c_double;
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
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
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
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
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
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut XC_switch: ::core::ffi::c_int;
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
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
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
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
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
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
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
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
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
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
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
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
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
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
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
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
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
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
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
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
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
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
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
        pub(super) static mut ON2_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Npoles: ::core::ffi::c_int;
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
        pub(super) static mut EGAC_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method_f: *mut ::core::ffi::c_int;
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
        pub(super) static mut EGAC_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Top: *mut ::core::ffi::c_int;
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
        pub(super) static mut Rcv_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_OLP_EGAC_Size: *mut ::core::ffi::c_int;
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
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid2: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Pos: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Guide: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Ng1_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nrank_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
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
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut slater_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut J: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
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
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut F_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF_NAO: ::core::ffi::c_int;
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
        pub(super) static mut Species_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Species_Top: *mut ::core::ffi::c_int;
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
        pub(super) static mut DFTD_IntDir3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir1: ::core::ffi::c_int;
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
        pub(super) static mut unfold_ubound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_lbound: ::core::ffi::c_double;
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
        pub(super) static mut descC: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descS: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_cols2: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk2: ::core::ffi::c_int;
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
        pub(super) static mut ictxt2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut ictxt1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF4: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF5: ::core::ffi::c_int;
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
