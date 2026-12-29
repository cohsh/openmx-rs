// Original notice from elpa-2018.05.001/elpa2_compute_complex.F90:
// !    This file is part of ELPA.
// !
// !    The ELPA library was originally created by the ELPA consortium,
// !    consisting of the following organizations:
// !
// !    - Max Planck Computing and Data Facility (MPCDF), fomerly known as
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
// ! ELPA2 -- 2-stage solver for ELPA
// !
// ! Copyright of the original code rests with the authors inside the ELPA
// ! consortium. The copyright of any additional modifications shall rest
// ! with their original authors, but shall adhere to the licensing terms
// ! distributed along with the original code in the file "COPYING".
// !
// ! Author: Andreas Marek, MPCDF
//! Original ELPA module elpa2_compute_complex, see the ELPA terms in NOTICE.md.
//! The templates that it includes keep their own source-unit modules. They are macros there,
//! and this module makes the functions of its case.
use super::compute_hh_trafo::compute_hh_trafo_complex_openmp_double;
use super::elpa1_compute_complex::*;
use super::elpa2_herm_matrix_allreduce_complex_template::herm_matrix_allreduce_double;
use super::pack_unpack_cpu::{
    pack_row_complex_cpu_openmp_double, unpack_row_complex_cpu_openmp_double,
};
use super::redist_band::redist_band_complex_double;

super::elpa2_bandred_template::Port_bandred!(
    bandred_complex_double,
    COMPLEXCASE,
    Port_complex_double
);

super::elpa2_trans_ev_band_to_full_template::Port_trans_ev_band_to_full!(
    trans_ev_band_to_full_complex_double,
    COMPLEXCASE,
    Port_complex_double
);

super::elpa2_tridiag_band_template::Port_tridiag_band!(
    tridiag_band_complex_double,
    COMPLEXCASE,
    Port_complex_double
);

super::elpa2_trans_ev_tridi_to_band_template::Port_trans_ev_tridi_to_band!(
    trans_ev_tridi_to_band_complex_double,
    COMPLEXCASE,
    Port_complex_double
);
