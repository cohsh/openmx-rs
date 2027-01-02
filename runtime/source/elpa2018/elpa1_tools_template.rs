// Original notice from elpa-2018.05.001/elpa1_tools_template.F90:
// !    This file is part of ELPA.
// !
// !    The ELPA library was originally created by the ELPA consortium,
// !    consisting of the following organizations:
// !
// !    - Max Planck Computing and Data Facility (MPCDF), formerly known as
// !      Rechenzentrum Garching der Max-Planck-Gesellschaft (RZG),
// !    - Bergische Universität Wuppertal, Lehrstuhl für angewandte
// !      Informatik,
// !    - Technische Universität München, Lehrstuhl für Informatik mit
// !      Schwerpunkt Wissenschaftliches Rechnen ,
// !    - Fritz-Haber-Institut, Berlin, Abt. Theorie,
// !    - Max-Plack-Institut für Mathematik in den Naturwissenschaften,
// !      Leipzig, Abt. Komplexe Strukutren in Biologie und Kognition,
// !      and
// !    - IBM Deutschland GmbH
// !
// !    This particular source code file contains additions, changes and
// !    enhancements authored by Intel Corporation which is not part of
// !    the ELPA consortium.
// !
// !    More information can be found here:
// !    http://elpa.mpcdf.mpg.de/
// !
// !    ELPA is free software: you can redistribute it and/or modify
// !    it under the terms of the version 3 of the license of the
// !    GNU Lesser General Public License as published by the Free
// !    Software Foundation.
// !
// !    ELPA is distributed in the hope that it will be useful,
// !    but WITHOUT ANY WARRANTY; without even the implied warranty of
// !    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// !    GNU Lesser General Public License for more details.
// !
// !    You should have received a copy of the GNU Lesser General Public License
// !    along with ELPA.  If not, see <http://www.gnu.org/licenses/>
// !
// !    ELPA reflects a substantial effort on the part of the original
// !    ELPA consortium, and we ask you to respect the spirit of the
// !    license that we chose: i.e., please contribute any changes you
// !    may have back to the original ELPA library distribution, and keep
// !    any derivatives of ELPA under the same license that we chose for
// !    the original distribution, the GNU Lesser General Public License.
// !
// !
// ! ELPA1 -- Faster replacements for ScaLAPACK symmetric eigenvalue routines
// !
// ! Copyright of the original code rests with the authors inside the ELPA
// ! consortium. The copyright of any additional modifications shall rest
// ! with their original authors, but shall adhere to the licensing terms
// ! distributed along with the original code in the file "COPYING".
//! Bundled ELPA elpa1_tools_template.F90, real and complex double branches,
//! see the ELPA terms in NOTICE.md. Copyright: the original ELPA consortium; see the original COPYING.
#![allow(non_snake_case, clippy::assign_op_pattern)]

// The double-precision operations also occur in elpa1.f90. Its entry points
// take just the numerical arguments. The 2018 interfaces add obj and, for
// Householder transformations, wantDebug. Neither changes these operations.
pub fn v_add_s_double(obj: i32, v: &mut [f64], n: i32, s: f64) {
    let _ = obj;
    v_add_s(v, n, s);
}

pub(crate) fn v_add_s(v: &mut [f64], n: i32, s: f64) {
    for Port_r in 1..=n {
        v[(Port_r - 1) as usize] = v[(Port_r - 1) as usize] + s;
    }
}

/// Bisection for eigenvalue i of the secular equation (fallback of DLAED4).
#[allow(clippy::too_many_arguments)]
pub fn solve_secular_equation_double(
    obj: i32,
    n: i32,
    i: i32,
    d: &[f64],
    z: &[f64],
    delta: &mut [f64],
    rho: f64,
    dlam: &mut f64,
) {
    let _ = obj;
    solve_secular_equation(n, i, d, z, delta, rho, dlam);
}

pub(crate) fn solve_secular_equation(
    n: i32,
    i: i32,
    d: &[f64],
    z: &[f64],
    delta: &mut [f64],
    rho: f64,
    dlam: &mut f64,
) {
    let (mut a, mut b, mut x, mut y, dshift);
    // SUM(z(:)**2/(d(:)-x)) and SUM(z(:)**2): the inline sums run upward from zero.
    let Port_sum = |delta: &[f64], x: f64| {
        let mut Port_s = 0.0;
        for Port_r in 0..n as usize {
            Port_s = Port_s + z[Port_r] * z[Port_r] / (delta[Port_r] - x);
        }
        Port_s
    };
    if i == n {
        dshift = d[(n - 1) as usize];
        for Port_r in 0..n as usize {
            delta[Port_r] = d[Port_r] - dshift;
        }
        a = 0.0;
        let mut Port_s = 0.0;
        for Port_r in 0..n as usize {
            Port_s = Port_s + z[Port_r] * z[Port_r];
        }
        b = rho * Port_s + 1.0;
    } else {
        x = 0.5 * (d[(i - 1) as usize] + d[i as usize]);
        y = 1.0 + rho * Port_sum(d, x);
        if y > 0.0 {
            dshift = d[(i - 1) as usize];
        } else {
            dshift = d[i as usize];
        }
        for Port_r in 0..n as usize {
            delta[Port_r] = d[Port_r] - dshift;
        }
        a = delta[(i - 1) as usize];
        b = delta[i as usize];
    }
    x = 0.0;
    for iter in 1..=200 {
        let _ = iter;
        x = 0.5 * (a + b);
        if x == a || x == b {
            break;
        }
        if x.abs() < 1.0e-200 {
            break;
        }
        y = 1.0 + rho * Port_sum(delta, x);
        if y == 0.0 {
            break;
        } else if y > 0.0 {
            b = x;
        } else {
            a = x;
        }
    }
    *dlam = x + dshift;
    for Port_r in 0..n as usize {
        delta[Port_r] = delta[Port_r] - x;
    }
}

