// Original notice from elpa-2018.05.001/elpa2_symm_matrix_allreduce_real_template.F90:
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
//! Bundled ELPA elpa2_symm_matrix_allreduce_real_template.F90 (included by
//! elpa2_compute_real), see the ELPA terms in NOTICE.md. Copyright: the original ELPA
//! consortium; see the original COPYING.
#![allow(non_snake_case, clippy::missing_safety_doc)]

// Both templates pack the upper triangle by column and mirror only off-diagonal entries.
macro_rules! Port_matrix_allreduce {
    ($Port_name:ident, $Port_CASE:ident, $Port_kinds:ident) => {
        pub(crate) unsafe fn $Port_name(
            obj: i32,
            n: i32,
            a: *mut super::precision_kinds::$Port_kinds::Port_rck,
            lda: i32,
            ldb: i32,
            comm: i32,
        ) {
            use super::precision_kinds::{Port_case, Port_case_conjg, $Port_kinds::*};
            use crate::port_elpa::*;
            let _ = (obj, ldb);
            let mut h1 = Port_zeros::<Port_rck>(&[n * n]);
            let mut h2 = Port_zeros::<Port_rck>(&[n * n]);
            let mut nc = 0;
            for i in 1..=n {
                for Port_r in 1..=i {
                    h1[(nc + Port_r - 1) as usize] = Port_f2!(a,lda;Port_r,i);
                }
                nc = nc + i;
            }
            let mpierr = MPI_Allreduce(
                h1.as_ptr().cast(),
                h2.as_mut_ptr().cast(),
                nc,
                Port_case!($Port_CASE, { MPI_REAL_PRECISION }, { MPI_COMPLEX_PRECISION }),
                MPI_SUM,
                MPI_Comm_f2c(comm),
            );
            let _ = mpierr;
            nc = 0;
            for i in 1..=n {
                for Port_r in 1..=i {
                    Port_f2!(a,lda;Port_r,i) = h2[(nc + Port_r - 1) as usize];
                }
                for Port_c in 1..=i - 1 {
                    Port_f2!(a,lda;i,Port_c) =
                        Port_case_conjg!($Port_CASE, Port_f2!(a,lda;Port_c,i));
                }
                nc = nc + i;
            }
        }
    };
}
pub(crate) use Port_matrix_allreduce;

Port_matrix_allreduce!(symm_matrix_allreduce_double, REALCASE, Port_real_double);
