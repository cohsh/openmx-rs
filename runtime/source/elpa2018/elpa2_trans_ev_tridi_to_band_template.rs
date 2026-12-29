// Original notice from elpa-2018.05.001/elpa2_trans_ev_tridi_to_band_template.F90:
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
//
//! Bundled ELPA elpa2_trans_ev_tridi_to_band_template.F90, see the ELPA terms in NOTICE.md.
//! Copyright: the original ELPA consortium; see the original COPYING.
//! Original CPU distributed backtransform with OpenMP workers, including row
//! redistribution, pipelined stripe borders and block-cyclic result messages.
//! elpa2_compute_real.F90 and elpa2_compute_complex.F90 include it.

// Every original PARALLEL DO over my_thread uses schedule(static,1). The
// synchronous team joins before any MPI operation or serial array access.
macro_rules! Port_for_my_thread {
    ($max_threads:expr, $my_thread:ident, $Port_body:block) => {
        parallel(&|| {
            port_for_static_chunk(1, i64::from($max_threads) + 1, 1, 1, |port_first, port_last| {
                for $my_thread in port_first as i32..port_last as i32 $Port_body
            });
        });
    };
}
pub(crate) use Port_for_my_thread;

/// `hh_dot_dev` is an argument of compute_hh_trafo in the real case only.
macro_rules! Port_trans_ev_tridi_to_band {
    ($Port_name:ident, $Port_CASE:ident, $Port_kinds:ident $(, $hh_dot_dev:ident)?) => {
        #[allow(clippy::too_many_arguments)]
        pub(crate) unsafe fn $Port_name(
            obj: i32,
            na: i32,
            nev: i32,
            nblk: i32,
            nbw: i32,
            q: *mut super::precision_kinds::$Port_kinds::Port_rck,
            q_dev: &mut core::mem::MaybeUninit<isize>,
            ldq: i32,
            matrixCols: i32,
            hh_trans: &super::precision_kinds::$Port_kinds::Port_matrix,
            mpi_comm_rows: i32,
            mpi_comm_cols: i32,
            wantDebug: bool,
            useGPU: bool,
            max_threads: i32,
            success: &mut bool,
            kernel: i32,
        ) {
            use super::aligned_mem::{free, posix_memalign};
            use super::elpa2_determine_workload::elpa2_workload::determine_workload;
            use super::elpa2_trans_ev_tridi_to_band_template::Port_for_my_thread;
            use super::elpa_utilities::{local_index, prow};
            use super::fortran_constants::*;
            use super::precision_kinds::{Port_case, Port_case_text, $Port_kinds::*};
            use crate::port_elpa::*;
            use crate::port_openmp::{parallel, port_for_static_chunk};
            macro_rules! Port_text {
                ($Port_after:expr) => {
                    Port_case_text!($Port_CASE, "trans_ev_tridi_to_band_", $Port_after)
                };
            }
            let _ = (q_dev, matrixCols);
            let gpuString = if useGPU { "_gpu" } else { "" };
            let mut n_times = 0;
            let (mut row_group_size, mut unpack_idx) = (0, 0);
            if useGPU {
                unpack_idx = 0;
                row_group_size = 0;
            }
            *success = true;
            let mut kernel_time = 0.0;
            let mut kernel_flops = 0;
            let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
            mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
            mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
            mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
            mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
            if nbw % nblk != 0 {
                if my_prow == 0 && my_pcol == 0 {
                    if wantDebug {
                        Port_write!(error_unit, None;
                            Port_case_text!(
                                $Port_CASE,
                                "ELPA2_trans_ev_tridi_to_band_",
                                ": ERROR: nbw="
                            ),
                            nbw,
                            ", nblk=",
                            nblk
                        );
                        Port_write!(error_unit, None;
                            Port_case_text!(
                                $Port_CASE,
                                "ELPA2_trans_ev_tridi_to_band_",
                                ": band backtransform works only for nbw==n*nblk"
                            )
                        );
                    }
                    *success = false;
                    return;
                }
            }
            let nfact = nbw / nblk;
            let l_nev = local_index(nev, my_pcol, np_cols, nblk, -1);
            let mut thread_width: i32 = 0;
            let mut stripe_width: i32 = 0;
            let mut stripe_count: i32 = 0;
            let mut last_stripe_width: i32 = 0;
            if l_nev == 0 {
                thread_width = 0;
                stripe_width = 0;
                stripe_count = 0;
                last_stripe_width = 0;
            } else if useGPU {
                stripe_width = 256;
                stripe_count = (l_nev - 1) / stripe_width + 1;
            } else {
                thread_width = (l_nev - 1) / max_threads + 1;
                stripe_width = 48;
                stripe_count = (thread_width - 1) / stripe_width + 1;
                stripe_width = (thread_width - 1) / stripe_count + 1;
                if Port_case!($Port_CASE, {
                    kernel == ELPA_2STAGE_REAL_AVX512_BLOCK2
                        || kernel == ELPA_2STAGE_REAL_AVX512_BLOCK4
                        || kernel == ELPA_2STAGE_REAL_AVX512_BLOCK6
                }, {
                    kernel == ELPA_2STAGE_COMPLEX_AVX512_BLOCK1
                        || kernel == ELPA_2STAGE_COMPLEX_AVX512_BLOCK2
                }) {
                    stripe_width = ((stripe_width + 7) / 8) * 8;
                } else {
                    stripe_width = ((stripe_width + 3) / 4) * 4;
                }
                Port_case! { $Port_CASE, {
                    last_stripe_width = l_nev - (stripe_count - 1) * stripe_width;
                }, {} }
            }
            let mut limits: Vec<i32> =
                Port_allocate(&[np_rows + 1], Port_text!(": error when allocating limits"));
            determine_workload(obj, na, nbw, np_rows, &mut limits);
            let mut max_blk_size = i32::MIN;
            for Port_r in 1..=np_rows {
                max_blk_size = max_blk_size.max(limits[Port_r as usize] - limits[(Port_r - 1) as usize]);
            }
            let a_dim2 = max_blk_size + nbw;
            if useGPU {
                Port_failure(Port_text!(": error when allocating limits"), b"")
            }
            let mut aIntern_ptr = core::ptr::null_mut();
            let Port_dims = [stripe_width, a_dim2, stripe_count, max_threads];
            if Port_array_extent::<Port_rck>(&Port_dims).is_none_or(|(_, Port_bytes)| {
                posix_memalign(&mut aIntern_ptr, 64, Port_bytes) != 0
            }) {
                Port_failure(Port_text!(": error when allocating aIntern"), &PORT_UNSET_MESSAGE)
            }
            // aIntern(stripe_width,a_dim2,stripe_count,max_threads)
            let aIntern = aIntern_ptr.cast::<Port_rck>();
            macro_rules! Port_aIntern {
                ($Port_i:expr, $Port_j:expr, $Port_k:expr, $Port_l:expr) => {
                    *aIntern.add(Port_position4(Port_dims, [$Port_i, $Port_j, $Port_k, $Port_l]))
                };
            }
            let mut row: Vec<Port_rck> =
                Port_allocate(&[l_nev], Port_text!(": error when allocating row"));
            // Original first-touch initialization of aIntern(:,:,:,my_thread).
            Port_for_my_thread!(max_threads, my_thread, {
                for Port_k in 1..=stripe_count {
                    for Port_j in 1..=a_dim2 {
                        for Port_i in 1..=stripe_width {
                            Port_aIntern!(Port_i, Port_j, Port_k, my_thread) = ZERO;
                        }
                    }
                }
            });
            for ip in (0..=np_rows - 1).rev() {
                if my_prow == ip {
                    let mut src_offset = local_index(limits[ip as usize], my_prow, np_rows, nblk, -1);
                    for i in limits[ip as usize] + 1..=limits[(ip + 1) as usize] {
                        let src = prow(i, nblk, np_rows);
                        if src < my_prow {
                            mpierr = MPI_Recv(
                                row.as_mut_ptr().cast(),
                                l_nev,
                                MPI_MATH_DATATYPE_PRECISION_EXPL,
                                src,
                                0,
                                MPI_Comm_f2c(mpi_comm_rows),
                                core::ptr::null_mut(),
                            );
                            Port_for_my_thread!(max_threads, my_thread, {
                                Port_case!($Port_CASE, { unpack_row_real_cpu_openmp_double }, {
                                    unpack_row_complex_cpu_openmp_double
                                })(
                                    obj,
                                    (aIntern, Port_dims),
                                    &row,
                                    i - limits[ip as usize],
                                    my_thread,
                                    stripe_count,
                                    thread_width,
                                    stripe_width,
                                    l_nev,
                                );
                            });
                        } else if src == my_prow {
                            src_offset = src_offset + 1;
                            if useGPU {
                                Port_failure(Port_text!(": error when allocating limits"), b"")
                            }
                            for Port_c in 1..=l_nev {
                                row[(Port_c - 1) as usize] = Port_f2!(q,ldq;src_offset,Port_c);
                            }
                            Port_for_my_thread!(max_threads, my_thread, {
                                Port_case!($Port_CASE, { unpack_row_real_cpu_openmp_double }, {
                                    unpack_row_complex_cpu_openmp_double
                                })(
                                    obj,
                                    (aIntern, Port_dims),
                                    &row,
                                    i - limits[ip as usize],
                                    my_thread,
                                    stripe_count,
                                    thread_width,
                                    stripe_width,
                                    l_nev,
                                );
                            });
                        }
                    }
                    let mut src_offset = 0;
                    for dst in 0..ip {
                        for i in limits[dst as usize] + 1..=limits[(dst + 1) as usize] {
                            if prow(i, nblk, np_rows) == my_prow {
                                src_offset = src_offset + 1;
                                for Port_c in 1..=l_nev {
                                    row[(Port_c - 1) as usize] = Port_f2!(q,ldq;src_offset,Port_c);
                                }
                                mpierr = MPI_Send(
                                    row.as_ptr().cast(),
                                    l_nev,
                                    MPI_MATH_DATATYPE_PRECISION_EXPL,
                                    dst,
                                    0,
                                    MPI_Comm_f2c(mpi_comm_rows),
                                );
                            }
                        }
                    }
                } else if my_prow < ip {
                    let mut src_offset = local_index(limits[ip as usize], my_prow, np_rows, nblk, -1);
                    for i in limits[ip as usize] + 1..=limits[(ip + 1) as usize] {
                        let src = prow(i, nblk, np_rows);
                        if src == my_prow {
                            src_offset = src_offset + 1;
                            for Port_c in 1..=l_nev {
                                row[(Port_c - 1) as usize] = Port_f2!(q,ldq;src_offset,Port_c);
                            }
                            mpierr = MPI_Send(
                                row.as_ptr().cast(),
                                l_nev,
                                MPI_MATH_DATATYPE_PRECISION_EXPL,
                                ip,
                                0,
                                MPI_Comm_f2c(mpi_comm_rows),
                            );
                        }
                    }
                    for i in limits[my_prow as usize] + 1..=limits[(my_prow + 1) as usize] {
                        let src = prow(i, nblk, np_rows);
                        if src == ip {
                            mpierr = MPI_Recv(
                                row.as_mut_ptr().cast(),
                                l_nev,
                                MPI_MATH_DATATYPE_PRECISION_EXPL,
                                src,
                                0,
                                MPI_Comm_f2c(mpi_comm_rows),
                                core::ptr::null_mut(),
                            );
                            Port_for_my_thread!(max_threads, my_thread, {
                                Port_case!($Port_CASE, { unpack_row_real_cpu_openmp_double }, {
                                    unpack_row_complex_cpu_openmp_double
                                })(
                                    obj,
                                    (aIntern, Port_dims),
                                    &row,
                                    i - limits[my_prow as usize],
                                    my_thread,
                                    stripe_count,
                                    thread_width,
                                    stripe_width,
                                    l_nev,
                                );
                            });
                        }
                    }
                }
            }
            let num_result_blocks = ((na - 1) / nblk + np_rows - my_prow) / np_rows;
            let num_result_buffers = 4 * nfact;
            const bottom_recv_tag: i32 = 111;
            const top_recv_tag: i32 = 222;
            const result_recv_tag: i32 = 333;
            // result_buffer(l_nev,nblk,num_result_buffers)
            let mut result_buffer = PortArray4::<Port_rck>::Port_new(
                [l_nev, nblk, num_result_buffers, 1],
                Port_text!(": error when allocating result_buffer"),
            );
            let mut result_send_request: Vec<MPI_Request> = Port_allocate(
                &[num_result_buffers],
                Port_text!(": error when allocating result_send_request"),
            );
            let mut result_recv_request: Vec<MPI_Request> = Port_allocate(
                &[num_result_buffers],
                Port_text!(": error when allocating result_recv_request"),
            );
            result_send_request.fill(MPI_REQUEST_NULL);
            result_recv_request.fill(MPI_REQUEST_NULL);
            if my_prow > 0 && l_nev > 0 {
                for j in 1..=num_result_buffers.min(num_result_blocks) {
                    let Port_start = result_buffer.position((1, 1, j, 1));
                    mpierr = MPI_Irecv(
                        result_buffer.as_mut_ptr().add(Port_start).cast(),
                        l_nev * nblk,
                        MPI_MATH_DATATYPE_PRECISION_EXPL,
                        0,
                        result_recv_tag,
                        MPI_Comm_f2c(mpi_comm_rows),
                        &mut result_recv_request[(j - 1) as usize],
                    );
                }
            }
            let mut num_bufs_recvd = 0;
            // MPI_DATATYPE is the misprint of the original source.
            let mut top_send_request: Vec<MPI_Request> = Port_allocate(
                &[stripe_count],
                "trans_ev_tridi_to_band_MPI_DATATYPE: error when allocating top_send_request",
            );
            let mut top_recv_request: Vec<MPI_Request> = Port_allocate(
                &[stripe_count],
                Port_text!(": error when allocating top_recv_request"),
            );
            let mut bottom_send_request: Vec<MPI_Request> = Port_allocate(
                &[stripe_count],
                Port_text!(": error when allocating bottom_send_request"),
            );
            let mut bottom_recv_request: Vec<MPI_Request> = Port_allocate(
                &[stripe_count],
                Port_text!(": error when allocating bottom_recv_request"),
            );
            top_send_request.fill(MPI_REQUEST_NULL);
            top_recv_request.fill(MPI_REQUEST_NULL);
            bottom_send_request.fill(MPI_REQUEST_NULL);
            bottom_recv_request.fill(MPI_REQUEST_NULL);
            let mut top_border_send_buffer = Port_allocate_matrix!(
                Port_matrix(stripe_width * nbw * max_threads, stripe_count),
                Port_text!(": error when allocating top_border_send_buffer")
            );
            let mut top_border_recv_buffer = Port_allocate_matrix!(
                Port_matrix(stripe_width * nbw * max_threads, stripe_count),
                Port_text!(": error when allocating top_border_recv_buffer")
            );
            let mut bottom_border_send_buffer = Port_allocate_matrix!(
                Port_matrix(stripe_width * nbw * max_threads, stripe_count),
                Port_text!(": error when allocating bottom_border_send_buffer")
            );
            let mut bottom_border_recv_buffer = Port_allocate_matrix!(
                Port_matrix(stripe_width * nbw * max_threads, stripe_count),
                Port_text!(": error when allocating bottom_border_recv_buffer")
            );
            let mut bcast_buffer = Port_allocate_matrix!(
                Port_matrix(nbw, max_blk_size),
                Port_text!(": error when allocating bcast_buffer")
            );
            let mut current_tv_off = 0;
            let mut a_off = 0;
            let mut top_msg_length = 0;
            let mut bottom_msg_length = 0;
            let mut aIntern_dev = core::mem::MaybeUninit::uninit();
            let mut bcast_buffer_dev = core::mem::MaybeUninit::uninit();
            $(let mut $hh_dot_dev = core::mem::MaybeUninit::uninit();)?
            let mut hh_tau_dev = core::mem::MaybeUninit::uninit();
            let Port_aIntern_dev = &raw mut aIntern_dev;
            let Port_bcast_buffer_dev = &raw mut bcast_buffer_dev;
            $(let $hh_dot_dev = &raw mut $hh_dot_dev;)?
            let Port_hh_tau_dev = &raw mut hh_tau_dev;
            let Port_kernel_flops = &raw mut kernel_flops;
            let Port_kernel_time = &raw mut kernel_time;
            let Port_n_times = &raw mut n_times;
            // Raw shared argument bindings avoid overlapping Rust mutable references.
            // Call the original compute_hh_trafo argument list.
            macro_rules! Port_compute {
                ($off:expr, $ncols:expr, $i:expr, $my_thread:expr) => {
                    Port_case!($Port_CASE, { compute_hh_trafo_real_openmp_double }, {
                        compute_hh_trafo_complex_openmp_double
                    })(
                        obj,
                        useGPU,
                        wantDebug,
                        aIntern,
                        Port_aIntern_dev,
                        stripe_width,
                        a_dim2,
                        stripe_count,
                        max_threads,
                        l_nev,
                        a_off,
                        nbw,
                        max_blk_size,
                        &bcast_buffer,
                        Port_bcast_buffer_dev,
                        $($hh_dot_dev,)?
                        Port_hh_tau_dev,
                        Port_kernel_flops,
                        Port_kernel_time,
                        Port_n_times,
                        $off,
                        $ncols,
                        $i,
                        $my_thread,
                        thread_width,
                        kernel,
                    )
                };
            }
            // Exact Fortran RESHAPE order: first stripe element, then row, then thread.
            macro_rules! Port_unpack_border {
                ($Port_buffer:ident, $Port_offset:expr, $Port_height:expr, $Port_stripe:expr, $Port_width:expr, $my_thread:expr) => {{
                    let b_len = $Port_width * $Port_height;
                    let b_off = ($my_thread - 1) * b_len;
                    for Port_c in 1..=$Port_height {
                        for Port_r in 1..=$Port_width {
                            Port_aIntern!(Port_r, $Port_offset + Port_c, $Port_stripe, $my_thread) =
                                $Port_buffer[(b_off + (Port_c - 1) * $Port_width + Port_r, $Port_stripe)];
                        }
                    }
                }};
            }
            macro_rules! Port_pack_border {
                ($Port_buffer:ident, $Port_offset:expr, $Port_height:expr, $Port_stripe:expr, $Port_width:expr) => {
                    for Port_thread in 1..=max_threads {
                        for Port_c in 1..=$Port_height {
                            for Port_r in 1..=$Port_width {
                                let Port_index = (Port_thread - 1) * $Port_width * $Port_height
                                    + (Port_c - 1) * $Port_width
                                    + Port_r;
                                $Port_buffer[(Port_index, $Port_stripe)] =
                                    Port_aIntern!(Port_r, $Port_offset + Port_c, $Port_stripe, Port_thread);
                            }
                        }
                    }
                };
            }
            for sweep in 0..=(na - 1) / nbw {
                let current_n = na - sweep * nbw;
                determine_workload(obj, current_n, nbw, np_rows, &mut limits);
                let current_n_start = limits[my_prow as usize];
                let current_n_end = limits[(my_prow + 1) as usize];
                let current_local_n = current_n_end - current_n_start;
                let next_n = (current_n - nbw).max(0);
                determine_workload(obj, next_n, nbw, np_rows, &mut limits);
                let next_n_start = limits[my_prow as usize];
                let next_n_end = limits[(my_prow + 1) as usize];
                let next_local_n = next_n_end - next_n_start;
                if next_n_end < next_n {
                    bottom_msg_length = current_n_end - next_n_end;
                } else {
                    bottom_msg_length = 0;
                }
                let next_top_msg_length = if next_local_n > 0 {
                    current_n_start - next_n_start
                } else {
                    0
                };
                if sweep == 0 && current_n_end < current_n && l_nev > 0 {
                    for i in 1..=stripe_count {
                        let csw = stripe_width.min(thread_width - (i - 1) * stripe_width);
                        let b_len = csw * nbw * max_threads;
                        let Port_start = (i - 1) * bottom_border_recv_buffer.rows;
                        mpierr = MPI_Irecv(
                            bottom_border_recv_buffer
                                .as_mut_ptr()
                                .add(Port_start as usize)
                                .cast(),
                            b_len,
                            MPI_MATH_DATATYPE_PRECISION_EXPL,
                            my_prow + 1,
                            bottom_recv_tag,
                            MPI_Comm_f2c(mpi_comm_rows),
                            &mut bottom_recv_request[(i - 1) as usize],
                        );
                    }
                }
                if current_local_n > 1 {
                    if my_pcol == sweep % np_cols {
                        for Port_c in 1..=current_local_n {
                            for Port_r in 1..=nbw {
                                bcast_buffer[(Port_r, Port_c)] =
                                    hh_trans[(Port_r, current_tv_off + Port_c)];
                            }
                        }
                        current_tv_off = current_tv_off + current_local_n;
                    }
                    mpierr = MPI_Bcast(
                        bcast_buffer.as_mut_ptr().cast(),
                        nbw * current_local_n,
                        MPI_MATH_DATATYPE_PRECISION_EXPL,
                        sweep % np_cols,
                        MPI_Comm_f2c(mpi_comm_cols),
                    );
                } else {
                    for Port_r in 1..=nbw {
                        bcast_buffer[(Port_r, 1)] = ZERO;
                    }
                }
                if l_nev == 0 {
                    continue;
                }
                if current_local_n > 0 {
                    for i in 1..=stripe_count {
                        if useGPU {
                            Port_failure("trans_ev_tridi_to_band_real: not yet implemented", b"")
                        }
                        let csw = stripe_width.min(thread_width - (i - 1) * stripe_width);
                        if current_n_end < current_n {
                            if useGPU {
                                Port_failure("trans_ev_tridi_to_band_real: not yet implemented", b"")
                            }
                            mpierr = MPI_Wait(
                                &mut bottom_recv_request[(i - 1) as usize],
                                core::ptr::null_mut(),
                            );
                            Port_for_my_thread!(max_threads, my_thread, {
                                let n_off = current_local_n + a_off;
                                Port_unpack_border!(
                                    bottom_border_recv_buffer,
                                    n_off,
                                    nbw,
                                    i,
                                    csw,
                                    my_thread
                                );
                            });
                            if next_n_end < next_n {
                                if useGPU {
                                    Port_failure(
                                        "trans_ev_tridi_to_band_real: not yet implemented",
                                        b"",
                                    )
                                }
                                let Port_start = (i - 1) * bottom_border_recv_buffer.rows;
                                mpierr = MPI_Irecv(
                                    bottom_border_recv_buffer
                                        .as_mut_ptr()
                                        .add(Port_start as usize)
                                        .cast(),
                                    csw * nbw * max_threads,
                                    MPI_MATH_DATATYPE_PRECISION_EXPL,
                                    my_prow + 1,
                                    bottom_recv_tag,
                                    MPI_Comm_f2c(mpi_comm_rows),
                                    &mut bottom_recv_request[(i - 1) as usize],
                                );
                            }
                        }
                        if current_local_n <= bottom_msg_length + top_msg_length {
                            if top_msg_length > 0 {
                                if useGPU {
                                    Port_failure(Port_text!(": not yet implemented"), b"")
                                }
                                mpierr = MPI_Wait(
                                    &mut top_recv_request[(i - 1) as usize],
                                    core::ptr::null_mut(),
                                );
                            }
                            Port_for_my_thread!(max_threads, my_thread, {
                                if top_msg_length > 0 {
                                    Port_unpack_border!(
                                        top_border_recv_buffer,
                                        a_off,
                                        top_msg_length,
                                        i,
                                        csw,
                                        my_thread
                                    );
                                }
                                Port_compute!(0, current_local_n, i, my_thread);
                            });
                            mpierr = MPI_Wait(
                                &mut bottom_send_request[(i - 1) as usize],
                                core::ptr::null_mut(),
                            );
                            if bottom_msg_length > 0 {
                                let n_off = current_local_n + nbw - bottom_msg_length + a_off;
                                let b_len = csw * bottom_msg_length * max_threads;
                                Port_pack_border!(
                                    bottom_border_send_buffer,
                                    n_off,
                                    bottom_msg_length,
                                    i,
                                    csw
                                );
                                let Port_start = (i - 1) * bottom_border_send_buffer.rows;
                                mpierr = MPI_Isend(
                                    bottom_border_send_buffer
                                        .as_ptr()
                                        .add(Port_start as usize)
                                        .cast(),
                                    b_len,
                                    MPI_MATH_DATATYPE_PRECISION_EXPL,
                                    my_prow + 1,
                                    top_recv_tag,
                                    MPI_Comm_f2c(mpi_comm_rows),
                                    &mut bottom_send_request[(i - 1) as usize],
                                );
                            }
                        } else {
                            if useGPU {
                                Port_failure("trans_ev_tridi_to_band_real: not yet implemented", b"")
                            }
                            Port_for_my_thread!(max_threads, my_thread, {
                                Port_compute!(
                                    current_local_n - bottom_msg_length,
                                    bottom_msg_length,
                                    i,
                                    my_thread
                                );
                            });
                            mpierr = MPI_Wait(
                                &mut bottom_send_request[(i - 1) as usize],
                                core::ptr::null_mut(),
                            );
                            if bottom_msg_length > 0 {
                                let n_off = current_local_n + nbw - bottom_msg_length + a_off;
                                let b_len = csw * bottom_msg_length * max_threads;
                                Port_pack_border!(
                                    bottom_border_send_buffer,
                                    n_off,
                                    bottom_msg_length,
                                    i,
                                    csw
                                );
                                let Port_start = (i - 1) * bottom_border_send_buffer.rows;
                                mpierr = MPI_Isend(
                                    bottom_border_send_buffer
                                        .as_ptr()
                                        .add(Port_start as usize)
                                        .cast(),
                                    b_len,
                                    MPI_MATH_DATATYPE_PRECISION_EXPL,
                                    my_prow + 1,
                                    top_recv_tag,
                                    MPI_Comm_f2c(mpi_comm_rows),
                                    &mut bottom_send_request[(i - 1) as usize],
                                );
                            }
                            Port_for_my_thread!(max_threads, my_thread, {
                                Port_compute!(
                                    top_msg_length,
                                    current_local_n - top_msg_length - bottom_msg_length,
                                    i,
                                    my_thread
                                );
                            });
                            if top_msg_length > 0 {
                                mpierr = MPI_Wait(
                                    &mut top_recv_request[(i - 1) as usize],
                                    core::ptr::null_mut(),
                                );
                            }
                            Port_for_my_thread!(max_threads, my_thread, {
                                if top_msg_length > 0 {
                                    Port_unpack_border!(
                                        top_border_recv_buffer,
                                        a_off,
                                        top_msg_length,
                                        i,
                                        csw,
                                        my_thread
                                    );
                                }
                                Port_compute!(0, top_msg_length, i, my_thread);
                            });
                        }
                        if next_top_msg_length > 0 {
                            let b_len = csw * next_top_msg_length * max_threads;
                            let Port_start = (i - 1) * top_border_recv_buffer.rows;
                            mpierr = MPI_Irecv(
                                top_border_recv_buffer
                                    .as_mut_ptr()
                                    .add(Port_start as usize)
                                    .cast(),
                                b_len,
                                MPI_MATH_DATATYPE_PRECISION_EXPL,
                                my_prow - 1,
                                top_recv_tag,
                                MPI_Comm_f2c(mpi_comm_rows),
                                &mut top_recv_request[(i - 1) as usize],
                            );
                        }
                        if my_prow > 0 {
                            mpierr = MPI_Wait(
                                &mut top_send_request[(i - 1) as usize],
                                core::ptr::null_mut(),
                            );
                            let b_len = csw * nbw * max_threads;
                            Port_pack_border!(top_border_send_buffer, a_off, nbw, i, csw);
                            let Port_start = (i - 1) * top_border_send_buffer.rows;
                            mpierr = MPI_Isend(
                                top_border_send_buffer
                                    .as_ptr()
                                    .add(Port_start as usize)
                                    .cast(),
                                b_len,
                                MPI_MATH_DATATYPE_PRECISION_EXPL,
                                my_prow - 1,
                                bottom_recv_tag,
                                MPI_Comm_f2c(mpi_comm_rows),
                                &mut top_send_request[(i - 1) as usize],
                            );
                        }
                        if stripe_count > 1 {
                            let Port_previous = if i > 1 { i - 2 } else { stripe_count - 1 };
                            mpierr = MPI_Wait(
                                &mut top_recv_request[Port_previous as usize],
                                core::ptr::null_mut(),
                            );
                        }
                    }
                    top_msg_length = next_top_msg_length;
                } else {
                    for i in 1..=stripe_count {
                        mpierr = MPI_Wait(
                            &mut top_send_request[(i - 1) as usize],
                            core::ptr::null_mut(),
                        );
                    }
                }
                if my_prow == 0 {
                    for j in 0..=nfact - 1 {
                        let num_blk = sweep * nfact + j;
                        if num_blk * nblk >= na {
                            break;
                        }
                        let nbuf = num_blk % num_result_buffers + 1;
                        mpierr = MPI_Wait(
                            &mut result_send_request[(nbuf - 1) as usize],
                            core::ptr::null_mut(),
                        );
                        let dst = num_blk % np_rows;
                        if dst == 0 {
                            if useGPU {
                                Port_failure(Port_text!(": error in cudaMemcpy"), b"")
                            }
                            for i in 1..=(na - num_blk * nblk).min(nblk) {
                                Port_case!($Port_CASE, { pack_row_real_cpu_openmp_double }, {
                                    pack_row_complex_cpu_openmp_double
                                })(
                                    obj,
                                    (aIntern, Port_dims),
                                    &mut row,
                                    j * nblk + i + a_off,
                                    stripe_width,
                                    stripe_count,
                                    max_threads,
                                    thread_width,
                                    l_nev,
                                );
                                for Port_c in 1..=l_nev {
                                    Port_f2!(q,ldq;(num_blk / np_rows) * nblk + i,Port_c) =
                                        row[(Port_c - 1) as usize];
                                }
                            }
                        } else {
                            if useGPU {
                                Port_failure(Port_text!(": error in cudaMemcpy"), b"")
                            }
                            for i in 1..=nblk {
                                let Port_start = result_buffer.position((1, i, nbuf, 1));
                                let Port_result = core::slice::from_raw_parts_mut(
                                    result_buffer.as_mut_ptr().add(Port_start),
                                    l_nev as usize,
                                );
                                Port_case!($Port_CASE, { pack_row_real_cpu_openmp_double }, {
                                    pack_row_complex_cpu_openmp_double
                                })(
                                    obj,
                                    (aIntern, Port_dims),
                                    Port_result,
                                    j * nblk + i + a_off,
                                    stripe_width,
                                    stripe_count,
                                    max_threads,
                                    thread_width,
                                    l_nev,
                                );
                            }
                            let Port_start = result_buffer.position((1, 1, nbuf, 1));
                            mpierr = MPI_Isend(
                                result_buffer.as_mut_ptr().add(Port_start).cast(),
                                l_nev * nblk,
                                MPI_MATH_DATATYPE_PRECISION_EXPL,
                                dst,
                                result_recv_tag,
                                MPI_Comm_f2c(mpi_comm_rows),
                                &mut result_send_request[(nbuf - 1) as usize],
                            );
                        }
                    }
                } else {
                    let mut j = num_bufs_recvd;
                    while j < num_result_blocks {
                        let nbuf = j % num_result_buffers + 1;
                        if next_local_n > 0 {
                            let mut flag = 0;
                            mpierr = MPI_Test(
                                &mut result_recv_request[(nbuf - 1) as usize],
                                &mut flag,
                                core::ptr::null_mut(),
                            );
                            if flag == 0 {
                                break;
                            }
                        } else {
                            mpierr = MPI_Wait(
                                &mut result_recv_request[(nbuf - 1) as usize],
                                core::ptr::null_mut(),
                            );
                        }
                        let num_blk = j * np_rows + my_prow;
                        for i in 1..=(na - num_blk * nblk).min(nblk) {
                            for Port_c in 1..=l_nev {
                                Port_f2!(q,ldq;j * nblk + i,Port_c) = result_buffer[(Port_c, i, nbuf, 1)];
                            }
                        }
                        if j + num_result_buffers < num_result_blocks {
                            let Port_start = result_buffer.position((1, 1, nbuf, 1));
                            mpierr = MPI_Irecv(
                                result_buffer.as_mut_ptr().add(Port_start).cast(),
                                l_nev * nblk,
                                MPI_MATH_DATATYPE_PRECISION_EXPL,
                                0,
                                result_recv_tag,
                                MPI_Comm_f2c(mpi_comm_rows),
                                &mut result_recv_request[(nbuf - 1) as usize],
                            );
                        }
                        j = j + 1;
                    }
                    num_bufs_recvd = j;
                }
                let offset = nbw - top_msg_length;
                if offset < 0 {
                    if wantDebug {
                        Port_write!(error_unit, None;
                            Port_case_text!(
                                $Port_CASE,
                                "ELPA2_trans_ev_tridi_to_band_",
                                ": internal error, offset for shifting = "
                            ),
                            offset
                        );
                    }
                    *success = false;
                    return;
                }
                a_off = a_off + offset;
                if a_off + next_local_n + nbw > a_dim2 {
                    if useGPU {
                        Port_failure("trans_ev_tridi_to_band_real: not yet implemented", b"")
                    }
                    Port_for_my_thread!(max_threads, my_thread, {
                        for i in 1..=stripe_count {
                            for j in top_msg_length + 1..=top_msg_length + next_local_n {
                                for Port_r in 1..=stripe_width {
                                    Port_aIntern!(Port_r, j, i, my_thread) =
                                        Port_aIntern!(Port_r, j + a_off, i, my_thread);
                                }
                            }
                        }
                    });
                    a_off = 0;
                }
            }
            // if (ANY(request /= MPI_REQUEST_NULL)) write(error_unit,*) text,my_prow,my_pcol
            let Port_any = |Port_request: &[MPI_Request], Port_text: &str| {
                if Port_request.iter().any(|&Port_r| Port_r != MPI_REQUEST_NULL) {
                    Port_write!(error_unit, None; Port_text, my_prow, my_pcol);
                }
            };
            Port_any(&top_send_request, "*** ERROR top_send_request ***");
            Port_any(&bottom_send_request, "*** ERROR bottom_send_request ***");
            Port_any(&top_recv_request, "*** ERROR top_recv_request ***");
            Port_any(&bottom_recv_request, "*** ERROR bottom_recv_request ***");
            if my_prow == 0 {
                mpierr = MPI_Waitall(
                    num_result_buffers,
                    result_send_request.as_mut_ptr(),
                    core::ptr::null_mut(),
                );
            }
            Port_any(&result_send_request, "*** ERROR result_send_request ***");
            Port_any(&result_recv_request, "*** ERROR result_recv_request ***");
            let print_flops = 0;
            if my_prow == 0 && my_pcol == 0 && print_flops == 1 {
                Port_write!(error_unit, Some("(\" Kernel time:\",f10.3,\" MFlops: \",es12.5)");
                    kernel_time,
                    kernel_flops as f64 / kernel_time * 1.0e-6
                );
            }
            if useGPU {
                Port_failure("trans_ev_tridi_to_band_real: not yet implemented", b"")
            }
            free(aIntern_ptr);
            Port_deallocate_named!(Port_text; row);
            Port_deallocate(Some(limits), Port_text!(": error when deallocating limits"));
            Port_deallocate_named!(Port_text;
                result_send_request, result_recv_request,
                top_border_send_buffer, top_border_recv_buffer,
                bottom_border_send_buffer, bottom_border_recv_buffer,
                result_buffer, bcast_buffer,
                top_send_request, top_recv_request, bottom_send_request, bottom_recv_request,
            );
        }
    };
}
pub(crate) use Port_trans_ev_tridi_to_band;
