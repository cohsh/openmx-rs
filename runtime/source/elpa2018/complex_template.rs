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
//! Bundled ELPA complex_template.F90. The CPU build selects ck8. complex.F90
//! also includes the ck4 profile when WANT_SINGLE_PRECISION_COMPLEX is set.
//! Copyright: the original ELPA consortium. See NOTICE.md and the original COPYING.
#![allow(non_snake_case, clippy::assign_op_pattern, clippy::missing_safety_doc)]
use super::precision_kinds::{Port_case_conjg, Port_complex32};
use super::real_template::Port_kernel_2hv;
use crate::port_elpa::{PortPair as Port_scalar, Port_check_ldq, Port_conjg, Port_f2, PORT_CONE};

crate::port_elpa::Port_pair_ops!(Port_complex32, f32, Port_conjg32);

// Both two-vector templates accumulate the same product after the first term.
macro_rules! Port_hh_dot {
    ($case:ident, $hh:ident, $ldh:ident, $nb:ident, $first:expr) => {{
        let mut s = $first;
        for i in 3..=$nb {
            s = s + Port_case_conjg!($case, Port_f2!($hh,$ldh;i,2)) * Port_f2!($hh,$ldh;i-1,1);
        }
        s
    }};
}
pub(crate) use Port_hh_dot;

macro_rules! Port_complex_kernel {
    ($name:ident; $(($x:ident,$r:literal)),+) => {
        pub unsafe fn $name(q: *mut Port_scalar, hh: *const Port_scalar, nb: i32, ldq: i32) {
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

macro_rules! Port_complex_kernel_2hv {
    ($name:ident; $(($x:ident,$y:ident,$r:literal)),+) => {
        pub unsafe fn $name(
            q: *mut Port_scalar,
            hh: *const Port_scalar,
            nb: i32,
            ldq: i32,
            ldh: i32,
            s: Port_scalar,
        ) {
            Port_kernel_2hv!(COMPLEXCASE;q,ldq;hh,ldh;nb,s;$(($x,$y,$r)),+);
        }
    }
}

// All six unrolled kernels use prefixes of the same row list. The 12-row
// kernels spell the last three x variables differently in the original.
macro_rules! Port_complex_rows {
    ($k4:ident, $k8:ident, $k12:ident, $pair4:ident, $pair8:ident, $pair12:ident;
     [$(($x:ident,$y:ident,$r:literal)),+], [$(($u:ident,$v:ident,$t:literal)),+]) => {
        Port_complex_kernel!($k4; $(($x,$r)),+);
        Port_complex_kernel!($k8; $(($x,$r)),+, $(($u,$t)),+);
        Port_complex_kernel!($k12; $(($x,$r)),+, $(($u,$t)),+, (x9,9),(xa,10),(xb,11),(xc,12));
        Port_complex_kernel_2hv!($pair4; $(($x,$y,$r)),+);
        Port_complex_kernel_2hv!($pair8; $(($x,$y,$r)),+, $(($u,$v,$t)),+);
        Port_complex_kernel_2hv!($pair12; $(($x,$y,$r)),+, $(($u,$v,$t)),+,
            (x9,y9,9),(x10,y10,10),(x11,y11,11),(x12,y12,12));
    };
}

macro_rules! Port_complex_profile {
    ($single:ident, $double:ident, $k12:ident, $k8:ident, $k4:ident,
     $pair4:ident, $pair8:ident, $pair12:ident) => {
        Port_complex_rows!($k4, $k8, $k12, $pair4, $pair8, $pair12;
            [(x1,y1,1),(x2,y2,2),(x3,y3,3),(x4,y4,4)],
            [(x5,y5,5),(x6,y6,6),(x7,y7,7),(x8,y8,8)]);

        pub unsafe fn $single(q: *mut Port_scalar, hh: *const Port_scalar, nb: i32, nq: i32, ldq: i32) {
            Port_check_ldq(ldq);
            let mut i = 1;
            while i <= nq - 8 {
                $k12(q.offset((i - 1) as isize), hh, nb, ldq);
                i += 12;
            }
            if nq - i + 1 > 4 {
                $k8(q.offset((i - 1) as isize), hh, nb, ldq);
            } else if nq - i + 1 > 0 {
                $k4(q.offset((i - 1) as isize), hh, nb, ldq);
            }
        }

        pub unsafe fn $double(
            q: *mut Port_scalar,
            hh: *const Port_scalar,
            nb: i32,
            nq: i32,
            ldq: i32,
            ldh: i32,
        ) {
            Port_check_ldq(ldq);
            let s = Port_hh_dot!(COMPLEXCASE, hh, ldh, nb, Port_conjg(Port_f2!(hh,ldh;2,2) * PORT_CONE));
            let mut i = 1;
            while i <= nq {
                $pair4(q.offset((i - 1) as isize), hh, nb, ldq, ldh, s);
                i += 4;
            }
        }
    };
}

Port_complex_profile!(
    single_hh_trafo_complex_generic_double,
    double_hh_trafo_complex_generic_double,
    hh_trafo_complex_kernel_12_double,
    hh_trafo_complex_kernel_8_double,
    hh_trafo_complex_kernel_4_double,
    hh_trafo_complex_kernel_4_2hv_double,
    hh_trafo_complex_kernel_8_2hv_double,
    hh_trafo_complex_kernel_12_2hv_double
);

mod Port_single {
    use super::super::precision_kinds::Port_complex_single::{Port_rck as Port_scalar, ONE as PORT_CONE};
    use super::{Port_case_conjg, Port_check_ldq, Port_conjg32 as Port_conjg, Port_f2, Port_kernel_2hv};

    Port_complex_profile!(
        single_hh_trafo_complex_generic_single,
        double_hh_trafo_complex_generic_single,
        hh_trafo_complex_kernel_12_single,
        hh_trafo_complex_kernel_8_single,
        hh_trafo_complex_kernel_4_single,
        hh_trafo_complex_kernel_4_2hv_single,
        hh_trafo_complex_kernel_8_2hv_single,
        hh_trafo_complex_kernel_12_2hv_single
    );
}
pub use Port_single::*;
