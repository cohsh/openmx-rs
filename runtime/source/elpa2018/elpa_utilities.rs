// Original notice from elpa-2018.05.001/elpa_utilities.F90:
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
// ! Copyright of the original code rests with the authors inside the ELPA
// ! consortium. The copyright of any additional modifications shall rest
// ! with their original authors, but shall adhere to the licensing terms
// ! distributed along with the original code in the file "COPYING".
// !
// ! Author: Andreas Marek, MPCDF
//
//! Bundled ELPA elpa_utilities.F90, see the ELPA terms in NOTICE.md.
//! Copyright: the original ELPA consortium; see the original COPYING.
pub use super::map_global_to_local::map_global_array_index_to_local_index;
pub use super::prow_pcol::{pcol, prow};
use crate::port_elpa::Port_print_stop;

// ELPA_utilities publishes the ISO_FORTRAN_ENV units used by the connected runtime.
pub const output_unit: i32 = crate::port_gfortran::output_unit;
pub const error_unit: i32 = crate::port_gfortran::error_unit;

// The earlier ELPA module also imports these two functions.
pub fn local_index(idx: i32, my_proc: i32, num_procs: i32, nblk: i32, iflag: i32) -> i32 {
    let iblk = (idx - 1) / nblk;
    let mut local_index;
    if iblk % num_procs == my_proc {
        local_index = (iblk / num_procs) * nblk + (idx - 1) % nblk + 1;
    } else if iflag == 0 {
        local_index = 0;
    } else {
        local_index = (iblk / num_procs) * nblk;
        if iblk % num_procs > my_proc {
            local_index += nblk;
        }
        if iflag > 0 {
            local_index += 1;
        }
    }
    local_index
}

pub fn least_common_multiple(a: i32, b: i32) -> i32 {
    let mut least_common_multiple = a;
    while least_common_multiple <= a * (b - 1) {
        if least_common_multiple % b == 0 {
            break;
        }
        least_common_multiple += a;
    }
    least_common_multiple
}

pub fn check_alloc(function_name: &str, variable_name: &str, istat: i32, errorMessage: &[u8]) {
    if istat != 0 {
        Port_print_stop!(
            function_name,
            ": error when allocating ",
            variable_name,
            " ",
            errorMessage
        );
    }
}
fn Port_check_cuda(file_name: &str, line: i32, successCUDA: bool, Port_message: &str) {
    if !successCUDA {
        Port_print_stop!(file_name, ":", line, Port_message);
    }
}
pub fn check_alloc_CUDA_f(file_name: &str, line: i32, successCUDA: bool) {
    Port_check_cuda(
        file_name,
        line,
        successCUDA,
        " error in cuda_malloc when allocating ",
    );
}
pub fn check_dealloc_CUDA_f(file_name: &str, line: i32, successCUDA: bool) {
    Port_check_cuda(
        file_name,
        line,
        successCUDA,
        " error in cuda_free when deallocating ",
    );
}
pub fn check_memcpy_CUDA_f(file_name: &str, line: i32, successCUDA: bool) {
    Port_check_cuda(
        file_name,
        line,
        successCUDA,
        " error in cuda_memcpy when copying ",
    );
}
