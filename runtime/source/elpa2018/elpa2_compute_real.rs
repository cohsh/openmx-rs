// Original notice from elpa-2018.05.001/elpa2_compute_real.F90:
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
//! Original ELPA module elpa2_compute_real, see the ELPA terms in NOTICE.md.
//! The templates that it includes keep their own source-unit modules. They are macros there,
//! and this module makes the functions of its case.
use super::compute_hh_trafo::compute_hh_trafo_real_openmp_double;
use super::elpa1_compute_real::*;
use super::elpa2_determine_workload::elpa2_workload::divide_band;
use super::elpa2_symm_matrix_allreduce_real_template::symm_matrix_allreduce_double;
use super::pack_unpack_cpu::{pack_row_real_cpu_openmp_double, unpack_row_real_cpu_openmp_double};
use super::precision_kinds::Port_real_double::*;
use super::redist_band::redist_band_real_double;
use crate::port_elpa::*;

// Defines which QR-decomposition algorithm will be used: 0 for unblocked, 1 for blocked
// (maxrank: nblk).
#[cfg_attr(
    feature = "port-test-probes",
    unsafe(export_name = "__elpa2_compute_real_MOD_which_qr_decomposition")
)]
pub(crate) static mut which_qr_decomposition: i32 = 1;

super::elpa2_bandred_template::Port_bandred!(
    bandred_real_double,
    REALCASE,
    Port_real_double,
    useQR
);

super::elpa2_trans_ev_band_to_full_template::Port_trans_ev_band_to_full!(
    trans_ev_band_to_full_real_double,
    REALCASE,
    Port_real_double,
    useQr
);

super::elpa2_tridiag_band_template::Port_tridiag_band!(
    tridiag_band_real_double,
    REALCASE,
    Port_real_double
);

super::elpa2_trans_ev_tridi_to_band_template::Port_trans_ev_tridi_to_band!(
    trans_ev_tridi_to_band_real_double,
    REALCASE,
    Port_real_double,
    hh_dot_dev
);

