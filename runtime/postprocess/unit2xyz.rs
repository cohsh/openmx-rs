// Original source: source/unit2xyz.c.

#![allow(clippy::missing_safety_doc, unused_must_use)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn scanf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
}
pub type size_t = usize;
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
pub unsafe fn main() -> ::core::ffi::c_int {
    static mut atomnum: ::core::ffi::c_int = 0;
    static mut n: ::core::ffi::c_int = 0;
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut k: ::core::ffi::c_int = 0;
    static mut l: ::core::ffi::c_int = 0;
    static mut m: ::core::ffi::c_int = 0;
    static mut i1: ::core::ffi::c_int = 0;
    static mut i2: ::core::ffi::c_int = 0;
    static mut j1: ::core::ffi::c_int = 0;
    static mut j2: ::core::ffi::c_int = 0;
    static mut za0: ::core::ffi::c_double = 0.;
    static mut za1: ::core::ffi::c_double = 0.;
    static mut za2: ::core::ffi::c_double = 0.;
    static mut za3: ::core::ffi::c_double = 0.;
    static mut ka1: ::core::ffi::c_double = 0.;
    static mut ka2: ::core::ffi::c_double = 0.;
    static mut ka3: ::core::ffi::c_double = 0.;
    static mut al: ::core::ffi::c_double = 0.;
    static mut be: ::core::ffi::c_double = 0.;
    static mut ga: ::core::ffi::c_double = 0.;
    static mut c1: ::core::ffi::c_double = 0.;
    static mut c2: ::core::ffi::c_double = 0.;
    static mut c3: ::core::ffi::c_double = 0.;
    static mut s2: ::core::ffi::c_double = 0.;
    static mut s3: ::core::ffi::c_double = 0.;
    static mut xyz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut rxyz: [::core::ffi::c_double; 10] = [0.; 10];
    static mut tvxyz: [[::core::ffi::c_double; 4]; 5] = [[0.; 4]; 5];
    static mut tvx: [::core::ffi::c_double; 5] = [0.; 5];
    static mut tvy: [::core::ffi::c_double; 5] = [0.; 5];
    static mut tvz: [::core::ffi::c_double; 5] = [0.; 5];
    static mut atvx: [::core::ffi::c_double; 15] = [0.; 15];
    static mut atvy: [::core::ffi::c_double; 15] = [0.; 15];
    static mut atvz: [::core::ffi::c_double; 15] = [0.; 15];
    static mut la1: ::core::ffi::c_double = 0.;
    static mut la2: ::core::ffi::c_double = 0.;
    static mut la3: ::core::ffi::c_double = 0.;
    static mut ang1: ::core::ffi::c_double = 0.;
    static mut ang2: ::core::ffi::c_double = 0.;
    static mut ang3: ::core::ffi::c_double = 0.;
    static mut r: ::core::ffi::c_double = 0.;
    static mut dx: ::core::ffi::c_double = 0.;
    static mut dy: ::core::ffi::c_double = 0.;
    static mut dz: ::core::ffi::c_double = 0.;
    static mut Name: [::core::ffi::c_char; 100] = [0; 100];
    scanf(
        b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut la1,
        &raw mut la2,
        &raw mut la3,
    );
    scanf(
        b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut ang1,
        &raw mut ang2,
        &raw mut ang3,
    );
    scanf(
        b"%i\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut atomnum,
    );
    xyz = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_4265: {
        i = 0 as ::core::ffi::c_int;
        while i <= atomnum {
            'port_c_scope_4706: {
                let fresh8 = &raw mut *xyz.offset(i as isize);
                *fresh8 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ang1 = PI * ang1 / 180.0f64;
    ang2 = PI * ang2 / 180.0f64;
    ang3 = PI * ang3 / 180.0f64;
    tvx[1 as ::core::ffi::c_int as usize] = la1 * cos(ang2);
    tvz[1 as ::core::ffi::c_int as usize] =
        (la1 * cos(ang3) - tvx[1 as ::core::ffi::c_int as usize] * cos(ang1)) / sin(ang1);
    tvy[1 as ::core::ffi::c_int as usize] = sqrt(
        la1 * la1
            - tvx[1 as ::core::ffi::c_int as usize] * tvx[1 as ::core::ffi::c_int as usize]
            - tvz[1 as ::core::ffi::c_int as usize] * tvz[1 as ::core::ffi::c_int as usize],
    );
    tvx[2 as ::core::ffi::c_int as usize] = la2 * cos(ang1);
    tvy[2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
    tvz[2 as ::core::ffi::c_int as usize] = la2 * sin(ang1);
    tvx[3 as ::core::ffi::c_int as usize] = la3;
    tvy[3 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
    tvz[3 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
    ATV(
        &raw mut atvx as *mut ::core::ffi::c_double,
        &raw mut atvy as *mut ::core::ffi::c_double,
        &raw mut atvz as *mut ::core::ffi::c_double,
        &raw mut tvx as *mut ::core::ffi::c_double,
        &raw mut tvy as *mut ::core::ffi::c_double,
        &raw mut tvz as *mut ::core::ffi::c_double,
    );
    'port_c_scope_4279: {
        i = 1 as ::core::ffi::c_int;
        while i <= atomnum {
            'port_c_scope_4319: {
                scanf(
                    b"%lf  %s %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut za0,
                    &raw mut Name,
                    &raw mut za1,
                    &raw mut za2,
                    &raw mut za3,
                );
                *(*xyz.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize) = za0;
                *(*xyz.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize) = za1
                    * tvx[1 as ::core::ffi::c_int as usize]
                    + za2 * tvx[2 as ::core::ffi::c_int as usize]
                    + za3 * tvx[3 as ::core::ffi::c_int as usize];
                *(*xyz.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize) = za1
                    * tvy[1 as ::core::ffi::c_int as usize]
                    + za2 * tvy[2 as ::core::ffi::c_int as usize]
                    + za3 * tvy[3 as ::core::ffi::c_int as usize];
                *(*xyz.offset(i as isize)).offset(3 as ::core::ffi::c_int as isize) = za1
                    * tvz[1 as ::core::ffi::c_int as usize]
                    + za2 * tvz[2 as ::core::ffi::c_int as usize]
                    + za3 * tvz[3 as ::core::ffi::c_int as usize];
                printf(
                    b"%4d   %3s %16.12f  %16.12f  %16.12f\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    i,
                    &raw mut Name as *mut ::core::ffi::c_char,
                    *(*xyz.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize),
                    *(*xyz.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize),
                    *(*xyz.offset(i as isize)).offset(3 as ::core::ffi::c_int as isize),
                );
            }
            i += 1;
        }
    }
    'port_c_scope_4280: {
        i = 0 as ::core::ffi::c_int;
        while i <= atomnum {
            'port_c_scope_4294: {
                free(*xyz.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(xyz as *mut ::core::ffi::c_void);
    return 0;
}
pub unsafe extern "C" fn ATV(
    mut atvx: *mut ::core::ffi::c_double,
    mut atvy: *mut ::core::ffi::c_double,
    mut atvz: *mut ::core::ffi::c_double,
    mut tvx: *mut ::core::ffi::c_double,
    mut tvy: *mut ::core::ffi::c_double,
    mut tvz: *mut ::core::ffi::c_double,
) {
    *atvx.offset(0 as ::core::ffi::c_int as isize) =
        0 as ::core::ffi::c_int as ::core::ffi::c_double;
    *atvy.offset(0 as ::core::ffi::c_int as isize) =
        0 as ::core::ffi::c_int as ::core::ffi::c_double;
    *atvz.offset(0 as ::core::ffi::c_int as isize) =
        0 as ::core::ffi::c_int as ::core::ffi::c_double;
    *atvx.offset(1 as ::core::ffi::c_int as isize) = *tvx.offset(1 as ::core::ffi::c_int as isize);
    *atvy.offset(1 as ::core::ffi::c_int as isize) = *tvy.offset(1 as ::core::ffi::c_int as isize);
    *atvz.offset(1 as ::core::ffi::c_int as isize) = *tvz.offset(1 as ::core::ffi::c_int as isize);
    *atvx.offset(2 as ::core::ffi::c_int as isize) = *tvx.offset(2 as ::core::ffi::c_int as isize);
    *atvy.offset(2 as ::core::ffi::c_int as isize) = *tvy.offset(2 as ::core::ffi::c_int as isize);
    *atvz.offset(2 as ::core::ffi::c_int as isize) = *tvz.offset(2 as ::core::ffi::c_int as isize);
    *atvx.offset(3 as ::core::ffi::c_int as isize) = *tvx.offset(3 as ::core::ffi::c_int as isize);
    *atvy.offset(3 as ::core::ffi::c_int as isize) = *tvy.offset(3 as ::core::ffi::c_int as isize);
    *atvz.offset(3 as ::core::ffi::c_int as isize) = *tvz.offset(3 as ::core::ffi::c_int as isize);
    *atvx.offset(4 as ::core::ffi::c_int as isize) = *tvx.offset(1 as ::core::ffi::c_int as isize)
        + *tvx.offset(3 as ::core::ffi::c_int as isize);
    *atvy.offset(4 as ::core::ffi::c_int as isize) = *tvy.offset(1 as ::core::ffi::c_int as isize)
        + *tvy.offset(3 as ::core::ffi::c_int as isize);
    *atvz.offset(4 as ::core::ffi::c_int as isize) = *tvz.offset(1 as ::core::ffi::c_int as isize)
        + *tvz.offset(3 as ::core::ffi::c_int as isize);
    *atvx.offset(5 as ::core::ffi::c_int as isize) = *tvx.offset(1 as ::core::ffi::c_int as isize)
        - *tvx.offset(3 as ::core::ffi::c_int as isize);
    *atvy.offset(5 as ::core::ffi::c_int as isize) = *tvy.offset(1 as ::core::ffi::c_int as isize)
        - *tvy.offset(3 as ::core::ffi::c_int as isize);
    *atvz.offset(5 as ::core::ffi::c_int as isize) = *tvz.offset(1 as ::core::ffi::c_int as isize)
        - *tvz.offset(3 as ::core::ffi::c_int as isize);
    *atvx.offset(6 as ::core::ffi::c_int as isize) = *tvx.offset(1 as ::core::ffi::c_int as isize)
        + *tvx.offset(2 as ::core::ffi::c_int as isize);
    *atvy.offset(6 as ::core::ffi::c_int as isize) = *tvy.offset(1 as ::core::ffi::c_int as isize)
        + *tvy.offset(2 as ::core::ffi::c_int as isize);
    *atvz.offset(6 as ::core::ffi::c_int as isize) = *tvz.offset(1 as ::core::ffi::c_int as isize)
        + *tvz.offset(2 as ::core::ffi::c_int as isize);
    *atvx.offset(7 as ::core::ffi::c_int as isize) = *tvx.offset(1 as ::core::ffi::c_int as isize)
        - *tvx.offset(2 as ::core::ffi::c_int as isize);
    *atvy.offset(7 as ::core::ffi::c_int as isize) = *tvy.offset(1 as ::core::ffi::c_int as isize)
        - *tvy.offset(2 as ::core::ffi::c_int as isize);
    *atvz.offset(7 as ::core::ffi::c_int as isize) = *tvz.offset(1 as ::core::ffi::c_int as isize)
        - *tvz.offset(2 as ::core::ffi::c_int as isize);
    *atvx.offset(8 as ::core::ffi::c_int as isize) = *tvx.offset(2 as ::core::ffi::c_int as isize)
        + *tvx.offset(3 as ::core::ffi::c_int as isize);
    *atvy.offset(8 as ::core::ffi::c_int as isize) = *tvy.offset(2 as ::core::ffi::c_int as isize)
        + *tvy.offset(3 as ::core::ffi::c_int as isize);
    *atvz.offset(8 as ::core::ffi::c_int as isize) = *tvz.offset(2 as ::core::ffi::c_int as isize)
        + *tvz.offset(3 as ::core::ffi::c_int as isize);
    *atvx.offset(9 as ::core::ffi::c_int as isize) = *tvx.offset(2 as ::core::ffi::c_int as isize)
        - *tvx.offset(3 as ::core::ffi::c_int as isize);
    *atvy.offset(9 as ::core::ffi::c_int as isize) = *tvy.offset(2 as ::core::ffi::c_int as isize)
        - *tvy.offset(3 as ::core::ffi::c_int as isize);
    *atvz.offset(9 as ::core::ffi::c_int as isize) = *tvz.offset(2 as ::core::ffi::c_int as isize)
        - *tvz.offset(3 as ::core::ffi::c_int as isize);
    *atvx.offset(10 as ::core::ffi::c_int as isize) = *tvx.offset(1 as ::core::ffi::c_int as isize)
        + *tvx.offset(2 as ::core::ffi::c_int as isize)
        + *tvx.offset(3 as ::core::ffi::c_int as isize);
    *atvy.offset(10 as ::core::ffi::c_int as isize) = *tvy.offset(1 as ::core::ffi::c_int as isize)
        + *tvy.offset(2 as ::core::ffi::c_int as isize)
        + *tvy.offset(3 as ::core::ffi::c_int as isize);
    *atvz.offset(10 as ::core::ffi::c_int as isize) = *tvz.offset(1 as ::core::ffi::c_int as isize)
        + *tvz.offset(2 as ::core::ffi::c_int as isize)
        + *tvz.offset(3 as ::core::ffi::c_int as isize);
    *atvx.offset(11 as ::core::ffi::c_int as isize) = -*tvx
        .offset(1 as ::core::ffi::c_int as isize)
        + *tvx.offset(2 as ::core::ffi::c_int as isize)
        + *tvx.offset(3 as ::core::ffi::c_int as isize);
    *atvy.offset(11 as ::core::ffi::c_int as isize) = -*tvy
        .offset(1 as ::core::ffi::c_int as isize)
        + *tvy.offset(2 as ::core::ffi::c_int as isize)
        + *tvy.offset(3 as ::core::ffi::c_int as isize);
    *atvz.offset(11 as ::core::ffi::c_int as isize) = -*tvz
        .offset(1 as ::core::ffi::c_int as isize)
        + *tvz.offset(2 as ::core::ffi::c_int as isize)
        + *tvz.offset(3 as ::core::ffi::c_int as isize);
    *atvx.offset(12 as ::core::ffi::c_int as isize) = *tvx.offset(1 as ::core::ffi::c_int as isize)
        - *tvx.offset(2 as ::core::ffi::c_int as isize)
        + *tvx.offset(3 as ::core::ffi::c_int as isize);
    *atvy.offset(12 as ::core::ffi::c_int as isize) = *tvy.offset(1 as ::core::ffi::c_int as isize)
        - *tvy.offset(2 as ::core::ffi::c_int as isize)
        + *tvy.offset(3 as ::core::ffi::c_int as isize);
    *atvz.offset(12 as ::core::ffi::c_int as isize) = *tvz.offset(1 as ::core::ffi::c_int as isize)
        - *tvz.offset(2 as ::core::ffi::c_int as isize)
        + *tvz.offset(3 as ::core::ffi::c_int as isize);
    *atvx.offset(13 as ::core::ffi::c_int as isize) = *tvx.offset(1 as ::core::ffi::c_int as isize)
        + *tvx.offset(2 as ::core::ffi::c_int as isize)
        - *tvx.offset(3 as ::core::ffi::c_int as isize);
    *atvy.offset(13 as ::core::ffi::c_int as isize) = *tvy.offset(1 as ::core::ffi::c_int as isize)
        + *tvy.offset(2 as ::core::ffi::c_int as isize)
        - *tvy.offset(3 as ::core::ffi::c_int as isize);
    *atvz.offset(13 as ::core::ffi::c_int as isize) = *tvz.offset(1 as ::core::ffi::c_int as isize)
        + *tvz.offset(2 as ::core::ffi::c_int as isize)
        - *tvz.offset(3 as ::core::ffi::c_int as isize);
}
pub unsafe extern "C" fn fnjoint(
    mut name1: *mut ::core::ffi::c_char,
    mut name2: *mut ::core::ffi::c_char,
    mut name3: *mut ::core::ffi::c_char,
) {
    static mut name4: [::core::ffi::c_char; 100] = [0; 100];
    let mut f1: *mut ::core::ffi::c_char = name1 as *mut ::core::ffi::c_char;
    let mut f2: *mut ::core::ffi::c_char = name2 as *mut ::core::ffi::c_char;
    let mut f3: *mut ::core::ffi::c_char = name3 as *mut ::core::ffi::c_char;
    let mut f4: *mut ::core::ffi::c_char = &raw mut name4 as *mut ::core::ffi::c_char;
    while *f1 != 0 {
        'port_c_scope_3477: {
            *f4 = *f1;
            let fresh0 = f1;
            f1 = f1.offset(1);
            *fresh0;
            let fresh1 = f4;
            f4 = f4.offset(1);
            *fresh1;
        }
    }
    while *f2 != 0 {
        'port_c_scope_3450: {
            *f4 = *f2;
            let fresh2 = f2;
            f2 = f2.offset(1);
            *fresh2;
            let fresh3 = f4;
            f4 = f4.offset(1);
            *fresh3;
        }
    }
    while *f3 != 0 {
        'port_c_scope_3426: {
            *f4 = *f3;
            let fresh4 = f3;
            f3 = f3.offset(1);
            *fresh4;
            let fresh5 = f4;
            f4 = f4.offset(1);
            *fresh5;
        }
    }
    *f4 = *f3;
    chcp(name3, &raw mut name4 as *mut ::core::ffi::c_char);
}
pub unsafe extern "C" fn chcp(
    mut name1: *mut ::core::ffi::c_char,
    mut name2: *mut ::core::ffi::c_char,
) {
    let mut f1: *mut ::core::ffi::c_char = name1 as *mut ::core::ffi::c_char;
    let mut f2: *mut ::core::ffi::c_char = name2 as *mut ::core::ffi::c_char;
    while *f2 != 0 {
        'port_c_scope_3387: {
            *f1 = *f2;
            let fresh6 = f1;
            f1 = f1.offset(1);
            *fresh6;
            let fresh7 = f2;
            f2 = f2.offset(1);
            *fresh7;
        }
    }
    *f1 = *f2;
}
pub unsafe extern "C" fn sgn(mut nu: ::core::ffi::c_double) -> ::core::ffi::c_double {
    let mut result: ::core::ffi::c_double = 0.;
    if nu < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        result = -(1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    } else {
        result = 1 as ::core::ffi::c_int as ::core::ffi::c_double;
    }
    return result;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