/// Similar to the LAPACK routines DLARFP and ZLARFP, but uses ||x||**2 instead of x(:)
/// and returns the factor xf by which x has to be scaled.
macro_rules! Port_hh_transform {
    ($Port_name:ident, $Port_CASE:ident, $Port_kinds:ident) => {
        pub(crate) fn $Port_name(
            alpha: &mut super::precision_kinds::$Port_kinds::Port_rck,
            xnorm_sq: f64,
            xf: &mut super::precision_kinds::$Port_kinds::Port_rck,
            tau: &mut super::precision_kinds::$Port_kinds::Port_rck,
        ) {
            use super::precision_kinds::{$Port_kinds::*, Port_case};
            use crate::port_elpa::PortPair;
            Port_case! { $Port_CASE, {}, {
                let mut ALPHR = alpha.r;
                let ALPHI = alpha.i;
            } }
            let mut BETA;
            if Port_case!($Port_CASE, { xnorm_sq == 0.0 }, {
                xnorm_sq == 0.0 && ALPHI == 0.0
            }) {
                if Port_case!($Port_CASE, { *alpha >= 0.0 }, { ALPHR >= 0.0 }) {
                    *tau = ZERO;
                } else {
                    *tau = Port_rck::from(2.0);
                    *alpha = -*alpha;
                }
                *xf = ZERO;
            } else {
                BETA = Port_case!(
                    $Port_CASE,
                    { (*alpha * *alpha + xnorm_sq).sqrt().copysign(*alpha) },
                    {
                        (ALPHR * ALPHR + ALPHI * ALPHI + xnorm_sq)
                            .sqrt()
                            .copysign(ALPHR)
                    }
                );
                *alpha = *alpha + BETA;
                if BETA < 0.0 {
                    BETA = -BETA;
                    *tau = -*alpha / BETA;
                } else {
                    Port_case! { $Port_CASE, {
                        *alpha = xnorm_sq / *alpha;
                        *tau = *alpha / BETA;
                        *alpha = -*alpha;
                    }, {
                        ALPHR = ALPHI * (ALPHI / alpha.r);
                        ALPHR = ALPHR + xnorm_sq / alpha.r;
                        *tau = PortPair {
                            r: ALPHR / BETA,
                            i: -ALPHI / BETA,
                        };
                        *alpha = PortPair {
                            r: -ALPHR,
                            i: ALPHI,
                        };
                    } }
                }
                *xf = 1.0 / *alpha;
                *alpha = Port_rck::from(BETA);
            }
        }
    };
}
Port_hh_transform!(hh_transform_real, REALCASE, Port_real_double);
Port_hh_transform!(hh_transform_complex, COMPLEXCASE, Port_complex_double);

// Each Fortran generic selects one double-precision procedure in this build.
macro_rules! Port_hh_interface {
    ($generic:ident, $specific:ident, $Port_kinds:ident) => {
        pub fn $specific(
            obj: i32,
            alpha: &mut super::precision_kinds::$Port_kinds::Port_rck,
            xnorm_sq: f64,
            xf: &mut super::precision_kinds::$Port_kinds::Port_rck,
            tau: &mut super::precision_kinds::$Port_kinds::Port_rck,
            wantDebug: bool,
        ) {
            let _ = (obj, wantDebug);
            super::elpa1_tools_template::$generic(alpha, xnorm_sq, xf, tau);
        }
        pub use self::$specific as $generic;
    };
}
pub(crate) use Port_hh_interface;

// Keep the original Fortran argument list.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn distribute_global_column_double(
    obj: i32,
    g_col: *const f64,
    l_col: *mut f64,
    noff: i32,
    nlen: i32,
    my_prow: i32,
    np_rows: i32,
    nblk: i32,
) {
    let _ = obj;
    distribute_global_column(g_col, l_col, noff, nlen, my_prow, np_rows, nblk);
}

pub(crate) unsafe fn distribute_global_column(
    g_col: *const f64,
    l_col: *mut f64,
    noff: i32,
    nlen: i32,
    my_prow: i32,
    np_rows: i32,
    nblk: i32,
) {
    let nbs = noff / (nblk * np_rows);
    let nbe = (noff + nlen - 1) / (nblk * np_rows);
    for jb in nbs..=nbe {
        let g_off = jb * nblk * np_rows + nblk * my_prow;
        let l_off = jb * nblk;
        let js = (noff + 1 - g_off).max(1);
        let je = (noff + nlen - g_off).min(nblk);
        if je < js {
            continue;
        }
        for Port_r in js..=je {
            *l_col.offset((l_off + Port_r - 1) as isize) =
                *g_col.offset((g_off + Port_r - noff - 1) as isize);
        }
    }
}
