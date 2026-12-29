// Original source: source/BentNT.c.
// /*********************************************************************
//
//  program for generating a structure of a bented carbon nanotube
//
//    USAGE:
//
//     ./BentNT < inp > out
//
//     where inp and out are files.
//     The file, inp, must be like this:
//
//      5 5
//      14.0
//      10.0
//
//     '5 5' is the index of a nanotube,
//     '14.0' is the length (ang.) of the nanotube,
//     '10.0' is the radius (ang.) of curvature.
//
// *********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn scanf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn rand() -> ::core::ffi::c_int;
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn atan(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
pub const asize2: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;
pub const asize1: ::core::ffi::c_int = 200000 as ::core::ffi::c_int;
pub unsafe fn main() -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut tnum: ::core::ffi::c_int = 0;
    let mut atomnum: ::core::ffi::c_int = 0;
    let mut nn: ::core::ffi::c_int = 0;
    let mut bit: [::core::ffi::c_int; asize1 as usize] = [0; asize1 as usize];
    let mut sx: ::core::ffi::c_double = 0.;
    let mut sy: ::core::ffi::c_double = 0.;
    let mut sz: ::core::ffi::c_double = 0.;
    let mut sumx: ::core::ffi::c_double = 0.;
    let mut sumy: ::core::ffi::c_double = 0.;
    let mut sumz: ::core::ffi::c_double = 0.;
    let mut di: ::core::ffi::c_double = 0.;
    let mut dj: ::core::ffi::c_double = 0.;
    let mut dk: ::core::ffi::c_double = 0.;
    let mut m: ::core::ffi::c_double = 0.;
    let mut n: ::core::ffi::c_double = 0.;
    let mut l: ::core::ffi::c_double = 0.;
    let mut C: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut dtheta: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut length: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut dy: ::core::ffi::c_double = 0.;
    let mut dz: ::core::ffi::c_double = 0.;
    let mut scaleF: ::core::ffi::c_double = 0.;
    let mut gx: [::core::ffi::c_double; asize1 as usize] = [0.; asize1 as usize];
    let mut gy: [::core::ffi::c_double; asize1 as usize] = [0.; asize1 as usize];
    let mut nx: [::core::ffi::c_double; asize1 as usize] = [0.; asize1 as usize];
    let mut ny: [::core::ffi::c_double; asize1 as usize] = [0.; asize1 as usize];
    let mut nz: [::core::ffi::c_double; asize1 as usize] = [0.; asize1 as usize];
    let mut tx: [::core::ffi::c_double; 5] = [0.; 5];
    let mut ty: [::core::ffi::c_double; 5] = [0.; 5];
    let mut ax: [::core::ffi::c_double; 3] = [0.; 3];
    let mut ay: [::core::ffi::c_double; 3] = [0.; 3];
    let mut xyz: [[::core::ffi::c_double; 4]; asize2 as usize] = [[0.; 4]; asize2 as usize];
    let mut curveR: ::core::ffi::c_double = 0.;
    scanf(
        b"%lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut m,
        &raw mut n,
    );
    scanf(
        b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut length,
    );
    scanf(
        b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut curveR,
    );
    l = 1.42f64;
    theta = atan(n * sqrt(3.0f64) / 2.0f64 / (m + 0.50f64 * n));
    phi = PI / 6.0f64 - theta;
    C = l * sqrt((m + 0.50f64 * n) * (m + 0.50f64 * n) * 3.0f64 + 9.0f64 / 4.0f64 * n * n);
    r = 0.50f64 * (C - 0.0000000000000f64) / PI;
    tx[1 as ::core::ffi::c_int as usize] = 0.0f64;
    ty[1 as ::core::ffi::c_int as usize] = 0.0f64;
    tx[2 as ::core::ffi::c_int as usize] = l * 0.50f64;
    ty[2 as ::core::ffi::c_int as usize] = sqrt(3.0f64) / 2.0f64 * l;
    tx[3 as ::core::ffi::c_int as usize] = 1.50f64 * l;
    ty[3 as ::core::ffi::c_int as usize] = sqrt(3.0f64) / 2.0f64 * l;
    tx[4 as ::core::ffi::c_int as usize] = 2.0f64 * l;
    ty[4 as ::core::ffi::c_int as usize] = 0.0f64;
    ax[1 as ::core::ffi::c_int as usize] = 0.0f64;
    ay[1 as ::core::ffi::c_int as usize] = sqrt(3.0f64) * l;
    ax[2 as ::core::ffi::c_int as usize] = 3.0f64 * l;
    ay[2 as ::core::ffi::c_int as usize] = 0.0f64;
    num = 0 as ::core::ffi::c_int;
    di = -(31 as ::core::ffi::c_int) as ::core::ffi::c_double;
    'port_c_scope_3302: {
        i = -(30 as ::core::ffi::c_int);
        while i <= 100 as ::core::ffi::c_int {
            'port_c_scope_4262: {
                di = di + 1.0f64;
                dj = -(31 as ::core::ffi::c_int) as ::core::ffi::c_double;
                'port_c_scope_4265: {
                    j = -(30 as ::core::ffi::c_int);
                    while j <= 10 as ::core::ffi::c_int {
                        'port_c_scope_4269: {
                            dj = dj + 1.0f64;
                            'port_c_scope_4271: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= 4 as ::core::ffi::c_int {
                                    'port_c_scope_4275: {
                                        num += 1;
                                        if asize1 <= num {
                                            'port_c_scope_4350: {
                                                printf(
                                                    b"asize1 is small.\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                exit(0 as ::core::ffi::c_int);
                                            }
                                        }
                                        gx[num as usize] = tx[k as usize]
                                            + di * ax[1 as ::core::ffi::c_int as usize]
                                            + dj * ax[2 as ::core::ffi::c_int as usize];
                                        gy[num as usize] = ty[k as usize]
                                            + di * ay[1 as ::core::ffi::c_int as usize]
                                            + dj * ay[2 as ::core::ffi::c_int as usize];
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
    'port_c_scope_3303: {
        i = 1 as ::core::ffi::c_int;
        while i <= num {
            'port_c_scope_4171: {
                x = gx[i as usize] * cos(-phi) - gy[i as usize] * sin(-phi);
                y = gx[i as usize] * sin(-phi) + gy[i as usize] * cos(-phi);
                gx[i as usize] = x;
                gy[i as usize] = y;
            }
            i += 1;
        }
    }
    tnum = 0 as ::core::ffi::c_int;
    'port_c_scope_3305: {
        i = 1 as ::core::ffi::c_int;
        while i <= num {
            'port_c_scope_4050: {
                if 0 as ::core::ffi::c_int as ::core::ffi::c_double <= gy[i as usize]
                    && gy[i as usize] <= length
                {
                    'port_c_scope_4053: {
                        if 0 as ::core::ffi::c_int as ::core::ffi::c_double <= gx[i as usize]
                            && gx[i as usize] <= C
                        {
                            'port_c_scope_4056: {
                                tnum += 1;
                                dtheta = gx[i as usize] / r;
                                nx[tnum as usize] = r * cos(dtheta);
                                ny[tnum as usize] = r * sin(dtheta);
                                nz[tnum as usize] = gy[i as usize];
                            }
                        }
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_3306: {
        i = 1 as ::core::ffi::c_int;
        while i <= tnum {
            'port_c_scope_4030: {
                bit[i as usize] = 0 as ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    nn = 0 as ::core::ffi::c_int;
    'port_c_scope_3308: {
        i = 1 as ::core::ffi::c_int;
        while i <= tnum {
            'port_c_scope_3900: {
                'port_c_scope_3901: {
                    j = i + 1 as ::core::ffi::c_int;
                    while j <= tnum {
                        'port_c_scope_3905: {
                            if i != j {
                                'port_c_scope_3908: {
                                    dx = nx[i as usize] - nx[j as usize];
                                    dy = ny[i as usize] - ny[j as usize];
                                    dz = nz[i as usize] - nz[j as usize];
                                    dum = dx * dx + dy * dy + dz * dz;
                                    if sqrt(dum) < 0.3f64 {
                                        'port_c_scope_3915: {
                                            bit[j as usize] = 1 as ::core::ffi::c_int;
                                            nn += 1;
                                        }
                                    }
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
    atomnum = tnum - nn;
    sumx = 0.0f64;
    sumy = 0.0f64;
    sumz = 0.0f64;
    'port_c_scope_3313: {
        i = 1 as ::core::ffi::c_int;
        while i <= tnum {
            'port_c_scope_3825: {
                if bit[i as usize] == 0 as ::core::ffi::c_int {
                    'port_c_scope_3828: {
                        sumx = sumx + nx[i as usize];
                        sumy = sumy + ny[i as usize];
                        sumz = sumz + nz[i as usize];
                    }
                }
            }
            i += 1;
        }
    }
    sx = sumx / atomnum as ::core::ffi::c_double;
    sy = sumy / atomnum as ::core::ffi::c_double;
    sz = sumz / atomnum as ::core::ffi::c_double;
    num = 0 as ::core::ffi::c_int;
    'port_c_scope_3318: {
        i = 1 as ::core::ffi::c_int;
        while i <= tnum {
            'port_c_scope_3695: {
                if bit[i as usize] == 0 as ::core::ffi::c_int {
                    'port_c_scope_3698: {
                        num += 1;
                        xyz[num as usize][1 as ::core::ffi::c_int as usize] =
                            nx[i as usize] - sx + rd();
                        xyz[num as usize][2 as ::core::ffi::c_int as usize] =
                            ny[i as usize] - sy + rd();
                        xyz[num as usize][3 as ::core::ffi::c_int as usize] =
                            nz[i as usize] - sz + rd();
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_3319: {
        i = 1 as ::core::ffi::c_int;
        while i <= atomnum {
            'port_c_scope_3570: {
                dx = fabs(curveR - xyz[i as usize][1 as ::core::ffi::c_int as usize]);
                theta = xyz[i as usize][3 as ::core::ffi::c_int as usize] / dx;
                x = curveR + dx * cos(theta);
                y = xyz[i as usize][2 as ::core::ffi::c_int as usize];
                z = dx * sin(theta);
                xyz[i as usize][1 as ::core::ffi::c_int as usize] = x;
                xyz[i as usize][2 as ::core::ffi::c_int as usize] = y;
                xyz[i as usize][3 as ::core::ffi::c_int as usize] = z;
            }
            i += 1;
        }
    }
    sumx = 0.0f64;
    sumy = 0.0f64;
    sumz = 0.0f64;
    'port_c_scope_3323: {
        i = 1 as ::core::ffi::c_int;
        while i <= atomnum {
            'port_c_scope_3504: {
                sumx = sumx + xyz[i as usize][1 as ::core::ffi::c_int as usize];
                sumy = sumy + xyz[i as usize][2 as ::core::ffi::c_int as usize];
                sumz = sumz + xyz[i as usize][3 as ::core::ffi::c_int as usize];
            }
            i += 1;
        }
    }
    sx = sumx / atomnum as ::core::ffi::c_double;
    sy = sumy / atomnum as ::core::ffi::c_double;
    sz = sumz / atomnum as ::core::ffi::c_double;
    'port_c_scope_3327: {
        i = 1 as ::core::ffi::c_int;
        while i <= atomnum {
            'port_c_scope_3396: {
                xyz[i as usize][1 as ::core::ffi::c_int as usize] =
                    xyz[i as usize][1 as ::core::ffi::c_int as usize] - sx;
                xyz[i as usize][2 as ::core::ffi::c_int as usize] =
                    xyz[i as usize][2 as ::core::ffi::c_int as usize] - sy;
                xyz[i as usize][3 as ::core::ffi::c_int as usize] =
                    xyz[i as usize][3 as ::core::ffi::c_int as usize] - sz;
            }
            i += 1;
        }
    }
    printf(
        b"%i\n\0" as *const u8 as *const ::core::ffi::c_char,
        atomnum,
    );
    'port_c_scope_3329: {
        i = 1 as ::core::ffi::c_int;
        while i <= atomnum {
            'port_c_scope_3333: {
                printf(
                    b"%4d  C  %15.10f %15.10f %15.10f  2.0 2.0\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    i,
                    xyz[i as usize][3 as ::core::ffi::c_int as usize],
                    xyz[i as usize][1 as ::core::ffi::c_int as usize],
                    xyz[i as usize][2 as ::core::ffi::c_int as usize],
                );
            }
            i += 1;
        }
    }
    return 0;
}
pub unsafe extern "C" fn rd() -> ::core::ffi::c_double {
    static mut result: ::core::ffi::c_double = 0.;
    static mut width: ::core::ffi::c_double = 0.;
    result = rand() as ::core::ffi::c_double;
    width = 0.010f64;
    while width < result {
        'port_c_scope_3240: {
            result = result / 2.0f64;
        }
    }
    result = result - width * 0.75f64;
    return result;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
