// Original notice from elpa-2018.05.001/simple_template_real.F90 (inside its `#if 0`):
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
// ! --------------------------------------------------------------------------------------------------
// !
// ! This file contains the compute intensive kernels for the Householder transformations.
// !
// ! This is the small and simple version (no hand unrolling of loops etc.) but for some
// ! compilers this performs better than a sophisticated version with transformed and unrolled loops.
// !
// ! It should be compiled with the highest possible optimization level.
// !
// ! Copyright of the original code rests with the authors inside the ELPA
// ! consortium. The copyright of any additional modifications shall rest
// ! with their original authors, but shall adhere to the licensing terms
// ! distributed along with the original code in the file "COPYING".
// !
// ! --------------------------------------------------------------------------------------------------
//! Bundled ELPA simple_template_real.F90, REALCASE/double-precision branch.
//! see the ELPA terms in NOTICE.md; copyright the original ELPA consortium.
//! No bundled source includes this template and the original makefile never
//! compiles it. The bundled configuration (config-f90.h: USE_ASSUMED_SIZE,
//! REALCASE, DOUBLE_PRECISION) selects the assumed-size real kernel below.
//! The COMPLEXCASE and single-precision template branches have no includer in
//! the bundled tree and are not instantiated. Array assignments over `1:nq`
//! are element loops with the Rust-only index `Port_j`; every element keeps
//! the original left-to-right expression order without contraction.
#![allow(
    non_snake_case,
    clippy::assign_op_pattern,
    clippy::too_many_arguments,
    clippy::missing_safety_doc,
    // The original declares s, h1, h2, tau1, tau2 before the first statement.
    clippy::needless_late_init
)]
use crate::port_elpa::*;

/// # Safety
/// `q(ldq,*)` holds at least `nb+1` columns and `hh(ldh,*)` at least two;
/// `nq <= ldq` and `nb <= ldh`, as in the original assumed-size kernel.
pub unsafe fn double_hh_trafo_real_generic_simple_double(
    q: *mut f64,
    hh: *const f64,
    nb: i32,
    nq: i32,
    ldq: i32,
    ldh: i32,
) {
    let mut s: f64;
    let mut h1: f64;
    let mut h2: f64;
    let tau1: f64;
    let tau2: f64;
    // Automatic arrays x(nq), y(nq): every element is assigned before use.
    let mut x = Port_zeros::<f64>(&[nq]);
    let mut y = Port_zeros::<f64>(&[nq]);

    // Calculate dot product of the two Householder vectors
    s = Port_f2!(hh,ldh;2,2) * 1.0;
    for i in 3..=nb {
        s = s + Port_f2!(hh,ldh;i,2) * Port_f2!(hh,ldh;i-1,1);
    }

    // Do the Householder transformations

    for Port_j in 1..=nq {
        x[(Port_j - 1) as usize] = Port_f2!(q,ldq;Port_j,2);
    }
    for Port_j in 1..=nq {
        y[(Port_j - 1) as usize] =
            Port_f2!(q,ldq;Port_j,1) + Port_f2!(q,ldq;Port_j,2) * Port_f2!(hh,ldh;2,2);
    }

    for i in 3..=nb {
        h1 = Port_f2!(hh,ldh;i-1,1);
        h2 = Port_f2!(hh,ldh;i,2);
        for Port_j in 1..=nq {
            x[(Port_j - 1) as usize] = x[(Port_j - 1) as usize] + Port_f2!(q,ldq;Port_j,i) * h1;
        }
        for Port_j in 1..=nq {
            y[(Port_j - 1) as usize] = y[(Port_j - 1) as usize] + Port_f2!(q,ldq;Port_j,i) * h2;
        }
    }

    for Port_j in 1..=nq {
        x[(Port_j - 1) as usize] =
            x[(Port_j - 1) as usize] + Port_f2!(q,ldq;Port_j,nb+1) * Port_f2!(hh,ldh;nb,1);
    }
    tau1 = Port_f2!(hh,ldh;1,1);
    tau2 = Port_f2!(hh,ldh;1,2);

    h1 = -tau1;
    for Port_j in 1..=nq {
        x[(Port_j - 1) as usize] = x[(Port_j - 1) as usize] * h1;
    }
    h1 = -tau2;
    h2 = -tau2 * s;
    for Port_j in 1..=nq {
        y[(Port_j - 1) as usize] = y[(Port_j - 1) as usize] * h1 + x[(Port_j - 1) as usize] * h2;
    }

    for Port_j in 1..=nq {
        Port_f2!(q,ldq;Port_j,1) = Port_f2!(q,ldq;Port_j,1) + y[(Port_j - 1) as usize];
    }
    for Port_j in 1..=nq {
        Port_f2!(q,ldq;Port_j,2) = Port_f2!(q,ldq;Port_j,2)
            + x[(Port_j - 1) as usize]
            + y[(Port_j - 1) as usize] * Port_f2!(hh,ldh;2,2);
    }

    for i in 3..=nb {
        h1 = Port_f2!(hh,ldh;i-1,1);
        h2 = Port_f2!(hh,ldh;i,2);
        for Port_j in 1..=nq {
            Port_f2!(q,ldq;Port_j,i) = Port_f2!(q,ldq;Port_j,i)
                + x[(Port_j - 1) as usize] * h1
                + y[(Port_j - 1) as usize] * h2;
        }
    }

    for Port_j in 1..=nq {
        Port_f2!(q,ldq;Port_j,nb+1) =
            Port_f2!(q,ldq;Port_j,nb+1) + x[(Port_j - 1) as usize] * Port_f2!(hh,ldh;nb,1);
    }
}
