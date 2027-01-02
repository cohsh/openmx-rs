// Original notice from elpa-2018.05.001/compute_hh_trafo.F90:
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
//! Bundled ELPA compute_hh_trafo.F90, real and complex generic/double, see the ELPA terms in NOTICE.md.
//! Copyright: the original ELPA consortium; see the original COPYING.
//! mod_compute_hh_trafo_real.F90 and mod_compute_hh_trafo_complex.F90 include it.
use super::complex_template::single_hh_trafo_complex_generic_double;
use super::fortran_constants::*;
use super::mod_single_hh_trafo_real::single_hh_trafo_real::single_hh_trafo_real_cpu_openmp_double;
use super::precision_kinds::Port_case;
use super::real_template::double_hh_trafo_real_generic_double;
use crate::port_elpa::*;

// The serial interface supplies the final width directly. Its rank-three
// array has the same offsets as one thread plane of the OpenMP array.
macro_rules! Port_stripe {
    ($stripe:ident, $count:ident, $width:ident, $threads:ident; $last:ident) => {{
        let nl = if $stripe < $count { $width } else { $last };
        (1, 1, nl)
    }};
    ($stripe:ident, $count:ident, $width:ident, $threads:ident;
     $l_nev:ident, $my_thread:ident, $thread_width:ident) => {{
        let nl;
        if $stripe < $count {
            nl = $width;
        } else {
            let noff = ($my_thread - 1) * $thread_width + ($stripe - 1) * $width;
            nl = ($my_thread * $thread_width - noff).min($l_nev - noff);
            if nl <= 0 {
                return;
            }
        }
        ($my_thread, $threads, nl)
    }};
}

