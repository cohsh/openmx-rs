// Original notice from elpa-2018.05.001/elpa2_tridiag_band_template.F90:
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
// ! Copyright of the original code rests with the authors inside the ELPA
// ! consortium. The copyright of any additional modifications shall rest
// ! with their original authors, but shall adhere to the licensing terms
// ! distributed along with the original code in the file "COPYING".
//! Bundled ELPA elpa2_tridiag_band_template.F90, real and complex double, see the ELPA terms in NOTICE.md.
//! Copyright: the original ELPA consortium; see the original COPYING.
//! Original distributed CPU band reduction and OpenMP block pipeline, including
//! neighbor-column, Householder-vector and result redistribution messages.
//! elpa2_compute_real.F90 and elpa2_compute_complex.F90 include it.

macro_rules! Port_tridiag_band {
    ($Port_name:ident, $Port_CASE:ident, $Port_kinds:ident) => {
        #[allow(clippy::missing_safety_doc, clippy::too_many_arguments)]
        pub unsafe fn $Port_name(
            obj: i32,
            na: i32,
            nb: i32,
            nblk: i32,
            a_mat: *const super::precision_kinds::$Port_kinds::Port_rck,
            a_dev: &mut core::mem::MaybeUninit<isize>,
            lda: i32,
            d: *mut f64,
            e: *mut f64,
            matrixCols: i32,
            hh_trans: &mut Option<super::precision_kinds::$Port_kinds::Port_matrix>,
            mpi_comm_rows: i32,
            mpi_comm_cols: i32,
            communicator: i32,
            useGPU: bool,
            wantDebug: bool,
            nrThreads: i32,
        ) {
            use super::elpa2_determine_workload::elpa2_workload::{determine_workload, divide_band};
            use super::precision_kinds::{
                Port_case, Port_case_conjg, Port_case_text, $Port_kinds::*,
            };
            use crate::port_elpa::*;
            macro_rules! Port_text {
                ($Port_after:expr) => {
                    Port_case_text!($Port_CASE, "tridiag_band_", $Port_after)
                };
            }
            const MPI_STATUS_IGNORE: *mut MPI_Status = core::ptr::null_mut();
            const MPI_STATUSES_IGNORE: *mut MPI_Status = core::ptr::null_mut();
            let gpuString = if useGPU { "_gpu" } else { "" };
            let (mut my_pe, mut n_pes, mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) =
                (0, 0, 0, 0, 0, 0, 0);
            mpi_comm_rank(communicator, &mut my_pe, &mut mpierr);
            mpi_comm_size(communicator, &mut n_pes, &mut mpierr);
            mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
            mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
            mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
            mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
            let mut global_id: Vec<i32> = Port_allocate(
                &[np_rows, np_cols],
                Port_text!(": error when allocating global_id "),
            );
            global_id[(my_prow + my_pcol * np_rows) as usize] = my_pe;
            let mut global_id_tmp: Vec<i32> = Port_allocate(
                &[np_rows, np_cols],
                Port_text!(": error when allocating global_id_tmp "),
            );
            global_id_tmp.copy_from_slice(&global_id);
            mpierr = MPI_Allreduce(
                global_id_tmp.as_ptr().cast(),
                global_id.as_mut_ptr().cast(),
                np_rows * np_cols,
                MPI_INTEGER,
                MPI_SUM,
                MPI_Comm_f2c(communicator),
            );
            Port_deallocate_named!(Port_text; global_id_tmp);
            let nblocks_total = (na - 1) / nb + 1;
            let mut block_limits: Vec<i32> = Port_allocate(
                &[n_pes + 1],
                Port_text!(": error when allocating block_limits"),
            );
            divide_band(obj, nblocks_total, n_pes, &mut block_limits);
            let nblocks = block_limits[(my_pe + 1) as usize] - block_limits[my_pe as usize];
            let mut ab = Port_allocate_matrix!(
                Port_matrix(2 * nb, (nblocks + 1) * nb),
                Port_text!(": error when allocating ab")
            );
            let mut n_off = block_limits[my_pe as usize] * nb;
            Port_case!($Port_CASE, { redist_band_real_double }, { redist_band_complex_double })(
                obj,
                a_mat,
                a_dev,
                lda,
                na,
                nblk,
                nb,
                matrixCols,
                mpi_comm_rows,
                mpi_comm_cols,
                communicator,
                &mut ab,
                useGPU,
            );
            let mut limits: Vec<i32> =
                Port_allocate(&[np_rows + 1], Port_text!(": error when allocating limits"));
            determine_workload(obj, na, nb, np_rows, &mut limits);
            let max_blk_size = (1..=np_rows)
                .map(|i| limits[i as usize] - limits[(i - 1) as usize])
                .max()
                .unwrap();
            let mut num_hh_vecs = 0;
            let mut num_chunks = 0;
            let mut nx = na;
            for n in 1..=nblocks_total {
                determine_workload(obj, nx, nb, np_rows, &mut limits);
                let local_size = limits[(my_prow + 1) as usize] - limits[my_prow as usize];
                if (n - 1) % np_cols == my_pcol && local_size > 0 && nx > 1 {
                    num_hh_vecs = num_hh_vecs + local_size;
                    num_chunks = num_chunks + 1;
                }
                nx = nx - nb;
            }
            // hh_trans(nb,num_hh_vecs): every column arrives through the receives below.
            let mut Port_hh_trans = Port_allocate_matrix!(
                Port_matrix(nb, num_hh_vecs),
                Port_case!($Port_CASE, { "tridiag_band_real: error when allocating hh_trans" }, {
                    "tridiag_band_complex: error when allocating hh_trans "
                })
            );
            let mut ireq_hhr: Vec<MPI_Request> =
                Port_allocate(&[num_chunks], Port_text!(": error when allocating ireq_hhr"));
            ireq_hhr.fill(MPI_REQUEST_NULL);
            // MATH_DATATYEP is the misprint of the original source.
            let mut ireq_hhs: Vec<MPI_Request> = Port_allocate(
                &[nblocks],
                "tridiag_band_MATH_DATATYEP: error when allocating ireq_hhs",
            );
            num_hh_vecs = 0;
            num_chunks = 0;
            nx = na;
            let mut nt = 0;
            for n in 1..=nblocks_total {
                determine_workload(obj, nx, nb, np_rows, &mut limits);
                let local_size = limits[(my_prow + 1) as usize] - limits[my_prow as usize];
                if (n - 1) % np_cols == my_pcol && local_size > 0 && nx > 1 {
                    num_chunks = num_chunks + 1;
                    mpierr = MPI_Irecv(
                        Port_hh_trans
                            .as_mut_ptr()
                            .add((nb * num_hh_vecs) as usize)
                            .cast(),
                        nb * local_size,
                        MPI_MATH_DATATYPE_PRECISION_EXPL,
                        nt,
                        10 + n - block_limits[nt as usize],
                        MPI_Comm_f2c(communicator),
                        &mut ireq_hhr[(num_chunks - 1) as usize],
                    );
                    num_hh_vecs = num_hh_vecs + local_size;
                }
                nx = nx - nb;
                if n == block_limits[(nt + 1) as usize] {
                    nt = nt + 1;
                }
            }
            ireq_hhs.fill(MPI_REQUEST_NULL);
            // hh_gath(nb,max_blk_size,nblocks) and hh_send(nb,max_blk_size,nblocks).
            let mut hh_gath = PortArray4::<Port_rck>::Port_new(
                [nb, max_blk_size, nblocks, 1],
                Port_text!(": error when allocating hh_gath"),
            );
            let mut hh_send = PortArray4::<Port_rck>::Port_new(
                [nb, max_blk_size, nblocks, 1],
                Port_text!(": error when allocating hh_send"),
            );
            let mut hh_cnt: Vec<i32> =
                Port_allocate(&[nblocks], Port_text!(": error when allocating hh_cnt"));
            let mut hh_dst: Vec<i32> =
                Port_allocate(&[nblocks], Port_text!(": error when allocating hh_dst"));
            hh_cnt.fill(1);
            hh_dst.fill(0);
            let mut ireq_ab = MPI_REQUEST_NULL;
            let mut ireq_hv = MPI_REQUEST_NULL;
            // snd_limits(0:np_rows,nblocks): column iblk starts at (iblk-1)*(np_rows+1).
            let mut snd_limits: Vec<i32> = Port_allocate(
                &[np_rows + 1, nblocks],
                Port_text!(": error when allocating snd_limits"),
            );
            for iblk in 1..=nblocks {
                let Port_start = ((iblk - 1) * (np_rows + 1)) as usize;
                determine_workload(
                    obj,
                    na - (iblk + block_limits[my_pe as usize] - 1) * nb,
                    nb,
                    np_rows,
                    &mut snd_limits[Port_start..=Port_start + np_rows as usize],
                );
            }
            let mut max_threads = nrThreads;
            max_threads = max_threads.min(nblocks / 2);
            if max_threads == 0 {
                max_threads = 1;
            }
            let mut omp_block_limits: Vec<i32> = Port_allocate(
                &[max_threads + 1],
                Port_text!(": error when allocating omp_block_limits"),
            );
            divide_band(obj, nblocks, max_threads, &mut omp_block_limits);
            // Original hv_t(nb,max_threads), tau_t(max_threads), initialized to zero.
            let mut hv_t = Port_allocate_matrix!(
                Port_matrix(nb, max_threads),
                Port_text!(": error when allocating hv_t, tau_t")
            );
            let mut tau_t: Vec<Port_rck> =
                Port_allocate(&[max_threads], Port_text!(": error when allocating hv_t, tau_t"));
            let mut hv = Port_zeros::<Port_rck>(&[nb]);
            let mut hv_new = Port_zeros::<Port_rck>(&[nb]);
            let mut hd = Port_zeros::<Port_rck>(&[nb]);
            let mut hs = Port_zeros::<Port_rck>(&[nb]);
            let mut h = Port_zeros::<Port_rck>(&[nb]);
            // Original persistent send buffers: wait before every later overwrite.
            let mut ab_s = Port_zeros::<Port_rck>(&[nb + 1]);
            let mut hv_s = Port_zeros::<Port_rck>(&[nb]);
            let mut na_s = block_limits[my_pe as usize] * nb + 1;
            if my_pe > 0 && na_s <= na {
                for Port_r in 1..=nb + 1 {
                    ab_s[(Port_r - 1) as usize] = ab[(Port_r, na_s - n_off)];
                }
                mpierr = MPI_Isend(
                    ab_s.as_ptr().cast(),
                    nb + 1,
                    MPI_MATH_DATATYPE_PRECISION_EXPL,
                    my_pe - 1,
                    1,
                    MPI_Comm_f2c(communicator),
                    &mut ireq_ab,
                );
            }
            for istep in 1..=na - 1 - block_limits[my_pe as usize] * nb {
                let mut tau = ZERO;
                if my_pe == 0 {
                    let n = (na - na_s).min(nb);
                    hv.fill(ZERO);
                    tau = ZERO;
                    // The last step (istep=na-1) of the real case only sends the last HH vectors: the
                    // sign of the last element is not flipped. That of the complex case makes the last
                    // subdiagonal element a real number.
                    if Port_case!($Port_CASE, { istep < na - 1 }, { true }) {
                        let mut vnorm2 = 0.0;
                        for Port_r in 3..=n + 1 {
                            Port_case! { $Port_CASE, {
                                vnorm2 = vnorm2 + ab[(Port_r, na_s - n_off)] * ab[(Port_r, na_s - n_off)];
                            }, {
                                // sum(real(ab)**2+dimag(ab)**2) over the column, upward from zero.
                                let Port_z = ab[(Port_r, na_s - n_off)];
                                vnorm2 = vnorm2 + (Port_z.r * Port_z.r + Port_z.i * Port_z.i);
                            } }
                        }
                        Port_case! { $Port_CASE, {}, {
                            if n < 2 {
                                vnorm2 = 0.0;
                            }
                        } }
                        let mut hf = ZERO;
                        Port_case!($Port_CASE, { hh_transform_real_double }, {
                            hh_transform_complex_double
                        })(
                            obj,
                            &mut ab[(2, na_s - n_off)],
                            vnorm2,
                            &mut hf,
                            &mut tau,
                            wantDebug,
                        );
                        hv[0] = ONE;
                        for Port_r in 2..=n {
                            hv[(Port_r - 1) as usize] = ab[(Port_r + 1, na_s - n_off)] * hf;
                        }
                    }
                    *d.offset((istep - 1) as isize) =
                        Port_case!($Port_CASE, { ab[(1, na_s - n_off)] }, { ab[(1, na_s - n_off)].r });
                    *e.offset((istep - 1) as isize) =
                        Port_case!($Port_CASE, { ab[(2, na_s - n_off)] }, { ab[(2, na_s - n_off)].r });
                    if istep == na - 1 {
                        *d.offset((na - 1) as isize) = Port_case!($Port_CASE, {
                            ab[(1, na_s + 1 - n_off)]
                        }, {
                            ab[(1, na_s + 1 - n_off)].r
                        });
                        *e.offset((na - 1) as isize) = 0.0;
                    }
                } else if na > na_s {
                    mpierr = MPI_Recv(
                        hv.as_mut_ptr().cast(),
                        nb,
                        MPI_MATH_DATATYPE_PRECISION_EXPL,
                        my_pe - 1,
                        2,
                        MPI_Comm_f2c(communicator),
                        MPI_STATUS_IGNORE,
                    );
                    tau = hv[0];
                    hv[0] = ONE;
                }
                na_s = na_s + 1;
                if na_s - n_off > nb {
                    for Port_c in 1..=nblocks * nb {
                        for Port_r in 1..=2 * nb {
                            ab[(Port_r, Port_c)] = ab[(Port_r, Port_c + nb)];
                        }
                    }
                    for Port_c in nblocks * nb + 1..=(nblocks + 1) * nb {
                        for Port_r in 1..=2 * nb {
                            ab[(Port_r, Port_c)] = ZERO;
                        }
                    }
                    n_off = n_off + nb;
                }
                if max_threads > 1 {
                    // F90 535--748: each worker follows its predecessor by one
                    // reduction cycle. The two joined teams keep MPI outside OpenMP.
                    for Port_r in 1..=nb {
                        hv_t[(Port_r, 1)] = hv[(Port_r - 1) as usize];
                    }
                    tau_t[0] = tau;
                    for iter in 1..=2 {
                        // Raw aliases preserve disjoint worker columns/blocks without
                        // creating concurrent mutable references to whole Rust arrays.
                        let Port_ab = ab.as_mut_ptr();
                        let Port_hv_t = hv_t.as_mut_ptr();
                        let Port_tau_t = tau_t.as_mut_ptr();
                        let Port_hh_cnt = hh_cnt.as_mut_ptr();
                        let Port_hh_dims = hh_gath.dims;
                        let Port_hh_gath = hh_gath.as_mut_ptr();
                        crate::port_openmp::port_parallel_num_threads(max_threads as u32, &|| {
                            let ab = Port_ab;
                            let hv_t = Port_hv_t;
                            let tau_t = Port_tau_t;
                            let hh_cnt = Port_hh_cnt;
                            let hh_gath = Port_hh_gath;
                            // Original private(my_thread,my_block_s,my_block_e,iblk,
                            // ns,ne,hv,tau,nc,nr,hs,hd,vnorm2,hf,x,h,i).
                            let mut hv = Port_zeros::<Port_rck>(&[nb]);
                            let mut hs = Port_zeros::<Port_rck>(&[nb]);
                            let mut hd = Port_zeros::<Port_rck>(&[nb]);
                            let mut h = Port_zeros::<Port_rck>(&[nb]);
                            let (
                                mut my_thread,
                                mut my_block_s,
                                mut my_block_e,
                                mut iblk,
                                mut ns,
                                mut ne,
                                mut nc,
                                mut nr,
                                mut i,
                            ) = (0, 0, 0, 0, 0, 0, 0, 0, 0);
                            let (mut tau, mut vnorm2, mut hf, mut x) = (ZERO, 0.0f64, ZERO, ZERO);
                            crate::port_openmp::port_for_static_chunk(
                                1,
                                (max_threads + 1).into(),
                                1,
                                1,
                                |Port_first, Port_last| {
                                    my_thread = Port_first as i32;
                                    while my_thread < Port_last as i32 {
                                        if iter == 1 {
                                            my_block_s = omp_block_limits[(my_thread - 1) as usize] + 1;
                                            my_block_e = my_block_s;
                                        } else {
                                            my_block_s = omp_block_limits[(my_thread - 1) as usize] + 2;
                                            my_block_e = omp_block_limits[my_thread as usize];
                                        }
                                        iblk = my_block_s;
                                        while iblk <= my_block_e {
                                            ns = na_s + (iblk - 1) * nb - n_off - my_thread + 1;
                                            ne = ns + nb - 1;
                                            if istep < my_thread || ns + n_off > na {
                                                break;
                                            }
                                            for Port_r in 1..=nb {
                                                hv[(Port_r - 1) as usize] =
                                                    Port_f2!(hv_t,nb;Port_r,my_thread);
                                            }
                                            tau = *tau_t.add((my_thread - 1) as usize);
                                            *hh_cnt.add((iblk - 1) as usize) += 1;
                                            // hh_gath(nb,max_blk_size,nblocks), all bounds 1-based.
                                            let Port_col = *hh_cnt.add((iblk - 1) as usize);
                                            let Port_base = hh_gath.add(Port_position4(
                                                Port_hh_dims, [1, Port_col, iblk, 1],
                                            ));
                                            *Port_base = tau;
                                            for Port_r in 2..=nb {
                                                *Port_base.add((Port_r - 1) as usize) =
                                                    hv[(Port_r - 1) as usize];
                                            }
                                            nc = (na - ns - n_off + 1).min(nb);
                                            nr = (na - nb - ns - n_off + 1).min(nb);
                                            Port_case!($Port_CASE, { PRECISION_SYMV }, { PRECISION_HEMV })(
                                                b"L".as_ptr(),
                                                &nc,
                                                &tau,
                                                ab.add(((ns - 1) * 2 * nb) as usize),
                                                &(2 * nb - 1),
                                                hv.as_ptr(),
                                                &1,
                                                &ZERO,
                                                hd.as_mut_ptr(),
                                                &1,
                                                1,
                                            );
                                            x = ZERO;
                                            for Port_r in 1..=nc {
                                                x = x + Port_case_conjg!($Port_CASE, hv[(Port_r - 1) as usize])
                                                    * hd[(Port_r - 1) as usize];
                                            }
                                            x = x * Port_case_conjg!($Port_CASE, tau);
                                            for Port_r in 1..=nc {
                                                hd[(Port_r - 1) as usize] = hd[(Port_r - 1) as usize]
                                                    - 0.5 * x * hv[(Port_r - 1) as usize];
                                            }
                                            Port_case!($Port_CASE, { PRECISION_SYR2 }, { PRECISION_HER2 })(
                                                b"L".as_ptr(),
                                                &nc,
                                                &-ONE,
                                                hd.as_ptr(),
                                                &1,
                                                hv.as_ptr(),
                                                &1,
                                                ab.add(((ns - 1) * 2 * nb) as usize),
                                                &(2 * nb - 1),
                                                1,
                                            );
                                            for Port_r in 1..=nb {
                                                Port_f2!(hv_t,nb;Port_r,my_thread) = ZERO;
                                            }
                                            *tau_t.add((my_thread - 1) as usize) = ZERO;
                                            if nr <= 0 {
                                                iblk += 1;
                                                continue;
                                            }
                                            PRECISION_GEMV(
                                                b"N".as_ptr(),
                                                &nr,
                                                &nb,
                                                &tau,
                                                ab.add((nb + (ns - 1) * 2 * nb) as usize),
                                                &(2 * nb - 1),
                                                hv.as_ptr(),
                                                &1,
                                                &ZERO,
                                                hs.as_mut_ptr(),
                                                &1,
                                                1,
                                            );
                                            if nr > 1 {
                                                for Port_r in 1..=nr {
                                                    Port_f2!(ab,2*nb;nb+Port_r,ns) = Port_f2!(ab,2*nb;nb+Port_r,ns)
                                                        - hs[(Port_r - 1) as usize];
                                                }
                                                vnorm2 = 0.0;
                                                for Port_r in nb + 2..=nb + nr {
                                                    Port_case! { $Port_CASE, {
                                                        vnorm2 = vnorm2
                                                            + Port_f2!(ab,2*nb;Port_r,ns)
                                                                * Port_f2!(ab,2*nb;Port_r,ns);
                                                    }, {
                                                        let Port_z = Port_f2!(ab,2*nb;Port_r,ns);
                                                        vnorm2 = vnorm2
                                                            + (Port_z.r * Port_z.r + Port_z.i * Port_z.i);
                                                    } }
                                                }
                                                Port_case!($Port_CASE, { hh_transform_real_double }, {
                                                    hh_transform_complex_double
                                                })(
                                                    obj,
                                                    &mut Port_f2!(ab,2*nb;nb+1,ns),
                                                    vnorm2,
                                                    &mut hf,
                                                    &mut *tau_t.add((my_thread - 1) as usize),
                                                    wantDebug,
                                                );
                                                Port_f2!(hv_t,nb;1,my_thread) = ONE;
                                                for Port_r in 2..=nr {
                                                    Port_f2!(hv_t,nb;Port_r,my_thread) =
                                                        Port_f2!(ab,2*nb;nb+Port_r,ns) * hf;
                                                }
                                                for Port_r in nb + 2..=2 * nb {
                                                    Port_f2!(ab,2*nb;Port_r,ns) = ZERO;
                                                }
                                                PRECISION_GEMV(
                                                    BLAS_TRANS_OR_CONJ.as_ptr(),
                                                    &nr,
                                                    &(nb - 1),
                                                    tau_t.add((my_thread - 1) as usize),
                                                    ab.add(((nb - 1) + ns * 2 * nb) as usize),
                                                    &(2 * nb - 1),
                                                    hv_t.add(((my_thread - 1) * nb) as usize),
                                                    &1,
                                                    &ZERO,
                                                    h.as_mut_ptr().add(1),
                                                    &1,
                                                    1,
                                                );
                                                x = ZERO;
                                                for Port_r in 1..=nr {
                                                    x = x + Port_case_conjg!($Port_CASE, hs[(Port_r - 1) as usize])
                                                        * Port_f2!(hv_t,nb;Port_r,my_thread);
                                                }
                                                x = x * *tau_t.add((my_thread - 1) as usize);
                                                for Port_r in 2..=nb {
                                                    h[(Port_r - 1) as usize] = h[(Port_r - 1) as usize]
                                                        - x * hv[(Port_r - 1) as usize];
                                                }
                                                i = 2;
                                                while i <= nb {
                                                    for Port_r in 1..=nr {
                                                        Port_f2!(ab,2*nb;1+nb-i+Port_r,i+ns-1) = Port_f2!(ab,2*nb;1+nb-i+Port_r,i+ns-1)
                                                            - Port_f2!(hv_t,nb;Port_r,my_thread)
                                                                * Port_case_conjg!($Port_CASE, h[(i - 1) as usize])
                                                            - hs[(Port_r - 1) as usize]
                                                                * Port_case_conjg!($Port_CASE, hv[(i - 1) as usize]);
                                                    }
                                                    i += 1;
                                                }
                                            } else {
                                                Port_f2!(ab,2*nb;nb+1,ns) =
                                                    Port_f2!(ab,2*nb;nb+1,ns) - hs[0];
                                                i = 2;
                                                while i <= nb {
                                                    Port_f2!(ab,2*nb;2+nb-i,i+ns-1) = Port_f2!(ab,2*nb;2+nb-i,i+ns-1)
                                                        - hs[0] * Port_case_conjg!($Port_CASE, hv[(i - 1) as usize]);
                                                    i += 1;
                                                }
                                                Port_f2!(hv_t,nb;1,my_thread) = ONE;
                                            }
                                            iblk += 1;
                                        }
                                        my_thread += 1;
                                    }
                                },
                            );
                        });
                        if iter == 1 {
                            if my_pe > 0 && na_s <= na {
                                mpierr = MPI_Wait(&mut ireq_ab, MPI_STATUS_IGNORE);
                                for Port_r in 1..=nb + 1 {
                                    ab_s[(Port_r - 1) as usize] = ab[(Port_r, na_s - n_off)];
                                }
                                mpierr = MPI_Isend(
                                    ab_s.as_ptr().cast(),
                                    nb + 1,
                                    MPI_MATH_DATATYPE_PRECISION_EXPL,
                                    my_pe - 1,
                                    1,
                                    MPI_Comm_f2c(communicator),
                                    &mut ireq_ab,
                                );
                            }
                            let ne = na_s + nblocks * nb - (max_threads - 1) - 1;
                            if istep >= max_threads && ne <= na {
                                mpierr = MPI_Recv(
                                    ab.as_mut_ptr()
                                        .add(((ne - n_off - 1) * 2 * nb) as usize)
                                        .cast(),
                                    nb + 1,
                                    MPI_MATH_DATATYPE_PRECISION_EXPL,
                                    my_pe + 1,
                                    1,
                                    MPI_Comm_f2c(communicator),
                                    MPI_STATUS_IGNORE,
                                );
                            }
                        } else {
                            let ne = na_s + nblocks * nb - (max_threads - 1) - 1;
                            if istep >= max_threads && ne < na {
                                mpierr = MPI_Wait(&mut ireq_hv, MPI_STATUS_IGNORE);
                                hv_s[0] = tau_t[(max_threads - 1) as usize];
                                for Port_r in 2..=nb {
                                    hv_s[(Port_r - 1) as usize] = hv_t[(Port_r, max_threads)];
                                }
                                mpierr = MPI_Isend(
                                    hv_s.as_ptr().cast(),
                                    nb,
                                    MPI_MATH_DATATYPE_PRECISION_EXPL,
                                    my_pe + 1,
                                    2,
                                    MPI_Comm_f2c(communicator),
                                    &mut ireq_hv,
                                );
                            }
                            for my_thread in (2..=max_threads).rev() {
                                for Port_r in 1..=nb {
                                    hv_t[(Port_r, my_thread)] = hv_t[(Port_r, my_thread - 1)];
                                }
                                tau_t[(my_thread - 1) as usize] = tau_t[(my_thread - 2) as usize];
                            }
                        }
                    }
                } else {
                    for iblk in 1..=nblocks {
                        let ns = na_s + (iblk - 1) * nb - n_off;
                        let ne = ns + nb - 1;
                        if ns + n_off > na {
                            break;
                        }
                        hh_cnt[(iblk - 1) as usize] += 1;
                        hh_gath[(1, hh_cnt[(iblk - 1) as usize], iblk, 1)] = tau;
                        for Port_r in 2..=nb {
                            hh_gath[(Port_r, hh_cnt[(iblk - 1) as usize], iblk, 1)] =
                                hv[(Port_r - 1) as usize];
                        }
                        let nc = (na - ns - n_off + 1).min(nb);
                        let nr = (na - nb - ns - n_off + 1).min(nb);
                        if iblk == nblocks && nc == nb {
                            ab[(1, ne)] = ZERO;
                            Port_case!($Port_CASE, { PRECISION_SYMV }, { PRECISION_HEMV })(
                                b"L".as_ptr(),
                                &nc,
                                &tau,
                                ab.as_ptr().add(((ns - 1) * 2 * nb) as usize),
                                &(2 * nb - 1),
                                hv.as_ptr(),
                                &1,
                                &ZERO,
                                hd.as_mut_ptr(),
                                &1,
                                1,
                            );
                            if nr > 0 {
                                PRECISION_GEMV(
                                    b"N".as_ptr(),
                                    &nr,
                                    &(nb - 1),
                                    &tau,
                                    ab.as_ptr().add((nb + (ns - 1) * 2 * nb) as usize),
                                    &(2 * nb - 1),
                                    hv.as_ptr(),
                                    &1,
                                    &ZERO,
                                    hs.as_mut_ptr(),
                                    &1,
                                    1,
                                );
                            }
                            mpierr = MPI_Recv(
                                ab.as_mut_ptr().add(((ne - 1) * 2 * nb) as usize).cast(),
                                nb + 1,
                                MPI_MATH_DATATYPE_PRECISION_EXPL,
                                my_pe + 1,
                                1,
                                MPI_Comm_f2c(communicator),
                                MPI_STATUS_IGNORE,
                            );
                            for Port_r in 1..=nr {
                                hs[(Port_r - 1) as usize] = hs[(Port_r - 1) as usize]
                                    + ab[(Port_r + 1, ne)] * tau * hv[(nb - 1) as usize];
                            }
                            hd[(nb - 1) as usize] =
                                hd[(nb - 1) as usize] + ab[(1, ne)] * hv[(nb - 1) as usize] * tau;
                        } else {
                            Port_case!($Port_CASE, { PRECISION_SYMV }, { PRECISION_HEMV })(
                                b"L".as_ptr(),
                                &nc,
                                &tau,
                                ab.as_ptr().add(((ns - 1) * 2 * nb) as usize),
                                &(2 * nb - 1),
                                hv.as_ptr(),
                                &1,
                                &ZERO,
                                hd.as_mut_ptr(),
                                &1,
                                1,
                            );
                            if nr > 0 {
                                PRECISION_GEMV(
                                    b"N".as_ptr(),
                                    &nr,
                                    &nb,
                                    &tau,
                                    ab.as_ptr().add((nb + (ns - 1) * 2 * nb) as usize),
                                    &(2 * nb - 1),
                                    hv.as_ptr(),
                                    &1,
                                    &ZERO,
                                    hs.as_mut_ptr(),
                                    &1,
                                    1,
                                );
                            }
                        }
                        hv_new.fill(ZERO);
                        let mut tau_new = ZERO;
                        if nr > 0 {
                            for Port_r in 1..=nr {
                                ab[(nb + Port_r, ns)] = ab[(nb + Port_r, ns)] - hs[(Port_r - 1) as usize];
                            }
                            if nr > 1 {
                                let mut vnorm2 = 0.0;
                                for Port_r in nb + 2..=nb + nr {
                                    Port_case! { $Port_CASE, {
                                        vnorm2 = vnorm2 + ab[(Port_r, ns)] * ab[(Port_r, ns)];
                                    }, {
                                        let Port_z = ab[(Port_r, ns)];
                                        vnorm2 = vnorm2 + (Port_z.r * Port_z.r + Port_z.i * Port_z.i);
                                    } }
                                }
                                let mut hf = ZERO;
                                Port_case!($Port_CASE, { hh_transform_real_double }, {
                                    hh_transform_complex_double
                                })(
                                    obj,
                                    &mut ab[(nb + 1, ns)],
                                    vnorm2,
                                    &mut hf,
                                    &mut tau_new,
                                    wantDebug,
                                );
                                hv_new[0] = ONE;
                                for Port_r in 2..=nr {
                                    hv_new[(Port_r - 1) as usize] = ab[(nb + Port_r, ns)] * hf;
                                }
                                for Port_r in nb + 2..=2 * nb {
                                    ab[(Port_r, ns)] = ZERO;
                                }
                            }
                            if iblk == nblocks {
                                mpierr = MPI_Wait(&mut ireq_hv, MPI_STATUS_IGNORE);
                                hv_s[0] = tau_new;
                                hv_s[1..].copy_from_slice(&hv_new[1..]);
                                mpierr = MPI_Isend(
                                    hv_s.as_ptr().cast(),
                                    nb,
                                    MPI_MATH_DATATYPE_PRECISION_EXPL,
                                    my_pe + 1,
                                    2,
                                    MPI_Comm_f2c(communicator),
                                    &mut ireq_hv,
                                );
                            }
                        }
                        // dot_product(hv(1:nc),hd(1:nc)) = sum(conjg(hv)*hd), upward from zero.
                        let mut x = ZERO;
                        for Port_r in 1..=nc {
                            x = x + Port_case_conjg!($Port_CASE, hv[(Port_r - 1) as usize])
                                * hd[(Port_r - 1) as usize];
                        }
                        x = x * Port_case_conjg!($Port_CASE, tau);
                        for Port_r in 1..=nc {
                            hd[(Port_r - 1) as usize] =
                                hd[(Port_r - 1) as usize] - 0.5 * x * hv[(Port_r - 1) as usize];
                        }
                        if my_pe > 0 && iblk == 1 {
                            for Port_r in 1..=nc {
                                ab[(Port_r, ns)] = ab[(Port_r, ns)]
                                    - hd[(Port_r - 1) as usize] * Port_case_conjg!($Port_CASE, hv[0])
                                    - hv[(Port_r - 1) as usize] * Port_case_conjg!($Port_CASE, hd[0]);
                            }
                            mpierr = MPI_Wait(&mut ireq_ab, MPI_STATUS_IGNORE);
                            for Port_r in 1..=nb + 1 {
                                ab_s[(Port_r - 1) as usize] = ab[(Port_r, ns)];
                            }
                            mpierr = MPI_Isend(
                                ab_s.as_ptr().cast(),
                                nb + 1,
                                MPI_MATH_DATATYPE_PRECISION_EXPL,
                                my_pe - 1,
                                1,
                                MPI_Comm_f2c(communicator),
                                &mut ireq_ab,
                            );
                            if nc > 1 {
                                Port_case!($Port_CASE, { PRECISION_SYR2 }, { PRECISION_HER2 })(
                                    b"L".as_ptr(),
                                    &(nc - 1),
                                    &-ONE,
                                    hd.as_ptr().add(1),
                                    &1,
                                    hv.as_ptr().add(1),
                                    &1,
                                    ab.as_mut_ptr().add((ns * 2 * nb) as usize),
                                    &(2 * nb - 1),
                                    1,
                                );
                            }
                        } else {
                            Port_case!($Port_CASE, { PRECISION_SYR2 }, { PRECISION_HER2 })(
                                b"L".as_ptr(),
                                &nc,
                                &-ONE,
                                hd.as_ptr(),
                                &1,
                                hv.as_ptr(),
                                &1,
                                ab.as_mut_ptr().add(((ns - 1) * 2 * nb) as usize),
                                &(2 * nb - 1),
                                1,
                            );
                        }
                        if nr > 0 {
                            if nr > 1 {
                                PRECISION_GEMV(
                                    BLAS_TRANS_OR_CONJ.as_ptr(),
                                    &nr,
                                    &(nb - 1),
                                    &tau_new,
                                    ab.as_ptr().add(((nb - 1) + ns * 2 * nb) as usize),
                                    &(2 * nb - 1),
                                    hv_new.as_ptr(),
                                    &1,
                                    &ZERO,
                                    h.as_mut_ptr().add(1),
                                    &1,
                                    1,
                                );
                                let mut x = ZERO;
                                for Port_r in 1..=nr {
                                    x = x + Port_case_conjg!($Port_CASE, hs[(Port_r - 1) as usize])
                                        * hv_new[(Port_r - 1) as usize];
                                }
                                x = x * tau_new;
                                for Port_r in 2..=nb {
                                    h[(Port_r - 1) as usize] =
                                        h[(Port_r - 1) as usize] - x * hv[(Port_r - 1) as usize];
                                }
                                for i in 2..=nb {
                                    for Port_k in 1..=nr {
                                        let (Port_i, Port_j) = (1 + nb - i + Port_k, i + ns - 1);
                                        ab[(Port_i, Port_j)] = ab[(Port_i, Port_j)]
                                            - hv_new[(Port_k - 1) as usize]
                                                * Port_case_conjg!($Port_CASE, h[(i - 1) as usize])
                                            - hs[(Port_k - 1) as usize]
                                                * Port_case_conjg!($Port_CASE, hv[(i - 1) as usize]);
                                    }
                                }
                            } else {
                                for i in 2..=nb {
                                    ab[(2 + nb - i, i + ns - 1)] = ab[(2 + nb - i, i + ns - 1)]
                                        - hs[0] * Port_case_conjg!($Port_CASE, hv[(i - 1) as usize]);
                                }
                            }
                        }
                        hv.copy_from_slice(&hv_new);
                        tau = tau_new;
                    }
                }
                for iblk in 1..=nblocks {
                    let Port_l = &snd_limits[((iblk - 1) * (np_rows + 1)) as usize..];
                    let Port_d = hh_dst[(iblk - 1) as usize];
                    if Port_d >= np_rows {
                        break;
                    }
                    if Port_l[(Port_d + 1) as usize] == Port_l[Port_d as usize] {
                        break;
                    }
                    let Port_n = Port_l[(Port_d + 1) as usize] - Port_l[Port_d as usize];
                    if hh_cnt[(iblk - 1) as usize] == Port_n {
                        mpierr = MPI_Wait(&mut ireq_hhs[(iblk - 1) as usize], MPI_STATUS_IGNORE);
                        for Port_c in 1..=hh_cnt[(iblk - 1) as usize] {
                            for Port_r in 1..=nb {
                                hh_send[(Port_r, Port_c, iblk, 1)] = hh_gath[(Port_r, Port_c, iblk, 1)];
                            }
                        }
                        // global_id(hh_dst(iblk), mod(iblk+block_limits(my_pe)-1,np_cols))
                        let Port_pcol = (iblk + block_limits[my_pe as usize] - 1) % np_cols;
                        mpierr = MPI_Isend(
                            hh_send
                                .as_mut_ptr()
                                .add(hh_send.position((1, 1, iblk, 1)))
                                .cast(),
                            nb * hh_cnt[(iblk - 1) as usize],
                            MPI_MATH_DATATYPE_PRECISION_EXPL,
                            global_id[(Port_d + Port_pcol * np_rows) as usize],
                            10 + iblk,
                            MPI_Comm_f2c(communicator),
                            &mut ireq_hhs[(iblk - 1) as usize],
                        );
                        hh_cnt[(iblk - 1) as usize] = 0;
                        hh_dst[(iblk - 1) as usize] = hh_dst[(iblk - 1) as usize] + 1;
                    }
                }
            }
            mpierr = MPI_Wait(&mut ireq_ab, MPI_STATUS_IGNORE);
            mpierr = MPI_Wait(&mut ireq_hv, MPI_STATUS_IGNORE);
            mpierr = MPI_Waitall(nblocks, ireq_hhs.as_mut_ptr(), MPI_STATUSES_IGNORE);
            mpierr = MPI_Waitall(num_chunks, ireq_hhr.as_mut_ptr(), MPI_STATUSES_IGNORE);
            mpierr = MPI_Barrier(MPI_Comm_f2c(communicator));
            Port_deallocate(Some(ab), Port_text!(": error when deallocating ab"));
            Port_deallocate(
                Some((ireq_hhr, ireq_hhs)),
                Port_text!(": error when deallocating ireq_hhr, ireq_hhs"),
            );
            Port_deallocate(
                Some((hh_cnt, hh_dst)),
                Port_text!(": error when deallocating hh_cnt, hh_dst"),
            );
            Port_deallocate(
                Some((hh_gath, hh_send)),
                Port_text!(": error when deallocating hh_gath, hh_send"),
            );
            Port_deallocate(
                Some((limits, snd_limits)),
                Port_text!(": error when deallocating limits, send_limits"),
            );
            Port_deallocate(Some(block_limits), Port_text!(": error when deallocating block_limits"));
            // The original DEALLOCATE diagnostic says "allocating".
            Port_deallocate(Some(global_id), Port_text!(": error when allocating global_id"));
            *hh_trans = Some(Port_hh_trans);
        }
    };
}
pub(crate) use Port_tridiag_band;
