// Original source: source/PhiF.c.
// /**********************************************************************
//   PhiF.c:
//
//     PhiF.c is a subroutine to calculate the value of a radial function
//     at R.
//
//   Log of PhiF.c:
//
//      7/Apr/2004  Released by T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
#[no_mangle]
pub unsafe extern "C" fn PhiF(
    mut R: ::core::ffi::c_double,
    mut phi0: *mut ::core::ffi::c_double,
    mut MRV: *mut ::core::ffi::c_double,
    mut Grid_Num: ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut mp_min: ::core::ffi::c_int = 0;
    let mut mp_max: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut h1: ::core::ffi::c_double = 0.;
    let mut h2: ::core::ffi::c_double = 0.;
    let mut h3: ::core::ffi::c_double = 0.;
    let mut f1: ::core::ffi::c_double = 0.;
    let mut f2: ::core::ffi::c_double = 0.;
    let mut f3: ::core::ffi::c_double = 0.;
    let mut f4: ::core::ffi::c_double = 0.;
    let mut g1: ::core::ffi::c_double = 0.;
    let mut g2: ::core::ffi::c_double = 0.;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut y2: ::core::ffi::c_double = 0.;
    let mut f: ::core::ffi::c_double = 0.;
    let mut df: ::core::ffi::c_double = 0.;
    let mut a: ::core::ffi::c_double = 0.;
    let mut b: ::core::ffi::c_double = 0.;
    let mut rm: ::core::ffi::c_double = 0.;
    let mut y12: ::core::ffi::c_double = 0.;
    let mut y22: ::core::ffi::c_double = 0.;
    let mut result: ::core::ffi::c_double = 0.;
    mp_min = 0 as ::core::ffi::c_int;
    mp_max = Grid_Num - 1 as ::core::ffi::c_int;
    po = 0 as ::core::ffi::c_int;
    if *MRV.offset((Grid_Num - 1 as ::core::ffi::c_int) as isize) < R {
        'port_c_scope_421: {
            result = 0.0f64;
            po = 1 as ::core::ffi::c_int;
        }
    } else if R < *MRV.offset(0 as ::core::ffi::c_int as isize) {
        'port_c_scope_424: {
            po = 1 as ::core::ffi::c_int;
            m = 4 as ::core::ffi::c_int;
            rm = *MRV.offset(m as isize);
            h1 = *MRV.offset((m - 1 as ::core::ffi::c_int) as isize)
                - *MRV.offset((m - 2 as ::core::ffi::c_int) as isize);
            h2 = *MRV.offset(m as isize) - *MRV.offset((m - 1 as ::core::ffi::c_int) as isize);
            h3 = *MRV.offset((m + 1 as ::core::ffi::c_int) as isize) - *MRV.offset(m as isize);
            f1 = *phi0.offset((m - 2 as ::core::ffi::c_int) as isize);
            f2 = *phi0.offset((m - 1 as ::core::ffi::c_int) as isize);
            f3 = *phi0.offset(m as isize);
            f4 = *phi0.offset((m + 1 as ::core::ffi::c_int) as isize);
            g1 = ((f3 - f2) * h1 / h2 + (f2 - f1) * h2 / h1) / (h1 + h2);
            g2 = ((f4 - f3) * h2 / h3 + (f3 - f2) * h3 / h2) / (h2 + h3);
            x1 = rm - *MRV.offset((m - 1 as ::core::ffi::c_int) as isize);
            x2 = rm - *MRV.offset(m as isize);
            y1 = x1 / h2;
            y2 = x2 / h2;
            y12 = y1 * y1;
            y22 = y2 * y2;
            f = y22 * (3.0f64 * f2 + h2 * g1 + (2.0f64 * f2 + h2 * g1) * y2)
                + y12 * (3.0f64 * f3 - h2 * g2 - (2.0f64 * f3 - h2 * g2) * y1);
            df = 2.0f64 * y2 / h2 * (3.0f64 * f2 + h2 * g1 + (2.0f64 * f2 + h2 * g1) * y2)
                + y22 * (2.0f64 * f2 + h2 * g1) / h2
                + 2.0f64 * y1 / h2 * (3.0f64 * f3 - h2 * g2 - (2.0f64 * f3 - h2 * g2) * y1)
                - y12 * (2.0f64 * f3 - h2 * g2) / h2;
            a = 0.5f64 * df / rm;
            b = f - a * rm * rm;
            result = a * R * R + b;
        }
    } else {
        'port_c_scope_425: {
            loop {
                'port_c_scope_455: {
                    m = (mp_min + mp_max) / 2 as ::core::ffi::c_int;
                    if *MRV.offset(m as isize) < R {
                        mp_min = m;
                    } else {
                        mp_max = m;
                    }
                }
                if !(mp_max - mp_min != 1 as ::core::ffi::c_int) {
                    break;
                }
            }
            m = mp_max;
            if m < 2 as ::core::ffi::c_int {
                m = 2 as ::core::ffi::c_int;
            } else if Grid_Num <= m {
                m = Grid_Num - 2 as ::core::ffi::c_int;
            }
        }
    }
    if po == 0 as ::core::ffi::c_int {
        'port_c_scope_69: {
            h1 = *MRV.offset((m - 1 as ::core::ffi::c_int) as isize)
                - *MRV.offset((m - 2 as ::core::ffi::c_int) as isize);
            h2 = *MRV.offset(m as isize) - *MRV.offset((m - 1 as ::core::ffi::c_int) as isize);
            h3 = *MRV.offset((m + 1 as ::core::ffi::c_int) as isize) - *MRV.offset(m as isize);
            f1 = *phi0.offset((m - 2 as ::core::ffi::c_int) as isize);
            f2 = *phi0.offset((m - 1 as ::core::ffi::c_int) as isize);
            f3 = *phi0.offset(m as isize);
            f4 = *phi0.offset((m + 1 as ::core::ffi::c_int) as isize);
            if m == 1 as ::core::ffi::c_int {
                'port_c_scope_306: {
                    h1 = -(h2 + h3);
                    f1 = f4;
                }
            }
            if m == Grid_Num - 1 as ::core::ffi::c_int {
                'port_c_scope_282: {
                    h3 = -(h1 + h2);
                    f4 = f1;
                }
            }
            g1 = ((f3 - f2) * h1 / h2 + (f2 - f1) * h2 / h1) / (h1 + h2);
            g2 = ((f4 - f3) * h2 / h3 + (f3 - f2) * h3 / h2) / (h2 + h3);
            x1 = R - *MRV.offset((m - 1 as ::core::ffi::c_int) as isize);
            x2 = R - *MRV.offset(m as isize);
            y1 = x1 / h2;
            y2 = x2 / h2;
            f = y2 * y2 * (3.0f64 * f2 + h2 * g1 + (2.0f64 * f2 + h2 * g1) * y2)
                + y1 * y1 * (3.0f64 * f3 - h2 * g2 - (2.0f64 * f3 - h2 * g2) * y1);
            result = f;
        }
    }
    return result;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
