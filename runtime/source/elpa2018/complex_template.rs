// Original notice from elpa-2018.05.001/complex_template.F90:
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
//! Bundled ELPA complex_template.F90, double branch, see the ELPA terms in NOTICE.md. No kernel choice of this
//! build calls the functions for two Householder vectors.
//! Copyright: the original ELPA consortium; see the original COPYING.
//! The Rust macro only shares the source's unrolled 12/8/4-row spelling; each
//! row keeps the original accumulation and update order.
#![allow(non_snake_case, clippy::assign_op_pattern, clippy::missing_safety_doc)]
use super::precision_kinds::Port_case_conjg;
use super::real_template::Port_kernel_2hv;
use crate::port_elpa::*;

macro_rules! Port_complex_kernel {
    ($name:ident; $(($x:ident,$r:literal)),+) => {
        pub unsafe fn $name(q: *mut PortPair, hh: *const PortPair, nb: i32, ldq: i32) {
            let mut h1;
            let tau1;
            $(let mut $x = Port_f2!(q,ldq;$r,1);)+
            for i in 2..=nb {
                h1 = Port_conjg(*hh.offset((i - 1) as isize));
                $($x = $x + Port_f2!(q,ldq;$r,i) * h1;)+
            }
            tau1 = *hh;
            h1 = -tau1;
            $($x = $x * h1;)+
            $(Port_f2!(q,ldq;$r,1) = Port_f2!(q,ldq;$r,1) + $x;)+
            for i in 2..=nb {
                h1 = *hh.offset((i - 1) as isize);
                $(Port_f2!(q,ldq;$r,i) = Port_f2!(q,ldq;$r,i) + $x * h1;)+
            }
        }
    }
}
Port_complex_kernel!(hh_trafo_complex_kernel_12_double;
    (x1,1),(x2,2),(x3,3),(x4,4),(x5,5),(x6,6),(x7,7),(x8,8),(x9,9),(xa,10),(xb,11),(xc,12));
Port_complex_kernel!(hh_trafo_complex_kernel_8_double;
    (x1,1),(x2,2),(x3,3),(x4,4),(x5,5),(x6,6),(x7,7),(x8,8));
Port_complex_kernel!(hh_trafo_complex_kernel_4_double; (x1,1),(x2,2),(x3,3),(x4,4));

macro_rules! Port_complex_kernel_2hv {
    ($name:ident; $(($x:ident,$y:ident,$r:literal)),+) => {
        pub unsafe fn $name(
            q: *mut PortPair,
            hh: *const PortPair,
            nb: i32,
            ldq: i32,
            ldh: i32,
            s: PortPair,
        ) {
            Port_kernel_2hv!(COMPLEXCASE;q,ldq;hh,ldh;nb,s;$(($x,$y,$r)),+);
        }
    }
}
Port_complex_kernel_2hv!(hh_trafo_complex_kernel_4_2hv_double;
    (x1,y1,1),(x2,y2,2),(x3,y3,3),(x4,y4,4));
Port_complex_kernel_2hv!(hh_trafo_complex_kernel_8_2hv_double;
    (x1,y1,1),(x2,y2,2),(x3,y3,3),(x4,y4,4),(x5,y5,5),(x6,y6,6),(x7,y7,7),(x8,y8,8));
Port_complex_kernel_2hv!(hh_trafo_complex_kernel_12_2hv_double;
    (x1,y1,1),(x2,y2,2),(x3,y3,3),(x4,y4,4),(x5,y5,5),(x6,y6,6),
    (x7,y7,7),(x8,y8,8),(x9,y9,9),(x10,y10,10),(x11,y11,11),(x12,y12,12));

pub unsafe fn double_hh_trafo_complex_generic_double(
    q: *mut PortPair,
    hh: *const PortPair,
    nb: i32,
    nq: i32,
    ldq: i32,
    ldh: i32,
) {
    Port_check_ldq(ldq);
    // The factor 1 is the complex number (1,0) of the original product.
    let mut s = Port_conjg(Port_f2!(hh,ldh;2,2) * PORT_CONE);
    for i in 3..=nb {
        s = s + Port_conjg(Port_f2!(hh,ldh;i,2)) * Port_f2!(hh,ldh;i - 1,1);
    }
    let mut i = 1;
    while i <= nq {
        hh_trafo_complex_kernel_4_2hv_double(q.offset((i - 1) as isize), hh, nb, ldq, ldh, s);
        i += 4;
    }
}

pub unsafe fn single_hh_trafo_complex_generic_double(
    q: *mut PortPair,
    hh: *const PortPair,
    nb: i32,
    nq: i32,
    ldq: i32,
) {
    Port_check_ldq(ldq);
    let mut i = 1;
    while i <= nq - 8 {
        hh_trafo_complex_kernel_12_double(q.offset((i - 1) as isize), hh, nb, ldq);
        i += 12;
    }
    if nq - i + 1 > 4 {
        hh_trafo_complex_kernel_8_double(q.offset((i - 1) as isize), hh, nb, ldq);
    } else if nq - i + 1 > 0 {
        hh_trafo_complex_kernel_4_double(q.offset((i - 1) as isize), hh, nb, ldq);
    }
}
