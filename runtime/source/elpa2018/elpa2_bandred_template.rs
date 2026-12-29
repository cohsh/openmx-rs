// Original notice from elpa-2018.05.001/elpa2_bandred_template.F90:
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
// !
// ! ELPA1 -- Faster replacements for ScaLAPACK symmetric eigenvalue routines
// !
// ! Copyright of the original code rests with the authors inside the ELPA
// ! consortium. The copyright of any additional modifications shall rest
// ! with their original authors, but shall adhere to the licensing terms
// ! distributed along with the original code in the file "COPYING".
// ! ELPA2 -- 2-stage solver for ELPA
// !
// ! Copyright of the original code rests with the authors inside the ELPA
// ! consortium. The copyright of any additional modifications shall rest
// ! with their original authors, but shall adhere to the licensing terms
// ! distributed along with the original code in the file "COPYING".
//! Bundled ELPA elpa2_bandred_template.F90, see the ELPA terms in NOTICE.md.
//! Copyright: the original ELPA consortium; see the original COPYING.
//! Reduction with the original distributed row/column collectives and worker regions.
//! elpa2_compute_real.F90 and elpa2_compute_complex.F90 include it.
use core::ffi::c_long;

// Algorithm 4 has its `!$omp parallel` and `!$omp do` in `#if REALCASE == 1`. The complex case
// runs the region and its loops once, without a team.
pub(crate) fn Port_no_parallel<F: Fn()>(port_body: &F) {
    port_body()
}
pub(crate) fn Port_no_do<F: FnMut(c_long, c_long)>(
    port_start: c_long,
    port_end: c_long,
    port_increment: c_long,
    mut port_body: F,
) {
    let _ = port_increment;
    port_body(port_start, port_end)
}
pub(crate) fn Port_no_do_chunk<F: FnMut(c_long, c_long)>(
    port_start: c_long,
    port_end: c_long,
    port_increment: c_long,
    port_chunk: c_long,
    port_body: F,
) {
    let _ = port_chunk;
    Port_no_do(port_start, port_end, port_increment, port_body)
}

