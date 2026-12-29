// Original source: source/test_openmp2.c.
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn gettimeofday(__tv: *mut timeval, __tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn omp_get_num_threads() -> ::core::ffi::c_int;
    fn omp_get_thread_num() -> ::core::ffi::c_int;
    fn omp_get_num_procs() -> ::core::ffi::c_int;
    fn sin(_: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn cos(_: ::core::ffi::c_double) -> ::core::ffi::c_double;
}
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut id: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut kp: ::core::ffi::c_int = 0;
    let mut sum: [::core::ffi::c_double; 100] = [0.; 100];
    let mut tsum: ::core::ffi::c_double = 0.;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    dtime(&raw mut stime);
    N = 30000000 as ::core::ffi::c_int;
    k = 0 as ::core::ffi::c_int;
    {
        let k = &raw mut k;
        let sum = &raw mut sum;
        let Nthrds = &raw mut Nthrds;
        let Nprocs = &raw mut Nprocs;
        crate::port_openmp::parallel(&|| {
            let mut i: ::core::ffi::c_int = 0;
            let mut id: ::core::ffi::c_int = 0;
            let mut kp: ::core::ffi::c_int = 0;
            let mut tsum: ::core::ffi::c_double = 0.;
            'port_c_scope_2730: {
                id = omp_get_thread_num();
                *Nthrds = omp_get_num_threads();
                *Nprocs = omp_get_num_procs();
                printf(
                    b"Nprocs=%2d Nthrds=%2d id=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    *Nprocs,
                    *Nthrds,
                    id,
                );
                kp = id;
                *k = *Nthrds - 1 as ::core::ffi::c_int;
                loop {
                    'port_c_scope_2801: {
                        (*sum)[kp as usize] = 0.0f64;
                        'port_c_scope_2808: {
                            i = 0 as ::core::ffi::c_int;
                            while i < N {
                                'port_c_scope_2836: {
                                    (*sum)[kp as usize] += sin((i + kp) as ::core::ffi::c_double)
                                        + cos((i + 2 as ::core::ffi::c_int * kp)
                                            as ::core::ffi::c_double);
                                }
                                i += 1;
                            }
                        }
                        printf(
                            b"id=%2d kp=%2d sum=%15.12f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            id,
                            kp,
                            (*sum)[kp as usize],
                        );
                        crate::port_openmp::port_critical(|| {
                            *k += 1;
                            kp = *k;
                        });
                    }
                    if !(*k < 20 as ::core::ffi::c_int) {
                        break;
                    }
                }
                crate::port_openmp::port_barrier();
                'port_c_scope_2762: {
                    tsum = 0.0f64;
                    'port_c_scope_2774: {
                        i = 0 as ::core::ffi::c_int;
                        while i < 20 as ::core::ffi::c_int {
                            'port_c_scope_2778: {
                                tsum += (*sum)[i as usize];
                            }
                            i += 1;
                        }
                    }
                }
                printf(
                    b"tsum=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    tsum,
                );
            }
        });
    }
    dtime(&raw mut etime);
    printf(
        b"Elapsed time (s)=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
        etime - stime,
    );
    return 0 as ::core::ffi::c_int;
}
pub unsafe extern "C" fn dtime(mut t: *mut ::core::ffi::c_double) {
    let mut timev: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    gettimeofday(&raw mut timev, NULL);
    *t = timev.tv_sec as ::core::ffi::c_double + timev.tv_usec as ::core::ffi::c_double * 1e-6f64;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval2 {
    pub tv_sec: ::core::ffi::c_long,
    pub tv_usec: ::core::ffi::c_long,
}
