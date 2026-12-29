// Original source: source/test_cp.c.
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut Npbc: ::core::ffi::c_int = 0;
    let mut Ng: ::core::ffi::c_int = 0;
    let mut Ng0: ::core::ffi::c_int = 0;
    let mut method: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_double = 0.;
    let mut a: ::core::ffi::c_double = 0.;
    let mut G: ::core::ffi::c_double = 0.;
    let mut Gq: ::core::ffi::c_double = 0.;
    let mut Gp: ::core::ffi::c_double = 0.;
    let mut G0: ::core::ffi::c_double = 0.;
    let mut xmin: ::core::ffi::c_double = 0.;
    let mut xmax: ::core::ffi::c_double = 0.;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumr: ::core::ffi::c_double = 0.;
    let mut sumi: ::core::ffi::c_double = 0.;
    let mut rphi1_G: [::core::ffi::c_double; 2000] = [0.; 2000];
    let mut iphi1_G: [::core::ffi::c_double; 2000] = [0.; 2000];
    let mut rphi2_G: [::core::ffi::c_double; 2000] = [0.; 2000];
    let mut iphi2_G: [::core::ffi::c_double; 2000] = [0.; 2000];
    let mut rA: [::core::ffi::c_double; 2000] = [0.; 2000];
    let mut iA: [::core::ffi::c_double; 2000] = [0.; 2000];
    let mut rB: [::core::ffi::c_double; 2000] = [0.; 2000];
    let mut iB: [::core::ffi::c_double; 2000] = [0.; 2000];
    method = 4 as ::core::ffi::c_int;
    L = 2.0f64;
    Npbc = 10 as ::core::ffi::c_int;
    a = 0.08f64;
    Ng = 500 as ::core::ffi::c_int;
    xmin = 0.0f64;
    xmax = L;
    dx = (xmax - xmin) / Ng as ::core::ffi::c_double;
    G0 = 2.0f64 * PI / L;
    if method == 1 as ::core::ffi::c_int {
        'port_c_scope_5942: {
            'port_c_scope_5943: {
                i = 0 as ::core::ffi::c_int;
                while i < Ng {
                    'port_c_scope_5947: {
                        x1 = xmin + i as ::core::ffi::c_double * dx;
                        sum = 0.0f64;
                        'port_c_scope_5950: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 180 as ::core::ffi::c_int * Ng {
                                'port_c_scope_5978: {
                                    x2 = xmin - 90.0f64 * L + j as ::core::ffi::c_double * dx;
                                    sum +=
                                        phi1(x2, L) * 1.0f64 / ((x1 - x2) * (x1 - x2) + a * a) * dx;
                                }
                                j += 1;
                            }
                        }
                        sum = sum * phi2(x1, L);
                        printf(
                            b"ABC1 %15.12f %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                            x1,
                            sum,
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    if method == 2 as ::core::ffi::c_int {
        'port_c_scope_5679: {
            'port_c_scope_5680: {
                i = 0 as ::core::ffi::c_int;
                while i < Ng {
                    'port_c_scope_5831: {
                        G = i as ::core::ffi::c_double * G0;
                        sumr = 0.0f64;
                        sumi = 0.0f64;
                        'port_c_scope_5835: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Ng {
                                'port_c_scope_5857: {
                                    x2 = xmin + j as ::core::ffi::c_double * dx;
                                    sumr += cos(G * x2) * phi1(x2, L);
                                    sumi -= sin(G * x2) * phi1(x2, L);
                                }
                                j += 1;
                            }
                        }
                        rphi1_G[i as usize] = sumr;
                        iphi1_G[i as usize] = sumi;
                    }
                    i += 1;
                }
            }
            'port_c_scope_5681: {
                i = 0 as ::core::ffi::c_int;
                while i < Ng {
                    'port_c_scope_5685: {
                        x1 = xmin + i as ::core::ffi::c_double * dx;
                        sumr = 0.0f64;
                        sumi = 0.0f64;
                        'port_c_scope_5689: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Ng {
                                'port_c_scope_5729: {
                                    G = j as ::core::ffi::c_double * G0;
                                    sumr += cos(G * x1) * exp(-a * G) * rphi1_G[j as usize]
                                        - sin(G * x1) * exp(-a * G) * iphi1_G[j as usize];
                                }
                                j += 1;
                            }
                        }
                        sumr = sumr * PI / a * phi2(x1, L) / (0.5f64 * Ng as ::core::ffi::c_double);
                        printf(
                            b"ABC2 %15.12f %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                            x1,
                            sumr,
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    if method == 3 as ::core::ffi::c_int {
        'port_c_scope_5086: {
            'port_c_scope_5087: {
                i = 0 as ::core::ffi::c_int;
                while i < Ng {
                    'port_c_scope_5568: {
                        G = i as ::core::ffi::c_double * G0;
                        sumr = 0.0f64;
                        sumi = 0.0f64;
                        'port_c_scope_5572: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Ng {
                                'port_c_scope_5594: {
                                    x1 = xmin + j as ::core::ffi::c_double * dx;
                                    sumr += cos(G * x1) * phi2(x1, L);
                                    sumi += sin(G * x1) * phi2(x1, L);
                                }
                                j += 1;
                            }
                        }
                        rphi2_G[i as usize] = sumr;
                        iphi2_G[i as usize] = sumi;
                    }
                    i += 1;
                }
            }
            'port_c_scope_5088: {
                i = 0 as ::core::ffi::c_int;
                while i < Ng {
                    'port_c_scope_5406: {
                        x2 = xmin + i as ::core::ffi::c_double * dx;
                        sumr = 0.0f64;
                        sumi = 0.0f64;
                        'port_c_scope_5410: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Ng {
                                'port_c_scope_5432: {
                                    G = j as ::core::ffi::c_double * G0;
                                    sumr += (cos(G * x2) * rphi2_G[j as usize]
                                        + sin(G * x2) * iphi2_G[j as usize])
                                        * exp(-a * G);
                                    sumi += (cos(G * x2) * iphi2_G[j as usize]
                                        - sin(G * x2) * rphi2_G[j as usize])
                                        * exp(-a * G);
                                }
                                j += 1;
                            }
                        }
                        rA[i as usize] = sumr;
                        iA[i as usize] = sumi;
                    }
                    i += 1;
                }
            }
            'port_c_scope_5089: {
                i = 0 as ::core::ffi::c_int;
                while i < Ng {
                    'port_c_scope_5228: {
                        G = i as ::core::ffi::c_double * G0;
                        sumr = 0.0f64;
                        sumi = 0.0f64;
                        'port_c_scope_5232: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Ng {
                                'port_c_scope_5274: {
                                    x2 = xmin + j as ::core::ffi::c_double * dx;
                                    sumr += (cos(G * x2) * rA[j as usize]
                                        + sin(G * x2) * iA[j as usize])
                                        * phi1(x2, L);
                                    sumi += (cos(G * x2) * iA[j as usize]
                                        - sin(G * x2) * rA[j as usize])
                                        * phi1(x2, L);
                                }
                                j += 1;
                            }
                        }
                        rB[i as usize] = sumr * exp(-a * G);
                        iB[i as usize] = sumi * exp(-a * G);
                    }
                    i += 1;
                }
            }
            'port_c_scope_5090: {
                i = 0 as ::core::ffi::c_int;
                while i < Ng {
                    'port_c_scope_5094: {
                        x1 = xmin + i as ::core::ffi::c_double * dx;
                        sumr = 0.0f64;
                        sumi = 0.0f64;
                        'port_c_scope_5098: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Ng {
                                'port_c_scope_5114: {
                                    G = j as ::core::ffi::c_double * G0;
                                    sumr +=
                                        cos(G * x1) * rB[j as usize] - sin(G * x1) * iB[j as usize];
                                    sumi +=
                                        cos(G * x1) * iB[j as usize] + sin(G * x1) * rB[j as usize];
                                }
                                j += 1;
                            }
                        }
                        printf(
                            b"ABC3 %15.12f %15.12f %15.12f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            x1,
                            sumr,
                            sumi,
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    if method == 4 as ::core::ffi::c_int {
        'port_c_scope_4506: {
            'port_c_scope_4507: {
                i = 0 as ::core::ffi::c_int;
                while i < Ng {
                    'port_c_scope_4975: {
                        G = i as ::core::ffi::c_double * G0;
                        sumr = 0.0f64;
                        sumi = 0.0f64;
                        'port_c_scope_4979: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Ng {
                                'port_c_scope_5001: {
                                    x1 = xmin + j as ::core::ffi::c_double * dx;
                                    sumr += cos(G * x1) * phi2(x1, L);
                                    sumi -= sin(G * x1) * phi2(x1, L);
                                }
                                j += 1;
                            }
                        }
                        rphi2_G[i as usize] = sumr;
                        iphi2_G[i as usize] = sumi;
                    }
                    i += 1;
                }
            }
            'port_c_scope_4508: {
                p = 0 as ::core::ffi::c_int;
                while p < Ng {
                    'port_c_scope_4665: {
                        'port_c_scope_4666: {
                            i = 0 as ::core::ffi::c_int;
                            while i < Ng {
                                'port_c_scope_4768: {
                                    x2 = xmin + i as ::core::ffi::c_double * dx;
                                    sumr = 0.0f64;
                                    sumi = 0.0f64;
                                    'port_c_scope_4772: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < Ng {
                                            'port_c_scope_4794: {
                                                l = p - j;
                                                if l < 0 as ::core::ffi::c_int {
                                                    l = l + Ng;
                                                } else if Ng <= l {
                                                    l = l - Ng;
                                                }
                                                Gq = j as ::core::ffi::c_double * G0;
                                                sumr += (cos(Gq * x2) * rphi2_G[l as usize]
                                                    + sin(Gq * x2) * iphi2_G[l as usize])
                                                    * exp(-a * Gq);
                                                sumi += (cos(Gq * x2) * iphi2_G[l as usize]
                                                    - sin(Gq * x2) * rphi2_G[l as usize])
                                                    * exp(-a * Gq);
                                            }
                                            j += 1;
                                        }
                                    }
                                    rA[i as usize] = sumr;
                                    iA[i as usize] = sumi;
                                }
                                i += 1;
                            }
                        }
                        sumr = 0.0f64;
                        sumi = 0.0f64;
                        'port_c_scope_4669: {
                            i = 0 as ::core::ffi::c_int;
                            while i < Ng {
                                'port_c_scope_4704: {
                                    x2 = xmin + i as ::core::ffi::c_double * dx;
                                    sumr += phi1(x2, L) * rA[i as usize];
                                    sumi += phi1(x2, L) * iA[i as usize];
                                }
                                i += 1;
                            }
                        }
                        rB[p as usize] = sumr * PI / Ng as ::core::ffi::c_double;
                        iB[p as usize] = sumi * PI / Ng as ::core::ffi::c_double;
                    }
                    p += 1;
                }
            }
            'port_c_scope_4509: {
                i = 0 as ::core::ffi::c_int;
                while i < Ng {
                    'port_c_scope_4513: {
                        x1 = xmin + i as ::core::ffi::c_double * dx;
                        sumr = 0.0f64;
                        sumi = 0.0f64;
                        'port_c_scope_4517: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Ng {
                                'port_c_scope_4551: {
                                    G = j as ::core::ffi::c_double * G0;
                                    sumr +=
                                        cos(G * x1) * rB[j as usize] - sin(G * x1) * iB[j as usize];
                                    sumi +=
                                        cos(G * x1) * iB[j as usize] + sin(G * x1) * rB[j as usize];
                                }
                                j += 1;
                            }
                        }
                        sumr = sumr / Ng as ::core::ffi::c_double;
                        sumi = sumi / Ng as ::core::ffi::c_double;
                        printf(
                            b"ABC3 %15.12f %15.12f %15.12f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            x1,
                            sumr,
                            sumi,
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    if method == 5 as ::core::ffi::c_int {
        'port_c_scope_3666: {
            'port_c_scope_3667: {
                i = 0 as ::core::ffi::c_int;
                while i < Ng {
                    'port_c_scope_4367: {
                        G = i as ::core::ffi::c_double * G0;
                        sumr = 0.0f64;
                        sumi = 0.0f64;
                        'port_c_scope_4371: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Ng {
                                'port_c_scope_4420: {
                                    x1 = xmin + j as ::core::ffi::c_double * dx;
                                    sumr += cos(G * x1) * phi2(x1, L);
                                    sumi -= sin(G * x1) * phi2(x1, L);
                                }
                                j += 1;
                            }
                        }
                        if i < Ng / 5 as ::core::ffi::c_int {
                            'port_c_scope_4374: {
                                rphi2_G[i as usize] = sumr;
                                iphi2_G[i as usize] = sumi;
                            }
                        } else {
                            'port_c_scope_4375: {
                                rphi2_G[i as usize] = 0.0f64;
                                iphi2_G[i as usize] = 0.0f64;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if 1 as ::core::ffi::c_int != 0 {
                'port_c_scope_4199: {
                    'port_c_scope_4200: {
                        i = 0 as ::core::ffi::c_int;
                        while i < Ng {
                            'port_c_scope_4204: {
                                x2 = xmin + i as ::core::ffi::c_double * dx;
                                sumr = 0.0f64;
                                sumi = 0.0f64;
                                'port_c_scope_4208: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < Ng {
                                        'port_c_scope_4230: {
                                            G = j as ::core::ffi::c_double * G0;
                                            sumr += (cos(G * x2) * rphi2_G[j as usize]
                                                - sin(G * x2) * iphi2_G[j as usize])
                                                * exp(a * G);
                                            sumi += (cos(G * x2) * iphi2_G[j as usize]
                                                + sin(G * x2) * rphi2_G[j as usize])
                                                * exp(a * G);
                                        }
                                        j += 1;
                                    }
                                }
                                rA[i as usize] = sumr;
                                iA[i as usize] = sumi;
                            }
                            i += 1;
                        }
                    }
                }
            }
            if 0 as ::core::ffi::c_int != 0 {
                'port_c_scope_4024: {
                    'port_c_scope_4025: {
                        i = 0 as ::core::ffi::c_int;
                        while i < Ng {
                            'port_c_scope_4029: {
                                x2 = xmin + i as ::core::ffi::c_double * dx;
                                sumr = 0.0f64;
                                sumi = 0.0f64;
                                'port_c_scope_4033: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < Ng {
                                        'port_c_scope_4055: {
                                            G = j as ::core::ffi::c_double * G0;
                                            sumr += (cos(G * x2) * rphi2_G[j as usize]
                                                + sin(G * x2) * -iphi2_G[j as usize])
                                                * exp(-a * G);
                                            sumi += (cos(G * x2) * -iphi2_G[j as usize]
                                                - sin(G * x2) * rphi2_G[j as usize])
                                                * exp(-a * G);
                                        }
                                        j += 1;
                                    }
                                }
                                rA[i as usize] = sumr;
                                iA[i as usize] = sumi;
                            }
                            i += 1;
                        }
                    }
                }
            }
            'port_c_scope_3670: {
                i = 0 as ::core::ffi::c_int;
                while i < Ng {
                    'port_c_scope_3842: {
                        G = i as ::core::ffi::c_double * G0;
                        sumr = 0.0f64;
                        sumi = 0.0f64;
                        'port_c_scope_3846: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Ng {
                                'port_c_scope_3889: {
                                    x2 = xmin + j as ::core::ffi::c_double * dx;
                                    sumr += (cos(G * x2) * rA[j as usize]
                                        + sin(G * x2) * iA[j as usize])
                                        * phi1(x2, L);
                                    sumi += (cos(G * x2) * iA[j as usize]
                                        - sin(G * x2) * rA[j as usize])
                                        * phi1(x2, L);
                                }
                                j += 1;
                            }
                        }
                        rB[i as usize] = sumr * exp(-a * G);
                        iB[i as usize] = sumi * exp(-a * G);
                    }
                    i += 1;
                }
            }
            'port_c_scope_3671: {
                i = 0 as ::core::ffi::c_int;
                while i < Ng {
                    'port_c_scope_3675: {
                        x1 = xmin + i as ::core::ffi::c_double * dx;
                        sumr = 0.0f64;
                        sumi = 0.0f64;
                        'port_c_scope_3679: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Ng {
                                'port_c_scope_3719: {
                                    G = j as ::core::ffi::c_double * G0;
                                    sumr +=
                                        cos(G * x1) * rB[j as usize] - sin(G * x1) * iB[j as usize];
                                    sumi +=
                                        cos(G * x1) * iB[j as usize] + sin(G * x1) * rB[j as usize];
                                }
                                j += 1;
                            }
                        }
                        sumr = sumr / Ng as ::core::ffi::c_double;
                        sumi = sumi / Ng as ::core::ffi::c_double;
                        printf(
                            b"ABC3 %15.12f %15.12f %15.12f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            x1,
                            sumr,
                            sumi,
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    exit(0 as ::core::ffi::c_int);
}
pub unsafe extern "C" fn phi1(
    mut x: ::core::ffi::c_double,
    mut L: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    return sin(1.0f64 * x / L * 2.0f64 * PI) + cos(4.0f64 * x / L * 2.0f64 * PI)
        - cos(8.0f64 * x / L * 2.0f64 * PI);
}
pub unsafe extern "C" fn phi2(
    mut x: ::core::ffi::c_double,
    mut L: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    return sin(5.0f64 * x / L * 2.0f64 * PI) - cos(2.0f64 * x / L * 2.0f64 * PI)
        + cos(2.0f64 * x / L * 2.0f64 * PI) * sin(4.0f64 * x / L * 2.0f64 * PI);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
