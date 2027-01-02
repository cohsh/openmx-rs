// Original notice from elpa-2018.05.001/elpa1_compute_real.F90:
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
//
//! Original ELPA module elpa1_compute_real, see the ELPA terms in NOTICE.md.
//! Included source templates keep their own original source-unit modules. Those of the
//! two cases are macros there, and this module makes the functions of its case.

super::elpa_transpose_vectors::Port_elpa_transpose_vectors!(
    elpa_transpose_vectors_real_double,
    REALCASE,
    Port_real_double
);

super::elpa_reduce_add_vectors::Port_elpa_reduce_add_vectors!(
    elpa_reduce_add_vectors_real_double,
    REALCASE,
    Port_real_double
);

super::elpa1_solve_tridi_real_template::Port_solve_tridi!(
    solve_tridi_double,
    solve_tridi_col_double,
    solve_tridi_single_problem_double
);

super::elpa1_solve_tridi_real_template::Port_solve_tridi!(
    solve_tridi_double_impl,
    solve_tridi_col_double_impl,
    solve_tridi_single_problem_double_impl
);

super::elpa1_tools_template::Port_hh_interface!(
    hh_transform_real,
    hh_transform_real_double,
    Port_real_double
);

pub(crate) use self::{
    elpa_reduce_add_vectors_real_double as elpa_reduce_add_vectors_real,
    elpa_transpose_vectors_real_double as elpa_transpose_vectors_real,
};
