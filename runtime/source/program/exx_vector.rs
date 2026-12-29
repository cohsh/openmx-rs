// Original source: source/exx_vector.c.
// /*----------------------------------------------------------------------
//   exx_vector.c
//
//   Some simple geometrical calculations.
//
//   Coded by M. Toyoda, 07/JAN/2010
// ----------------------------------------------------------------------*/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn abort() -> !;
    fn atan2(__y: ::core::ffi::c_double, __x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
pub unsafe extern "C" fn EXX_Vector_Distance(
    mut v: *const ::core::ffi::c_double,
    mut w: *const ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut dx: ::core::ffi::c_double = 0.;
    let mut dy: ::core::ffi::c_double = 0.;
    let mut dz: ::core::ffi::c_double = 0.;
    dx = *v.offset(0 as ::core::ffi::c_int as isize) - *w.offset(0 as ::core::ffi::c_int as isize);
    dy = *v.offset(1 as ::core::ffi::c_int as isize) - *w.offset(1 as ::core::ffi::c_int as isize);
    dz = *v.offset(2 as ::core::ffi::c_int as isize) - *w.offset(2 as ::core::ffi::c_int as isize);
    return sqrt(dx * dx + dy * dy + dz * dz);
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Vector_F2C(
    mut v_c: *mut ::core::ffi::c_double,
    mut v: *const ::core::ffi::c_double,
    mut pvec: *const ::core::ffi::c_double,
) {
    *v_c.offset(0 as ::core::ffi::c_int as isize) = *pvec.offset(0 as ::core::ffi::c_int as isize)
        * *v.offset(0 as ::core::ffi::c_int as isize)
        + *pvec.offset(3 as ::core::ffi::c_int as isize)
            * *v.offset(1 as ::core::ffi::c_int as isize)
        + *pvec.offset(6 as ::core::ffi::c_int as isize)
            * *v.offset(2 as ::core::ffi::c_int as isize);
    *v_c.offset(1 as ::core::ffi::c_int as isize) = *pvec.offset(1 as ::core::ffi::c_int as isize)
        * *v.offset(0 as ::core::ffi::c_int as isize)
        + *pvec.offset(4 as ::core::ffi::c_int as isize)
            * *v.offset(1 as ::core::ffi::c_int as isize)
        + *pvec.offset(7 as ::core::ffi::c_int as isize)
            * *v.offset(2 as ::core::ffi::c_int as isize);
    *v_c.offset(2 as ::core::ffi::c_int as isize) = *pvec.offset(2 as ::core::ffi::c_int as isize)
        * *v.offset(0 as ::core::ffi::c_int as isize)
        + *pvec.offset(5 as ::core::ffi::c_int as isize)
            * *v.offset(1 as ::core::ffi::c_int as isize)
        + *pvec.offset(8 as ::core::ffi::c_int as isize)
            * *v.offset(2 as ::core::ffi::c_int as isize);
}
unsafe extern "C" fn mat_inverse(
    mut a: *const ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_double,
) {
    let mut det: ::core::ffi::c_double = 0.;
    let mut ood: ::core::ffi::c_double = 0.;
    det = *a.offset(0 as ::core::ffi::c_int as isize)
        * *a.offset(4 as ::core::ffi::c_int as isize)
        * *a.offset(8 as ::core::ffi::c_int as isize)
        + *a.offset(1 as ::core::ffi::c_int as isize)
            * *a.offset(5 as ::core::ffi::c_int as isize)
            * *a.offset(6 as ::core::ffi::c_int as isize)
        + *a.offset(2 as ::core::ffi::c_int as isize)
            * *a.offset(3 as ::core::ffi::c_int as isize)
            * *a.offset(7 as ::core::ffi::c_int as isize)
        - *a.offset(0 as ::core::ffi::c_int as isize)
            * *a.offset(5 as ::core::ffi::c_int as isize)
            * *a.offset(7 as ::core::ffi::c_int as isize)
        - *a.offset(1 as ::core::ffi::c_int as isize)
            * *a.offset(3 as ::core::ffi::c_int as isize)
            * *a.offset(8 as ::core::ffi::c_int as isize)
        - *a.offset(2 as ::core::ffi::c_int as isize)
            * *a.offset(4 as ::core::ffi::c_int as isize)
            * *a.offset(6 as ::core::ffi::c_int as isize);
    if fabs(det) < 1e-10f64 {
        'port_c_scope_8949: {
            fprintf(
                CGlobals::stderr,
                b"***ERROR: %s (%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
                b"exx_vector.c\0" as *const u8 as *const ::core::ffi::c_char,
                55 as ::core::ffi::c_int,
            );
            abort();
        }
    }
    ood = 1.0f64 / det;
    *b.offset(0 as ::core::ffi::c_int as isize) = (*a.offset(4 as ::core::ffi::c_int as isize)
        * *a.offset(8 as ::core::ffi::c_int as isize)
        - *a.offset(5 as ::core::ffi::c_int as isize)
            * *a.offset(7 as ::core::ffi::c_int as isize))
        * ood;
    *b.offset(1 as ::core::ffi::c_int as isize) = (*a.offset(2 as ::core::ffi::c_int as isize)
        * *a.offset(7 as ::core::ffi::c_int as isize)
        - *a.offset(1 as ::core::ffi::c_int as isize)
            * *a.offset(8 as ::core::ffi::c_int as isize))
        * ood;
    *b.offset(2 as ::core::ffi::c_int as isize) = (*a.offset(1 as ::core::ffi::c_int as isize)
        * *a.offset(5 as ::core::ffi::c_int as isize)
        - *a.offset(2 as ::core::ffi::c_int as isize)
            * *a.offset(4 as ::core::ffi::c_int as isize))
        * ood;
    *b.offset(3 as ::core::ffi::c_int as isize) = (*a.offset(5 as ::core::ffi::c_int as isize)
        * *a.offset(6 as ::core::ffi::c_int as isize)
        - *a.offset(3 as ::core::ffi::c_int as isize)
            * *a.offset(8 as ::core::ffi::c_int as isize))
        * ood;
    *b.offset(4 as ::core::ffi::c_int as isize) = (*a.offset(0 as ::core::ffi::c_int as isize)
        * *a.offset(8 as ::core::ffi::c_int as isize)
        - *a.offset(2 as ::core::ffi::c_int as isize)
            * *a.offset(6 as ::core::ffi::c_int as isize))
        * ood;
    *b.offset(5 as ::core::ffi::c_int as isize) = (*a.offset(2 as ::core::ffi::c_int as isize)
        * *a.offset(3 as ::core::ffi::c_int as isize)
        - *a.offset(0 as ::core::ffi::c_int as isize)
            * *a.offset(5 as ::core::ffi::c_int as isize))
        * ood;
    *b.offset(6 as ::core::ffi::c_int as isize) = (*a.offset(3 as ::core::ffi::c_int as isize)
        * *a.offset(7 as ::core::ffi::c_int as isize)
        - *a.offset(4 as ::core::ffi::c_int as isize)
            * *a.offset(6 as ::core::ffi::c_int as isize))
        * ood;
    *b.offset(7 as ::core::ffi::c_int as isize) = (*a.offset(1 as ::core::ffi::c_int as isize)
        * *a.offset(6 as ::core::ffi::c_int as isize)
        - *a.offset(0 as ::core::ffi::c_int as isize)
            * *a.offset(7 as ::core::ffi::c_int as isize))
        * ood;
    *b.offset(8 as ::core::ffi::c_int as isize) = (*a.offset(0 as ::core::ffi::c_int as isize)
        * *a.offset(4 as ::core::ffi::c_int as isize)
        - *a.offset(1 as ::core::ffi::c_int as isize)
            * *a.offset(3 as ::core::ffi::c_int as isize))
        * ood;
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Vector_C2F(
    mut v_f: *mut ::core::ffi::c_double,
    mut v: *const ::core::ffi::c_double,
    mut pvec: *const ::core::ffi::c_double,
) {
    let mut pvec_i: [::core::ffi::c_double; 9] = [0.; 9];
    mat_inverse(pvec, &raw mut pvec_i as *mut ::core::ffi::c_double);
    *v_f.offset(0 as ::core::ffi::c_int as isize) = pvec_i[0 as ::core::ffi::c_int as usize]
        * *v.offset(0 as ::core::ffi::c_int as isize)
        + pvec_i[3 as ::core::ffi::c_int as usize] * *v.offset(1 as ::core::ffi::c_int as isize)
        + pvec_i[6 as ::core::ffi::c_int as usize] * *v.offset(2 as ::core::ffi::c_int as isize);
    *v_f.offset(1 as ::core::ffi::c_int as isize) = pvec_i[1 as ::core::ffi::c_int as usize]
        * *v.offset(0 as ::core::ffi::c_int as isize)
        + pvec_i[4 as ::core::ffi::c_int as usize] * *v.offset(1 as ::core::ffi::c_int as isize)
        + pvec_i[7 as ::core::ffi::c_int as usize] * *v.offset(2 as ::core::ffi::c_int as isize);
    *v_f.offset(2 as ::core::ffi::c_int as isize) = pvec_i[2 as ::core::ffi::c_int as usize]
        * *v.offset(0 as ::core::ffi::c_int as isize)
        + pvec_i[5 as ::core::ffi::c_int as usize] * *v.offset(1 as ::core::ffi::c_int as isize)
        + pvec_i[8 as ::core::ffi::c_int as usize] * *v.offset(2 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Vector_F2C_Offsite(
    mut v_c: *mut ::core::ffi::c_double,
    mut v: *const ::core::ffi::c_double,
    mut pvec: *const ::core::ffi::c_double,
    mut icell: ::core::ffi::c_int,
    mut nshell: ::core::ffi::c_int,
) {
    let mut ncd: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    ncd = 2 as ::core::ffi::c_int * nshell + 1 as ::core::ffi::c_int;
    x = *v.offset(0 as ::core::ffi::c_int as isize)
        + (icell % ncd - nshell) as ::core::ffi::c_double;
    y = *v.offset(1 as ::core::ffi::c_int as isize)
        + (icell / ncd % ncd - nshell) as ::core::ffi::c_double;
    z = *v.offset(2 as ::core::ffi::c_int as isize)
        + (icell / ncd / ncd % ncd - nshell) as ::core::ffi::c_double;
    *v_c.offset(0 as ::core::ffi::c_int as isize) = *pvec.offset(0 as ::core::ffi::c_int as isize)
        * x
        + *pvec.offset(3 as ::core::ffi::c_int as isize) * y
        + *pvec.offset(6 as ::core::ffi::c_int as isize) * z;
    *v_c.offset(1 as ::core::ffi::c_int as isize) = *pvec.offset(1 as ::core::ffi::c_int as isize)
        * x
        + *pvec.offset(4 as ::core::ffi::c_int as isize) * y
        + *pvec.offset(7 as ::core::ffi::c_int as isize) * z;
    *v_c.offset(2 as ::core::ffi::c_int as isize) = *pvec.offset(2 as ::core::ffi::c_int as isize)
        * x
        + *pvec.offset(5 as ::core::ffi::c_int as isize) * y
        + *pvec.offset(8 as ::core::ffi::c_int as isize) * z;
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Vector_C2S(
    mut v: *const ::core::ffi::c_double,
    mut r: *mut ::core::ffi::c_double,
    mut theta: *mut ::core::ffi::c_double,
    mut phi: *mut ::core::ffi::c_double,
) {
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    x = *v.offset(0 as ::core::ffi::c_int as isize);
    y = *v.offset(1 as ::core::ffi::c_int as isize);
    z = *v.offset(2 as ::core::ffi::c_int as isize);
    *r = sqrt(x * x + y * y + z * z);
    *theta = atan2(sqrt(x * x + y * y), z);
    *phi = atan2(y, x);
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Vector_PAO_Overlap(
    mut rc1: ::core::ffi::c_double,
    mut rc2: ::core::ffi::c_double,
    mut d: ::core::ffi::c_double,
    mut pair_rc: *mut ::core::ffi::c_double,
    mut pair_cx: *mut ::core::ffi::c_double,
) {
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    x = rc1 * rc1 / d / d;
    y = rc2 * rc2 / d / d;
    if fabs(d) < 1e-10f64 {
        'port_c_scope_9438: {
            *pair_cx = 0.5f64;
            *pair_rc = if rc1 < rc2 { rc1 } else { rc2 };
            return;
        }
    }
    *pair_cx = 0.5f64 * (1.0f64 - x + y);
    *pair_rc = 0.5f64 * d * sqrt(2.0f64 * (x + y) - 1.0f64 - (x - y) * (x - y));
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::FILE;
    unsafe extern "C" {
        pub(super) static mut stderr: *mut FILE;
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
