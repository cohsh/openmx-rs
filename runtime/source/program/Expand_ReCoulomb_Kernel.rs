// Original source: source/Expand_ReCoulomb_Kernel.c.
// /**********************************************************************
//   Exnapnd_ReCoulomb_Kernel.c:
//
//    Exnapnd_ReCoulomb_Kernel.c is a subroutine to expand the reciprocal
//    Coulomb kernel into a separable form of \sum_{i} \lambda_i A_i(G1)B_i{G2}.
//
//   Log of Exnapnd_ReCoulomb_Kernel.c:
//
//    10/Feb./2024  Released by T.Ozaki
//
// ***********************************************************************/
//
// The original translation unit does not compile in the reference version
// (GCC: 6 errors): Yukawa_Exponent_Rec_Coulomb, SVals_Rec_Coulomb,
// SVecs_Rec_Coulomb and xg are declared nowhere (openmx_common.h declares
// SVals_Coulomb, SVecs_U_Coulomb and SVecs_V_Coulomb instead), and
// Approximate_ReCoulomb_Kernel declares qmin both as int and as double. No
// original caller exists. Only the test feature "port-test-rec-coulomb"
// compiles this module. The fixture supplies the missing objects with the
// types implied by their use, including storage for Ng1 doubles at xg.
#![allow(clippy::missing_safety_doc)]
extern "C" {
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn Eigen_lapack3(
        a: *mut ::core::ffi::c_double,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EVmax: ::core::ffi::c_int,
    );
    fn qsort_double_int2(
        n: ::core::ffi::c_long,
        a: *mut ::core::ffi::c_double,
        b: *mut ::core::ffi::c_int,
    );
    fn Port_rec_observe(
        Ng1: ::core::ffi::c_int,
        Nrank: ::core::ffi::c_int,
        Ndim: ::core::ffi::c_int,
        qmin: ::core::ffi::c_double,
        qmax: ::core::ffi::c_double,
        dq: ::core::ffi::c_double,
        c: ::core::ffi::c_double,
        i: ::core::ffi::c_int,
        i1: ::core::ffi::c_int,
        j1: ::core::ffi::c_int,
        k1: ::core::ffi::c_int,
        i2: ::core::ffi::c_int,
        j2: ::core::ffi::c_int,
        k2: ::core::ffi::c_int,
    );
}
pub type size_t = usize;

unsafe fn port_rec_parameters(port_qmin_int: i32) -> (i32, i32, i32, f64, f64, f64, f64) {
    let Ng1 = CGlobals::Ng1_Rec_Coulomb;
    let Nrank = CGlobals::Nrank_Rec_Coulomb;
    if Ng1 <= 1 || Ng1 > ::core::ffi::c_int::MAX / Ng1 / Ng1 {
        exit(1);
    }
    let Ndim = Ng1 * Ng1 * Ng1;
    let qmin = CGlobals::xmin_Rec_Coulomb;
    let qmin = match port_qmin_int {
        0 => qmin,
        1 if (i32::MIN as f64..=i32::MAX as f64).contains(&qmin.trunc()) => {
            qmin as ::core::ffi::c_int as ::core::ffi::c_double
        }
        _ => exit(1),
    };
    let qmax = CGlobals::xmax_Rec_Coulomb;
    let dq = (qmax - qmin) / (Ng1 - 1) as ::core::ffi::c_double;
    let c = CGlobals::Yukawa_Exponent_Rec_Coulomb;
    (Ng1, Nrank, Ndim, qmin, qmax, dq, c)
}

