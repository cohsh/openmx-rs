// Original source: source/rot.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
}
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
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
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    static mut ct_AN: ::core::ffi::c_int = 0;
    static mut Gxyz2: [[::core::ffi::c_double; 10]; 10] = [[0.; 10]; 10];
    static mut xyz2: [[::core::ffi::c_double; 10]; 10] = [[0.; 10]; 10];
    static mut Q1: ::core::ffi::c_double = 0.;
    static mut Q2: ::core::ffi::c_double = 0.;
    static mut Q3: ::core::ffi::c_double = 0.;
    static mut Sx: ::core::ffi::c_double = 0.;
    static mut Sy: ::core::ffi::c_double = 0.;
    static mut Sz: ::core::ffi::c_double = 0.;
    static mut Cx: ::core::ffi::c_double = 0.;
    static mut Cy: ::core::ffi::c_double = 0.;
    static mut Cz: ::core::ffi::c_double = 0.;
    static mut Rot: [[::core::ffi::c_double; 5]; 5] = [[0.; 5]; 5];
    static mut r: ::core::ffi::c_double = 0.;
    Gxyz2[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] = 0.0f64;
    Gxyz2[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] = 0.0f64;
    Gxyz2[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] = 0.0f64;
    Gxyz2[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] = 0.76f64;
    Gxyz2[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] = 0.59f64;
    Gxyz2[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] = 0.00f64;
    Gxyz2[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] = -0.76f64;
    Gxyz2[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] = 0.59f64;
    Gxyz2[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] = 0.00f64;
    Q1 = 30.0f64 / 180.0f64 * PI;
    Q2 = 40.0f64 / 180.0f64 * PI;
    Q3 = 50.0f64 / 180.0f64 * PI;
    Sx = sin(Q1);
    Cx = cos(Q1);
    Sy = sin(Q2);
    Cy = cos(Q2);
    Sz = sin(Q3);
    Cz = cos(Q3);
    Rot[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] = Cy * Cz;
    Rot[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        Sx * Sy * Cz - Cx * Sz;
    Rot[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        Cx * Sy * Cz + Sx * Sz;
    Rot[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] = Cy * Sz;
    Rot[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        Sx * Sy * Sz + Cx * Cz;
    Rot[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        Cx * Sy * Sz - Sx * Cz;
    Rot[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] = -Sy;
    Rot[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] = Sx * Cy;
    Rot[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] = Cx * Cy;
    'port_c_scope_3377: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= 3 as ::core::ffi::c_int {
            'port_c_scope_3381: {
                xyz2[ct_AN as usize][1 as ::core::ffi::c_int as usize] = Rot
                    [1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                    * Gxyz2[ct_AN as usize][1 as ::core::ffi::c_int as usize]
                    + Rot[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                        * Gxyz2[ct_AN as usize][2 as ::core::ffi::c_int as usize]
                    + Rot[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                        * Gxyz2[ct_AN as usize][3 as ::core::ffi::c_int as usize];
                xyz2[ct_AN as usize][2 as ::core::ffi::c_int as usize] = Rot
                    [2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                    * Gxyz2[ct_AN as usize][1 as ::core::ffi::c_int as usize]
                    + Rot[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                        * Gxyz2[ct_AN as usize][2 as ::core::ffi::c_int as usize]
                    + Rot[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                        * Gxyz2[ct_AN as usize][3 as ::core::ffi::c_int as usize];
                xyz2[ct_AN as usize][3 as ::core::ffi::c_int as usize] = Rot
                    [3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                    * Gxyz2[ct_AN as usize][1 as ::core::ffi::c_int as usize]
                    + Rot[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                        * Gxyz2[ct_AN as usize][2 as ::core::ffi::c_int as usize]
                    + Rot[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                        * Gxyz2[ct_AN as usize][3 as ::core::ffi::c_int as usize];
                r = sqrt(
                    xyz2[ct_AN as usize][1 as ::core::ffi::c_int as usize]
                        * xyz2[ct_AN as usize][1 as ::core::ffi::c_int as usize]
                        + xyz2[ct_AN as usize][2 as ::core::ffi::c_int as usize]
                            * xyz2[ct_AN as usize][2 as ::core::ffi::c_int as usize]
                        + xyz2[ct_AN as usize][3 as ::core::ffi::c_int as usize]
                            * xyz2[ct_AN as usize][3 as ::core::ffi::c_int as usize],
                );
                printf(
                    b" %15.12f %15.12f %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    xyz2[ct_AN as usize][1 as ::core::ffi::c_int as usize],
                    xyz2[ct_AN as usize][2 as ::core::ffi::c_int as usize],
                    xyz2[ct_AN as usize][3 as ::core::ffi::c_int as usize],
                );
            }
            ct_AN += 1;
        }
    }
    return 0;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
