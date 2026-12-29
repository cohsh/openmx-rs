// Original notice from elpa-2018.05.001/pack_unpack_cpu.F90:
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
// ! This file was written by A. Marek, MPCDF
//! Bundled ELPA pack_unpack_cpu.F90 (OpenMP CPU forms), real and complex
//! double, see the ELPA terms in NOTICE.md. Copyright: the original ELPA consortium; see the
//! original COPYING. mod_pack_unpack_cpu_real.F90 and mod_pack_unpack_cpu_complex.F90
//! include it; its cases differ in the types only.
use crate::port_elpa::Port_position4;

macro_rules! Port_pack_unpack_cpu {
    ($pack_row:ident, $unpack_row:ident, $Port_kinds:ident) => {
        /// # Safety
        /// `a` carries the original Fortran storage and its dimensions. Nothing writes the
        /// rows that this call reads.
        #[allow(clippy::too_many_arguments)]
        pub(crate) unsafe fn $pack_row(
            obj: i32,
            a: (*mut super::precision_kinds::$Port_kinds::Port_rck, [i32; 4]),
            row: &mut [super::precision_kinds::$Port_kinds::Port_rck],
            n: i32,
            stripe_width: i32,
            stripe_count: i32,
            max_threads: i32,
            thread_width: i32,
            l_nev: i32,
        ) {
            let (a, Port_dims) = a;
            let _ = obj;
            for nt in 1..=max_threads {
                for i in 1..=stripe_count {
                    let noff = (nt - 1) * thread_width + (i - 1) * stripe_width;
                    let nl = stripe_width.min(nt * thread_width - noff).min(l_nev - noff);
                    if nl <= 0 {
                        break;
                    }
                    for Port_r in 1..=nl {
                        row[(noff + Port_r - 1) as usize] =
                            *a.add(Port_position4(Port_dims, [Port_r, n, i, nt]));
                    }
                }
            }
        }

        /// # Safety
        /// `a` carries the original Fortran storage and its dimensions.
        /// The caller owns the disjoint a(:,:,:,my_thread) section
        /// until this call finishes, and `row` contains the input eigenvector row.
        #[allow(clippy::too_many_arguments)]
        pub(crate) unsafe fn $unpack_row(
            obj: i32,
            a: (*mut super::precision_kinds::$Port_kinds::Port_rck, [i32; 4]),
            row: &[super::precision_kinds::$Port_kinds::Port_rck],
            n: i32,
            my_thread: i32,
            stripe_count: i32,
            thread_width: i32,
            stripe_width: i32,
            l_nev: i32,
        ) {
            let (a, Port_dims) = a;
            let _ = obj;
            for i in 1..=stripe_count {
                let noff = (my_thread - 1) * thread_width + (i - 1) * stripe_width;
                let nl = stripe_width
                    .min(my_thread * thread_width - noff)
                    .min(l_nev - noff);
                if nl <= 0 {
                    break;
                }
                for Port_r in 1..=nl {
                    *a.add(Port_position4(Port_dims, [Port_r, n, i, my_thread])) =
                        row[(noff + Port_r - 1) as usize];
                }
            }
        }
    };
}

Port_pack_unpack_cpu!(
    pack_row_real_cpu_openmp_double,
    unpack_row_real_cpu_openmp_double,
    Port_real_double
);
Port_pack_unpack_cpu!(
    pack_row_complex_cpu_openmp_double,
    unpack_row_complex_cpu_openmp_double,
    Port_complex_double
);