#[no_mangle]
#[allow(unreachable_code)]
pub unsafe extern "C" fn Exnapnd_ReCoulomb_Kernel() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut j2: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut jun_sv: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut x1: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut z1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut y2: ::core::ffi::c_double = 0.;
    let mut z2: ::core::ffi::c_double = 0.;
    let mut anal: ::core::ffi::c_double = 0.;
    let mut q: ::core::ffi::c_double = 0.;
    let mut sx: ::core::ffi::c_double = 0.;
    let mut sy: ::core::ffi::c_double = 0.;
    let mut sz: ::core::ffi::c_double = 0.;
    let mut max_diff: ::core::ffi::c_double = 0.;
    let mut tensor: ::core::ffi::c_double = 0.;
    let mut A: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut xgrid: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    /* set parameters */
    let (Ng1, Nrank, Ndim, qmin, qmax, dq, c) = port_rec_parameters(0);
    /* allocation of arrays */
    xgrid = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Ng1 as size_t),
    ) as *mut ::core::ffi::c_double;
    A = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Ndim as size_t)
            .wrapping_mul(Ndim as size_t),
    ) as *mut ::core::ffi::c_double;
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Ndim as size_t),
    ) as *mut ::core::ffi::c_double;
    jun_sv = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(Ndim as size_t),
    ) as *mut ::core::ffi::c_int;
    /* set xgrid */
    i1 = 0 as ::core::ffi::c_int;
    while i1 < Ng1 {
        *xgrid.offset(i1 as isize) = dq * i1 as ::core::ffi::c_double;
        if 0.50f64 * qmax <= *xgrid.offset(i1 as isize) {
            *xgrid.offset(i1 as isize) = *xgrid.offset(i1 as isize) - qmax;
        }
        i1 += 1;
    }
    /* construct the matrix by the discretization of 1/(|r1+r2|^2 + c) */
    n = 0 as ::core::ffi::c_int;
    i1 = 0 as ::core::ffi::c_int;
    while i1 < Ng1 {
        x1 = *xgrid.offset(i1 as isize);
        j1 = 0 as ::core::ffi::c_int;
        while j1 < Ng1 {
            y1 = *xgrid.offset(j1 as isize);
            k1 = 0 as ::core::ffi::c_int;
            while k1 < Ng1 {
                z1 = *xgrid.offset(k1 as isize);
                m = 0 as ::core::ffi::c_int;
                i2 = 0 as ::core::ffi::c_int;
                while i2 < Ng1 {
                    x2 = *xgrid.offset(i2 as isize);
                    sx = x1 + x2;
                    j2 = 0 as ::core::ffi::c_int;
                    while j2 < Ng1 {
                        y2 = *xgrid.offset(j2 as isize);
                        sy = y1 + y2;
                        k2 = 0 as ::core::ffi::c_int;
                        while k2 < Ng1 {
                            z2 = *xgrid.offset(k2 as isize);
                            sz = z1 + z2;
                            *A.offset((m * Ndim + n) as isize) =
                                1.0f64 / (sx * sx + sy * sy + sz * sz + c);
                            m += 1;
                            k2 += 1;
                        }
                        j2 += 1;
                    }
                    i2 += 1;
                }
                n += 1;
                k1 += 1;
            }
            j1 += 1;
        }
        i1 += 1;
    }
    /* singular value decomposition (SVD) of A */
    Eigen_lapack3(A, ko, Ndim, Ndim);
    i = 0 as ::core::ffi::c_int;
    while i < Ndim {
        *CGlobals::SVals_Rec_Coulomb.offset(i as isize) = fabs(*ko.offset(i as isize));
        *jun_sv.offset(i as isize) = i;
        i += 1;
    }
    qsort_double_int2(
        Ndim as ::core::ffi::c_long,
        CGlobals::SVals_Rec_Coulomb,
        jun_sv,
    );
    i = 0 as ::core::ffi::c_int;
    while i < Ndim {
        printf(
            b"ABC1 i=%2d sv=%15.12f jun=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
            i,
            *CGlobals::SVals_Rec_Coulomb.offset(i as isize),
            *jun_sv.offset(i as isize),
        );
        i += 1;
    }
    /* the sign is attached to the singular value */
    i = 0 as ::core::ffi::c_int;
    while i < Ndim {
        k = *jun_sv.offset(i as isize);
        *CGlobals::SVals_Rec_Coulomb.offset(i as isize) = *ko.offset(k as isize);
        i += 1;
    }
    /* store singular vectors */
    i = 0 as ::core::ffi::c_int;
    while i < Nrank {
        k = *jun_sv.offset(i as isize);
        j = 0 as ::core::ffi::c_int;
        while j < Ndim {
            *(*CGlobals::SVecs_Rec_Coulomb.offset(i as isize)).offset(j as isize) =
                *A.offset((k * Ndim + j) as isize);
            j += 1;
        }
        i += 1;
    }
    /* check the accuracy of the approximation */
    max_diff = -1.0f64;
    m = 0 as ::core::ffi::c_int;
    i1 = 0 as ::core::ffi::c_int;
    while i1 < Ng1 {
        x1 = *xgrid.offset(i1 as isize);
        j1 = 0 as ::core::ffi::c_int;
        while j1 < Ng1 {
            y1 = *xgrid.offset(j1 as isize);
            k1 = 0 as ::core::ffi::c_int;
            while k1 < Ng1 {
                z1 = *xgrid.offset(k1 as isize);
                n = 0 as ::core::ffi::c_int;
                i2 = 0 as ::core::ffi::c_int;
                while i2 < Ng1 {
                    x2 = *xgrid.offset(i2 as isize);
                    sx = x1 + x2;
                    j2 = 0 as ::core::ffi::c_int;
                    while j2 < Ng1 {
                        y2 = *xgrid.offset(j2 as isize);
                        sy = y1 + y2;
                        k2 = 0 as ::core::ffi::c_int;
                        while k2 < Ng1 {
                            z2 = *xgrid.offset(k2 as isize);
                            sz = z1 + z2;
                            anal = 1.0f64 / (sx * sx + sy * sy + sz * sz + c);
                            tensor = 0.0f64;
                            p = 0 as ::core::ffi::c_int;
                            while p < Nrank {
                                tensor += *CGlobals::SVals_Rec_Coulomb.offset(p as isize)
                                    * *(*CGlobals::SVecs_Rec_Coulomb.offset(p as isize))
                                        .offset(m as isize)
                                    * *(*CGlobals::SVecs_Rec_Coulomb.offset(p as isize))
                                        .offset(n as isize);
                                p += 1;
                            }
                            if max_diff < fabs(anal - tensor) {
                                max_diff = fabs(anal - tensor);
                            }
                            n += 1;
                            k2 += 1;
                        }
                        j2 += 1;
                    }
                    i2 += 1;
                }
                m += 1;
                k1 += 1;
            }
            j1 += 1;
        }
        i1 += 1;
    }
    printf(
        b"Nrank=%2d max_diff=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Nrank,
        max_diff,
    );
    MPI_Finalize();
    exit(0 as ::core::ffi::c_int);
    /* freeing of arrays */
    free(xgrid as *mut ::core::ffi::c_void);
    free(A as *mut ::core::ffi::c_void);
    free(ko as *mut ::core::ffi::c_void);
    free(jun_sv as *mut ::core::ffi::c_void);
}

