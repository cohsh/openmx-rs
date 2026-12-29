// Original notice from source/elpa-2018.05.001/mod_precision.F90:
// !    This file is part of ELPA.
// !
// !    The ELPA library was originally created by the ELPA consortium,
// !    consisting of the following organizations:
// !
// !    - Rechenzentrum Garching der Max-Planck-Gesellschaft (RZG),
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
// !    http://elpa.rzg.mpg.de/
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
// ! This file was written by A. Marek, MPCDF
//! Original source/elpa-2018.05.001/mod_precision.F90 (ELPA).
//! Original module and kind-parameter spelling; Linux x86_64/GFortran ABI.

// External iso_c_binding kind values for the currently selected ABI. The
// independent Fortran probe checks these, including integer and complex kinds.
pub(crate) mod Port_iso_c_binding {
    pub const C_FLOAT: i32 = 4;
    pub const C_DOUBLE: i32 = 8;
    pub const C_FLOAT_COMPLEX: i32 = 4;
    pub const C_DOUBLE_COMPLEX: i32 = 8;
    pub const C_INT32_T: i32 = 4;
    pub const C_INT64_T: i32 = 8;
    pub const C_INT: i32 = 4;
}

pub mod precision {
    pub use super::Port_iso_c_binding::{
        C_DOUBLE, C_DOUBLE_COMPLEX, C_FLOAT, C_FLOAT_COMPLEX, C_INT, C_INT32_T, C_INT64_T,
    };

    pub const rk8: i32 = C_DOUBLE;
    pub const rk4: i32 = C_FLOAT;
    pub const ck8: i32 = C_DOUBLE_COMPLEX;
    pub const ck4: i32 = C_FLOAT_COMPLEX;
    pub const ik: i32 = C_INT32_T;
    pub const lik: i32 = C_INT64_T;
}
