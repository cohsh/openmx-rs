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
//! Bundled ELPA simple_template_real.F90. See the ELPA terms in NOTICE.md.
//! The source has real and complex branches. The bundled makefile has no
//! includer for this template, so these procedures have no solver dispatch.
#![allow(non_snake_case, clippy::assign_op_pattern)]
use super::complex_template::Port_hh_dot;
use super::precision_kinds::{Port_case_conjg, Port_real_double, Port_real_single};
use super::real_template::Port_kernel_2hv;
use crate::port_elpa::Port_f2;

// Rows are independent. A single row of the shared two-vector kernel keeps
// the expression order of x(j), y(j) and q(j,:) without touching padding.
macro_rules! Port_simple {
    ($name:ident, $case:ident, $kind:ident) => {
        /// # Safety
        /// q(ldq,*) has nb+1 columns, hh(ldh,*) has two. The arrays do not
        /// overlap, 0 <= nq <= ldq, and 2 <= nb <= ldh.
        pub unsafe fn $name(
            q: *mut $kind::Port_rck,
            hh: *const $kind::Port_rck,
            nb: i32,
            nq: i32,
            ldq: i32,
            ldh: i32,
        ) {
            let s = Port_hh_dot!(
                $case,
                hh,
                ldh,
                nb,
                Port_case_conjg!($case, Port_f2!(hh,ldh;2,2)) * 1.0
            );
            for Port_j in 1..=nq {
                let Port_row = q.offset((Port_j - 1) as isize);
                Port_kernel_2hv!($case;Port_row,ldq;hh,ldh;nb,s;(x,y,1));
            }
        }
    };
}

Port_simple!(double_hh_trafo_real_generic_simple_double, REALCASE, Port_real_double);
Port_simple!(double_hh_trafo_real_generic_simple_single, REALCASE, Port_real_single);

mod Port_double {
    use super::super::precision_kinds::Port_complex_double;
    use super::{Port_case_conjg, Port_f2, Port_hh_dot, Port_kernel_2hv};
    use crate::port_elpa::Port_conjg;

    Port_simple!(double_hh_trafo_complex_generic_simple_double, COMPLEXCASE, Port_complex_double);
}

mod Port_single {
    use super::super::complex_template::Port_conjg32 as Port_conjg;
    use super::super::precision_kinds::Port_complex_single;
    use super::{Port_case_conjg, Port_f2, Port_hh_dot, Port_kernel_2hv};

    Port_simple!(double_hh_trafo_complex_generic_simple_single, COMPLEXCASE, Port_complex_single);
}

pub use Port_double::*;
pub use Port_single::*;