// The original declares a double result but ends without a return statement.
// Both test candidates use void and observe the final locals. Mode 0 keeps
// the double declaration of qmin, mode 1 keeps the int declaration.
#[no_mangle]
pub unsafe extern "C" fn Approximate_ReCoulomb_Kernel(
    x1: ::core::ffi::c_double,
    y1: ::core::ffi::c_double,
    z1: ::core::ffi::c_double,
    x2: ::core::ffi::c_double,
    y2: ::core::ffi::c_double,
    z2: ::core::ffi::c_double,
) {
    let (Ng1, Nrank, Ndim, qmin, qmax, dq, c) = port_rec_parameters(CGlobals::Port_rec_qmin_int);
    let xg = CGlobals::xg;
    if xg.is_null() || !dq.is_finite() || dq <= 0.0 {
        exit(1);
    }
    let mut i1 = 0;
    while i1 < Ng1 {
        *xg.offset(i1 as isize) = dq * i1 as ::core::ffi::c_double;
        i1 += 1;
    }

    // Preserve all six full scans, including the final value of i. Outside
    // the half-open grid the original supplies no valid index to observe.
    let mut i = 0;
    let mut port_find = |port_coordinate: ::core::ffi::c_double| {
        let mut port_index = None;
        i = 0;
        while i < Ng1 {
            if dq * i as ::core::ffi::c_double <= port_coordinate
                && port_coordinate < dq * (i + 1) as ::core::ffi::c_double
            {
                port_index = Some(i);
            }
            i += 1;
        }
        port_index.unwrap_or_else(|| exit(1))
    };
    i1 = port_find(x1);
    let j1 = port_find(y1);
    let k1 = port_find(z1);
    let i2 = port_find(x2);
    let j2 = port_find(y2);
    let k2 = port_find(z2);
    Port_rec_observe(
        Ng1, Nrank, Ndim, qmin, qmax, dq, c, i, i1, j1, k1, i2, j2, k2,
    );
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    unsafe extern "C" {
        pub(super) static mut Nrank_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ng1_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    // Undeclared in the reference; external objects with the types of their
    // use, defined only by the test that compiles this unit.
    unsafe extern "C" {
        pub(super) static mut xg: *mut ::core::ffi::c_double;
        pub(super) static mut Port_rec_qmin_int: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_Exponent_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVals_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_Rec_Coulomb: *mut *mut ::core::ffi::c_double;
    }
}