/// The generic kernels take two Householder vectors per call in the real case and one in the
/// complex case, from the last column back to the first. `hh_dot_dev` is an argument of the real
/// case only.
macro_rules! Port_compute_hh_trafo {
    ($Port_name:ident, $Port_CASE:ident, $Port_kinds:ident,
     ($($l_nev:ident)?), ($($stripe_arg:ident),+) $(, $hh_dot_dev:ident)?) => {
        #[allow(clippy::too_many_arguments)]
        pub(crate) unsafe fn $Port_name(
            obj: i32,
            useGPU: bool,
            wantDebug: bool,
            a: *mut super::precision_kinds::$Port_kinds::Port_rck,
            a_dev: *mut core::mem::MaybeUninit<isize>,
            stripe_width: i32,
            a_dim2: i32,
            stripe_count: i32,
            max_threads: i32,
            $($l_nev: i32,)?
            a_off: i32,
            nbw: i32,
            max_blk_size: i32,
            bcast_buffer: &super::precision_kinds::$Port_kinds::Port_matrix,
            bcast_buffer_dev: *mut core::mem::MaybeUninit<isize>
            $(, $hh_dot_dev: *mut core::mem::MaybeUninit<isize>)?,
            hh_tau_dev: *mut core::mem::MaybeUninit<isize>,
            kernel_flops: *mut i64,
            kernel_time: *mut f64,
            n_times: *mut i32,
            off: i32,
            ncols: i32,
            istripe: i32,
            $($stripe_arg: i32,)+
            kernel: i32,
        ) {
            let _ = (
                obj,
                useGPU,
                wantDebug,
                a_dev,
                bcast_buffer_dev,
                $($hh_dot_dev,)?
                hh_tau_dev,
                max_blk_size,
                max_threads,
            );
            let (my_thread, Port_planes, nl) = Port_stripe!(
                istripe, stripe_count, stripe_width, max_threads; $($l_nev,)? $($stripe_arg),+
            );
            let Port_column = |Port_j| {
                a.add(Port_position4(
                    [stripe_width, a_dim2, stripe_count, Port_planes],
                    [1, Port_j, istripe, my_thread],
                ))
            };
            let mut j = -99;
            // Only the loop of the complex case sets ttt; it starts at zero, the agreed base of an
            // uninitialized variable.
            let mut ttt = 0.0;
            Port_case! { $Port_CASE, {
                if kernel == ELPA_2STAGE_REAL_GPU {
                    // The GPU kernel is not part of this build of the original.
                } else if kernel == ELPA_2STAGE_REAL_AVX_BLOCK2
                    || kernel == ELPA_2STAGE_REAL_AVX2_BLOCK2
                    || kernel == ELPA_2STAGE_REAL_AVX512_BLOCK2
                    || kernel == ELPA_2STAGE_REAL_SSE_BLOCK2
                    || kernel == ELPA_2STAGE_REAL_SPARC64_BLOCK2
                    || kernel == ELPA_2STAGE_REAL_VSX_BLOCK2
                    || kernel == ELPA_2STAGE_REAL_GENERIC
                    || kernel == ELPA_2STAGE_REAL_GENERIC_SIMPLE
                    || kernel == ELPA_2STAGE_REAL_SSE_ASSEMBLY
                    || kernel == ELPA_2STAGE_REAL_BGP
                    || kernel == ELPA_2STAGE_REAL_BGQ
                {
                    if kernel == ELPA_2STAGE_REAL_GENERIC {
                        let mut w = PortMatrix::zeros(nbw, 6);
                        j = ncols;
                        while j >= 2 {
                            for Port_r in 1..=nbw {
                                w[(Port_r, 1)] = bcast_buffer[(Port_r, j + off)];
                                w[(Port_r, 2)] = bcast_buffer[(Port_r, j + off - 1)];
                            }
                            double_hh_trafo_real_generic_double(
                                Port_column(j + off + a_off - 1),
                                w.as_ptr(),
                                nbw,
                                nl,
                                stripe_width,
                                nbw,
                            );
                            j -= 2;
                        }
                    }
                    if j == 1 {
                        single_hh_trafo_real_cpu_openmp_double(
                            Port_column(off + a_off + 1),
                            bcast_buffer.as_ptr().offset(Port_offset2(nbw, 1, off + 1)),
                            nbw,
                            nl,
                            stripe_width,
                        );
                    }
                }
            }, {
                if kernel == ELPA_2STAGE_COMPLEX_GPU {
                    // The GPU kernel is not part of this build of the original.
                } else if kernel == ELPA_2STAGE_COMPLEX_GENERIC
                    || kernel == ELPA_2STAGE_COMPLEX_BGP
                    || kernel == ELPA_2STAGE_COMPLEX_BGQ
                {
                    ttt = MPI_Wtime();
                    j = ncols;
                    while j >= 1 {
                        single_hh_trafo_complex_generic_double(
                            Port_column(j + off + a_off),
                            bcast_buffer.as_ptr().offset(Port_offset2(nbw, 1, j + off)),
                            nbw,
                            nl,
                            stripe_width,
                        );
                        j -= 1;
                    }
                }
            } }
            if my_thread == 1 {
                *kernel_flops = *kernel_flops + 4 * i64::from(nl) * i64::from(ncols) * i64::from(nbw);
                *kernel_time = *kernel_time + MPI_Wtime() - ttt;
                *n_times = *n_times + 1;
            }
        }
    };
}

Port_compute_hh_trafo!(
    compute_hh_trafo_real_openmp_double,
    REALCASE,
    Port_real_double,
    (l_nev),
    (my_thread, thread_width),
    hh_dot_dev
);
Port_compute_hh_trafo!(
    compute_hh_trafo_complex_openmp_double,
    COMPLEXCASE,
    Port_complex_double,
    (l_nev),
    (my_thread, thread_width)
);
Port_compute_hh_trafo!(
    compute_hh_trafo_real_double,
    REALCASE,
    Port_real_double,
    (),
    (last_stripe_width),
    hh_dot_dev
);
Port_compute_hh_trafo!(
    compute_hh_trafo_complex_double,
    COMPLEXCASE,
    Port_complex_double,
    (),
    (last_stripe_width)
);
