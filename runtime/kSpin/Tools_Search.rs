// Original source: source/Tools_Search.c, compiled without -DSIGMAEK.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn EigenValue_Problem(
        k1: ::core::ffi::c_double,
        k2: ::core::ffi::c_double,
        k3: ::core::ffi::c_double,
        calc_switch: ::core::ffi::c_int,
    );
}
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type kSpin = Option<unsafe extern "C" fn() -> ::core::ffi::c_int>;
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
pub unsafe extern "C" fn func_Newton(
    mut k1: *mut ::core::ffi::c_double,
    mut E1: ::core::ffi::c_double,
    mut k2: *mut ::core::ffi::c_double,
    mut E2: ::core::ffi::c_double,
    mut k3: *mut ::core::ffi::c_double,
    mut E3: *mut ::core::ffi::c_double,
    mut EF: ::core::ffi::c_double,
    mut l: ::core::ffi::c_int,
    mut loopMAX: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut d0: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    if loopMAX < 1 as ::core::ffi::c_int {
        loopMAX = 1 as ::core::ffi::c_int;
    }
    'port_c_scope_8613: {
        i = 0 as ::core::ffi::c_int;
        while i < loopMAX {
            d0 = (E2 * *k1.offset(0 as ::core::ffi::c_int as isize)
                - E1 * *k2.offset(0 as ::core::ffi::c_int as isize))
                / (E2 - E1);
            if d0 < *k1.offset(0 as ::core::ffi::c_int as isize)
                && d0 < *k2.offset(0 as ::core::ffi::c_int as isize)
                || d0 > *k1.offset(0 as ::core::ffi::c_int as isize)
                    && d0 > *k2.offset(0 as ::core::ffi::c_int as isize)
            {
                d0 = (*k1.offset(0 as ::core::ffi::c_int as isize)
                    + *k2.offset(0 as ::core::ffi::c_int as isize))
                    * 0.5f64;
            }
            d1 = (E2 * *k1.offset(1 as ::core::ffi::c_int as isize)
                - E1 * *k2.offset(1 as ::core::ffi::c_int as isize))
                / (E2 - E1);
            if d1 < *k1.offset(1 as ::core::ffi::c_int as isize)
                && d1 < *k2.offset(1 as ::core::ffi::c_int as isize)
                || d1 > *k1.offset(1 as ::core::ffi::c_int as isize)
                    && d1 > *k2.offset(1 as ::core::ffi::c_int as isize)
            {
                d1 = (*k1.offset(1 as ::core::ffi::c_int as isize)
                    + *k2.offset(1 as ::core::ffi::c_int as isize))
                    * 0.5f64;
            }
            d2 = (E2 * *k1.offset(2 as ::core::ffi::c_int as isize)
                - E1 * *k2.offset(2 as ::core::ffi::c_int as isize))
                / (E2 - E1);
            if d2 < *k1.offset(2 as ::core::ffi::c_int as isize)
                && d2 < *k2.offset(2 as ::core::ffi::c_int as isize)
                || d2 > *k1.offset(2 as ::core::ffi::c_int as isize)
                    && d2 > *k2.offset(2 as ::core::ffi::c_int as isize)
            {
                d2 = (*k1.offset(2 as ::core::ffi::c_int as isize)
                    + *k2.offset(2 as ::core::ffi::c_int as isize))
                    * 0.5f64;
            }
            if CGlobals::switch_Eigen_Newton == 1 as ::core::ffi::c_int {
                'port_c_scope_8770: {
                    d3 = E1 + E2;
                    if d3 < E1 && d3 < E2 || d3 > E1 && d3 > E2 {
                        d3 = (E1 + E2) * 0.5f64;
                    }
                }
            } else if CGlobals::switch_Eigen_Newton == 0 as ::core::ffi::c_int {
                'port_c_scope_8773: {
                    EigenValue_Problem(d0, d1, d2, 0 as ::core::ffi::c_int);
                    d3 = *CGlobals::EIGEN.offset(l as isize);
                }
            }
            if (d3 - EF) * (E1 - EF) < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                'port_c_scope_8677: {
                    *k2.offset(0 as ::core::ffi::c_int as isize) = d0;
                    *k2.offset(1 as ::core::ffi::c_int as isize) = d1;
                    *k2.offset(2 as ::core::ffi::c_int as isize) = d2;
                    E2 = d3;
                }
            } else if (d3 - EF) * (E2 - EF) < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                'port_c_scope_8680: {
                    *k1.offset(0 as ::core::ffi::c_int as isize) = d0;
                    *k1.offset(1 as ::core::ffi::c_int as isize) = d1;
                    *k1.offset(2 as ::core::ffi::c_int as isize) = d2;
                    E1 = d3;
                }
            }
            if fabs(d3 - EF) <= 1.0e-5f64 {
                break;
            }
            i += 1;
        }
    }
    *k3.offset(0 as ::core::ffi::c_int as isize) = d0;
    *k3.offset(1 as ::core::ffi::c_int as isize) = d1;
    *k3.offset(2 as ::core::ffi::c_int as isize) = d2;
    *E3.offset(0 as ::core::ffi::c_int as isize) = d3;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::kSpin;
    unsafe extern "C" {
        pub(super) static mut fname: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname_wf: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname_out: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut mode: kSpin;
    }
    unsafe extern "C" {
        pub(super) static mut TNO_MAX: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ClaOrb_MAX: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ClaOrb: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut An2Spe: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut OrbName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut OrbSym: [[::core::ffi::c_char; 2]; 5];
    }
    unsafe extern "C" {
        pub(super) static mut k_CNT: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut k_CNT1: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut E_Range: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut EIGEN: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_VecScale: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut MulP_up: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_dw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Data_MulP: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Nband: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Spin_Dege: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut switch_Eigen_Newton: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut plane_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k2_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_domain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k2_domain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut kRange_3mesh: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut kRange_domain: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut l_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_min: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_cal: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_Nkpath: ::core::ffi::c_int;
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
}
