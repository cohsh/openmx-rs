// Original notice from elpa-2018.05.001/elpa2_determine_workload.F90:
// !   This file is part of ELPA.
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
// !
// ! ELPA1 -- Faster replacements for ScaLAPACK symmetric eigenvalue routines
// !
// ! Copyright of the original code rests with the authors inside the ELPA
// ! consortium. The copyright of any additional modifications shall rest
// ! with their original authors, but shall adhere to the licensing terms
// ! distributed along with the original code in the file "COPYING".
//
//
//
// ! ELPA2 -- 2-stage solver for ELPA
// !
// ! Copyright of the original code rests with the authors inside the ELPA
// ! consortium. The copyright of any additional modifications shall rest
// ! with their original authors, but shall adhere to the licensing terms
// ! distributed along with the original code in the file "COPYING".
//
//! Bundled ELPA elpa2_determine_workload.F90, see the ELPA terms in NOTICE.md.
//! Copyright: the original ELPA consortium; see the original COPYING.
#![allow(non_snake_case)]
pub mod elpa2_workload {
    pub fn determine_workload(obj: i32, na: i32, nb: i32, nprocs: i32, limits: &mut [i32]) {
        let _ = obj;
        if na <= 0 {
            limits.fill(0);
            return;
        }
        if nb * nprocs > na {
            for i in 0..=nprocs {
                limits[i as usize] = na.min(i * nb);
            }
        } else {
            for i in 0..=nprocs {
                limits[i as usize] = (i * na) / nprocs;
            }
        }
    }
    pub fn divide_band(obj: i32, nblocks_total: i32, n_pes: i32, block_limits: &mut [i32]) {
        let _ = obj;
        block_limits[0] = 0;
        if nblocks_total < n_pes {
            for n in 1..=n_pes {
                block_limits[n as usize] = nblocks_total.min(n);
            }
        } else {
            let nblocks = nblocks_total / n_pes;
            let nblocks_left = nblocks_total - n_pes * nblocks;
            for n in 1..=n_pes {
                if n <= n_pes - nblocks_left {
                    block_limits[n as usize] = block_limits[(n - 1) as usize] + nblocks;
                } else {
                    block_limits[n as usize] = block_limits[(n - 1) as usize] + nblocks + 1;
                }
            }
        }
    }
}
