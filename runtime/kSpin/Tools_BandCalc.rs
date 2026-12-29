// Original source: source/Tools_BandCalc.c, compiled without -DSIGMAEK.
// /**********************************************************************
//
//  **********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn acos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn asin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn log10(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn gettimeofday(__tv: *mut timeval, __tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
}
pub type size_t = usize;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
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

pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;

#[no_mangle]
pub unsafe extern "C" fn kgrid_dist(
    mut x1: ::core::ffi::c_double,
    mut x2: ::core::ffi::c_double,
    mut y1: ::core::ffi::c_double,
    mut y2: ::core::ffi::c_double,
    mut z1: ::core::ffi::c_double,
    mut z2: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    k1 = CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        * (x2 - x1)
        + CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * (y2 - y1)
        + CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * (z2 - z1);
    k2 = CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        * (x2 - x1)
        + CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * (y2 - y1)
        + CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * (z2 - z1);
    k3 = CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        * (x2 - x1)
        + CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            * (y2 - y1)
        + CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            * (z2 - z1);
    return sqrt(k1 * k1 + k2 * k2 + k3 * k3);
}
#[no_mangle]
pub unsafe extern "C" fn Print_kxyzEig(
    mut Pdata_s: *mut ::core::ffi::c_char,
    mut kx: ::core::ffi::c_double,
    mut ky: ::core::ffi::c_double,
    mut kz: ::core::ffi::c_double,
    mut l: ::core::ffi::c_int,
    mut EIG: ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    sprintf(
        Pdata_s,
        b"%10.6lf  %10.6lf  %10.6lf     %6d  %10.6lf \0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] * kx
            + CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                * ky
            + CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                * kz,
        CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] * kx
            + CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                * ky
            + CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                * kz,
        CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] * kx
            + CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                * ky
            + CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                * kz,
        l,
        EIG,
    );
}
#[no_mangle]
pub unsafe extern "C" fn dtime(mut t: *mut ::core::ffi::c_double) {
    let mut timev: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    gettimeofday(&raw mut timev, NULL);
    *t = timev.tv_sec as ::core::ffi::c_double + timev.tv_usec as ::core::ffi::c_double * 1e-6f64;
}
#[no_mangle]
pub unsafe extern "C" fn name_Nband(
    mut fname1: *mut ::core::ffi::c_char,
    mut fname2: *mut ::core::ffi::c_char,
    mut l: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut num: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut a: ::core::ffi::c_double = 0.;
    a = log10(l as ::core::ffi::c_double);
    i = a as ::core::ffi::c_int;
    num = malloc(
        (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
            .wrapping_mul(i as size_t)
            .wrapping_add(2 as size_t),
    ) as *mut ::core::ffi::c_char;
    'port_c_scope_10267: {
        j = i;
        while j >= 0 as ::core::ffi::c_int {
            'port_c_scope_10311: {
                k = l % 10 as ::core::ffi::c_int;
                *num.offset(j as isize) = (k + 48 as ::core::ffi::c_int) as ::core::ffi::c_char;
                l /= 10 as ::core::ffi::c_int;
            }
            j -= 1;
        }
    }
    *num.offset((i + 1 as ::core::ffi::c_int) as isize) = '\0' as i32 as ::core::ffi::c_char;
    strcat(fname1, fname2);
    strcat(fname1, num);
    free(num as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn k_inversion(
    mut i: ::core::ffi::c_int,
    mut j: ::core::ffi::c_int,
    mut k: ::core::ffi::c_int,
    mut mi: ::core::ffi::c_int,
    mut mj: ::core::ffi::c_int,
    mut mk: ::core::ffi::c_int,
    mut ii: *mut ::core::ffi::c_int,
    mut ij: *mut ::core::ffi::c_int,
    mut ik: *mut ::core::ffi::c_int,
) {
    *ii = mi - i - 1 as ::core::ffi::c_int;
    *ij = mj - j - 1 as ::core::ffi::c_int;
    *ik = mk - k - 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn sgn(mut nu: ::core::ffi::c_double) -> ::core::ffi::c_double {
    let mut result: ::core::ffi::c_double = 0.;
    if nu < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        result = -(1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    } else {
        result = 1 as ::core::ffi::c_int as ::core::ffi::c_double;
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn xyz2spherical(
    mut x: ::core::ffi::c_double,
    mut y: ::core::ffi::c_double,
    mut z: ::core::ffi::c_double,
    mut xo: ::core::ffi::c_double,
    mut yo: ::core::ffi::c_double,
    mut zo: ::core::ffi::c_double,
    mut S_coordinate: *mut ::core::ffi::c_double,
) {
    let mut dx: ::core::ffi::c_double = 0.;
    let mut dy: ::core::ffi::c_double = 0.;
    let mut dz: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut r1: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut dum1: ::core::ffi::c_double = 0.;
    let mut Min_r: ::core::ffi::c_double = 0.;
    Min_r = 10e-15f64;
    dx = x - xo;
    dy = y - yo;
    dz = z - zo;
    dum = dx * dx + dy * dy;
    r = sqrt(dum + dz * dz);
    r1 = sqrt(dum);
    if Min_r <= r {
        'port_c_scope_10498: {
            if r < fabs(dz) {
                dum1 = sgn(dz) * 1.0f64;
            } else {
                dum1 = dz / r;
            }
            theta = acos(dum1);
            if Min_r <= r1 {
                'port_c_scope_10515: {
                    if 0.0f64 <= dx {
                        'port_c_scope_10523: {
                            if r1 < fabs(dy) {
                                dum1 = sgn(dy) * 1.0f64;
                            } else {
                                dum1 = dy / r1;
                            }
                            phi = asin(dum1);
                        }
                    } else {
                        'port_c_scope_10524: {
                            if r1 < fabs(dy) {
                                dum1 = sgn(dy) * 1.0f64;
                            } else {
                                dum1 = dy / r1;
                            }
                            phi = PI - asin(dum1);
                        }
                    }
                }
            } else {
                'port_c_scope_10516: {
                    phi = 0.0f64;
                }
            }
        }
    } else {
        'port_c_scope_10499: {
            theta = 0.5f64 * PI;
            phi = 0.0f64;
        }
    }
    *S_coordinate.offset(0 as ::core::ffi::c_int as isize) = r;
    *S_coordinate.offset(1 as ::core::ffi::c_int as isize) = theta;
    *S_coordinate.offset(2 as ::core::ffi::c_int as isize) = phi;
}
#[no_mangle]
pub unsafe extern "C" fn EulerAngle_Spin(
    mut quickcalc_flag: ::core::ffi::c_int,
    mut Re11: ::core::ffi::c_double,
    mut Re22: ::core::ffi::c_double,
    mut Re12: ::core::ffi::c_double,
    mut Im12: ::core::ffi::c_double,
    mut Re21: ::core::ffi::c_double,
    mut Im21: ::core::ffi::c_double,
    mut Nup: *mut ::core::ffi::c_double,
    mut Ndown: *mut ::core::ffi::c_double,
    mut t: *mut ::core::ffi::c_double,
    mut p: *mut ::core::ffi::c_double,
) {
    let mut phi: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    let mut d4: ::core::ffi::c_double = 0.;
    let mut cop: ::core::ffi::c_double = 0.;
    let mut sip: ::core::ffi::c_double = 0.;
    let mut sit: ::core::ffi::c_double = 0.;
    let mut cot: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut prod: ::core::ffi::c_double = 0.;
    let mut mx: ::core::ffi::c_double = 0.;
    let mut my: ::core::ffi::c_double = 0.;
    let mut mz: ::core::ffi::c_double = 0.;
    let mut tn: ::core::ffi::c_double = 0.;
    let mut absm: ::core::ffi::c_double = 0.;
    let mut S_coordinate: [::core::ffi::c_double; 3] = [0.; 3];
    let mut bunbo: dcomplex = dcomplex { r: 0., i: 0. };
    let mut bunsi: dcomplex = dcomplex { r: 0., i: 0. };
    let mut cd1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut cd2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut cd3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut cd4: dcomplex = dcomplex { r: 0., i: 0. };
    let mut cNup: dcomplex = dcomplex { r: 0., i: 0. };
    let mut cNdown: dcomplex = dcomplex { r: 0., i: 0. };
    mx = 2.0f64 * Re12;
    my = -2.0f64 * Im12;
    mz = Re11 - Re22;
    xyz2spherical(
        mx,
        my,
        mz,
        0.0f64,
        0.0f64,
        0.0f64,
        &raw mut S_coordinate as *mut ::core::ffi::c_double,
    );
    absm = S_coordinate[0 as ::core::ffi::c_int as usize];
    theta = S_coordinate[1 as ::core::ffi::c_int as usize];
    phi = S_coordinate[2 as ::core::ffi::c_int as usize];
    tn = Re11 + Re22;
    *Nup.offset(0 as ::core::ffi::c_int as isize) = 0.5f64 * (tn + absm);
    *Nup.offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
    *Ndown.offset(0 as ::core::ffi::c_int as isize) = 0.5f64 * (tn - absm);
    *Ndown.offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
    *t.offset(0 as ::core::ffi::c_int as isize) = theta;
    *t.offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
    *p.offset(0 as ::core::ffi::c_int as isize) = phi;
    *p.offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::kSpin;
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
    #[no_mangle]
    pub static mut fname: [::core::ffi::c_char; 256] = [0; 256];
    #[no_mangle]
    pub static mut fname_wf: [::core::ffi::c_char; 256] = [0; 256];
    #[no_mangle]
    pub static mut fname_out: [::core::ffi::c_char; 256] = [0; 256];
    #[no_mangle]
    pub static mut Calc_Type: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut mode: kSpin = None;
    #[no_mangle]
    pub static mut TNO_MAX: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut ClaOrb_MAX: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut ClaOrb: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut OrbSym: [[::core::ffi::c_char; 2]; 5] = [[0; 2]; 5];
    #[no_mangle]
    pub static mut An2Spe: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    #[no_mangle]
    pub static mut OrbName: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    #[no_mangle]
    pub static mut k_CNT: [::core::ffi::c_double; 3] = [0.; 3];
    #[no_mangle]
    pub static mut k_CNT1: [::core::ffi::c_double; 3] = [0.; 3];
    #[no_mangle]
    pub static mut E_Range: [::core::ffi::c_double; 2] = [0.; 2];
    #[no_mangle]
    pub static mut EIGEN: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut MulP_VecScale: [::core::ffi::c_double; 3] = [0.; 3];
    #[no_mangle]
    pub static mut MulP_up: ::core::ffi::c_double = 0.;
    #[no_mangle]
    pub static mut MulP_theta: ::core::ffi::c_double = 0.;
    #[no_mangle]
    pub static mut MulP_dw: ::core::ffi::c_double = 0.;
    #[no_mangle]
    pub static mut MulP_phi: ::core::ffi::c_double = 0.;
    #[no_mangle]
    pub static mut Data_MulP: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut Nband: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut Spin_Dege: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut switch_Eigen_Newton: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut plane_3mesh: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut k1_3mesh: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut k2_3mesh: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut k1_domain: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut k2_domain: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut kRange_3mesh: [::core::ffi::c_double; 2] = [0.; 2];
    #[no_mangle]
    pub static mut kRange_domain: [::core::ffi::c_double; 2] = [0.; 2];
    #[no_mangle]
    pub static mut l_max: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut l_min: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut l_cal: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut Band_Nkpath: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut Band_N_perpath: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut Band_kpath: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut Band_kname: *mut *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_char>() as *mut *mut *mut ::core::ffi::c_char;
}

pub const kB: ::core::ffi::c_double = 0.00008617251324000000f64;

pub const BohrR: ::core::ffi::c_double = 0.529177249f64;

pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;

pub const asize10: ::core::ffi::c_int = 10 as ::core::ffi::c_int;

pub const Shift_K_Point: ::core::ffi::c_double = 0.0f64;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
