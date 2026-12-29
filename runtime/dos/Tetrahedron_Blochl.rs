// Original source: source/Tetrahedron_Blochl.c.

#![allow(clippy::missing_safety_doc)]
#[no_mangle]
pub unsafe extern "C" fn OrderE0(mut e: *mut ::core::ffi::c_double, mut n: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut t: ::core::ffi::c_double = 0.;
    'port_c_scope_695: {
        i = 0 as ::core::ffi::c_int;
        while i < n - 1 as ::core::ffi::c_int {
            'port_c_scope_699: {
                'port_c_scope_700: {
                    j = i;
                    while j < n {
                        'port_c_scope_704: {
                            if *e.offset(j as isize) < *e.offset(i as isize) {
                                'port_c_scope_707: {
                                    t = *e.offset(j as isize);
                                    *e.offset(j as isize) = *e.offset(i as isize);
                                    *e.offset(i as isize) = t;
                                }
                            }
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn OrderE(
    mut e: *mut ::core::ffi::c_double,
    mut a: *mut ::core::ffi::c_double,
    mut n: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut t: ::core::ffi::c_double = 0.;
    'port_c_scope_782: {
        i = 0 as ::core::ffi::c_int;
        while i < n - 1 as ::core::ffi::c_int {
            'port_c_scope_786: {
                'port_c_scope_787: {
                    j = i;
                    while j < n {
                        'port_c_scope_791: {
                            if *e.offset(j as isize) < *e.offset(i as isize) {
                                'port_c_scope_794: {
                                    t = *e.offset(j as isize);
                                    *e.offset(j as isize) = *e.offset(i as isize);
                                    *e.offset(i as isize) = t;
                                    t = *a.offset(j as isize);
                                    *a.offset(j as isize) = *a.offset(i as isize);
                                    *a.offset(i as isize) = t;
                                }
                            }
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn ATM_Dos(
    mut et: *mut ::core::ffi::c_double,
    mut e: *mut ::core::ffi::c_double,
    mut dos: *mut ::core::ffi::c_double,
) {
    let mut e21: ::core::ffi::c_double = 0.;
    let mut e31: ::core::ffi::c_double = 0.;
    let mut e32: ::core::ffi::c_double = 0.;
    let mut e41: ::core::ffi::c_double = 0.;
    let mut e42: ::core::ffi::c_double = 0.;
    let mut e43: ::core::ffi::c_double = 0.;
    let mut e1: ::core::ffi::c_double = 0.;
    let mut e2: ::core::ffi::c_double = 0.;
    let mut e4: ::core::ffi::c_double = 0.;
    et = et.wrapping_sub(1);
    e21 = *et.wrapping_add(2) - *et.wrapping_add(1);
    e31 = *et.wrapping_add(3) - *et.wrapping_add(1);
    e32 = *et.wrapping_add(3) - *et.wrapping_add(2);
    e41 = *et.wrapping_add(4) - *et.wrapping_add(1);
    e42 = *et.wrapping_add(4) - *et.wrapping_add(2);
    e43 = *et.wrapping_add(4) - *et.wrapping_add(3);
    if *e < *et.wrapping_add(1) {
        'port_c_scope_909: {
            *dos = 0.0f64;
        }
    } else if *e > *et.wrapping_add(1) && *e < *et.wrapping_add(2) {
        'port_c_scope_912: {
            e1 = *e - *et.wrapping_add(1);
            *dos = 3.0f64 * e1 * e1 / (e21 * e31 * e41);
        }
    } else if *e > *et.wrapping_add(2) && *e < *et.wrapping_add(3) {
        'port_c_scope_915: {
            e2 = *e - *et.wrapping_add(2);
            *dos = (e21 * 3.0f64 + e2 * 6.0f64 - (e31 + e42) * 3.0f64 * e2 * e2 / (e32 * e42))
                / (e31 * e41);
        }
    } else if *e > *et.wrapping_add(3) && *e < *et.wrapping_add(4) {
        'port_c_scope_918: {
            e4 = *et.wrapping_add(4) - *e;
            *dos = 3.0f64 * e4 * e4 / (e41 * e42 * e43);
        }
    } else if *e > *et.wrapping_add(4) {
        'port_c_scope_921: {
            *dos = 0.0f64;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ATM_Spectrum(
    mut et: *mut ::core::ffi::c_double,
    mut at: *mut ::core::ffi::c_double,
    mut e: *mut ::core::ffi::c_double,
    mut spectrum: *mut ::core::ffi::c_double,
) {
    let mut a21: ::core::ffi::c_double = 0.;
    let mut a31: ::core::ffi::c_double = 0.;
    let mut a32: ::core::ffi::c_double = 0.;
    let mut a41: ::core::ffi::c_double = 0.;
    let mut e21: ::core::ffi::c_double = 0.;
    let mut e31: ::core::ffi::c_double = 0.;
    let mut e32: ::core::ffi::c_double = 0.;
    let mut e41: ::core::ffi::c_double = 0.;
    let mut e42: ::core::ffi::c_double = 0.;
    let mut e43: ::core::ffi::c_double = 0.;
    let mut a42: ::core::ffi::c_double = 0.;
    let mut a43: ::core::ffi::c_double = 0.;
    let mut dos: ::core::ffi::c_double = 0.;
    at = at.wrapping_sub(1);
    ATM_Dos(et, e, &raw mut dos);
    et = et.wrapping_sub(1);
    e21 = *et.wrapping_add(2) - *et.wrapping_add(1);
    e31 = *et.wrapping_add(3) - *et.wrapping_add(1);
    e32 = *et.wrapping_add(3) - *et.wrapping_add(2);
    e41 = *et.wrapping_add(4) - *et.wrapping_add(1);
    e42 = *et.wrapping_add(4) - *et.wrapping_add(2);
    e43 = *et.wrapping_add(4) - *et.wrapping_add(3);
    a21 = *at.wrapping_add(2) - *at.wrapping_add(1);
    a31 = *at.wrapping_add(3) - *at.wrapping_add(1);
    a32 = *at.wrapping_add(3) - *at.wrapping_add(2);
    a41 = *at.wrapping_add(4) - *at.wrapping_add(1);
    a42 = *at.wrapping_add(4) - *at.wrapping_add(2);
    a43 = *at.wrapping_add(4) - *at.wrapping_add(3);
    if *e < *et.wrapping_add(1) {
        'port_c_scope_1260: {
            *spectrum = 0.0f64;
        }
    } else if *e > *et.wrapping_add(1) && *e < *et.wrapping_add(2) {
        'port_c_scope_1263: {
            *spectrum = dos
                * (*at.wrapping_add(1)
                    + (*e - *et.wrapping_add(1))
                        * 0.33333333333333331f64
                        * (a21 / e21 + a31 / e31 + a41 / e41));
        }
    } else if *e > *et.wrapping_add(2) && *e < *et.wrapping_add(3) {
        'port_c_scope_1266: {
            *spectrum = dos
                * (*at.wrapping_add(1)
                    + (a21 + e21 * a31 / e31 + e21 * a41 / e41)
                        * 0.33333333333333331f64
                        * (*et.wrapping_add(3) - *e)
                        / e32
                    + (*at.wrapping_add(4)
                        - *at.wrapping_add(1)
                        - (e43 * a41 / e41 + e43 * a42 / e42 + a43) * 0.33333333333333331f64)
                        * (*e - *et.wrapping_add(2))
                        / e32);
        }
    } else if *e > *et.wrapping_add(3) && *e < *et.wrapping_add(4) {
        'port_c_scope_1269: {
            *spectrum = dos
                * (*at.wrapping_add(4)
                    + (*e - *et.wrapping_add(4))
                        * 0.33333333333333331f64
                        * (a41 / e41 + a42 / e42 + a43 / e43));
        }
    } else if *e > *et.wrapping_add(4) {
        'port_c_scope_1272: {
            *spectrum = 0.0f64;
        }
    }
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