/// `useQR` is an argument of the real case only.
macro_rules! Port_bandred {
    ($Port_name:ident, $Port_CASE:ident, $Port_kinds:ident $(, $useQR:ident)?) => {
        #[allow(clippy::too_many_arguments)]
        pub(crate) unsafe fn $Port_name(
            obj: i32,
            na: i32,
            a_mat: *mut super::precision_kinds::$Port_kinds::Port_rck,
            a_dev: &mut core::mem::MaybeUninit<isize>,
            lda: i32,
            nblk: i32,
            nbw: i32,
            matrixCols: i32,
            numBlocks: i32,
            mpi_comm_rows: i32,
            mpi_comm_cols: i32,
            tmat: &mut crate::port_elpa::PortArray4<super::precision_kinds::$Port_kinds::Port_rck>,
            tmat_dev: &mut core::mem::MaybeUninit<isize>,
            wantDebug: bool,
            useGPU: bool,
            success: &mut bool
            $(, $useQR: bool)?,
            max_threads: i32,
        ) {
            use super::elpa2_bandred_template::{Port_no_do, Port_no_do_chunk, Port_no_parallel};
            use super::elpa_utilities::{least_common_multiple, local_index, pcol, prow};
            use super::precision_kinds::{
                Port_case, Port_case_conjg, Port_case_text, $Port_kinds::*,
            };
            use crate::port_elpa::*;
            use crate::port_openmp::{
                parallel, port_barrier, port_for_static, port_for_static_chunk, port_single,
            };
            use core::sync::atomic::{AtomicI32 as Port_AtomicI32, Ordering as Port_Ordering};
            macro_rules! Port_text {
                ($Port_after:expr) => {
                    Port_case_text!($Port_CASE, "bandred_", $Port_after)
                };
            }
            // These arrays are allocated together on every completed step.
            // Both ALLOCATED checks (inside and after the loop) consume the same owners.
            let mut Port_work = None;
            let Port_release = |Port_work| {
                if let Some((vr, umcCPU, vmrCPU)) = Port_work {
                    Port_deallocate_named!(Port_text; vr, umcCPU, vmrCPU);
                }
            };
            let Port_check_vmr = || {
                if useGPU {
                    Port_failure(Port_text!(": error in cudaMemcpy vmr_dev 4"), b"")
                }
            };
            let _ = (a_dev, matrixCols, numBlocks, tmat_dev);
            // This build never allocates the CUDA arrays or sets their leading dimensions.
            let mut vmrCUDA: Vec<Port_rck> = Vec::new();
            let mut umcCUDA: Vec<Port_rck> = Vec::new();
            let (cur_l_rows, cur_l_cols) = (0, 0);
            let gpuString = if useGPU { "_gpu" } else { "" };
            let mut useGPU_reduction_lower_block_to_tridiagonal = false;
            if useGPU {
                useGPU_reduction_lower_block_to_tridiagonal = true;
                $(
                    if $useQR {
                        useGPU_reduction_lower_block_to_tridiagonal = false;
                    }
                )?
            }
            let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
            mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
            mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
            mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
            mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
            *success = true;
            if nbw % nblk != 0 {
                if my_prow == 0 && my_pcol == 0 {
                    *success = false;
                    return;
                }
            }
            let mut tile_size = nblk * least_common_multiple(np_rows, np_cols);
            let mut min_tile_size = 0;
            if min_tile_size == 0 {
                min_tile_size = 128 * np_rows.max(np_cols);
            }
            tile_size = ((min_tile_size - 1) / tile_size + 1) * tile_size;
            let l_rows_tile = tile_size / np_rows;
            let l_cols_tile = tile_size / np_cols;
            // Original shared same-value assignments occur in every worker. Atomic
            // accesses retain their names and positions without a Rust data race.
            let transformChunkSize = Port_AtomicI32::new(0);
            let n_threads = Port_AtomicI32::new(0);
            let mut aux1 = Port_zeros::<Port_rck>(&[nbw]);
            let mut aux2 = Port_zeros::<Port_rck>(&[nbw]);
            let mut vav = Port_matrix::zeros(nbw, nbw);
            let mut istep = (na - 1) / nbw;
            while istep >= 1 {
                let n_cols = na.min((istep + 1) * nbw) - istep * nbw;
                let l_cols = local_index(istep * nbw, my_pcol, np_cols, nblk, -1);
                let l_rows = local_index(istep * nbw, my_prow, np_rows, nblk, -1);
                // The allocations leave the zeros of `vmrCPU(1:l_rows,1:n_cols) = 0` and `vr = 0`.
                let mut vmrCPU = Port_allocate_matrix!(
                    Port_matrix(l_rows.max(1), 2 * n_cols),
                    Port_text!(": error when allocating vmrCPU ")
                );
                let mut umcCPU = Port_allocate_matrix!(
                    Port_matrix(l_cols.max(1), 2 * n_cols),
                    Port_text!(": error when allocating umcCPU ")
                );
                let mut vr: Vec<Port_rck> =
                    Port_allocate(&[l_rows + 1], Port_text!(": error when allocating vr "));
                if useGPU {
                    for Port_r in 1..=cur_l_rows * n_cols {
                        vmrCUDA[(Port_r - 1) as usize] = ZERO;
                    }
                }
                for Port_c in 1..=nbw {
                    for Port_r in 1..=nbw {
                        tmat[(Port_r, Port_c, istep, 1)] = ZERO;
                    }
                }
                $(
                    if $useQR {
                        Port_failure(Port_text!(": qr unsupported "), b"")
                    }
                )?
                // The initial vmrCUDA(1:0) assignment is empty. Every remaining
                // GPU step needs storage, even if nrow == 1 skips the first
                // write and the first use is SYRK/HERK or the transpose.
                if useGPU && (vmrCUDA.is_empty() || umcCUDA.is_empty()) {
                    Port_unsupported(Port_text!(": unallocated vmrCUDA/umcCUDA"))
                }
                let mut lc = n_cols;
                while lc >= 1 {
                    let ncol = istep * nbw + lc;
                    let nrow = ncol - nbw;
                    let lr = local_index(nrow, my_prow, np_rows, nblk, -1);
                    let lch = local_index(ncol, my_pcol, np_cols, nblk, -1);
                    let mut tau = ZERO;
                    if nrow == 1 {
                        break;
                    }
                    let cur_pcol = pcol(ncol, nblk, np_cols);
                    if my_pcol == cur_pcol {
                        for Port_r in 1..=lr {
                            vr[(Port_r - 1) as usize] = Port_f2!(a_mat,lda;Port_r,lch);
                        }
                        // dot_product(a,b) = sum(conjg(a)*b), upward from zero.
                        let mut Port_dot = ZERO;
                        if my_prow == prow(nrow, nblk, np_rows) {
                            for Port_r in 1..=lr - 1 {
                                Port_dot = Port_dot
                                    + Port_case_conjg!($Port_CASE, vr[(Port_r - 1) as usize])
                                        * vr[(Port_r - 1) as usize];
                            }
                            aux1[0] = Port_dot;
                            aux1[1] = vr[(lr - 1) as usize];
                        } else {
                            for Port_r in 1..=lr {
                                Port_dot = Port_dot
                                    + Port_case_conjg!($Port_CASE, vr[(Port_r - 1) as usize])
                                        * vr[(Port_r - 1) as usize];
                            }
                            aux1[0] = Port_dot;
                            aux1[1] = ZERO;
                        }
                        mpierr = MPI_Allreduce(
                            aux1.as_ptr().cast(),
                            aux2.as_mut_ptr().cast(),
                            2,
                            MPI_MATH_DATATYPE_PRECISION,
                            MPI_SUM,
                            MPI_Comm_f2c(mpi_comm_rows),
                        );
                        let vnorm2 = Port_case!($Port_CASE, { aux2[0] }, { aux2[0].r });
                        let mut vrl = aux2[1];
                        let mut xf = ZERO;
                        Port_case!($Port_CASE, { hh_transform_real_double }, {
                            hh_transform_complex_double
                        })(obj, &mut vrl, vnorm2, &mut xf, &mut tau, wantDebug);
                        for Port_r in 1..=lr {
                            vr[(Port_r - 1) as usize] = vr[(Port_r - 1) as usize] * xf;
                        }
                        if my_prow == prow(nrow, nblk, np_rows) {
                            for Port_r in 1..=lr - 1 {
                                Port_f2!(a_mat,lda;Port_r,lch) = vr[(Port_r - 1) as usize];
                            }
                            Port_f2!(a_mat,lda;lr,lch) = vrl;
                            vr[(lr - 1) as usize] = ONE;
                        } else {
                            for Port_r in 1..=lr {
                                Port_f2!(a_mat,lda;Port_r,lch) = vr[(Port_r - 1) as usize];
                            }
                        }
                    }
                    vr[lr as usize] = tau;
                    mpierr = MPI_Bcast(
                        vr.as_mut_ptr().cast(),
                        lr + 1,
                        MPI_MATH_DATATYPE_PRECISION,
                        cur_pcol,
                        MPI_Comm_f2c(mpi_comm_cols),
                    );
                    if useGPU_reduction_lower_block_to_tridiagonal {
                        for Port_r in 1..=lr {
                            vmrCUDA[(cur_l_rows * (lc - 1) + Port_r - 1) as usize] =
                                vr[(Port_r - 1) as usize];
                        }
                    } else {
                        for Port_r in 1..=lr {
                            vmrCPU[(Port_r, lc)] = vr[(Port_r - 1) as usize];
                        }
                    }
                    tau = vr[lr as usize];
                    tmat[(lc, lc, istep, 1)] = Port_case_conjg!($Port_CASE, tau);
                    for Port_r in 1..=nbw {
                        aux1[(Port_r - 1) as usize] = ZERO;
                    }
                    // Original private(mynlc,j,lcx,ii,pp), shared aux1/aux2/vr.
                    let Port_aux1 = aux1.as_mut_ptr();
                    let Port_aux2 = aux2.as_mut_ptr();
                    let Port_vr = vr.as_ptr();
                    let Port_mpierr = &raw mut mpierr;
                    parallel(&|| {
                        let aux1 = Port_aux1;
                        let aux2 = Port_aux2;
                        let vr = Port_vr;
                        let mpierr = Port_mpierr;
                        let mut mynlc = 0;
                        for j in 1..=lc - 1 {
                            let lcx = local_index(istep * nbw + j, my_pcol, np_cols, nblk, 0);
                            if lcx > 0 {
                                mynlc = mynlc + 1;
                                if (j - 1) % omp_get_num_threads() == omp_get_thread_num() && lr > 0 {
                                    let mut Port_dot = ZERO;
                                    for Port_r in 1..=lr {
                                        Port_dot = Port_dot
                                            + Port_case_conjg!($Port_CASE, *vr.add((Port_r - 1) as usize))
                                                * Port_f2!(a_mat,lda;Port_r,lcx);
                                    }
                                    *aux1.add((mynlc - 1) as usize) = Port_dot;
                                }
                            }
                        }
                        port_barrier();
                        port_single(|| {
                            if mynlc > 0 {
                                *mpierr = MPI_Allreduce(
                                    aux1.cast(),
                                    aux2.cast(),
                                    mynlc,
                                    MPI_MATH_DATATYPE_PRECISION,
                                    MPI_SUM,
                                    MPI_Comm_f2c(mpi_comm_rows),
                                );
                            }
                        });
                        port_barrier();
                        transformChunkSize.store(32, Port_Ordering::Relaxed);
                        mynlc = 0;
                        for j in 1..=lc - 1 {
                            let lcx = local_index(istep * nbw + j, my_pcol, np_cols, nblk, 0);
                            if lcx > 0 {
                                mynlc = mynlc + 1;
                                let mut ii =
                                    omp_get_thread_num() * transformChunkSize.load(Port_Ordering::Relaxed);
                                while ii <= lr {
                                    for pp in 1..=transformChunkSize.load(Port_Ordering::Relaxed) {
                                        if pp + ii > lr {
                                            break;
                                        }
                                        Port_f2!(a_mat,lda;ii + pp,lcx) = Port_f2!(a_mat,lda;ii + pp,lcx)
                                            - Port_case_conjg!($Port_CASE, tau)
                                                * *aux2.add((mynlc - 1) as usize)
                                                * *vr.add((ii + pp - 1) as usize);
                                    }
                                    ii = ii
                                        + omp_get_num_threads()
                                            * transformChunkSize.load(Port_Ordering::Relaxed);
                                }
                            }
                        }
                    });
                    lc = lc - 1;
                }
                for Port_c in 1..=nbw {
                    for Port_r in 1..=nbw {
                        vav[(Port_r, Port_c)] = ZERO;
                    }
                }
                if l_rows > 0 {
                    let (Port_vmr, Port_ld) = if useGPU_reduction_lower_block_to_tridiagonal {
                        (vmrCUDA.as_ptr(), cur_l_rows)
                    } else {
                        (vmrCPU.as_ptr(), vmrCPU.rows)
                    };
                    // ONE and ZERO are complex parameters; ZHERK reads their real parts.
                    Port_case!($Port_CASE, { PRECISION_SYRK }, { PRECISION_HERK })(
                        b"U".as_ptr(),
                        Port_case!($Port_CASE, { b"T" }, { b"C" }).as_ptr(),
                        &n_cols,
                        &l_rows,
                        Port_case!($Port_CASE, { &ONE }, { &ONE.r }),
                        Port_vmr,
                        &Port_ld,
                        Port_case!($Port_CASE, { &ZERO }, { &ZERO.r }),
                        vav.as_mut_ptr(),
                        &nbw,
                        1,
                        1,
                    );
                }
                Port_case!($Port_CASE, { symm_matrix_allreduce_double }, {
                    herm_matrix_allreduce_double
                })(obj, n_cols, vav.as_mut_ptr(), nbw, nbw, mpi_comm_rows);
                lc = n_cols;
                while lc >= 1 {
                    let tau = tmat[(lc, lc, istep, 1)];
                    if lc < n_cols {
                        PRECISION_TRMV(
                            b"U".as_ptr(),
                            BLAS_TRANS_OR_CONJ.as_ptr(),
                            b"N".as_ptr(),
                            &(n_cols - lc),
                            tmat.as_mut_ptr()
                                .add(tmat.position((lc + 1, lc + 1, istep, 1))),
                            &nbw,
                            vav.as_mut_ptr().add((lc + (lc - 1) * nbw) as usize),
                            &1,
                            1,
                            1,
                            1,
                        );
                        // -tau * conjg(...): the negation applies to the product.
                        for Port_c in lc + 1..=n_cols {
                            tmat[(lc, Port_c, istep, 1)] =
                                Port_case!($Port_CASE, { -tau * vav[(Port_c, lc)] }, {
                                    -(tau * Port_conjg(vav[(Port_c, lc)]))
                                });
                        }
                    }
                    lc = lc - 1;
                }
                let (Port_vmr, Port_vmr_ld, Port_umc, Port_umc_ld) = if useGPU {
                    (
                        vmrCUDA.as_ptr(),
                        cur_l_rows,
                        &raw mut umcCUDA[(cur_l_cols * n_cols) as usize],
                        cur_l_cols,
                    )
                } else {
                    (
                        vmrCPU.as_ptr(),
                        vmrCPU.rows,
                        umcCPU.as_mut_ptr().add((n_cols * umcCPU.rows) as usize),
                        umcCPU.rows,
                    )
                };
                Port_case!($Port_CASE, { elpa_transpose_vectors_real_double }, {
                    elpa_transpose_vectors_complex_double
                })(
                    obj,
                    Port_vmr,
                    Port_vmr_ld,
                    mpi_comm_rows,
                    Port_umc,
                    Port_umc_ld,
                    mpi_comm_cols,
                    1,
                    istep * nbw,
                    n_cols,
                    nblk,
                    max_threads,
                );
                let mut n_way = 1;
                Port_case! { $Port_CASE, {
                    n_way = max_threads;
                }, {} }
                // Real Algorithm 4 retains both original initialization work shares
                // and the cyclic static,1 tile loop, including the strict > bounds.
                let port_vmrCPU_rows = vmrCPU.rows;
                let port_umcCPU_rows = umcCPU.rows;
                let Port_vmrCPU = vmrCPU.as_mut_ptr();
                let Port_umcCPU = umcCPU.as_mut_ptr();
                let Port_vmrCUDA = &raw mut vmrCUDA;
                let Port_umcCUDA = &raw mut umcCUDA;
                Port_case!($Port_CASE, { parallel }, { Port_no_parallel })(&|| {
                    let vmrCPU = Port_vmrCPU;
                    let umcCPU = Port_umcCPU;
                    if n_way > 1 {
                        Port_case!($Port_CASE, { port_for_static }, { Port_no_do })(
                            1,
                            (l_cols_tile.min(l_cols) + 1).into(),
                            1,
                            |Port_first, Port_last| {
                                for i in Port_first as i32..Port_last as i32 {
                                    for Port_c in 1..=n_cols {
                                        Port_f2!(umcCPU,port_umcCPU_rows;i,Port_c) = ZERO;
                                    }
                                }
                            },
                        );
                        Port_case!($Port_CASE, { port_for_static }, { Port_no_do })(
                            1,
                            (l_rows + 1).into(),
                            1,
                            |Port_first, Port_last| {
                                for i in Port_first as i32..Port_last as i32 {
                                    for Port_c in n_cols + 1..=2 * n_cols {
                                        Port_f2!(vmrCPU,port_vmrCPU_rows;i,Port_c) = ZERO;
                                    }
                                }
                            },
                        );
                        if l_cols > 0 && l_rows > 0 {
                            Port_case!($Port_CASE, { port_for_static_chunk }, { Port_no_do_chunk })(
                                0,
                                ((istep * nbw - 1) / tile_size + 1).into(),
                                1,
                                1,
                                |Port_first, Port_last| {
                                    for i in Port_first as i32..Port_last as i32 {
                                        let lcs = i * l_cols_tile + 1;
                                        let lce = l_cols.min((i + 1) * l_cols_tile);
                                        let lrs = i * l_rows_tile + 1;
                                        let lre = l_rows.min((i + 1) * l_rows_tile);
                                        if lre > lrs && l_cols > lcs {
                                            PRECISION_GEMM(
                                                b'N',
                                                b'N',
                                                lre - lrs + 1,
                                                n_cols,
                                                l_cols - lcs + 1,
                                                ONE,
                                                a_mat.add(((lrs - 1) + (lcs - 1) * lda) as usize),
                                                lda,
                                                umcCPU
                                                    .add(((lcs - 1) + n_cols * port_umcCPU_rows) as usize),
                                                port_umcCPU_rows,
                                                ZERO,
                                                vmrCPU
                                                    .add(((lrs - 1) + n_cols * port_vmrCPU_rows) as usize),
                                                port_vmrCPU_rows,
                                            );
                                        }
                                        if lce > lcs && i > 0 {
                                            PRECISION_GEMM(
                                                BLAS_TRANS_OR_CONJ[0],
                                                b'N',
                                                lce - lcs + 1,
                                                n_cols,
                                                lrs - 1,
                                                ONE,
                                                a_mat.add(((lcs - 1) * lda) as usize),
                                                lda,
                                                vmrCPU,
                                                port_vmrCPU_rows,
                                                ZERO,
                                                umcCPU.add((lcs - 1) as usize),
                                                port_umcCPU_rows,
                                            );
                                        }
                                    }
                                },
                            );
                        }
                    } else {
                        if useGPU {
                            let (vmrCUDA, umcCUDA) = (&mut *Port_vmrCUDA, &mut *Port_umcCUDA);
                            for Port_r in 1..=l_cols * n_cols {
                                umcCUDA[(Port_r - 1) as usize] = ZERO;
                            }
                            for Port_r in cur_l_rows * n_cols + 1..=cur_l_rows * n_cols * 2 {
                                vmrCUDA[(Port_r - 1) as usize] = ZERO;
                            }
                        } else {
                            for Port_c in 1..=n_cols {
                                for Port_r in 1..=l_cols {
                                    Port_f2!(umcCPU,port_umcCPU_rows;Port_r,Port_c) = ZERO;
                                }
                            }
                            for Port_c in n_cols + 1..=2 * n_cols {
                                for Port_r in 1..=l_rows {
                                    Port_f2!(vmrCPU,port_vmrCPU_rows;Port_r,Port_c) = ZERO;
                                }
                            }
                        }
                        if l_cols > 0 && l_rows > 0 {
                            for i in 0..=(istep * nbw - 1) / tile_size {
                                let lcs = i * l_cols_tile + 1;
                                let lce = l_cols.min((i + 1) * l_cols_tile);
                                if lce < lcs {
                                    continue;
                                }
                                let mut lre = l_rows.min((i + 1) * l_rows_tile);
                                Port_check_vmr();
                                PRECISION_GEMM(
                                    BLAS_TRANS_OR_CONJ[0],
                                    b'N',
                                    lce - lcs + 1,
                                    n_cols,
                                    lre,
                                    ONE,
                                    a_mat.add(((lcs - 1) * lda) as usize),
                                    lda,
                                    vmrCPU,
                                    port_vmrCPU_rows,
                                    ONE,
                                    umcCPU.add((lcs - 1) as usize),
                                    port_umcCPU_rows,
                                );
                                if i == 0 {
                                    continue;
                                }
                                lre = l_rows.min(i * l_rows_tile);
                                PRECISION_GEMM(
                                    b'N',
                                    b'N',
                                    lre,
                                    n_cols,
                                    lce - lcs + 1,
                                    ONE,
                                    a_mat.add(((lcs - 1) * lda) as usize),
                                    lda,
                                    umcCPU.add(((lcs - 1) + n_cols * port_umcCPU_rows) as usize),
                                    port_umcCPU_rows,
                                    ONE,
                                    vmrCPU.add((n_cols * port_vmrCPU_rows) as usize),
                                    port_vmrCPU_rows,
                                );
                            }
                        }
                    }
                });
                if tile_size < istep * nbw || n_way > 1 {
                    let (Port_vmr, Port_vmr_ld, Port_umc, Port_umc_ld) = if useGPU {
                        (
                            &raw const vmrCUDA[(cur_l_rows * n_cols) as usize],
                            cur_l_rows,
                            umcCUDA.as_mut_ptr(),
                            cur_l_cols,
                        )
                    } else {
                        (
                            vmrCPU.as_ptr().add((n_cols * vmrCPU.rows) as usize),
                            vmrCPU.rows,
                            umcCPU.as_mut_ptr(),
                            umcCPU.rows,
                        )
                    };
                    Port_case!($Port_CASE, { elpa_reduce_add_vectors_real_double }, {
                        elpa_reduce_add_vectors_complex_double
                    })(
                        obj,
                        Port_vmr,
                        Port_vmr_ld,
                        mpi_comm_rows,
                        Port_umc,
                        Port_umc_ld,
                        mpi_comm_cols,
                        istep * nbw,
                        n_cols,
                        nblk,
                        max_threads,
                    );
                }
                if l_cols > 0 {
                    Port_check_vmr();
                    let mut tmpCPU = Port_allocate_matrix!(
                        Port_matrix(l_cols, n_cols),
                        Port_text!(": error when allocating tmpCPU ")
                    );
                    mpierr = MPI_Allreduce(
                        umcCPU.as_ptr().cast(),
                        tmpCPU.as_mut_ptr().cast(),
                        l_cols * n_cols,
                        MPI_MATH_DATATYPE_PRECISION,
                        MPI_SUM,
                        MPI_Comm_f2c(mpi_comm_rows),
                    );
                    for Port_c in 1..=n_cols {
                        for Port_r in 1..=l_cols {
                            umcCPU[(Port_r, Port_c)] = tmpCPU[(Port_r, Port_c)];
                        }
                    }
                    Port_deallocate_named!(Port_text; tmpCPU);
                }
                Port_check_vmr();
                PRECISION_TRMM(
                    b"Right".as_ptr(),
                    b"Upper".as_ptr(),
                    BLAS_TRANS_OR_CONJ.as_ptr(),
                    b"Nonunit".as_ptr(),
                    &l_cols,
                    &n_cols,
                    &ONE,
                    tmat.as_mut_ptr().add(tmat.position((1, 1, istep, 1))),
                    &nbw,
                    umcCPU.as_mut_ptr(),
                    &umcCPU.rows,
                    5,
                    5,
                    1,
                    7,
                );
                PRECISION_GEMM(
                    BLAS_TRANS_OR_CONJ[0],
                    b'N',
                    n_cols,
                    n_cols,
                    l_cols,
                    ONE,
                    umcCPU.as_ptr(),
                    umcCPU.rows,
                    umcCPU.as_ptr().add((n_cols * umcCPU.rows) as usize),
                    umcCPU.rows,
                    ZERO,
                    vav.as_mut_ptr(),
                    nbw,
                );
                PRECISION_TRMM(
                    b"Right".as_ptr(),
                    b"Upper".as_ptr(),
                    BLAS_TRANS_OR_CONJ.as_ptr(),
                    b"Nonunit".as_ptr(),
                    &n_cols,
                    &n_cols,
                    &ONE,
                    tmat.as_mut_ptr().add(tmat.position((1, 1, istep, 1))),
                    &nbw,
                    vav.as_mut_ptr(),
                    &nbw,
                    5,
                    5,
                    1,
                    7,
                );
                Port_case!($Port_CASE, { symm_matrix_allreduce_double }, {
                    herm_matrix_allreduce_double
                })(obj, n_cols, vav.as_mut_ptr(), nbw, nbw, mpi_comm_cols);
                Port_check_vmr();
                PRECISION_GEMM(
                    b'N',
                    b'N',
                    l_cols,
                    n_cols,
                    n_cols,
                    Port_case!($Port_CASE, { -0.5 }, { PortPair { r: -0.5, i: 0.0 } }),
                    umcCPU.as_ptr().add((n_cols * umcCPU.rows) as usize),
                    umcCPU.rows,
                    vav.as_ptr(),
                    nbw,
                    ONE,
                    umcCPU.as_mut_ptr(),
                    umcCPU.rows,
                );
                Port_case!($Port_CASE, { elpa_transpose_vectors_real_double }, {
                    elpa_transpose_vectors_complex_double
                })(
                    obj,
                    umcCPU.as_ptr(),
                    umcCPU.rows,
                    mpi_comm_cols,
                    vmrCPU.as_mut_ptr().add((n_cols * vmrCPU.rows) as usize),
                    vmrCPU.rows,
                    mpi_comm_rows,
                    1,
                    istep * nbw,
                    n_cols,
                    nblk,
                    max_threads,
                );
                // Original two-dimensional worker partition of the final GEMM.
                let port_vmrCPU_rows = vmrCPU.rows;
                let port_umcCPU_rows = umcCPU.rows;
                let Port_vmrCPU = vmrCPU.as_ptr();
                let Port_umcCPU = umcCPU.as_ptr();
                parallel(&|| {
                    let vmrCPU = Port_vmrCPU;
                    let umcCPU = Port_umcCPU;
                    n_threads.store(omp_get_num_threads(), Port_Ordering::Relaxed);
                    let n_way = if n_threads.load(Port_Ordering::Relaxed) % 2 == 0 {
                        2
                    } else {
                        1
                    };
                    let m_way = n_threads.load(Port_Ordering::Relaxed) / n_way;
                    let m_id = omp_get_thread_num() % m_way;
                    let n_id = omp_get_thread_num() / m_way;
                    let mut ii = n_id * tile_size;
                    while ii <= istep * nbw - 1 {
                        let i = ii / tile_size;
                        let lcs = i * l_cols_tile + 1;
                        let lce = l_cols.min((i + 1) * l_cols_tile);
                        let lre = l_rows.min((i + 1) * l_rows_tile);
                        if lce >= lcs && lre >= 1 {
                            let mut work_per_thread = lre / m_way;
                            if work_per_thread * m_way < lre {
                                work_per_thread = work_per_thread + 1;
                            }
                            let mystart = m_id * work_per_thread + 1;
                            let mut myend = mystart + work_per_thread - 1;
                            if myend > lre {
                                myend = lre;
                            }
                            if myend - mystart + 1 >= 1 {
                                PRECISION_GEMM(
                                    b'N',
                                    BLAS_TRANS_OR_CONJ[0],
                                    myend - mystart + 1,
                                    lce - lcs + 1,
                                    2 * n_cols,
                                    -ONE,
                                    vmrCPU.add((mystart - 1) as usize),
                                    port_vmrCPU_rows,
                                    umcCPU.add((lcs - 1) as usize),
                                    port_umcCPU_rows,
                                    ONE,
                                    a_mat.offset(Port_offset2(lda, mystart, lcs)),
                                    lda,
                                );
                            }
                        }
                        ii = ii + tile_size * n_way;
                    }
                });
                Port_work = Some((vr, umcCPU, vmrCPU));
                if !useGPU {
                    Port_release(Port_work.take());
                }
                istep = istep - 1;
            }
            Port_release(Port_work);
        }
    };
}
pub(crate) use Port_bandred;