/// Reduces a real symmetric banded matrix to a real symmetric matrix with smaller bandwidth.
/// Householder transformations are not stored.
/// # Safety
/// `ab(2*nb,nbCol)`, `ab2(2*nb2,nb2Col)`, `d(na)` and `e(na)` have the shapes of the original,
/// and every process of the communicator calls this routine.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn band_band_real_double(
    obj: i32,
    na: i32,
    nb: i32,
    nbCol: i32,
    nb2: i32,
    nb2Col: i32,
    ab: *mut f64,
    ab2: *mut f64,
    d: *mut f64,
    e: *mut f64,
    communicator: i32,
) {
    const MPI_STATUS_IGNORE: *mut MPI_Status = core::ptr::null_mut();
    const MPI_STATUSES_IGNORE: *mut MPI_Status = core::ptr::null_mut();
    let _ = (nbCol, nb2Col);
    let mut hv = PortMatrix::zeros(nb, nb2);
    let mut w = PortMatrix::zeros(nb, nb2);
    let mut w_new = PortMatrix::zeros(nb, nb2);
    let mut tau = Port_zeros::<f64>(&[nb2]);
    let mut hv_new = PortMatrix::zeros(nb, nb2);
    let mut tau_new = Port_zeros::<f64>(&[nb2]);
    let mut ab_s = PortMatrix::zeros(1 + nb, nb2);
    let mut ab_r = PortMatrix::zeros(1 + nb, nb2);
    let mut ab_s2 = PortMatrix::zeros(2 * nb2, nb2);
    let mut hv_s = PortMatrix::zeros(nb, nb2);
    let mut work = Port_zeros::<f64>(&[nb * nb2]);
    let mut work2 = Port_zeros::<f64>(&[nb2 * nb2]);
    let mut info = 0;
    let (mut my_pe, mut n_pes, mut mpierr) = (0, 0, 0);
    mpi_comm_rank(communicator, &mut my_pe, &mut mpierr);
    mpi_comm_size(communicator, &mut n_pes, &mut mpierr);
    // Total number of blocks in the band.
    let nblocks_total = (na - 1) / nb + 1;
    let nblocks_total2 = (na - 1) / nb2 + 1;
    // Set work distribution.
    let mut block_limits: Vec<i32> = Port_allocate(&[n_pes + 1], "error allocating block_limits ");
    divide_band(obj, nblocks_total, n_pes, &mut block_limits);
    let mut block_limits2: Vec<i32> =
        Port_allocate(&[n_pes + 1], "error allocating block_limits2 ");
    divide_band(obj, nblocks_total2, n_pes, &mut block_limits2);
    // nblocks: the number of blocks for my task.
    let nblocks = block_limits[(my_pe + 1) as usize] - block_limits[my_pe as usize];
    let nblocks2 = block_limits2[(my_pe + 1) as usize] - block_limits2[my_pe as usize];
    let mut ireq_ab2: Vec<MPI_Request> = Port_allocate(&[nblocks2], "error allocating ireq_ab2 ");
    ireq_ab2.fill(MPI_REQUEST_NULL);
    let communicator = MPI_Comm_f2c(communicator);
    if nb2 > 1 {
        for i in 0..=nblocks2 - 1 {
            mpierr = MPI_Irecv(
                (&raw mut Port_f2!(ab2,2 * nb2;1,i * nb2 + 1)).cast(),
                2 * nb2 * nb2,
                MPI_REAL_PRECISION,
                0,
                3,
                communicator,
                &raw mut ireq_ab2[i as usize],
            );
        }
    }
    // n_off: Offset of ab within band.
    let mut n_off = block_limits[my_pe as usize] * nb;
    let lwork = nb * nb2;
    let mut dest = 0;
    let mut ireq_ab = MPI_REQUEST_NULL;
    let mut ireq_hv = MPI_REQUEST_NULL;
    // Start of calculations.
    let mut na_s = block_limits[my_pe as usize] * nb + 1;
    if my_pe > 0 && na_s <= na {
        // Send first nb2 columns to previous PE. Only the PE owning the diagonal does that
        // (sending 1 element of the subdiagonal block also).
        for i in 1..=nb2 {
            for Port_r in 1..=nb + 1 {
                ab_s[(Port_r, i)] = Port_f2!(ab,2 * nb;Port_r,na_s - n_off + i - 1);
            }
        }
        mpierr = MPI_Isend(
            ab_s.as_ptr().cast(),
            (nb + 1) * nb2,
            MPI_REAL_PRECISION,
            my_pe - 1,
            1,
            communicator,
            &mut ireq_ab,
        );
    }
    for istep in 1..=na / nb2 {
        if my_pe == 0 {
            let n = (na - na_s - nb2 + 1).min(nb); // number of rows to be reduced
            hv.data.fill(0.0);
            tau.fill(0.0);
            // The last step (istep=na-1) is only needed for sending the last HH vectors.
            // We don't want the sign of the last element flipped (analogous to the other sweeps).
            if istep < na / nb2 {
                // Transform first block column of remaining matrix.
                PRECISION_GEQRF(
                    &n,
                    &nb2,
                    &raw mut Port_f2!(ab,2 * nb;1 + nb2,na_s - n_off),
                    &(2 * nb - 1),
                    tau.as_mut_ptr(),
                    work.as_mut_ptr(),
                    &lwork,
                    &mut info,
                );
                for i in 1..=nb2 {
                    hv[(i, i)] = 1.0;
                    for Port_r in i + 1..=n {
                        hv[(Port_r, i)] =
                            Port_f2!(ab,2 * nb;1 + nb2 + Port_r - i,na_s - n_off + i - 1);
                    }
                    for Port_r in 1 + nb2 + 1..=2 * nb {
                        Port_f2!(ab,2 * nb;Port_r,na_s - n_off + i - 1) = 0.0;
                    }
                }
            }
            if nb2 == 1 {
                *d.offset((istep - 1) as isize) = Port_f2!(ab,2 * nb;1,na_s - n_off);
                *e.offset((istep - 1) as isize) = Port_f2!(ab,2 * nb;2,na_s - n_off);
                if istep == na {
                    *e.offset((na - 1) as isize) = 0.0;
                }
            } else {
                ab_s2.data.fill(0.0);
                // The section on the right side has nb2+1 rows and gives the loop its range.
                for Port_c in 1..=nb2 {
                    for Port_r in 1..=nb2 + 1 {
                        ab_s2[(Port_r, Port_c)] =
                            Port_f2!(ab,2 * nb;Port_r,na_s - n_off + Port_c - 1);
                    }
                }
                if block_limits2[(dest + 1) as usize] < istep {
                    dest = dest + 1;
                }
                mpierr = MPI_Send(
                    ab_s2.as_ptr().cast(),
                    2 * nb2 * nb2,
                    MPI_REAL_PRECISION,
                    dest,
                    3,
                    communicator,
                );
            }
        } else if na > na_s + nb2 - 1 {
            // Receive Householder vectors from previous task, from PE owning subdiagonal.
            mpierr = MPI_Recv(
                hv.as_mut_ptr().cast(),
                nb * nb2,
                MPI_REAL_PRECISION,
                my_pe - 1,
                2,
                communicator,
                MPI_STATUS_IGNORE,
            );
            for i in 1..=nb2 {
                tau[(i - 1) as usize] = hv[(i, i)];
                hv[(i, i)] = 1.0;
            }
        }
        na_s = na_s + nb2;
        if na_s - n_off > nb {
            let Port_len = 2 * nb * nb;
            core::ptr::copy(
                ab.offset(Port_len as isize),
                ab,
                (Port_len * nblocks) as usize,
            );
            for Port_c in nblocks * nb + 1..=(nblocks + 1) * nb {
                for Port_r in 1..=2 * nb {
                    Port_f2!(ab,2 * nb;Port_r,Port_c) = 0.0;
                }
            }
            n_off = n_off + nb;
        }
        for iblk in 1..=nblocks {
            let ns = na_s + (iblk - 1) * nb - n_off; // first column in block
            let ne = ns + nb - nb2; // last column in block
            if ns + n_off > na {
                break;
            }
            // The number of columns in the diagonal block, and the rows in the subdiagonal block (may be
            // < 0!!!). Note that nr>=0 implies that diagonal block is full (nc==nb)!
            let nc = (na - ns - n_off + 1).min(nb);
            let nr = (na - nb - ns - n_off + 1).min(nb);
            wy_gen_double(
                obj,
                nc,
                nb2,
                w.as_mut_ptr(),
                hv.as_ptr(),
                tau.as_ptr(),
                work.as_mut_ptr(),
                nb,
            );
            if iblk == nblocks && nc == nb {
                // Request last nb2 columns.
                mpierr = MPI_Recv(
                    ab_r.as_mut_ptr().cast(),
                    (nb + 1) * nb2,
                    MPI_REAL_PRECISION,
                    my_pe + 1,
                    1,
                    communicator,
                    MPI_STATUS_IGNORE,
                );
                for i in 1..=nb2 {
                    for Port_r in 1..=nb + 1 {
                        Port_f2!(ab,2 * nb;Port_r,ne + i - 1) = ab_r[(Port_r, i)];
                    }
                }
            }
            hv_new.data.fill(0.0); // Needed, last rows must be 0 for nr < nb
            tau_new.fill(0.0);
            if nr > 0 {
                wy_right_double(
                    obj,
                    nr,
                    nb,
                    nb2,
                    &raw mut Port_f2!(ab,2 * nb;nb + 1,ns),
                    2 * nb - 1,
                    w.as_ptr(),
                    hv.as_ptr(),
                    work.as_mut_ptr(),
                    nb,
                );
                PRECISION_GEQRF(
                    &nr,
                    &nb2,
                    &raw mut Port_f2!(ab,2 * nb;nb + 1,ns),
                    &(2 * nb - 1),
                    tau_new.as_mut_ptr(),
                    work.as_mut_ptr(),
                    &lwork,
                    &mut info,
                );
                for i in 1..=nb2 {
                    hv_new[(i, i)] = 1.0;
                    for Port_r in i + 1..=nb {
                        hv_new[(Port_r, i)] = Port_f2!(ab,2 * nb;nb + 1 + Port_r - i,ns + i - 1);
                    }
                    for Port_r in nb + 2..=2 * nb {
                        Port_f2!(ab,2 * nb;Port_r,ns + i - 1) = 0.0;
                    }
                }
                // Send hh-Vector.
                if iblk == nblocks {
                    mpierr = MPI_Wait(&mut ireq_hv, MPI_STATUS_IGNORE);
                    hv_s.data.copy_from_slice(&hv_new.data);
                    for i in 1..=nb2 {
                        hv_s[(i, i)] = tau_new[(i - 1) as usize];
                    }
                    mpierr = MPI_Isend(
                        hv_s.as_ptr().cast(),
                        nb * nb2,
                        MPI_REAL_PRECISION,
                        my_pe + 1,
                        2,
                        communicator,
                        &mut ireq_hv,
                    );
                }
            }
            wy_symm_double(
                obj,
                nc,
                nb2,
                &raw mut Port_f2!(ab,2 * nb;1,ns),
                2 * nb - 1,
                w.as_ptr(),
                hv.as_ptr(),
                work.as_mut_ptr(),
                work2.as_mut_ptr(),
                nb,
            );
            if my_pe > 0 && iblk == 1 {
                // Send first nb2 columns to previous PE.
                mpierr = MPI_Wait(&mut ireq_ab, MPI_STATUS_IGNORE);
                for i in 1..=nb2 {
                    for Port_r in 1..=nb + 1 {
                        ab_s[(Port_r, i)] = Port_f2!(ab,2 * nb;Port_r,ns + i - 1);
                    }
                }
                mpierr = MPI_Isend(
                    ab_s.as_ptr().cast(),
                    (nb + 1) * nb2,
                    MPI_REAL_PRECISION,
                    my_pe - 1,
                    1,
                    communicator,
                    &mut ireq_ab,
                );
            }
            if nr > 0 {
                wy_gen_double(
                    obj,
                    nr,
                    nb2,
                    w_new.as_mut_ptr(),
                    hv_new.as_ptr(),
                    tau_new.as_ptr(),
                    work.as_mut_ptr(),
                    nb,
                );
                wy_left_double(
                    obj,
                    nb - nb2,
                    nr,
                    nb2,
                    &raw mut Port_f2!(ab,2 * nb;nb + 1 - nb2,ns + nb2),
                    2 * nb - 1,
                    w_new.as_ptr(),
                    hv_new.as_ptr(),
                    work.as_mut_ptr(),
                    nb,
                );
            }
            // Use new HH Vector for the next block.
            hv.data.copy_from_slice(&hv_new.data);
            tau.copy_from_slice(&tau_new);
        }
    }
    // Finish the last outstanding requests.
    mpierr = MPI_Wait(&mut ireq_ab, MPI_STATUS_IGNORE);
    mpierr = MPI_Wait(&mut ireq_hv, MPI_STATUS_IGNORE);
    mpierr = MPI_Waitall(nblocks2, ireq_ab2.as_mut_ptr(), MPI_STATUSES_IGNORE);
    mpierr = MPI_Barrier(communicator);
    Port_deallocate(Some(block_limits), "error deallocating block_limits ");
    Port_deallocate(Some(block_limits2), "error deallocating block_limits2 ");
    Port_deallocate(Some(ireq_ab2), "error deallocating ireq_ab2 ");
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn wy_gen_double(
    obj: i32,
    n: i32,
    nb: i32,
    W: *mut f64,
    Y: *const f64,
    tau: *const f64,
    mem: *mut f64,
    lda: i32,
) {
    let _ = obj;
    for Port_r in 1..=n {
        Port_f2!(W,lda;Port_r,1) = *tau * Port_f2!(Y,lda;Port_r,1);
    }
    for i in 2..=nb {
        for Port_r in 1..=n {
            Port_f2!(W,lda;Port_r,i) = *tau.offset((i - 1) as isize) * Port_f2!(Y,lda;Port_r,i);
        }
        let Port_w = &raw mut Port_f2!(W,lda;1,i);
        PRECISION_GEMV(
            b"T".as_ptr(),
            &n,
            &(i - 1),
            &1.0,
            Y,
            &lda,
            Port_w,
            &1,
            &0.0,
            mem,
            &1,
            1,
        );
        PRECISION_GEMV(
            b"N".as_ptr(),
            &n,
            &(i - 1),
            &-1.0,
            W,
            &lda,
            mem,
            &1,
            &1.0,
            Port_w,
            &1,
            1,
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn wy_left_double(
    obj: i32,
    n: i32,
    m: i32,
    nb: i32,
    A: *mut f64,
    lda: i32,
    W: *const f64,
    Y: *const f64,
    mem: *mut f64,
    lda2: i32,
) {
    let _ = obj;
    PRECISION_GEMM(b'T', b'N', nb, n, m, 1.0, W, lda2, A, lda, 0.0, mem, nb);
    PRECISION_GEMM(b'N', b'N', m, n, nb, -1.0, Y, lda2, mem, nb, 1.0, A, lda);
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn wy_right_double(
    obj: i32,
    n: i32,
    m: i32,
    nb: i32,
    A: *mut f64,
    lda: i32,
    W: *const f64,
    Y: *const f64,
    mem: *mut f64,
    lda2: i32,
) {
    let _ = obj;
    PRECISION_GEMM(b'N', b'N', n, nb, m, 1.0, A, lda, W, lda2, 0.0, mem, n);
    PRECISION_GEMM(b'N', b'T', n, m, nb, -1.0, mem, n, Y, lda2, 1.0, A, lda);
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn wy_symm_double(
    obj: i32,
    n: i32,
    nb: i32,
    A: *mut f64,
    lda: i32,
    W: *const f64,
    Y: *const f64,
    mem: *mut f64,
    mem2: *mut f64,
    lda2: i32,
) {
    let _ = obj;
    PRECISION_SYMM(
        b"L".as_ptr(),
        b"L".as_ptr(),
        &n,
        &nb,
        &1.0,
        A,
        &lda,
        W,
        &lda2,
        &0.0,
        mem,
        &n,
        1,
        1,
    );
    PRECISION_GEMM(b'T', b'N', nb, nb, n, 1.0, mem, n, W, lda2, 0.0, mem2, nb);
    PRECISION_GEMM(b'N', b'N', n, nb, nb, -0.5, Y, lda2, mem2, nb, 1.0, mem, n);
    PRECISION_SYR2K(
        b"L".as_ptr(),
        b"N".as_ptr(),
        &n,
        &nb,
        &-1.0,
        Y,
        &lda2,
        mem,
        &n,
        &1.0,
        A,
        &lda,
        1,
        1,
    );
}
