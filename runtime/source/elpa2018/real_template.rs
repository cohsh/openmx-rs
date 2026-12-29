// Original notice from elpa-2018.05.001/real_template.F90:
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
// ! It should be compiled with the highest possible optimization level.
// !
// ! On Intel use -O3 -xSSE4.2 (or the SSE level fitting to your CPU)
// !
// ! Copyright of the original code rests with the authors inside the ELPA
// ! consortium. The copyright of any additional modifications shall rest
// ! with their original authors, but shall adhere to the licensing terms
// ! distributed along with the original code in the file "COPYING".
// !
// ! --------------------------------------------------------------------------------------------------
//! Bundled ELPA real_template.F90, double/PACK_REAL_TO_COMPLEX branch.
//! see the ELPA terms in NOTICE.md; copyright the original ELPA consortium.
//! The Rust macro only shares the source's unrolled 12/8/4-row spelling.
#![allow(
    non_snake_case,
    clippy::assign_op_pattern,
    clippy::too_many_arguments,
    clippy::missing_safety_doc
)]
use super::precision_kinds::Port_case_conjg;
use crate::port_elpa::*;

/// The statements of the kernels with two Householder vectors. real_template.F90 and
/// complex_template.F90 write them out for each row; the rows are complex numbers in both, and the
/// complex case takes the conjugate of the vectors where it forms `x` and `y`.
macro_rules! Port_kernel_2hv {
    ($Port_CASE:ident;$q:ident,$ldq:expr;$hh:ident,$ldh:ident;$nb:ident,$s:ident;
     $(($x:ident,$y:ident,$r:literal)),+) => {
        let (mut h1, mut h2);
        let (tau1, tau2);
        $(let mut $x = Port_f2!($q,$ldq;$r,2);)+
        $(let mut $y = Port_f2!($q,$ldq;$r,1)
            + Port_f2!($q,$ldq;$r,2) * Port_case_conjg!($Port_CASE, Port_f2!($hh,$ldh;2,2));)+
        for i in 3..=$nb {
            h1 = Port_case_conjg!($Port_CASE, Port_f2!($hh,$ldh;i - 1,1));
            h2 = Port_case_conjg!($Port_CASE, Port_f2!($hh,$ldh;i,2));
            $($x = $x + Port_f2!($q,$ldq;$r,i) * h1;
            $y = $y + Port_f2!($q,$ldq;$r,i) * h2;)+
        }
        $($x = $x
            + Port_f2!($q,$ldq;$r,$nb + 1) * Port_case_conjg!($Port_CASE, Port_f2!($hh,$ldh;$nb,1));)+
        tau1 = Port_f2!($hh,$ldh;1,1);
        tau2 = Port_f2!($hh,$ldh;1,2);
        h1 = -tau1;
        $($x = $x * h1;)+
        h1 = -tau2;
        h2 = -(tau2 * $s);
        $($y = $y * h1 + $x * h2;)+
        $(Port_f2!($q,$ldq;$r,1) = Port_f2!($q,$ldq;$r,1) + $y;)+
        $(Port_f2!($q,$ldq;$r,2) = Port_f2!($q,$ldq;$r,2) + $x + $y * Port_f2!($hh,$ldh;2,2);)+
        for i in 3..=$nb {
            h1 = Port_f2!($hh,$ldh;i - 1,1);
            h2 = Port_f2!($hh,$ldh;i,2);
            $(Port_f2!($q,$ldq;$r,i) = Port_f2!($q,$ldq;$r,i) + $x * h1 + $y * h2;)+
        }
        $(Port_f2!($q,$ldq;$r,$nb + 1) =
            Port_f2!($q,$ldq;$r,$nb + 1) + $x * Port_f2!($hh,$ldh;$nb,1);)+
    };
}
pub(crate) use Port_kernel_2hv;

macro_rules! Port_kernel {
    ($name:ident; $(($x:ident,$y:ident,$r:literal)),+) => {
        pub unsafe fn $name(q: *mut f64, hh: *const f64, nb: i32, ldq: i32, ldh: i32, s: f64) {
            // Two rows of q are one complex number.
            let q = q.cast::<PortPair>();
            Port_kernel_2hv!(REALCASE;q,ldq / 2;hh,ldh;nb,s;$(($x,$y,$r)),+);
        }
    }
}
Port_kernel!(hh_trafo_kernel_12_generic_double;(x1,y1,1),(x2,y2,2),(x3,y3,3),(x4,y4,4),(x5,y5,5),(x6,y6,6));
Port_kernel!(hh_trafo_kernel_8_generic_double;(x1,y1,1),(x2,y2,2),(x3,y3,3),(x4,y4,4));
Port_kernel!(hh_trafo_kernel_4_generic_double;(x1,y1,1),(x2,y2,2));

pub unsafe fn double_hh_trafo_real_generic_double(
    q: *mut f64,
    hh: *const f64,
    nb: i32,
    nq: i32,
    ldq: i32,
    ldh: i32,
) {
    Port_check_ldq(ldq);
    let mut s = Port_f2!(hh,ldh;2,2) * 1.0;
    for i in 3..=nb {
        s = s + Port_f2!(hh,ldh;i,2) * Port_f2!(hh,ldh;i-1,1);
    }
    let mut i = 1;
    while i <= nq - 8 {
        hh_trafo_kernel_12_generic_double(q.offset((i - 1) as isize), hh, nb, ldq, ldh, s);
        i += 12;
    }
    if nq - i + 1 > 4 {
        hh_trafo_kernel_8_generic_double(q.offset((i - 1) as isize), hh, nb, ldq, ldh, s);
    } else if nq - i + 1 > 0 {
        hh_trafo_kernel_4_generic_double(q.offset((i - 1) as isize), hh, nb, ldq, ldh, s);
    }
}
