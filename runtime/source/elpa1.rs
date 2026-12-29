// Original notice from source/elpa1.f90:
// ! ELPA1 -- Faster replacements for ScaLAPACK symmetric eigenvalue routines
// !
// ! Copyright of the original code rests with the authors inside the ELPA
// ! consortium. The copyright of any additional modifications shall rest
// ! with their original authors, but shall adhere to the licensing terms
// ! distributed along with the original code in the file "COPYING".
// ! Version 1.1.2, 2011-02-21
//! OpenMX source/elpa1.f90: the Fortran module ELPA1 (ELPA 1.1.2 as changed in
//! OpenMX) and the external routines elpa_transpose_vectors and
//! elpa_reduce_add_vectors after it, see the ELPA terms in NOTICE.md. Copyright: the
//! original ELPA consortium; see the original COPYING.
//! CPU eigensolvers, including the original distributed tridiagonal merge
//! and block-cyclic eigenvectors.
#![allow(
    non_snake_case,
    clippy::too_many_arguments,
    clippy::missing_safety_doc,
    clippy::assign_op_pattern,
    clippy::manual_clamp,
    clippy::needless_range_loop,
    clippy::collapsible_if,
    clippy::manual_div_ceil,
    clippy::int_plus_one
)]
use crate::elpa2018::prow_pcol;
use crate::port_elpa::*;

fn Port_site(Port_line: u32) -> Port_allocation<'static> {
    Port_allocate_at("elpa1.f90", Port_line)
}

// Bind the original statement functions pcol(i) and prow(i) to this process grid.
fn port_pcol_prow(
    nblk: i32,
    np_cols: i32,
    np_rows: i32,
) -> (impl Fn(i32) -> i32, impl Fn(i32) -> i32) {
    let pcol = move |i: i32| prow_pcol::pcol(i, nblk, np_cols);
    let prow = move |i: i32| prow_pcol::prow(i, nblk, np_rows);
    (pcol, prow)
}

// Module variables: timing results, set by every call to solve_evp_xxx.
#[cfg_attr(
    feature = "port-test-probes",
    unsafe(export_name = "__elpa1_MOD_time_evp_fwd")
)]
pub(crate) static mut time_evp_fwd: f64 = 0.0;
#[cfg_attr(
    feature = "port-test-probes",
    unsafe(export_name = "__elpa1_MOD_time_evp_solve")
)]
pub(crate) static mut time_evp_solve: f64 = 0.0;
#[cfg_attr(
    feature = "port-test-probes",
    unsafe(export_name = "__elpa1_MOD_time_evp_back")
)]
pub(crate) static mut time_evp_back: f64 = 0.0;
// Set elpa_print_times to .true. for explicit timing outputs.
#[cfg_attr(
    feature = "port-test-probes",
    unsafe(export_name = "__elpa1_MOD_elpa_print_times")
)]
pub(crate) static mut elpa_print_times: bool = false;

/// dot_product(x(1:n),y(1:n)) of real*8 operands with strides: the inline sum
/// runs upward from zero.
unsafe fn Port_ddot(n: i32, x: *const f64, incx: isize, y: *const f64, incy: isize) -> f64 {
    let mut Port_s = 0.0;
    for Port_k in 0..n as isize {
        Port_s = Port_s + *x.offset(Port_k * incx) * *y.offset(Port_k * incy);
    }
    Port_s
}
/// dot_product of complex*16 operands: sum(conjg(x)*y), upward from zero.
unsafe fn Port_zdot(
    n: i32,
    x: *const PortPair,
    incx: isize,
    y: *const PortPair,
    incy: isize,
) -> PortPair {
    let mut Port_s = PORT_CZERO;
    for Port_k in 0..n as isize {
        Port_s = Port_s + Port_conjg(*x.offset(Port_k * incx)) * *y.offset(Port_k * incy);
    }
    Port_s
}

pub(crate) unsafe fn tridiag_real(
    na: i32,
    a: *mut f64,
    lda: i32,
    nblk: i32,
    mpi_comm_rows: i32,
    mpi_comm_cols: i32,
    d: *mut f64,
    e: *mut f64,
    tau: *mut f64,
) {
    const max_stored_rows: i32 = 32;
    let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
    mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
    mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
    mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
    mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
    let (pcol, prow) = port_pcol_prow(nblk, np_cols, np_rows);
    let mut tile_size = nblk * least_common_multiple(np_rows, np_cols);
    tile_size = ((128 * np_rows.max(np_cols) - 1) / tile_size + 1) * tile_size;
    let l_rows_tile = tile_size / np_rows;
    let l_cols_tile = tile_size / np_cols;
    let totalblocks = (na - 1) / nblk + 1;
    let max_blocks_row = (totalblocks - 1) / np_rows + 1;
    let max_blocks_col = (totalblocks - 1) / np_cols + 1;
    let max_local_rows = max_blocks_row * nblk;
    let max_local_cols = max_blocks_col * nblk;
    let mut tmp = Port_allocate::<f64>(&[max_local_rows.max(max_local_cols)], Port_site(139));
    let mut vr = Port_allocate::<f64>(&[max_local_rows + 1], Port_site(140));
    let mut ur = Port_allocate::<f64>(&[max_local_rows], Port_site(141));
    let mut vc = Port_allocate::<f64>(&[max_local_cols], Port_site(142));
    let mut uc = Port_allocate::<f64>(&[max_local_cols], Port_site(143));
    let mut vur = PortMatrix::Port_new(max_local_rows, 2 * max_stored_rows, Port_site(151));
    let mut uvc = PortMatrix::Port_new(max_local_cols, 2 * max_stored_rows, Port_site(152));
    let mut aux = [0.0f64; (2 * max_stored_rows) as usize];
    let mut aux1 = [0.0f64; 2];
    let mut aux2 = [0.0f64; 2];
    for Port_r in 0..na as isize {
        *d.offset(Port_r) = 0.0;
        *e.offset(Port_r) = 0.0;
        *tau.offset(Port_r) = 0.0;
    }
    let mut nstor = 0;
    let mut l_rows = local_index(na, my_prow, np_rows, nblk, -1);
    let mut l_cols = local_index(na, my_pcol, np_cols, nblk, -1);
    if my_prow == prow(na) && my_pcol == pcol(na) {
        *d.offset((na - 1) as isize) = Port_f2!(a,lda;l_rows,l_cols);
    }
    let mut istep = na;
    while istep >= 3 {
        l_rows = local_index(istep - 1, my_prow, np_rows, nblk, -1);
        l_cols = local_index(istep - 1, my_pcol, np_cols, nblk, -1);
        if my_pcol == pcol(istep) {
            for Port_r in 1..=l_rows {
                vr[(Port_r - 1) as usize] = Port_f2!(a,lda;Port_r,l_cols + 1);
            }
            if nstor > 0 && l_rows > 0 {
                dgemv_(
                    b"N".as_ptr(),
                    &l_rows,
                    &(2 * nstor),
                    &1.0,
                    vur.as_ptr(),
                    &vur.rows,
                    uvc.as_ptr().add(l_cols as usize),
                    &uvc.rows,
                    &1.0,
                    vr.as_mut_ptr(),
                    &1,
                    1,
                );
            }
            if my_prow == prow(istep - 1) {
                aux1[0] = Port_ddot(l_rows - 1, vr.as_ptr(), 1, vr.as_ptr(), 1);
                aux1[1] = vr[(l_rows - 1) as usize];
            } else {
                aux1[0] = Port_ddot(l_rows, vr.as_ptr(), 1, vr.as_ptr(), 1);
                aux1[1] = 0.0;
            }
            mpierr = MPI_Allreduce(
                aux1.as_ptr().cast(),
                aux2.as_mut_ptr().cast(),
                2,
                MPI_REAL8,
                MPI_SUM,
                MPI_Comm_f2c(mpi_comm_rows),
            );
            let vnorm2 = aux2[0];
            let mut vrl = aux2[1];
            let mut xf = 0.0;
            hh_transform_real(
                &mut vrl,
                vnorm2,
                &mut xf,
                &mut *tau.offset((istep - 1) as isize),
            );
            for Port_r in 1..=l_rows {
                vr[(Port_r - 1) as usize] = vr[(Port_r - 1) as usize] * xf;
            }
            if my_prow == prow(istep - 1) {
                vr[(l_rows - 1) as usize] = 1.0;
                *e.offset((istep - 2) as isize) = vrl;
            }
            for Port_r in 1..=l_rows {
                Port_f2!(a,lda;Port_r,l_cols + 1) = vr[(Port_r - 1) as usize];
            }
        }
        if my_pcol == pcol(istep) {
            vr[l_rows as usize] = *tau.offset((istep - 1) as isize);
        }
        mpierr = MPI_Bcast(
            vr.as_mut_ptr().cast(),
            l_rows + 1,
            MPI_REAL8,
            pcol(istep),
            MPI_Comm_f2c(mpi_comm_cols),
        );
        *tau.offset((istep - 1) as isize) = vr[l_rows as usize];
        elpa_transpose_vectors(
            vr.as_ptr(),
            vr.len() as i32,
            mpi_comm_rows,
            vc.as_mut_ptr(),
            vc.len() as i32,
            mpi_comm_cols,
            1,
            istep - 1,
            1,
            nblk,
        );
        for Port_r in 1..=l_cols {
            uc[(Port_r - 1) as usize] = 0.0;
        }
        for Port_r in 1..=l_rows {
            ur[(Port_r - 1) as usize] = 0.0;
        }
        if l_rows > 0 && l_cols > 0 {
            for i in 0..=(istep - 2) / tile_size {
                let lcs = i * l_cols_tile + 1;
                let lce = l_cols.min((i + 1) * l_cols_tile);
                if lce < lcs {
                    continue;
                }
                for j in 0..=i {
                    let lrs = j * l_rows_tile + 1;
                    let lre = l_rows.min((j + 1) * l_rows_tile);
                    if lre < lrs {
                        continue;
                    }
                    let Port_a = a.add(((lrs - 1) + (lcs - 1) * lda) as usize);
                    dgemv_(
                        b"T".as_ptr(),
                        &(lre - lrs + 1),
                        &(lce - lcs + 1),
                        &1.0,
                        Port_a,
                        &lda,
                        vr.as_ptr().add((lrs - 1) as usize),
                        &1,
                        &1.0,
                        uc.as_mut_ptr().add((lcs - 1) as usize),
                        &1,
                        1,
                    );
                    if i != j {
                        dgemv_(
                            b"N".as_ptr(),
                            &(lre - lrs + 1),
                            &(lce - lcs + 1),
                            &1.0,
                            Port_a,
                            &lda,
                            vc.as_ptr().add((lcs - 1) as usize),
                            &1,
                            &1.0,
                            ur.as_mut_ptr().add((lrs - 1) as usize),
                            &1,
                            1,
                        );
                    }
                }
            }
            if nstor > 0 {
                dgemv_(
                    b"T".as_ptr(),
                    &l_rows,
                    &(2 * nstor),
                    &1.0,
                    vur.as_ptr(),
                    &vur.rows,
                    vr.as_ptr(),
                    &1,
                    &0.0,
                    aux.as_mut_ptr(),
                    &1,
                    1,
                );
                dgemv_(
                    b"N".as_ptr(),
                    &l_cols,
                    &(2 * nstor),
                    &1.0,
                    uvc.as_ptr(),
                    &uvc.rows,
                    aux.as_ptr(),
                    &1,
                    &1.0,
                    uc.as_mut_ptr(),
                    &1,
                    1,
                );
            }
        }
        if tile_size < istep - 1 {
            elpa_reduce_add_vectors(
                ur.as_ptr(),
                ur.len() as i32,
                mpi_comm_rows,
                uc.as_mut_ptr(),
                uc.len() as i32,
                mpi_comm_cols,
                istep - 1,
                1,
                nblk,
            );
        }
        if l_cols > 0 {
            for Port_r in 1..=l_cols {
                tmp[(Port_r - 1) as usize] = uc[(Port_r - 1) as usize];
            }
            mpierr = MPI_Allreduce(
                tmp.as_ptr().cast(),
                uc.as_mut_ptr().cast(),
                l_cols,
                MPI_REAL8,
                MPI_SUM,
                MPI_Comm_f2c(mpi_comm_rows),
            );
        }
        elpa_transpose_vectors(
            uc.as_ptr(),
            uc.len() as i32,
            mpi_comm_cols,
            ur.as_mut_ptr(),
            ur.len() as i32,
            mpi_comm_rows,
            1,
            istep - 1,
            1,
            nblk,
        );
        let mut x = 0.0;
        if l_cols > 0 {
            x = Port_ddot(l_cols, vc.as_ptr(), 1, uc.as_ptr(), 1);
        }
        let mut vav = 0.0;
        mpierr = MPI_Allreduce(
            (&raw const x).cast(),
            (&raw mut vav).cast(),
            1,
            MPI_REAL8,
            MPI_SUM,
            MPI_Comm_f2c(mpi_comm_cols),
        );
        let Port_tau = *tau.offset((istep - 1) as isize);
        for j in 1..=l_rows {
            vur[(j, 2 * nstor + 1)] = Port_tau * vr[(j - 1) as usize];
            vur[(j, 2 * nstor + 2)] =
                0.5 * Port_tau * vav * vr[(j - 1) as usize] - ur[(j - 1) as usize];
        }
        for j in 1..=l_cols {
            uvc[(j, 2 * nstor + 1)] =
                0.5 * Port_tau * vav * vc[(j - 1) as usize] - uc[(j - 1) as usize];
            uvc[(j, 2 * nstor + 2)] = Port_tau * vc[(j - 1) as usize];
        }
        nstor = nstor + 1;
        if nstor == max_stored_rows || istep == 3 {
            for i in 0..=(istep - 2) / tile_size {
                let lcs = i * l_cols_tile + 1;
                let lce = l_cols.min((i + 1) * l_cols_tile);
                let lrs = 1;
                let lre = l_rows.min((i + 1) * l_rows_tile);
                if lce < lcs || lre < lrs {
                    continue;
                }
                Port_dgemm(
                    b'N',
                    b'T',
                    lre - lrs + 1,
                    lce - lcs + 1,
                    2 * nstor,
                    1.0,
                    vur.as_ptr().add((lrs - 1) as usize),
                    vur.rows,
                    uvc.as_ptr().add((lcs - 1) as usize),
                    uvc.rows,
                    1.0,
                    a.add(((lrs - 1) + (lcs - 1) * lda) as usize),
                    lda,
                );
            }
            nstor = 0;
        }
        if my_prow == prow(istep - 1) && my_pcol == pcol(istep - 1) {
            if nstor > 0 {
                Port_f2!(a,lda;l_rows,l_cols) = Port_f2!(a,lda;l_rows,l_cols)
                    + Port_ddot(
                        2 * nstor,
                        vur.as_ptr().add((l_rows - 1) as usize),
                        vur.rows as isize,
                        uvc.as_ptr().add((l_cols - 1) as usize),
                        uvc.rows as isize,
                    );
            }
            *d.offset((istep - 2) as isize) = Port_f2!(a,lda;l_rows,l_cols);
        }
        istep = istep - 1;
    }
    // e(1) uses the last l_cols value of the loop above.
    if my_prow == prow(1) && my_pcol == pcol(2) {
        *e = Port_f2!(a,lda;1,l_cols);
    }
    if my_prow == prow(1) && my_pcol == pcol(1) {
        *d = Port_f2!(a,lda;1,1);
    }
    drop((tmp, vr, ur, vc, uc, vur, uvc));
    let mut tmp = Port_allocate::<f64>(&[na], Port_site(334));
    for Port_v in [d, e] {
        for Port_comm in [mpi_comm_rows, mpi_comm_cols] {
            for Port_r in 0..na as usize {
                tmp[Port_r] = *Port_v.add(Port_r);
            }
            mpierr = MPI_Allreduce(
                tmp.as_ptr().cast(),
                Port_v.cast(),
                na,
                MPI_REAL8,
                MPI_SUM,
                MPI_Comm_f2c(Port_comm),
            );
        }
    }
}

pub(crate) unsafe fn tridiag_complex(
    na: i32,
    a: *mut PortPair,
    lda: i32,
    nblk: i32,
    mpi_comm_rows: i32,
    mpi_comm_cols: i32,
    d: *mut f64,
    e: *mut f64,
    tau: *mut PortPair,
) {
    const max_stored_rows: i32 = 32;
    let CZERO = PORT_CZERO;
    let CONE = PORT_CONE;
    let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
    mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
    mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
    mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
    mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
    let (pcol, prow) = port_pcol_prow(nblk, np_cols, np_rows);
    let mut tile_size = nblk * least_common_multiple(np_rows, np_cols);
    tile_size = ((128 * np_rows.max(np_cols) - 1) / tile_size + 1) * tile_size;
    let l_rows_tile = tile_size / np_rows;
    let l_cols_tile = tile_size / np_cols;
    let totalblocks = (na - 1) / nblk + 1;
    let max_blocks_row = (totalblocks - 1) / np_rows + 1;
    let max_blocks_col = (totalblocks - 1) / np_cols + 1;
    let max_local_rows = max_blocks_row * nblk;
    let max_local_cols = max_blocks_col * nblk;
    let mut tmp = Port_allocate::<PortPair>(&[max_local_rows.max(max_local_cols)], Port_site(817));
    let mut vr = Port_allocate::<PortPair>(&[max_local_rows + 1], Port_site(818));
    let mut ur = Port_allocate::<PortPair>(&[max_local_rows], Port_site(819));
    let mut vc = Port_allocate::<PortPair>(&[max_local_cols], Port_site(820));
    let mut uc = Port_allocate::<PortPair>(&[max_local_cols], Port_site(821));
    let mut vur = PortZMatrix::Port_new(max_local_rows, 2 * max_stored_rows, Port_site(829));
    let mut uvc = PortZMatrix::Port_new(max_local_cols, 2 * max_stored_rows, Port_site(830));
    let mut aux = [CZERO; (2 * max_stored_rows) as usize];
    let mut aux1 = [CZERO; 2];
    let mut aux2 = [CZERO; 2];
    for Port_r in 0..na as isize {
        *d.offset(Port_r) = 0.0;
        *e.offset(Port_r) = 0.0;
        *tau.offset(Port_r) = CZERO;
    }
    let mut nstor = 0;
    let mut l_rows = local_index(na, my_prow, np_rows, nblk, -1);
    let mut l_cols = local_index(na, my_pcol, np_cols, nblk, -1);
    // A complex value stored into a real*8 variable keeps its real part.
    if my_prow == prow(na) && my_pcol == pcol(na) {
        *d.offset((na - 1) as isize) = Port_f2!(a,lda;l_rows,l_cols).r;
    }
    let mut istep = na;
    while istep >= 3 {
        l_rows = local_index(istep - 1, my_prow, np_rows, nblk, -1);
        l_cols = local_index(istep - 1, my_pcol, np_cols, nblk, -1);
        if my_pcol == pcol(istep) {
            for Port_r in 1..=l_rows {
                vr[(Port_r - 1) as usize] = Port_f2!(a,lda;Port_r,l_cols + 1);
            }
            if nstor > 0 && l_rows > 0 {
                for Port_c in 1..=2 * nstor {
                    aux[(Port_c - 1) as usize] = Port_conjg(uvc[(l_cols + 1, Port_c)]);
                }
                zgemv_(
                    b"N".as_ptr(),
                    &l_rows,
                    &(2 * nstor),
                    &CONE,
                    vur.as_ptr(),
                    &vur.rows,
                    aux.as_ptr(),
                    &1,
                    &CONE,
                    vr.as_mut_ptr(),
                    &1,
                    1,
                );
            }
            if my_prow == prow(istep - 1) {
                aux1[0] = Port_zdot(l_rows - 1, vr.as_ptr(), 1, vr.as_ptr(), 1);
                aux1[1] = vr[(l_rows - 1) as usize];
            } else {
                aux1[0] = Port_zdot(l_rows, vr.as_ptr(), 1, vr.as_ptr(), 1);
                aux1[1] = CZERO;
            }
            mpierr = MPI_Allreduce(
                aux1.as_ptr().cast(),
                aux2.as_mut_ptr().cast(),
                2,
                MPI_COMPLEX16,
                MPI_SUM,
                MPI_Comm_f2c(mpi_comm_rows),
            );
            let vnorm2 = aux2[0].r;
            let mut vrl = aux2[1];
            let mut xf = CZERO;
            hh_transform_complex(
                &mut vrl,
                vnorm2,
                &mut xf,
                &mut *tau.offset((istep - 1) as isize),
            );
            for Port_r in 1..=l_rows {
                vr[(Port_r - 1) as usize] = vr[(Port_r - 1) as usize] * xf;
            }
            if my_prow == prow(istep - 1) {
                vr[(l_rows - 1) as usize] = CONE;
                *e.offset((istep - 2) as isize) = vrl.r;
            }
            for Port_r in 1..=l_rows {
                Port_f2!(a,lda;Port_r,l_cols + 1) = vr[(Port_r - 1) as usize];
            }
        }
        if my_pcol == pcol(istep) {
            vr[l_rows as usize] = *tau.offset((istep - 1) as isize);
        }
        mpierr = MPI_Bcast(
            vr.as_mut_ptr().cast(),
            l_rows + 1,
            MPI_COMPLEX16,
            pcol(istep),
            MPI_Comm_f2c(mpi_comm_cols),
        );
        *tau.offset((istep - 1) as isize) = vr[l_rows as usize];
        // The complex vectors pass to the real*8 routine as twice as many reals.
        elpa_transpose_vectors(
            vr.as_ptr().cast(),
            2 * vr.len() as i32,
            mpi_comm_rows,
            vc.as_mut_ptr().cast(),
            2 * vc.len() as i32,
            mpi_comm_cols,
            1,
            2 * (istep - 1),
            1,
            2 * nblk,
        );
        for Port_r in 1..=l_cols {
            uc[(Port_r - 1) as usize] = CZERO;
        }
        for Port_r in 1..=l_rows {
            ur[(Port_r - 1) as usize] = CZERO;
        }
        if l_rows > 0 && l_cols > 0 {
            for i in 0..=(istep - 2) / tile_size {
                let lcs = i * l_cols_tile + 1;
                let lce = l_cols.min((i + 1) * l_cols_tile);
                if lce < lcs {
                    continue;
                }
                for j in 0..=i {
                    let lrs = j * l_rows_tile + 1;
                    let lre = l_rows.min((j + 1) * l_rows_tile);
                    if lre < lrs {
                        continue;
                    }
                    let Port_a = a.add(((lrs - 1) + (lcs - 1) * lda) as usize);
                    zgemv_(
                        b"C".as_ptr(),
                        &(lre - lrs + 1),
                        &(lce - lcs + 1),
                        &CONE,
                        Port_a,
                        &lda,
                        vr.as_ptr().add((lrs - 1) as usize),
                        &1,
                        &CONE,
                        uc.as_mut_ptr().add((lcs - 1) as usize),
                        &1,
                        1,
                    );
                    if i != j {
                        zgemv_(
                            b"N".as_ptr(),
                            &(lre - lrs + 1),
                            &(lce - lcs + 1),
                            &CONE,
                            Port_a,
                            &lda,
                            vc.as_ptr().add((lcs - 1) as usize),
                            &1,
                            &CONE,
                            ur.as_mut_ptr().add((lrs - 1) as usize),
                            &1,
                            1,
                        );
                    }
                }
            }
            if nstor > 0 {
                zgemv_(
                    b"C".as_ptr(),
                    &l_rows,
                    &(2 * nstor),
                    &CONE,
                    vur.as_ptr(),
                    &vur.rows,
                    vr.as_ptr(),
                    &1,
                    &CZERO,
                    aux.as_mut_ptr(),
                    &1,
                    1,
                );
                zgemv_(
                    b"N".as_ptr(),
                    &l_cols,
                    &(2 * nstor),
                    &CONE,
                    uvc.as_ptr(),
                    &uvc.rows,
                    aux.as_ptr(),
                    &1,
                    &CONE,
                    uc.as_mut_ptr(),
                    &1,
                    1,
                );
            }
        }
        if tile_size < istep - 1 {
            elpa_reduce_add_vectors(
                ur.as_ptr().cast(),
                2 * ur.len() as i32,
                mpi_comm_rows,
                uc.as_mut_ptr().cast(),
                2 * uc.len() as i32,
                mpi_comm_cols,
                2 * (istep - 1),
                1,
                2 * nblk,
            );
        }
        if l_cols > 0 {
            for Port_r in 1..=l_cols {
                tmp[(Port_r - 1) as usize] = uc[(Port_r - 1) as usize];
            }
            mpierr = MPI_Allreduce(
                tmp.as_ptr().cast(),
                uc.as_mut_ptr().cast(),
                l_cols,
                MPI_COMPLEX16,
                MPI_SUM,
                MPI_Comm_f2c(mpi_comm_rows),
            );
        }
        elpa_transpose_vectors(
            uc.as_ptr().cast(),
            2 * uc.len() as i32,
            mpi_comm_cols,
            ur.as_mut_ptr().cast(),
            2 * ur.len() as i32,
            mpi_comm_rows,
            1,
            2 * (istep - 1),
            1,
            2 * nblk,
        );
        let mut xc = CZERO;
        if l_cols > 0 {
            xc = Port_zdot(l_cols, vc.as_ptr(), 1, uc.as_ptr(), 1);
        }
        let mut vav = CZERO;
        mpierr = MPI_Allreduce(
            (&raw const xc).cast(),
            (&raw mut vav).cast(),
            1,
            MPI_COMPLEX16,
            MPI_SUM,
            MPI_Comm_f2c(mpi_comm_cols),
        );
        let Port_tau = Port_conjg(*tau.offset((istep - 1) as isize));
        // 0.5*conjg(tau): a real times a complex scales both parts.
        for j in 1..=l_rows {
            vur[(j, 2 * nstor + 1)] = Port_tau * vr[(j - 1) as usize];
            vur[(j, 2 * nstor + 2)] =
                Port_tau * 0.5 * vav * vr[(j - 1) as usize] - ur[(j - 1) as usize];
        }
        for j in 1..=l_cols {
            uvc[(j, 2 * nstor + 1)] =
                Port_tau * 0.5 * vav * vc[(j - 1) as usize] - uc[(j - 1) as usize];
            uvc[(j, 2 * nstor + 2)] = Port_tau * vc[(j - 1) as usize];
        }
        nstor = nstor + 1;
        if nstor == max_stored_rows || istep == 3 {
            for i in 0..=(istep - 2) / tile_size {
                let lcs = i * l_cols_tile + 1;
                let lce = l_cols.min((i + 1) * l_cols_tile);
                let lrs = 1;
                let lre = l_rows.min((i + 1) * l_rows_tile);
                if lce < lcs || lre < lrs {
                    continue;
                }
                Port_zgemm(
                    b'N',
                    b'C',
                    lre - lrs + 1,
                    lce - lcs + 1,
                    2 * nstor,
                    CONE,
                    vur.as_ptr().add((lrs - 1) as usize),
                    vur.rows,
                    uvc.as_ptr().add((lcs - 1) as usize),
                    uvc.rows,
                    CONE,
                    a.add(((lrs - 1) + (lcs - 1) * lda) as usize),
                    lda,
                );
            }
            nstor = 0;
        }
        if my_prow == prow(istep - 1) && my_pcol == pcol(istep - 1) {
            if nstor > 0 {
                Port_f2!(a,lda;l_rows,l_cols) = Port_f2!(a,lda;l_rows,l_cols)
                    + Port_zdot(
                        2 * nstor,
                        vur.as_ptr().add((l_rows - 1) as usize),
                        vur.rows as isize,
                        uvc.as_ptr().add((l_cols - 1) as usize),
                        uvc.rows as isize,
                    );
            }
            *d.offset((istep - 2) as isize) = Port_f2!(a,lda;l_rows,l_cols).r;
        }
        istep = istep - 1;
    }
    // Store e(1) and d(1); the last l_cols value of the loop above is used.
    if my_pcol == pcol(2) {
        if my_prow == prow(1) {
            let mut vrl = Port_f2!(a,lda;1,l_cols);
            let mut xf = CZERO;
            hh_transform_complex(&mut vrl, 0.0, &mut xf, &mut *tau.add(1));
            *e = vrl.r;
            Port_f2!(a,lda;1,l_cols) = CONE;
        }
        mpierr = MPI_Bcast(
            tau.add(1).cast(),
            1,
            MPI_COMPLEX16,
            prow(1),
            MPI_Comm_f2c(mpi_comm_rows),
        );
    }
    mpierr = MPI_Bcast(
        tau.add(1).cast(),
        1,
        MPI_COMPLEX16,
        pcol(2),
        MPI_Comm_f2c(mpi_comm_cols),
    );
    if my_prow == prow(1) && my_pcol == pcol(1) {
        *d = Port_f2!(a,lda;1,1).r;
    }
    drop((tmp, vr, ur, vc, uc, vur, uvc));
    let mut tmpr = Port_allocate::<f64>(&[na], Port_site(1023));
    for Port_v in [d, e] {
        for Port_comm in [mpi_comm_rows, mpi_comm_cols] {
            for Port_r in 0..na as usize {
                tmpr[Port_r] = *Port_v.add(Port_r);
            }
            mpierr = MPI_Allreduce(
                tmpr.as_ptr().cast(),
                Port_v.cast(),
                na,
                MPI_REAL8,
                MPI_SUM,
                MPI_Comm_f2c(Port_comm),
            );
        }
    }
}

pub(crate) unsafe fn trans_ev_real(
    na: i32,
    nqc: i32,
    a: *mut f64,
    lda: i32,
    tau: *mut f64,
    q: *mut f64,
    ldq: i32,
    nblk: i32,
    mpi_comm_rows: i32,
    mpi_comm_cols: i32,
) {
    let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
    mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
    mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
    mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
    mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
    let (pcol, prow) = port_pcol_prow(nblk, np_cols, np_rows);
    let totalblocks = (na - 1) / nblk + 1;
    let max_blocks_row = (totalblocks - 1) / np_rows + 1;
    let max_blocks_col = ((nqc - 1) / nblk) / np_cols + 1;
    let max_local_rows = max_blocks_row * nblk;
    let max_local_cols = max_blocks_col * nblk;
    let max_stored_rows = (63 / nblk + 1) * nblk;
    let mut tmat = PortMatrix::Port_new(max_stored_rows, max_stored_rows, Port_site(419));
    let mut h1 = Port_allocate::<f64>(&[max_stored_rows, max_stored_rows], Port_site(420));
    let mut h2 = Port_allocate::<f64>(&[max_stored_rows, max_stored_rows], Port_site(421));
    let mut tmp1 = Port_allocate::<f64>(&[max_local_cols, max_stored_rows], Port_site(422));
    let mut tmp2 = Port_allocate::<f64>(&[max_local_cols, max_stored_rows], Port_site(423));
    let mut hvb = Port_allocate::<f64>(&[max_local_rows, nblk], Port_site(424));
    let mut hvm = PortMatrix::Port_new(max_local_rows, max_stored_rows, Port_site(425));
    let l_cols = local_index(nqc, my_pcol, np_cols, nblk, -1);
    let mut nstor = 0;
    let mut l_rows = 0;
    let mut istep = 1;
    while istep <= na {
        let ics = istep.max(3);
        let ice = (istep + nblk - 1).min(na);
        if ice < ics {
            istep = istep + nblk;
            continue;
        }
        let cur_pcol = pcol(istep);
        let mut nb = 0;
        for ic in ics..=ice {
            let l_colh = local_index(ic, my_pcol, np_cols, nblk, -1);
            l_rows = local_index(ic - 1, my_prow, np_rows, nblk, -1);
            if my_pcol == cur_pcol {
                for Port_r in 1..=l_rows {
                    hvb[(nb + Port_r - 1) as usize] = Port_f2!(a,lda;Port_r,l_colh);
                }
                if my_prow == prow(ic - 1) {
                    hvb[(nb + l_rows - 1) as usize] = 1.0;
                }
            }
            nb = nb + l_rows;
        }
        if nb > 0 {
            mpierr = MPI_Bcast(
                hvb.as_mut_ptr().cast(),
                nb,
                MPI_REAL8,
                cur_pcol,
                MPI_Comm_f2c(mpi_comm_cols),
            );
        }
        nb = 0;
        for ic in ics..=ice {
            l_rows = local_index(ic - 1, my_prow, np_rows, nblk, -1);
            for Port_r in 1..=l_rows {
                hvm[(Port_r, nstor + 1)] = hvb[(nb + Port_r - 1) as usize];
            }
            nstor = nstor + 1;
            nb = nb + l_rows;
        }
        if nstor + nblk > max_stored_rows
            || istep + nblk > na
            || (na / np_rows <= 256 && nstor >= 32)
        {
            for Port_c in 1..=max_stored_rows {
                for Port_r in 1..=max_stored_rows {
                    tmat[(Port_r, Port_c)] = 0.0;
                }
            }
            if l_rows > 0 {
                dsyrk_(
                    b"U".as_ptr(),
                    b"T".as_ptr(),
                    &nstor,
                    &l_rows,
                    &1.0,
                    hvm.as_ptr(),
                    &hvm.rows,
                    &0.0,
                    tmat.as_mut_ptr(),
                    &max_stored_rows,
                    1,
                    1,
                );
            }
            let mut nc = 0;
            for n in 1..=nstor - 1 {
                for Port_r in 1..=n {
                    h1[(nc + Port_r - 1) as usize] = tmat[(Port_r, n + 1)];
                }
                nc = nc + n;
            }
            if nc > 0 {
                mpierr = MPI_Allreduce(
                    h1.as_ptr().cast(),
                    h2.as_mut_ptr().cast(),
                    nc,
                    MPI_REAL8,
                    MPI_SUM,
                    MPI_Comm_f2c(mpi_comm_rows),
                );
            }
            nc = 0;
            tmat[(1, 1)] = *tau.offset((ice - nstor) as isize);
            for n in 1..=nstor - 1 {
                dtrmv_(
                    b"L".as_ptr(),
                    b"T".as_ptr(),
                    b"N".as_ptr(),
                    &n,
                    tmat.as_ptr(),
                    &max_stored_rows,
                    h2.as_mut_ptr().add(nc as usize),
                    &1,
                    1,
                    1,
                    1,
                );
                let Port_tau = *tau.offset((ice - nstor + n) as isize);
                for Port_c in 1..=n {
                    tmat[(n + 1, Port_c)] = -h2[(nc + Port_c - 1) as usize] * Port_tau;
                }
                tmat[(n + 1, n + 1)] = Port_tau;
                nc = nc + n;
            }
            if l_rows > 0 {
                Port_dgemm(
                    b'T',
                    b'N',
                    nstor,
                    l_cols,
                    l_rows,
                    1.0,
                    hvm.as_ptr(),
                    hvm.rows,
                    q,
                    ldq,
                    0.0,
                    tmp1.as_mut_ptr(),
                    nstor,
                );
            } else {
                for Port_r in 1..=l_cols * nstor {
                    tmp1[(Port_r - 1) as usize] = 0.0;
                }
            }
            mpierr = MPI_Allreduce(
                tmp1.as_ptr().cast(),
                tmp2.as_mut_ptr().cast(),
                nstor * l_cols,
                MPI_REAL8,
                MPI_SUM,
                MPI_Comm_f2c(mpi_comm_rows),
            );
            if l_rows > 0 {
                dtrmm_(
                    b"L".as_ptr(),
                    b"L".as_ptr(),
                    b"N".as_ptr(),
                    b"N".as_ptr(),
                    &nstor,
                    &l_cols,
                    &1.0,
                    tmat.as_ptr(),
                    &max_stored_rows,
                    tmp2.as_mut_ptr(),
                    &nstor,
                    1,
                    1,
                    1,
                    1,
                );
                Port_dgemm(
                    b'N',
                    b'N',
                    l_rows,
                    l_cols,
                    nstor,
                    -1.0,
                    hvm.as_ptr(),
                    hvm.rows,
                    tmp2.as_ptr(),
                    nstor,
                    1.0,
                    q,
                    ldq,
                );
            }
            nstor = 0;
        }
        istep = istep + nblk;
    }
}

pub(crate) unsafe fn trans_ev_complex(
    na: i32,
    nqc: i32,
    a: *mut PortPair,
    lda: i32,
    tau: *mut PortPair,
    q: *mut PortPair,
    ldq: i32,
    nblk: i32,
    mpi_comm_rows: i32,
    mpi_comm_cols: i32,
) {
    let CZERO = PORT_CZERO;
    let CONE = PORT_CONE;
    let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
    mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
    mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
    mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
    mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
    let (pcol, prow) = port_pcol_prow(nblk, np_cols, np_rows);
    let totalblocks = (na - 1) / nblk + 1;
    let max_blocks_row = (totalblocks - 1) / np_rows + 1;
    let max_blocks_col = ((nqc - 1) / nblk) / np_cols + 1;
    let max_local_rows = max_blocks_row * nblk;
    let max_local_cols = max_blocks_col * nblk;
    let max_stored_rows = (63 / nblk + 1) * nblk;
    let mut tmat = PortZMatrix::Port_new(max_stored_rows, max_stored_rows, Port_site(1110));
    let mut h1 = Port_allocate::<PortPair>(&[max_stored_rows, max_stored_rows], Port_site(1111));
    let mut h2 = Port_allocate::<PortPair>(&[max_stored_rows, max_stored_rows], Port_site(1112));
    let mut tmp1 = Port_allocate::<PortPair>(&[max_local_cols, max_stored_rows], Port_site(1113));
    let mut tmp2 = Port_allocate::<PortPair>(&[max_local_cols, max_stored_rows], Port_site(1114));
    let mut hvb = Port_allocate::<PortPair>(&[max_local_rows, nblk], Port_site(1115));
    let mut hvm = PortZMatrix::Port_new(max_local_rows, max_stored_rows, Port_site(1116));
    let l_cols = local_index(nqc, my_pcol, np_cols, nblk, -1);
    let mut nstor = 0;
    if my_prow == prow(1) {
        // (1.d0,0.d0)-tau(2): a complex difference of both parts.
        let Port_f = CONE - *tau.add(1);
        for Port_c in 1..=l_cols {
            Port_f2!(q,ldq;1,Port_c) = Port_f2!(q,ldq;1,Port_c) * Port_f;
        }
    }
    let mut l_rows = 0;
    let mut istep = 1;
    while istep <= na {
        let ics = istep.max(3);
        let ice = (istep + nblk - 1).min(na);
        if ice < ics {
            istep = istep + nblk;
            continue;
        }
        let cur_pcol = pcol(istep);
        let mut nb = 0;
        for ic in ics..=ice {
            let l_colh = local_index(ic, my_pcol, np_cols, nblk, -1);
            l_rows = local_index(ic - 1, my_prow, np_rows, nblk, -1);
            if my_pcol == cur_pcol {
                for Port_r in 1..=l_rows {
                    hvb[(nb + Port_r - 1) as usize] = Port_f2!(a,lda;Port_r,l_colh);
                }
                if my_prow == prow(ic - 1) {
                    hvb[(nb + l_rows - 1) as usize] = CONE;
                }
            }
            nb = nb + l_rows;
        }
        if nb > 0 {
            mpierr = MPI_Bcast(
                hvb.as_mut_ptr().cast(),
                nb,
                MPI_COMPLEX16,
                cur_pcol,
                MPI_Comm_f2c(mpi_comm_cols),
            );
        }
        nb = 0;
        for ic in ics..=ice {
            l_rows = local_index(ic - 1, my_prow, np_rows, nblk, -1);
            for Port_r in 1..=l_rows {
                hvm[(Port_r, nstor + 1)] = hvb[(nb + Port_r - 1) as usize];
            }
            nstor = nstor + 1;
            nb = nb + l_rows;
        }
        if nstor + nblk > max_stored_rows
            || istep + nblk > na
            || (na / np_rows <= 256 && nstor >= 32)
        {
            for Port_c in 1..=max_stored_rows {
                for Port_r in 1..=max_stored_rows {
                    tmat[(Port_r, Port_c)] = CZERO;
                }
            }
            if l_rows > 0 {
                // CONE and CZERO are complex parameters; ZHERK reads their real parts.
                zherk_(
                    b"U".as_ptr(),
                    b"C".as_ptr(),
                    &nstor,
                    &l_rows,
                    &1.0,
                    hvm.as_ptr(),
                    &hvm.rows,
                    &0.0,
                    tmat.as_mut_ptr(),
                    &max_stored_rows,
                    1,
                    1,
                );
            }
            let mut nc = 0;
            for n in 1..=nstor - 1 {
                for Port_r in 1..=n {
                    h1[(nc + Port_r - 1) as usize] = tmat[(Port_r, n + 1)];
                }
                nc = nc + n;
            }
            if nc > 0 {
                mpierr = MPI_Allreduce(
                    h1.as_ptr().cast(),
                    h2.as_mut_ptr().cast(),
                    nc,
                    MPI_COMPLEX16,
                    MPI_SUM,
                    MPI_Comm_f2c(mpi_comm_rows),
                );
            }
            nc = 0;
            tmat[(1, 1)] = *tau.offset((ice - nstor) as isize);
            for n in 1..=nstor - 1 {
                ztrmv_(
                    b"L".as_ptr(),
                    b"C".as_ptr(),
                    b"N".as_ptr(),
                    &n,
                    tmat.as_ptr(),
                    &max_stored_rows,
                    h2.as_mut_ptr().add(nc as usize),
                    &1,
                    1,
                    1,
                    1,
                );
                let Port_tau = *tau.offset((ice - nstor + n) as isize);
                // -conjg(h2)*tau: the negation applies to the product.
                for Port_c in 1..=n {
                    tmat[(n + 1, Port_c)] =
                        -(Port_conjg(h2[(nc + Port_c - 1) as usize]) * Port_tau);
                }
                tmat[(n + 1, n + 1)] = Port_tau;
                nc = nc + n;
            }
            if l_rows > 0 {
                Port_zgemm(
                    b'C',
                    b'N',
                    nstor,
                    l_cols,
                    l_rows,
                    CONE,
                    hvm.as_ptr(),
                    hvm.rows,
                    q,
                    ldq,
                    CZERO,
                    tmp1.as_mut_ptr(),
                    nstor,
                );
            } else {
                for Port_r in 1..=l_cols * nstor {
                    tmp1[(Port_r - 1) as usize] = CZERO;
                }
            }
            mpierr = MPI_Allreduce(
                tmp1.as_ptr().cast(),
                tmp2.as_mut_ptr().cast(),
                nstor * l_cols,
                MPI_COMPLEX16,
                MPI_SUM,
                MPI_Comm_f2c(mpi_comm_rows),
            );
            if l_rows > 0 {
                ztrmm_(
                    b"L".as_ptr(),
                    b"L".as_ptr(),
                    b"N".as_ptr(),
                    b"N".as_ptr(),
                    &nstor,
                    &l_cols,
                    &CONE,
                    tmat.as_ptr(),
                    &max_stored_rows,
                    tmp2.as_mut_ptr(),
                    &nstor,
                    1,
                    1,
                    1,
                    1,
                );
                Port_zgemm(
                    b'N',
                    b'N',
                    l_rows,
                    l_cols,
                    nstor,
                    PORT_CMONE,
                    hvm.as_ptr(),
                    hvm.rows,
                    tmp2.as_ptr(),
                    nstor,
                    CONE,
                    q,
                    ldq,
                );
            }
            nstor = 0;
        }
        istep = istep + nblk;
    }
}

pub(crate) unsafe fn mult_at_b_real(
    uplo_a: u8,
    uplo_c: u8,
    na: i32,
    ncb: i32,
    a: *mut f64,
    lda: i32,
    b: *mut f64,
    ldb: i32,
    nblk: i32,
    mpi_comm_rows: i32,
    mpi_comm_cols: i32,
    c: *mut f64,
    ldc: i32,
) {
    let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
    mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
    mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
    mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
    mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
    let l_rows = local_index(na, my_prow, np_rows, nblk, -1);
    let l_cols = local_index(ncb, my_pcol, np_cols, nblk, -1);
    let nblk_mult = if na / np_rows <= 256 {
        (31 / nblk + 1) * nblk
    } else {
        (63 / nblk + 1) * nblk
    };
    let mut aux_mat = PortMatrix::Port_new(l_rows, nblk_mult, Port_site(610));
    let mut aux_bc = Port_allocate::<f64>(&[l_rows, nblk], Port_site(611));
    let mut lrs_save = Port_allocate::<i32>(&[nblk], Port_site(612));
    let mut lre_save = Port_allocate::<i32>(&[nblk], Port_site(613));
    let mut a_lower = false;
    let mut a_upper = false;
    let mut c_lower = false;
    let mut c_upper = false;
    if uplo_a == b'u' || uplo_a == b'U' {
        a_upper = true;
    }
    if uplo_a == b'l' || uplo_a == b'L' {
        a_lower = true;
    }
    if uplo_c == b'u' || uplo_c == b'U' {
        c_upper = true;
    }
    if uplo_c == b'l' || uplo_c == b'L' {
        c_lower = true;
    }
    let mut gcol_min = 0;
    let mut gcol = 0;
    for np in 0..=np_rows - 1 {
        let l_rows_np = local_index(na, np, np_rows, nblk, -1);
        let mut nr_done = 0;
        aux_mat.data.fill(0.0);
        let mut nstor = 0;
        for nb in 0..=(l_rows_np - 1) / nblk {
            let goff = nb * np_rows + np;
            let np_bc = goff % np_cols;
            let noff = goff / np_cols;
            let mut n_aux_bc = 0;
            for n in 1..=(l_rows_np - nb * nblk).min(nblk) {
                gcol = goff * nblk + n;
                if nstor == 0 && n == 1 {
                    gcol_min = gcol;
                }
                let mut lrs = 1;
                let mut lre = l_rows;
                if a_lower {
                    lrs = local_index(gcol, my_prow, np_rows, nblk, 1);
                }
                if a_upper {
                    lre = local_index(gcol, my_prow, np_rows, nblk, -1);
                }
                if lrs <= lre {
                    let nvals = lre - lrs + 1;
                    if my_pcol == np_bc {
                        for Port_r in 1..=nvals {
                            aux_bc[(n_aux_bc + Port_r - 1) as usize] =
                                Port_f2!(a,lda;lrs + Port_r - 1,noff * nblk + n);
                        }
                    }
                    n_aux_bc = n_aux_bc + nvals;
                }
                lrs_save[(n - 1) as usize] = lrs;
                lre_save[(n - 1) as usize] = lre;
            }
            mpierr = MPI_Bcast(
                aux_bc.as_mut_ptr().cast(),
                n_aux_bc,
                MPI_REAL8,
                np_bc,
                MPI_Comm_f2c(mpi_comm_cols),
            );
            n_aux_bc = 0;
            for n in 1..=(l_rows_np - nb * nblk).min(nblk) {
                nstor = nstor + 1;
                let lrs = lrs_save[(n - 1) as usize];
                let lre = lre_save[(n - 1) as usize];
                if lrs <= lre {
                    let nvals = lre - lrs + 1;
                    for Port_r in 1..=nvals {
                        aux_mat[(lrs + Port_r - 1, nstor)] =
                            aux_bc[(n_aux_bc + Port_r - 1) as usize];
                    }
                    n_aux_bc = n_aux_bc + nvals;
                }
            }
            if nstor == nblk_mult || nb * nblk + nblk >= l_rows_np {
                let mut lrs = 1;
                let mut lre = l_rows;
                if a_lower {
                    lrs = local_index(gcol_min, my_prow, np_rows, nblk, 1);
                }
                if a_upper {
                    lre = local_index(gcol, my_prow, np_rows, nblk, -1);
                }
                let mut lcs = 1;
                let mut lce = l_cols;
                if c_upper {
                    lcs = local_index(gcol_min, my_pcol, np_cols, nblk, 1);
                }
                if c_lower {
                    lce = local_index(gcol, my_pcol, np_cols, nblk, -1).min(l_cols);
                }
                if lcs <= lce {
                    // tmp1(nstor,lcs:lce) and tmp2(nstor,lcs:lce).
                    let mut tmp1 = PortMatrix::Port_new(nstor, lce - lcs + 1, Port_site(708));
                    let mut tmp2 = PortMatrix::Port_new(nstor, lce - lcs + 1, Port_site(708));
                    if lrs <= lre {
                        Port_dgemm(
                            b'T',
                            b'N',
                            nstor,
                            lce - lcs + 1,
                            lre - lrs + 1,
                            1.0,
                            aux_mat.as_ptr().add((lrs - 1) as usize),
                            aux_mat.rows,
                            b.add(((lrs - 1) + (lcs - 1) * ldb) as usize),
                            ldb,
                            0.0,
                            tmp1.as_mut_ptr(),
                            nstor,
                        );
                    } else {
                        tmp1.data.fill(0.0);
                    }
                    mpierr = MPI_Reduce(
                        tmp1.as_ptr().cast(),
                        tmp2.as_mut_ptr().cast(),
                        nstor * (lce - lcs + 1),
                        MPI_REAL8,
                        MPI_SUM,
                        np,
                        MPI_Comm_f2c(mpi_comm_rows),
                    );
                    if my_prow == np {
                        for Port_c in lcs..=lce {
                            for Port_r in 1..=nstor {
                                Port_f2!(c,ldc;nr_done + Port_r,Port_c) =
                                    tmp2[(Port_r, Port_c - lcs + 1)];
                            }
                        }
                    }
                }
                nr_done = nr_done + nstor;
                nstor = 0;
                aux_mat.data.fill(0.0);
            }
        }
    }
}

pub(crate) unsafe fn mult_ah_b_complex(
    uplo_a: u8,
    uplo_c: u8,
    na: i32,
    ncb: i32,
    a: *mut PortPair,
    lda: i32,
    b: *mut PortPair,
    ldb: i32,
    nblk: i32,
    mpi_comm_rows: i32,
    mpi_comm_cols: i32,
    c: *mut PortPair,
    ldc: i32,
) {
    let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
    mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
    mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
    mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
    mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
    let l_rows = local_index(na, my_prow, np_rows, nblk, -1);
    let l_cols = local_index(ncb, my_pcol, np_cols, nblk, -1);
    let nblk_mult = if na / np_rows <= 256 {
        (31 / nblk + 1) * nblk
    } else {
        (63 / nblk + 1) * nblk
    };
    let mut aux_mat = PortZMatrix::Port_new(l_rows, nblk_mult, Port_site(1306));
    let mut aux_bc = Port_allocate::<PortPair>(&[l_rows, nblk], Port_site(1307));
    let mut lrs_save = Port_allocate::<i32>(&[nblk], Port_site(1308));
    let mut lre_save = Port_allocate::<i32>(&[nblk], Port_site(1309));
    let mut a_lower = false;
    let mut a_upper = false;
    let mut c_lower = false;
    let mut c_upper = false;
    if uplo_a == b'u' || uplo_a == b'U' {
        a_upper = true;
    }
    if uplo_a == b'l' || uplo_a == b'L' {
        a_lower = true;
    }
    if uplo_c == b'u' || uplo_c == b'U' {
        c_upper = true;
    }
    if uplo_c == b'l' || uplo_c == b'L' {
        c_lower = true;
    }
    let mut gcol_min = 0;
    let mut gcol = 0;
    for np in 0..=np_rows - 1 {
        let l_rows_np = local_index(na, np, np_rows, nblk, -1);
        let mut nr_done = 0;
        aux_mat.data.fill(PORT_CZERO);
        let mut nstor = 0;
        for nb in 0..=(l_rows_np - 1) / nblk {
            let goff = nb * np_rows + np;
            let np_bc = goff % np_cols;
            let noff = goff / np_cols;
            let mut n_aux_bc = 0;
            for n in 1..=(l_rows_np - nb * nblk).min(nblk) {
                gcol = goff * nblk + n;
                if nstor == 0 && n == 1 {
                    gcol_min = gcol;
                }
                let mut lrs = 1;
                let mut lre = l_rows;
                if a_lower {
                    lrs = local_index(gcol, my_prow, np_rows, nblk, 1);
                }
                if a_upper {
                    lre = local_index(gcol, my_prow, np_rows, nblk, -1);
                }
                if lrs <= lre {
                    let nvals = lre - lrs + 1;
                    if my_pcol == np_bc {
                        for Port_r in 1..=nvals {
                            aux_bc[(n_aux_bc + Port_r - 1) as usize] =
                                Port_f2!(a,lda;lrs + Port_r - 1,noff * nblk + n);
                        }
                    }
                    n_aux_bc = n_aux_bc + nvals;
                }
                lrs_save[(n - 1) as usize] = lrs;
                lre_save[(n - 1) as usize] = lre;
            }
            mpierr = MPI_Bcast(
                aux_bc.as_mut_ptr().cast(),
                n_aux_bc,
                MPI_COMPLEX16,
                np_bc,
                MPI_Comm_f2c(mpi_comm_cols),
            );
            n_aux_bc = 0;
            for n in 1..=(l_rows_np - nb * nblk).min(nblk) {
                nstor = nstor + 1;
                let lrs = lrs_save[(n - 1) as usize];
                let lre = lre_save[(n - 1) as usize];
                if lrs <= lre {
                    let nvals = lre - lrs + 1;
                    for Port_r in 1..=nvals {
                        aux_mat[(lrs + Port_r - 1, nstor)] =
                            aux_bc[(n_aux_bc + Port_r - 1) as usize];
                    }
                    n_aux_bc = n_aux_bc + nvals;
                }
            }
            if nstor == nblk_mult || nb * nblk + nblk >= l_rows_np {
                let mut lrs = 1;
                let mut lre = l_rows;
                if a_lower {
                    lrs = local_index(gcol_min, my_prow, np_rows, nblk, 1);
                }
                if a_upper {
                    lre = local_index(gcol, my_prow, np_rows, nblk, -1);
                }
                let mut lcs = 1;
                let mut lce = l_cols;
                if c_upper {
                    lcs = local_index(gcol_min, my_pcol, np_cols, nblk, 1);
                }
                if c_lower {
                    lce = local_index(gcol, my_pcol, np_cols, nblk, -1).min(l_cols);
                }
                if lcs <= lce {
                    // tmp1(nstor,lcs:lce) and tmp2(nstor,lcs:lce).
                    let mut tmp1 = PortZMatrix::Port_new(nstor, lce - lcs + 1, Port_site(1404));
                    let mut tmp2 = PortZMatrix::Port_new(nstor, lce - lcs + 1, Port_site(1404));
                    if lrs <= lre {
                        Port_zgemm(
                            b'C',
                            b'N',
                            nstor,
                            lce - lcs + 1,
                            lre - lrs + 1,
                            PORT_CONE,
                            aux_mat.as_ptr().add((lrs - 1) as usize),
                            aux_mat.rows,
                            b.add(((lrs - 1) + (lcs - 1) * ldb) as usize),
                            ldb,
                            PORT_CZERO,
                            tmp1.as_mut_ptr(),
                            nstor,
                        );
                    } else {
                        tmp1.data.fill(PORT_CZERO);
                    }
                    mpierr = MPI_Reduce(
                        tmp1.as_ptr().cast(),
                        tmp2.as_mut_ptr().cast(),
                        nstor * (lce - lcs + 1),
                        MPI_COMPLEX16,
                        MPI_SUM,
                        np,
                        MPI_Comm_f2c(mpi_comm_rows),
                    );
                    if my_prow == np {
                        for Port_c in lcs..=lce {
                            for Port_r in 1..=nstor {
                                Port_f2!(c,ldc;nr_done + Port_r,Port_c) =
                                    tmp2[(Port_r, Port_c - lcs + 1)];
                            }
                        }
                    }
                }
                nr_done = nr_done + nstor;
                nstor = 0;
                aux_mat.data.fill(PORT_CZERO);
            }
        }
    }
}

pub(crate) unsafe fn solve_tridi(
    na: i32,
    nev: i32,
    d: *mut f64,
    e: *mut f64,
    q: *mut f64,
    ldq: i32,
    nblk: i32,
    mpi_comm_rows: i32,
    mpi_comm_cols: i32,
) {
    let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
    mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
    mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
    mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
    mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
    let l_rows = local_index(na, my_prow, np_rows, nblk, -1);
    let l_cols = local_index(na, my_pcol, np_cols, nblk, -1);
    for Port_c in 1..=l_cols {
        for Port_r in 1..=l_rows {
            Port_f2!(q,ldq;Port_r,Port_c) = 0.0;
        }
    }
    let mut limits = Port_allocate::<i32>(&[np_cols + 1], Port_site(1464));
    limits[0] = 0;
    for np in 0..=np_cols - 1 {
        let nc = local_index(na, np, np_cols, nblk, -1);
        if nc == 0 {
            Port_write!(output_unit, None; "ERROR: Problem contains processor column with zero width");
            MPI_Abort((&raw mut ompi_mpi_comm_world).cast(), 1);
        }
        limits[(np + 1) as usize] = limits[np as usize] + nc;
    }
    for i in 1..=np_cols - 1 {
        let n = limits[i as usize];
        *d.offset((n - 1) as isize) =
            *d.offset((n - 1) as isize) - (*e.offset((n - 1) as isize)).abs();
        *d.offset(n as isize) = *d.offset(n as isize) - (*e.offset((n - 1) as isize)).abs();
    }
    let nc = limits[my_pcol as usize];
    let nev1 = if np_cols > 1 { l_cols } else { nev.min(l_cols) };
    solve_tridi_col(
        l_cols,
        nev1,
        nc,
        d.offset(nc as isize),
        e.offset(nc as isize),
        q,
        ldq,
        nblk,
        mpi_comm_rows,
    );
    if np_cols == 1 {
        return;
    }
    let mut l_col = Port_allocate::<i32>(&[na], Port_site(1512));
    let mut p_col = Port_allocate::<i32>(&[na], Port_site(1513));
    let mut n = 0;
    for np in 0..np_cols {
        let nc = local_index(na, np, np_cols, nblk, -1);
        for i in 1..=nc {
            n += 1;
            l_col[(n - 1) as usize] = i;
            p_col[(n - 1) as usize] = np;
        }
    }
    let mut l_col_bc = Port_allocate::<i32>(&[na], Port_site(1527));
    let mut p_col_bc = Port_allocate::<i32>(&[na], Port_site(1528));
    p_col_bc.fill(-1);
    l_col_bc.fill(-1);
    let mut i = 0;
    while i <= na - 1 {
        for j in 0..np_cols {
            for n in 1..=nblk {
                if i + j * nblk + n <= nev.min(na) {
                    p_col_bc[(i + j * nblk + n - 1) as usize] = j;
                    l_col_bc[(i + j * nblk + n - 1) as usize] = i / np_cols + n;
                }
            }
        }
        i += nblk * np_cols;
    }
    // Host-associated contained procedure, called after both child merges.
    let mut merge_recursive = |np_off: i32, nprocs: i32| {
        if nprocs <= 1 {
            Port_write!(output_unit, None; "INTERNAL error merge_recursive: nprocs=", nprocs);
            MPI_Abort((&raw mut ompi_mpi_comm_world).cast(), 1);
        }
        let np1 = nprocs / 2;
        let noff = limits[np_off as usize];
        let nmid = limits[(np_off + np1) as usize] - noff;
        let nlen = limits[(np_off + nprocs) as usize] - noff;
        let mut mpi_status = core::mem::MaybeUninit::<MPI_Status>::uninit();
        if my_pcol == np_off {
            for n in np_off + np1..np_off + nprocs {
                mpierr = MPI_Send(
                    d.add(noff as usize).cast(),
                    nmid,
                    MPI_REAL8,
                    n,
                    1,
                    MPI_Comm_f2c(mpi_comm_cols),
                );
            }
        }
        if my_pcol >= np_off + np1 && my_pcol < np_off + nprocs {
            mpierr = MPI_Recv(
                d.add(noff as usize).cast(),
                nmid,
                MPI_REAL8,
                np_off,
                1,
                MPI_Comm_f2c(mpi_comm_cols),
                mpi_status.as_mut_ptr(),
            );
        }
        if my_pcol == np_off + np1 {
            for n in np_off..np_off + np1 {
                mpierr = MPI_Send(
                    d.add((noff + nmid) as usize).cast(),
                    nlen - nmid,
                    MPI_REAL8,
                    n,
                    1,
                    MPI_Comm_f2c(mpi_comm_cols),
                );
            }
        }
        if my_pcol >= np_off && my_pcol < np_off + np1 {
            mpierr = MPI_Recv(
                d.add((noff + nmid) as usize).cast(),
                nlen - nmid,
                MPI_REAL8,
                np_off + np1,
                1,
                MPI_Comm_f2c(mpi_comm_cols),
                mpi_status.as_mut_ptr(),
            );
        }
        if nprocs == np_cols {
            merge_systems(
                nlen,
                nmid,
                d.add(noff as usize),
                *e.add((noff + nmid - 1) as usize),
                q,
                ldq,
                noff,
                nblk,
                mpi_comm_rows,
                mpi_comm_cols,
                l_col.as_ptr(),
                p_col.as_ptr(),
                l_col_bc.as_ptr(),
                p_col_bc.as_ptr(),
                np_off,
                nprocs,
            );
        } else {
            merge_systems(
                nlen,
                nmid,
                d.add(noff as usize),
                *e.add((noff + nmid - 1) as usize),
                q,
                ldq,
                noff,
                nblk,
                mpi_comm_rows,
                mpi_comm_cols,
                l_col.as_ptr().add(noff as usize),
                p_col.as_ptr().add(noff as usize),
                l_col.as_ptr().add(noff as usize),
                p_col.as_ptr().add(noff as usize),
                np_off,
                nprocs,
            );
        }
    };
    Port_merge_tree(0, np_cols, &mut |np_off, nprocs| {
        merge_recursive(np_off, nprocs);
        true
    });
}

pub(crate) unsafe fn solve_tridi_col(
    na: i32,
    nev: i32,
    nqoff: i32,
    d: *mut f64,
    e: *mut f64,
    q: *mut f64,
    ldq: i32,
    nblk: i32,
    mpi_comm_rows: i32,
) {
    let min_submatrix_size = 16;
    let (mut my_prow, mut np_rows, mut mpierr) = (0, 0, 0);
    mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
    mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
    let mut n = na;
    let mut ndiv = 1;
    while 2 * ndiv <= np_rows && n > 2 * min_submatrix_size {
        n = ((n + 3) / 4) * 2;
        ndiv = ndiv * 2;
    }
    if np_rows == 1 && nev < na && na > 2 * min_submatrix_size {
        ndiv = 2;
    }
    let mut limits = Port_allocate::<i32>(&[ndiv + 1], Port_site(1662));
    limits[0] = 0;
    limits[ndiv as usize] = na;
    n = ndiv;
    while n > 1 {
        n = n / 2;
        let mut i = 0;
        while i <= ndiv - 1 {
            limits[(i + n) as usize] = limits[i as usize]
                + ((limits[(i + 2 * n) as usize] - limits[i as usize] + 3) / 4) * 2;
            i = i + 2 * n;
        }
    }
    let mut max_size: i32 = 0;
    for i in 1..=ndiv {
        max_size = max_size.max(limits[i as usize] - limits[(i - 1) as usize]);
    }
    for i in 1..=ndiv - 1 {
        let n = limits[i as usize];
        *d.offset((n - 1) as isize) =
            *d.offset((n - 1) as isize) - (*e.offset((n - 1) as isize)).abs();
        *d.offset(n as isize) = *d.offset(n as isize) - (*e.offset((n - 1) as isize)).abs();
    }
    if np_rows == 1 {
        for n in 0..=ndiv - 1 {
            let noff = limits[n as usize];
            let nlen = limits[(n + 1) as usize] - noff;
            solve_tridi_single_dsteqr(
                nlen,
                d.offset(noff as isize),
                e.offset(noff as isize),
                q.offset(Port_offset2(ldq, nqoff + noff + 1, noff + 1)),
                ldq,
            );
        }
    } else {
        let mut qmat1 = PortMatrix::Port_new(max_size, max_size, Port_site(1708));
        let mut qmat2 = PortMatrix::Port_new(max_size, max_size, Port_site(1709));
        if my_prow < ndiv {
            let noff = limits[my_prow as usize];
            let nlen = limits[(my_prow + 1) as usize] - noff;
            solve_tridi_single_dsteqr(
                nlen,
                d.add(noff as usize),
                e.add(noff as usize),
                qmat1.as_mut_ptr(),
                max_size,
            );
        }
        for np in 0..ndiv {
            let noff = limits[np as usize];
            let nlen = limits[(np + 1) as usize] - noff;
            mpierr = MPI_Bcast(
                d.add(noff as usize).cast(),
                nlen,
                MPI_REAL8,
                np,
                MPI_Comm_f2c(mpi_comm_rows),
            );
            qmat2.data.copy_from_slice(&qmat1.data);
            mpierr = MPI_Bcast(
                qmat2.as_mut_ptr().cast(),
                max_size * max_size,
                MPI_REAL8,
                np,
                MPI_Comm_f2c(mpi_comm_rows),
            );
            for i in 1..=nlen {
                distribute_global_column(
                    qmat2.as_ptr().offset(Port_offset2(max_size, 1, i)),
                    q.wrapping_offset(Port_offset2(ldq, 1, noff + i)),
                    nqoff + noff,
                    nlen,
                    my_prow,
                    np_rows,
                    nblk,
                );
            }
        }
    }
    let mut l_col = Port_allocate::<i32>(&[na], Port_site(1743));
    let mut p_col_i = Port_allocate::<i32>(&[na], Port_site(1743));
    let mut p_col_o = Port_allocate::<i32>(&[na], Port_site(1743));
    for i in 1..=na {
        l_col[(i - 1) as usize] = i;
        p_col_i[(i - 1) as usize] = 0;
        p_col_o[(i - 1) as usize] = 0;
    }
    let mpi_comm_self = Port_mpi_comm_self();
    n = 1;
    while n < ndiv {
        let mut i = 0;
        while i <= ndiv - 1 {
            let noff = limits[i as usize];
            let nmid = limits[(i + n) as usize] - noff;
            let nlen = limits[(i + 2 * n) as usize] - noff;
            if nlen == na {
                for Port_r in nev + 1..=na {
                    p_col_o[(Port_r - 1) as usize] = -1;
                }
            }
            merge_systems(
                nlen,
                nmid,
                d.offset(noff as isize),
                *e.offset((noff + nmid - 1) as isize),
                q,
                ldq,
                nqoff + noff,
                nblk,
                mpi_comm_rows,
                mpi_comm_self,
                l_col.as_ptr().offset(noff as isize),
                p_col_i.as_ptr().offset(noff as isize),
                l_col.as_ptr().offset(noff as isize),
                p_col_o.as_ptr().offset(noff as isize),
                0,
                1,
            );
            i = i + 2 * n;
        }
        n = 2 * n;
    }
}

pub(crate) unsafe fn solve_tridi_single_dsteqr(
    nlen: i32,
    d: *mut f64,
    e: *mut f64,
    q: *mut f64,
    ldq: i32,
) {
    let lwork = 1 + 4 * nlen + nlen * nlen;
    let mut work = Port_allocate::<f64>(&[lwork], Port_site(1801));
    let (mut info, mut mpierr) = (0, 0);
    dsteqr_(
        b"I".as_ptr(),
        &nlen,
        d,
        e,
        q,
        &ldq,
        work.as_mut_ptr(),
        &mut info,
        1,
    );
    if info != 0 {
        Port_write!(
            output_unit,
            Some("(a,i8,a)");
            "ERROR: Lapack routine DSTEQR failed, info= ",
            info,
            ", Aborting!"
        );
        mpierr = MPI_Abort((&raw mut ompi_mpi_comm_world).cast(), 0);
    }
}

pub(crate) unsafe fn solve_tridi_single_dstedc(
    nlen: i32,
    d: *mut f64,
    e: *mut f64,
    q: *mut f64,
    ldq: i32,
) {
    let lwork = 1 + 4 * nlen + nlen * nlen;
    let mut work = Port_allocate::<f64>(&[lwork], Port_site(1834));
    let liwork = 3 + 5 * nlen;
    let mut iwork = Port_allocate::<i32>(&[liwork], Port_site(1836));
    let (mut info, mut mpierr) = (0, 0);
    dstedc_(
        b"I".as_ptr(),
        &nlen,
        d,
        e,
        q,
        &ldq,
        work.as_mut_ptr(),
        &lwork,
        iwork.as_mut_ptr(),
        &liwork,
        &mut info,
        1,
    );
    if info != 0 {
        Port_write!(
            output_unit,
            Some("(a,i8,a)");
            "ERROR: Lapack routine DSTEDC failed, info= ",
            info,
            ", Aborting!"
        );
        mpierr = MPI_Abort((&raw mut ompi_mpi_comm_world).cast(), 0);
    }
}

pub(crate) unsafe fn solve_tridi_single_dstegr(
    nlen: i32,
    d: *mut f64,
    e: *mut f64,
    q: *mut f64,
    ldq: i32,
) {
    let mut lwork = 18 * nlen + 10;
    let mut liwork = 10 * nlen + 10;
    let mut work = Port_allocate::<f64>(&[lwork], Port_site(1871));
    let mut iwork = Port_allocate::<i32>(&[liwork], Port_site(1872));
    let mut w = Port_allocate::<f64>(&[nlen + 10], Port_site(1873));
    let mut isuppz = Port_allocate::<i32>(&[2 * nlen + 10], Port_site(1874));
    // vl, vu, il, iu and abstol are never set: DSTEGR reads none of them for RANGE='A'.
    let (mut vl, mut vu, mut abstol) = (0.0, 0.0, 0.0);
    let (mut il, mut iu, mut m, mut info, mut mpierr) = (0, 0, 0, 0, 0);
    let (mut Port_jobz, mut Port_range) = (b'V' as c_char, b'A' as c_char);
    let (mut Port_n, mut Port_ld) = (nlen, ldq);
    dstegr_(
        &mut Port_jobz,
        &mut Port_range,
        &mut Port_n,
        d,
        e,
        &mut vl,
        &mut vu,
        &mut il,
        &mut iu,
        &mut abstol,
        &mut m,
        w.as_mut_ptr(),
        q,
        &mut Port_ld,
        isuppz.as_mut_ptr(),
        work.as_mut_ptr(),
        &mut lwork,
        iwork.as_mut_ptr(),
        &mut liwork,
        &mut info,
    );
    for i in 1..=nlen {
        *d.offset((i - 1) as isize) = w[(i - 1) as usize];
    }
    if info != 0 {
        Port_write!(
            output_unit,
            Some("(a,i8,a)");
            "ERROR: Lapack routine DSTEGR failed, info= ",
            info,
            ", Aborting!"
        );
        mpierr = MPI_Abort((&raw mut ompi_mpi_comm_world).cast(), 0);
    }
}

pub(crate) unsafe fn merge_systems(
    na: i32,
    nm: i32,
    d: *mut f64,
    e: f64,
    q: *mut f64,
    ldq: i32,
    nqoff: i32,
    nblk: i32,
    mpi_comm_rows: i32,
    mpi_comm_cols: i32,
    l_col: *const i32,
    p_col: *const i32,
    l_col_out: *const i32,
    p_col_out: *const i32,
    npc_0: i32,
    npc_n: i32,
) {
    let max_strip: i32 = 128;
    let d = core::slice::from_raw_parts_mut(d, na as usize);
    let l_col = core::slice::from_raw_parts(l_col, na as usize);
    let p_col = core::slice::from_raw_parts(p_col, na as usize);
    let l_col_out = core::slice::from_raw_parts(l_col_out, na as usize);
    let p_col_out = core::slice::from_raw_parts(p_col_out, na as usize);
    // qtrans(2,2) in column order: qtrans(1,1), qtrans(2,1), qtrans(1,2), qtrans(2,2).
    let mut qtrans = [0.0f64; 4];
    let mut z = Port_zeros::<f64>(&[na]);
    let mut d1 = Port_zeros::<f64>(&[na]);
    let mut d2 = Port_zeros::<f64>(&[na]);
    let mut z1 = Port_zeros::<f64>(&[na]);
    let mut delta = Port_zeros::<f64>(&[na]);
    let mut dbase = Port_zeros::<f64>(&[na]);
    let mut ddiff = Port_zeros::<f64>(&[na]);
    let mut ev_scale = Port_zeros::<f64>(&[na]);
    let mut tmp = Port_zeros::<f64>(&[na]);
    let mut d1u = Port_zeros::<f64>(&[na]);
    let mut zu = Port_zeros::<f64>(&[na]);
    let mut d1l = Port_zeros::<f64>(&[na]);
    let mut zl = Port_zeros::<f64>(&[na]);
    let mut idx = Port_zeros::<i32>(&[na]);
    let mut idx1 = Port_zeros::<i32>(&[na]);
    let mut idx2 = Port_zeros::<i32>(&[na]);
    let mut coltyp = Port_zeros::<i32>(&[na]);
    let mut idxq1 = Port_zeros::<i32>(&[na]);
    let mut idxq2 = Port_zeros::<i32>(&[na]);
    // The default-real constant 1.0e-26 of the OpenMX safeguards, as real*8.
    let Port_tiny = 1.0e-26f32 as f64;
    let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
    mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
    mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
    mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
    mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
    if my_pcol < npc_0 || my_pcol >= npc_0 + npc_n {
        return;
    }
    let np_next = if my_pcol == npc_0 + npc_n - 1 {
        npc_0
    } else {
        my_pcol + 1
    };
    let np_prev = if my_pcol == npc_0 {
        npc_0 + npc_n - 1
    } else {
        my_pcol - 1
    };
    check_monotony(nm, &d[..nm as usize], "Input1");
    check_monotony(na - nm, &d[nm as usize..], "Input2");
    let n_procs = np_rows * npc_n;
    let my_proc = my_prow * npc_n + (my_pcol - npc_0);
    let l_rqs = local_index(nqoff + 1, my_prow, np_rows, nblk, 1);
    let l_rqm = local_index(nqoff + nm, my_prow, np_rows, nblk, -1);
    let l_rqe = local_index(nqoff + na, my_prow, np_rows, nblk, -1);
    let l_rnm = l_rqm - l_rqs + 1;
    let l_rows = l_rqe - l_rqs + 1;
    let mut l_cols: i32 = 0;
    for i in 1..=na {
        if p_col[(i - 1) as usize] == my_pcol {
            l_cols += 1;
        }
    }
    let mut max_local_cols: i32 = 0;
    for np in npc_0..=npc_0 + npc_n - 1 {
        let mut Port_count = 0;
        for i in 1..=na {
            if p_col[(i - 1) as usize] == np {
                Port_count += 1;
            }
        }
        max_local_cols = max_local_cols.max(Port_count);
    }
    let mut mpi_status = core::mem::MaybeUninit::<MPI_Status>::uninit();

    // Contained procedures. Each expansion reads and writes the host's own
    // variables in place, as host association does in the original.
    macro_rules! resort_ev {
        ($idx_ev:expr) => {{
            let idx_ev: &[i32] = &$idx_ev[..];
            if l_rows != 0 {
                let mut l_cols_out: i32 = 0;
                for i in 1..=na {
                    if p_col_out[(i - 1) as usize] == my_pcol {
                        l_cols_out += 1;
                    }
                }
                let mut qtmp = PortMatrix::Port_new(l_rows, l_cols_out, Port_site(2458));
                let mut nc = 0;
                for i in 1..=na {
                    let pc1 = p_col[(idx_ev[(i - 1) as usize] - 1) as usize];
                    let lc1 = l_col[(idx_ev[(i - 1) as usize] - 1) as usize];
                    let pc2 = p_col_out[(i - 1) as usize];
                    if pc2 < 0 {
                        continue;
                    }
                    if pc2 == my_pcol {
                        nc += 1;
                    }
                    if pc1 == my_pcol {
                        if pc2 == my_pcol {
                            for Port_r in 1..=l_rows {
                                qtmp[(Port_r, nc)] = Port_f2!(q,ldq;l_rqs + Port_r - 1,lc1);
                            }
                        } else {
                            mpierr = MPI_Send(q.offset(Port_offset2(ldq, l_rqs, lc1)).cast(),
                                              l_rows, MPI_REAL8, pc2, i % 4096, MPI_Comm_f2c(mpi_comm_cols));
                        }
                    } else if pc2 == my_pcol {
                        mpierr = MPI_Recv(qtmp.as_mut_ptr().offset(Port_offset2(l_rows, 1, nc)).cast(),
                                          l_rows, MPI_REAL8, pc1, i % 4096, MPI_Comm_f2c(mpi_comm_cols), mpi_status.as_mut_ptr());
                    }
                }
                nc = 0;
                for i in 1..=na {
                    let pc2 = p_col_out[(i - 1) as usize];
                    let lc2 = l_col_out[(i - 1) as usize];
                    if pc2 == my_pcol {
                        nc += 1;
                        for Port_r in 1..=l_rows {
                            Port_f2!(q,ldq;l_rqs + Port_r - 1,lc2) = qtmp[(Port_r, nc)];
                        }
                    }
                }
            }
        }};
    }
    macro_rules! transform_columns {
        ($col1:expr, $col2:expr) => {{
            let (col1, col2) = ($col1, $col2);
            if l_rows != 0 {
                let pc1 = p_col[(col1 - 1) as usize];
                let lc1 = l_col[(col1 - 1) as usize];
                let pc2 = p_col[(col2 - 1) as usize];
                let lc2 = l_col[(col2 - 1) as usize];
                if pc1 == my_pcol {
                    if pc2 == my_pcol {
                        for Port_r in 1..=l_rows {
                            tmp[(Port_r - 1) as usize] = Port_f2!(q,ldq;l_rqs + Port_r - 1,lc1)
                                * qtrans[0]
                                + Port_f2!(q,ldq;l_rqs + Port_r - 1,lc2) * qtrans[1];
                        }
                        for Port_r in l_rqs..=l_rqe {
                            Port_f2!(q,ldq;Port_r,lc2) = Port_f2!(q,ldq;Port_r,lc1) * qtrans[2]
                                + Port_f2!(q,ldq;Port_r,lc2) * qtrans[3];
                        }
                        for Port_r in 1..=l_rows {
                            Port_f2!(q,ldq;l_rqs + Port_r - 1,lc1) = tmp[(Port_r - 1) as usize];
                        }
                    } else {
                        mpierr = MPI_Sendrecv(q.offset(Port_offset2(ldq, l_rqs, lc1)).cast(),
                                              l_rows, MPI_REAL8, pc2, 1, tmp.as_mut_ptr().cast(),
                                              l_rows, MPI_REAL8, pc2, 1, MPI_Comm_f2c(mpi_comm_cols), mpi_status.as_mut_ptr());
                        for Port_r in 1..=l_rows {
                            Port_f2!(q,ldq;l_rqs + Port_r - 1,lc1) = Port_f2!(q,ldq;l_rqs + Port_r - 1,lc1) * qtrans[0]
                                + tmp[(Port_r - 1) as usize] * qtrans[1];
                        }
                    }
                } else if pc2 == my_pcol {
                    mpierr = MPI_Sendrecv(q.offset(Port_offset2(ldq, l_rqs, lc2)).cast(),
                                          l_rows, MPI_REAL8, pc1, 1, tmp.as_mut_ptr().cast(),
                                          l_rows, MPI_REAL8, pc1, 1, MPI_Comm_f2c(mpi_comm_cols), mpi_status.as_mut_ptr());
                    for Port_r in 1..=l_rows {
                        Port_f2!(q,ldq;l_rqs + Port_r - 1,lc2) = tmp[(Port_r - 1) as usize] * qtrans[2]
                            + Port_f2!(q,ldq;l_rqs + Port_r - 1,lc2) * qtrans[3];
                    }
                }
            }
        }};
    }
    macro_rules! global_gather {
        ($z:expr, $n:expr) => {{
            if npc_n != 1 || np_rows != 1 {
                let (z, n) = (&mut $z, $n);
                let mut tmp = Port_zeros::<f64>(&[n]);
                mpierr = MPI_Allreduce(
                    z.as_ptr().cast(),
                    tmp.as_mut_ptr().cast(),
                    n,
                    MPI_REAL8,
                    MPI_SUM,
                    MPI_Comm_f2c(mpi_comm_rows),
                );
                if npc_n == 1 {
                    z[..n as usize].copy_from_slice(&tmp);
                } else if npc_n == np_cols {
                    mpierr = MPI_Allreduce(
                        tmp.as_ptr().cast(),
                        z.as_mut_ptr().cast(),
                        n,
                        MPI_REAL8,
                        MPI_SUM,
                        MPI_Comm_f2c(mpi_comm_cols),
                    );
                } else {
                    z[..n as usize].fill(0.0);
                    for np in 1..=npc_n {
                        for Port_r in 0..n as usize {
                            z[Port_r] = z[Port_r] + tmp[Port_r];
                        }
                        mpierr = MPI_Sendrecv_replace(
                            z.as_mut_ptr().cast(),
                            n,
                            MPI_REAL8,
                            np_next,
                            1111,
                            np_prev,
                            1111,
                            MPI_Comm_f2c(mpi_comm_cols),
                            mpi_status.as_mut_ptr(),
                        );
                    }
                }
            }
        }};
    }
    macro_rules! global_product {
        ($z:expr, $n:expr) => {{
            if npc_n != 1 || np_rows != 1 {
                let (z, n) = (&mut $z, $n);
                let mut tmp = Port_zeros::<f64>(&[n]);
                mpierr = MPI_Allreduce(
                    z.as_ptr().cast(),
                    tmp.as_mut_ptr().cast(),
                    n,
                    MPI_REAL8,
                    MPI_PROD,
                    MPI_Comm_f2c(mpi_comm_rows),
                );
                if npc_n == 1 {
                    z[..n as usize].copy_from_slice(&tmp);
                } else if npc_n == np_cols {
                    mpierr = MPI_Allreduce(
                        tmp.as_ptr().cast(),
                        z.as_mut_ptr().cast(),
                        n,
                        MPI_REAL8,
                        MPI_PROD,
                        MPI_Comm_f2c(mpi_comm_cols),
                    );
                } else if my_pcol == npc_0 {
                    z[..n as usize].copy_from_slice(&tmp);
                    for np in npc_0 + 1..npc_0 + npc_n {
                        mpierr = MPI_Recv(
                            tmp.as_mut_ptr().cast(),
                            n,
                            MPI_REAL8,
                            np,
                            1111,
                            MPI_Comm_f2c(mpi_comm_cols),
                            mpi_status.as_mut_ptr(),
                        );
                        for Port_r in 0..n as usize {
                            z[Port_r] = z[Port_r] * tmp[Port_r];
                        }
                    }
                    for np in npc_0 + 1..npc_0 + npc_n {
                        mpierr = MPI_Send(
                            z.as_ptr().cast(),
                            n,
                            MPI_REAL8,
                            np,
                            1111,
                            MPI_Comm_f2c(mpi_comm_cols),
                        );
                    }
                } else {
                    mpierr = MPI_Send(
                        tmp.as_ptr().cast(),
                        n,
                        MPI_REAL8,
                        npc_0,
                        1111,
                        MPI_Comm_f2c(mpi_comm_cols),
                    );
                    mpierr = MPI_Recv(
                        z.as_mut_ptr().cast(),
                        n,
                        MPI_REAL8,
                        npc_0,
                        1111,
                        MPI_Comm_f2c(mpi_comm_cols),
                        mpi_status.as_mut_ptr(),
                    );
                }
            }
        }};
    }

    let beta = e.abs();
    let sig = 1.0f64.copysign(e);
    for i in 1..=na {
        z[(i - 1) as usize] = 0.0;
    }
    if prow_pcol::prow(nqoff + nm, nblk, np_rows) == my_prow {
        for i in 1..=na {
            if p_col[(i - 1) as usize] == my_pcol {
                z[(i - 1) as usize] = Port_f2!(q,ldq;l_rqm,l_col[(i - 1) as usize]);
            }
        }
    }
    if prow_pcol::port_block_owner(nqoff + nm, nblk, np_rows) == my_prow {
        for i in 1..=na {
            if p_col[(i - 1) as usize] == my_pcol {
                z[(i - 1) as usize] =
                    z[(i - 1) as usize] + sig * Port_f2!(q,ldq;l_rqm + 1,l_col[(i - 1) as usize]);
            }
        }
    }
    global_gather!(z, na);
    for i in 1..=na {
        z[(i - 1) as usize] = z[(i - 1) as usize] / 2.0f64.sqrt();
    }
    let rho = 2.0 * beta;
    dlamrg_(&nm, &(na - nm), d.as_ptr(), &1, &1, idx.as_mut_ptr());
    // maxval: the largest element (all are absolute values here).
    let mut zmax = f64::NEG_INFINITY;
    let mut dmax = f64::NEG_INFINITY;
    for i in 1..=na {
        if z[(i - 1) as usize].abs() > zmax {
            zmax = z[(i - 1) as usize].abs();
        }
    }
    for i in 1..=na {
        if d[(i - 1) as usize].abs() > dmax {
            dmax = d[(i - 1) as usize].abs();
        }
    }
    let eps = dlamch_(b"Epsilon".as_ptr(), 7);
    let tol = 8.0 * eps * dmax.max(zmax);
    if rho * zmax <= tol {
        for i in 1..=na {
            tmp[(i - 1) as usize] = d[(i - 1) as usize];
        }
        for i in 1..=na {
            d[(i - 1) as usize] = tmp[(idx[(i - 1) as usize] - 1) as usize];
        }
        resort_ev!(idx);
        return;
    }
    let mut na1 = 0;
    let mut na2 = 0;
    for i in 1..=nm {
        coltyp[(i - 1) as usize] = 1;
    }
    for i in nm + 1..=na {
        coltyp[(i - 1) as usize] = 3;
    }
    for i in 1..=na {
        // Port_ix: zero-based position of idx(i).
        let Port_ix = (idx[(i - 1) as usize] - 1) as usize;
        if rho * z[Port_ix].abs() <= tol {
            na2 += 1;
            d2[(na2 - 1) as usize] = d[Port_ix];
            idx2[(na2 - 1) as usize] = idx[(i - 1) as usize];
            coltyp[Port_ix] = 4;
        } else if na1 > 0 {
            let mut s = z[Port_ix];
            let mut c = z1[(na1 - 1) as usize];
            let tau = dlapy2_(&c, &s);
            let t = d1[(na1 - 1) as usize] - d[Port_ix];
            c = c / tau;
            s = -s / tau;
            if (t * c * s).abs() <= tol {
                na2 += 1;
                z1[(na1 - 1) as usize] = tau;
                let mut d2new = d[Port_ix] * (c * c) + d1[(na1 - 1) as usize] * (s * s);
                let mut d1new = d[Port_ix] * (s * s) + d1[(na1 - 1) as usize] * (c * c);
                if d1new < d1[(na1 - 1) as usize] {
                    d1new = d1[(na1 - 1) as usize];
                }
                if d1new > d[Port_ix] {
                    d1new = d[Port_ix];
                }
                if d2new < d1[(na1 - 1) as usize] {
                    d2new = d1[(na1 - 1) as usize];
                }
                if d2new > d[Port_ix] {
                    d2new = d[Port_ix];
                }
                d1[(na1 - 1) as usize] = d1new;
                let mut j = na2 - 1;
                while j >= 1 {
                    if d2new < d2[(j - 1) as usize] {
                        d2[j as usize] = d2[(j - 1) as usize];
                        idx2[j as usize] = idx2[(j - 1) as usize];
                    } else {
                        break;
                    }
                    j -= 1;
                }
                d2[j as usize] = d2new;
                idx2[j as usize] = idx[(i - 1) as usize];
                qtrans[0] = c;
                qtrans[2] = -s;
                qtrans[1] = s;
                qtrans[3] = c;
                transform_columns!(idx[(i - 1) as usize], idx1[(na1 - 1) as usize]);
                let Port_ix1 = (idx1[(na1 - 1) as usize] - 1) as usize;
                if coltyp[Port_ix] == 1 && coltyp[Port_ix1] != 1 {
                    coltyp[Port_ix1] = 2;
                }
                if coltyp[Port_ix] == 3 && coltyp[Port_ix1] != 3 {
                    coltyp[Port_ix1] = 2;
                }
                coltyp[Port_ix] = 4;
            } else {
                na1 += 1;
                d1[(na1 - 1) as usize] = d[Port_ix];
                z1[(na1 - 1) as usize] = z[Port_ix];
                idx1[(na1 - 1) as usize] = idx[(i - 1) as usize];
            }
        } else {
            na1 += 1;
            d1[(na1 - 1) as usize] = d[Port_ix];
            z1[(na1 - 1) as usize] = z[Port_ix];
            idx1[(na1 - 1) as usize] = idx[(i - 1) as usize];
        }
    }
    check_monotony(na1, &d1, "Sorted1");
    check_monotony(na2, &d2, "Sorted2");
    if na1 == 1 || na1 == 2 {
        if na1 == 1 {
            d[0] = d1[0] + rho * (z1[0] * z1[0]);
        } else {
            dlaed5_(
                &1,
                d1.as_ptr(),
                z1.as_ptr(),
                qtrans.as_mut_ptr(),
                &rho,
                &mut d[0],
            );
            dlaed5_(
                &2,
                d1.as_ptr(),
                z1.as_ptr(),
                qtrans.as_mut_ptr().add(2),
                &rho,
                &mut d[1],
            );
            transform_columns!(idx1[0], idx1[1]);
        }
        for Port_r in 1..=na2 {
            d[(na1 + Port_r - 1) as usize] = d2[(Port_r - 1) as usize];
        }
        dlamrg_(&na1, &(na - na1), d.as_ptr(), &1, &1, idx.as_mut_ptr());
        for i in 1..=na {
            tmp[(i - 1) as usize] = d[(i - 1) as usize];
        }
        for i in 1..=na {
            d[(i - 1) as usize] = tmp[(idx[(i - 1) as usize] - 1) as usize];
        }
        for i in 1..=na {
            if idx[(i - 1) as usize] <= na1 {
                idxq1[(i - 1) as usize] = idx1[(idx[(i - 1) as usize] - 1) as usize];
            } else {
                idxq1[(i - 1) as usize] = idx2[(idx[(i - 1) as usize] - na1 - 1) as usize];
            }
        }
        resort_ev!(idxq1);
    } else if na1 > 2 {
        for Port_r in 1..=na1 {
            z[(Port_r - 1) as usize] = 1.0;
            dbase[(Port_r - 1) as usize] = 0.0;
            ddiff[(Port_r - 1) as usize] = 0.0;
        }
        let mut info = 0;
        let mut s = 0.0;
        for i in (my_proc + 1..=na1).step_by(n_procs as usize) {
            solve_secular_equation(
                na1,
                i,
                &d1[..na1 as usize],
                &z1[..na1 as usize],
                &mut delta[..na1 as usize],
                rho,
                &mut s,
            );
            for j in 1..=na1 {
                if i != j {
                    z[(j - 1) as usize] = z[(j - 1) as usize]
                        * (delta[(j - 1) as usize] / (d1[(j - 1) as usize] - d1[(i - 1) as usize]));
                }
            }
            z[(i - 1) as usize] = z[(i - 1) as usize] * delta[(i - 1) as usize];
            if i < na1 {
                if delta[i as usize].abs() < delta[(i - 1) as usize].abs() {
                    dbase[(i - 1) as usize] = d1[i as usize];
                    ddiff[(i - 1) as usize] = delta[i as usize];
                } else {
                    dbase[(i - 1) as usize] = d1[(i - 1) as usize];
                    ddiff[(i - 1) as usize] = delta[(i - 1) as usize];
                }
            } else {
                dbase[(i - 1) as usize] = d1[(i - 1) as usize];
                ddiff[(i - 1) as usize] = delta[(i - 1) as usize];
            }
        }
        global_product!(z, na1);
        for Port_r in 1..=na1 {
            z[(Port_r - 1) as usize] = (-z[(Port_r - 1) as usize])
                .sqrt()
                .copysign(z1[(Port_r - 1) as usize]);
        }
        global_gather!(dbase, na1);
        global_gather!(ddiff, na1);
        for Port_r in 1..=na1 {
            d[(Port_r - 1) as usize] = dbase[(Port_r - 1) as usize] - ddiff[(Port_r - 1) as usize];
        }
        for Port_r in 1..=na {
            ev_scale[(Port_r - 1) as usize] = 0.0;
        }
        for i in (my_proc + 1..=na1).step_by(n_procs as usize) {
            for Port_r in 1..=na1 {
                tmp[(Port_r - 1) as usize] = d1[(Port_r - 1) as usize] - dbase[(i - 1) as usize];
            }
            v_add_s(&mut tmp, na1, ddiff[(i - 1) as usize]);
            for Port_r in 1..=na1 {
                tmp[(Port_r - 1) as usize] =
                    z[(Port_r - 1) as usize] / (tmp[(Port_r - 1) as usize] + Port_tiny);
            }
            let Port_dot = Port_ddot(na1, tmp.as_ptr(), 1, tmp.as_ptr(), 1);
            ev_scale[(i - 1) as usize] = 1.0 / (Port_dot.sqrt() + Port_tiny);
        }
        global_gather!(ev_scale, na1);
        for Port_r in 1..=na2 {
            d[(na1 + Port_r - 1) as usize] = d2[(Port_r - 1) as usize];
        }
        dlamrg_(&na1, &(na - na1), d.as_ptr(), &1, &1, idx.as_mut_ptr());
        for i in 1..=na {
            tmp[(i - 1) as usize] = d[(i - 1) as usize];
        }
        for i in 1..=na {
            d[(i - 1) as usize] = tmp[(idx[(i - 1) as usize] - 1) as usize];
        }
        check_monotony(na, d, "Output");
        let mut nqcols1: i32 = 0;
        let mut nqcols2: i32 = 0;
        for i in 1..=na {
            if p_col_out[(i - 1) as usize] == my_pcol {
                if idx[(i - 1) as usize] <= na1 {
                    nqcols1 += 1;
                    idxq1[(nqcols1 - 1) as usize] = i;
                } else {
                    nqcols2 += 1;
                    idxq2[(nqcols2 - 1) as usize] = i;
                }
            }
        }
        let mut ev = PortMatrix::Port_new(
            max_local_cols,
            max_strip.min(1i32.max(nqcols1)),
            Port_site(2285),
        );
        let mut qtmp1 = PortMatrix::Port_new(1i32.max(l_rows), max_local_cols, Port_site(2286));
        let mut qtmp2 = PortMatrix::Port_new(
            1i32.max(l_rows),
            max_strip.min(1i32.max(nqcols1)),
            Port_site(2287),
        );
        let mut nnzu: i32 = 0;
        let mut nnzl: i32 = 0;
        for i in 1..=na1 {
            let Port_ix1 = (idx1[(i - 1) as usize] - 1) as usize;
            let l_idx = l_col[Port_ix1];
            if p_col[Port_ix1] == my_pcol {
                if coltyp[Port_ix1] == 1 || coltyp[Port_ix1] == 2 {
                    nnzu += 1;
                    for Port_r in 1..=l_rnm {
                        qtmp1[(Port_r, nnzu)] = Port_f2!(q,ldq;l_rqs + Port_r - 1,l_idx);
                    }
                }
                if coltyp[Port_ix1] == 3 || coltyp[Port_ix1] == 2 {
                    nnzl += 1;
                    for Port_r in l_rnm + 1..=l_rows {
                        qtmp1[(Port_r, nnzl)] = Port_f2!(q,ldq;l_rqm + Port_r - l_rnm,l_idx);
                    }
                }
            }
        }
        let mut ndef = nnzu.max(nnzl);
        for i in 1..=na2 {
            let Port_ix2 = (idx2[(i - 1) as usize] - 1) as usize;
            let l_idx = l_col[Port_ix2];
            if p_col[Port_ix2] == my_pcol {
                ndef += 1;
                for Port_r in 1..=l_rows {
                    qtmp1[(Port_r, ndef)] = Port_f2!(q,ldq;l_rqs + Port_r - 1,l_idx);
                }
            }
        }
        let l_cols_qreorg = ndef;
        for i in 1..=na {
            if p_col_out[(i - 1) as usize] == my_pcol {
                for Port_r in l_rqs..=l_rqe {
                    Port_f2!(q,ldq;Port_r,l_col_out[(i - 1) as usize]) = 0.0;
                }
            }
        }
        let mut np_rem = my_pcol;
        for np in 1..=npc_n {
            if np > 1 {
                if np_rem == npc_0 {
                    np_rem = npc_0 + npc_n - 1;
                } else {
                    np_rem = np_rem - 1;
                }
                mpierr = MPI_Sendrecv_replace(
                    qtmp1.as_mut_ptr().cast(),
                    l_rows * max_local_cols,
                    MPI_REAL8,
                    np_next,
                    1111,
                    np_prev,
                    1111,
                    MPI_Comm_f2c(mpi_comm_cols),
                    mpi_status.as_mut_ptr(),
                );
            }
            nnzu = 0;
            nnzl = 0;
            for i in 1..=na1 {
                let Port_ix1 = (idx1[(i - 1) as usize] - 1) as usize;
                if p_col[Port_ix1] == np_rem {
                    if coltyp[Port_ix1] == 1 || coltyp[Port_ix1] == 2 {
                        nnzu += 1;
                        d1u[(nnzu - 1) as usize] = d1[(i - 1) as usize];
                        zu[(nnzu - 1) as usize] = z[(i - 1) as usize];
                    }
                    if coltyp[Port_ix1] == 3 || coltyp[Port_ix1] == 2 {
                        nnzl += 1;
                        d1l[(nnzl - 1) as usize] = d1[(i - 1) as usize];
                        zl[(nnzl - 1) as usize] = z[(i - 1) as usize];
                    }
                }
            }
            ndef = nnzu.max(nnzl);
            for i in 1..=na {
                let j = idx[(i - 1) as usize];
                if j > na1 && p_col[(idx2[(j - na1 - 1) as usize] - 1) as usize] == np_rem {
                    ndef += 1;
                    if p_col_out[(i - 1) as usize] == my_pcol {
                        for Port_r in 1..=l_rows {
                            Port_f2!(q,ldq;l_rqs + Port_r - 1,l_col_out[(i - 1) as usize]) =
                                qtmp1[(Port_r, ndef)];
                        }
                    }
                }
            }
            let mut ns = 0;
            while ns <= nqcols1 - 1 {
                let ncnt = max_strip.min(nqcols1 - ns);
                for i in 1..=ncnt {
                    let Port_c = l_col_out[(idxq1[(i + ns - 1) as usize] - 1) as usize];
                    for Port_r in 1..=l_rows {
                        qtmp2[(Port_r, i)] = Port_f2!(q,ldq;l_rqs + Port_r - 1,Port_c);
                    }
                }
                for i in 1..=ncnt {
                    let j = idx[(idxq1[(i + ns - 1) as usize] - 1) as usize];
                    for Port_r in 1..=nnzu {
                        tmp[(Port_r - 1) as usize] =
                            d1u[(Port_r - 1) as usize] - dbase[(j - 1) as usize];
                    }
                    v_add_s(&mut tmp, nnzu, ddiff[(j - 1) as usize]);
                    for Port_r in 1..=nnzu {
                        ev[(Port_r, i)] = zu[(Port_r - 1) as usize]
                            / (tmp[(Port_r - 1) as usize] + Port_tiny)
                            * ev_scale[(j - 1) as usize];
                    }
                }
                if l_rnm > 0 && ncnt > 0 && nnzu > 0 {
                    Port_dgemm(
                        b'N',
                        b'N',
                        l_rnm,
                        ncnt,
                        nnzu,
                        1.0,
                        qtmp1.as_ptr(),
                        qtmp1.rows,
                        ev.as_ptr(),
                        ev.rows,
                        1.0,
                        qtmp2.as_mut_ptr(),
                        qtmp2.rows,
                    );
                }
                for i in 1..=ncnt {
                    let j = idx[(idxq1[(i + ns - 1) as usize] - 1) as usize];
                    for Port_r in 1..=nnzl {
                        tmp[(Port_r - 1) as usize] =
                            d1l[(Port_r - 1) as usize] - dbase[(j - 1) as usize];
                    }
                    v_add_s(&mut tmp, nnzl, ddiff[(j - 1) as usize]);
                    for Port_r in 1..=nnzl {
                        ev[(Port_r, i)] = zl[(Port_r - 1) as usize]
                            / (tmp[(Port_r - 1) as usize] + Port_tiny)
                            * ev_scale[(j - 1) as usize];
                    }
                }
                if l_rows - l_rnm > 0 && ncnt > 0 && nnzl > 0 {
                    Port_dgemm(
                        b'N',
                        b'N',
                        l_rows - l_rnm,
                        ncnt,
                        nnzl,
                        1.0,
                        qtmp1.as_ptr().add(l_rnm as usize),
                        qtmp1.rows,
                        ev.as_ptr(),
                        ev.rows,
                        1.0,
                        qtmp2.as_mut_ptr().add(l_rnm as usize),
                        qtmp2.rows,
                    );
                }
                for i in 1..=ncnt {
                    let Port_c = l_col_out[(idxq1[(i + ns - 1) as usize] - 1) as usize];
                    for Port_r in 1..=l_rows {
                        Port_f2!(q,ldq;l_rqs + Port_r - 1,Port_c) = qtmp2[(Port_r, i)];
                    }
                }
                ns += max_strip;
            }
        }
    }
}

/// The contained check_monotony: a decreasing pair is printed and ends every process.
unsafe fn check_monotony(n: i32, d: &[f64], text: &str) {
    for i in 1..=n - 1 {
        if d[i as usize] < d[(i - 1) as usize] {
            Port_write!(
                output_unit,
                Some("(a,a,i8,2g25.17)");
                "Monotony error on ",
                text,
                i,
                d[(i - 1) as usize],
                d[i as usize]
            );
            MPI_Abort((&raw mut ompi_mpi_comm_world).cast(), 0);
        }
    }
}

pub(crate) fn v_add_s(v: &mut [f64], n: i32, s: f64) {
    for Port_r in 1..=n {
        v[(Port_r - 1) as usize] = v[(Port_r - 1) as usize] + s;
    }
}

pub(crate) unsafe fn distribute_global_column(
    g_col: *const f64,
    l_col: *mut f64,
    noff: i32,
    nlen: i32,
    my_prow: i32,
    np_rows: i32,
    nblk: i32,
) {
    let nbs = noff / (nblk * np_rows);
    let nbe = (noff + nlen - 1) / (nblk * np_rows);
    for jb in nbs..=nbe {
        let g_off = jb * nblk * np_rows + nblk * my_prow;
        let l_off = jb * nblk;
        let js = (noff + 1 - g_off).max(1);
        let je = (noff + nlen - g_off).min(nblk);
        if je < js {
            continue;
        }
        for Port_r in js..=je {
            *l_col.offset((l_off + Port_r - 1) as isize) =
                *g_col.offset((g_off + Port_r - noff - 1) as isize);
        }
    }
}

/// Bisection for eigenvalue i of the secular equation.
pub(crate) fn solve_secular_equation(
    n: i32,
    i: i32,
    d: &[f64],
    z: &[f64],
    delta: &mut [f64],
    rho: f64,
    dlam: &mut f64,
) {
    let (mut a, mut b, mut x, mut y, dshift);
    // SUM(z(:)**2/(d(:)-x)) and SUM(z(:)**2): the inline sums run upward from zero.
    let Port_sum = |delta: &[f64], x: f64| {
        let mut Port_s = 0.0;
        for Port_r in 0..n as usize {
            Port_s = Port_s + z[Port_r] * z[Port_r] / (delta[Port_r] - x);
        }
        Port_s
    };
    if i == n {
        dshift = d[(n - 1) as usize];
        for Port_r in 0..n as usize {
            delta[Port_r] = d[Port_r] - dshift;
        }
        a = 0.0;
        let mut Port_s = 0.0;
        for Port_r in 0..n as usize {
            Port_s = Port_s + z[Port_r] * z[Port_r];
        }
        b = rho * Port_s + 1.0;
    } else {
        x = 0.5 * (d[(i - 1) as usize] + d[i as usize]);
        y = 1.0 + rho * Port_sum(d, x);
        if y > 0.0 {
            dshift = d[(i - 1) as usize];
        } else {
            dshift = d[i as usize];
        }
        for Port_r in 0..n as usize {
            delta[Port_r] = d[Port_r] - dshift;
        }
        a = delta[(i - 1) as usize];
        b = delta[i as usize];
    }
    x = 0.0;
    for iter in 1..=200 {
        let _ = iter;
        x = 0.5 * (a + b);
        if x == a || x == b {
            break;
        }
        if x.abs() < 1.0e-200 {
            break;
        }
        y = 1.0 + rho * Port_sum(delta, x);
        if y == 0.0 {
            break;
        } else if y > 0.0 {
            b = x;
        } else {
            a = x;
        }
    }
    *dlam = x + dshift;
    for Port_r in 0..n as usize {
        delta[Port_r] = delta[Port_r] - x;
    }
}

pub(crate) fn local_index(idx: i32, my_proc: i32, num_procs: i32, nblk: i32, iflag: i32) -> i32 {
    let iblk = (idx - 1) / nblk;
    let mut local_index;
    if iblk % num_procs == my_proc {
        local_index = (iblk / num_procs) * nblk + (idx - 1) % nblk + 1;
    } else if iflag == 0 {
        local_index = 0;
    } else {
        local_index = (iblk / num_procs) * nblk;
        if iblk % num_procs > my_proc {
            local_index = local_index + nblk;
        }
        if iflag > 0 {
            local_index = local_index + 1;
        }
    }
    local_index
}

/// The values of the variable of a DO loop whose step has either sign. The
/// number of the trips is fixed before the first one; there is none when the
/// step leads away from the last value.
fn Port_do(Port_first: i32, Port_last: i32, Port_step: i32) -> impl Iterator<Item = i32> {
    let Port_trips = (Port_last - Port_first + Port_step) / Port_step;
    (0..Port_trips).map(move |Port_trip| Port_first + Port_trip * Port_step)
}

pub(crate) unsafe fn cholesky_real(
    na: i32,
    a: *mut f64,
    lda: i32,
    nblk: i32,
    mpi_comm_rows: i32,
    mpi_comm_cols: i32,
) {
    let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
    mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
    mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
    mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
    mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
    let (pcol, prow) = port_pcol_prow(nblk, np_cols, np_rows);
    let mut tile_size = nblk * least_common_multiple(np_rows, np_cols);
    tile_size = ((128 * np_rows.max(np_cols) - 1) / tile_size + 1) * tile_size;
    let l_rows_tile = tile_size / np_rows;
    let l_cols_tile = tile_size / np_cols;
    let l_rows = local_index(na, my_prow, np_rows, nblk, -1);
    let l_cols = local_index(na, my_pcol, np_cols, nblk, -1);
    let mut tmp1 = Port_allocate::<f64>(&[nblk, nblk], Port_site(2950));
    let mut tmp2 = PortMatrix::Port_new(nblk, nblk, Port_site(2951));
    let mut tmatr = PortMatrix::Port_new(l_rows, nblk, Port_site(2955));
    let mut tmatc = PortMatrix::Port_new(l_cols, nblk, Port_site(2956));
    let mut info = 0;
    for n in Port_do(1, na, nblk) {
        let l_row1 = local_index(n, my_prow, np_rows, nblk, 1);
        let l_col1 = local_index(n, my_pcol, np_cols, nblk, 1);
        let l_rowx = local_index(n + nblk, my_prow, np_rows, nblk, 1);
        let l_colx = local_index(n + nblk, my_pcol, np_cols, nblk, 1);
        if n + nblk > na {
            if my_prow == prow(n) && my_pcol == pcol(n) {
                let (mut Port_u, mut Port_n, mut Port_ld) = (b'U' as c_char, na - n + 1, lda);
                dpotrf_(
                    &mut Port_u,
                    &mut Port_n,
                    a.add(((l_row1 - 1) + (l_col1 - 1) * lda) as usize),
                    &mut Port_ld,
                    &mut info,
                );
                if info != 0 {
                    Port_write!(output_unit, None; "Error in dpotrf");
                    mpierr = MPI_Abort((&raw mut ompi_mpi_comm_world).cast(), 1);
                }
            }
            break;
        }
        if my_prow == prow(n) {
            if my_pcol == pcol(n) {
                let (mut Port_u, mut Port_n, mut Port_ld) = (b'U' as c_char, nblk, lda);
                dpotrf_(
                    &mut Port_u,
                    &mut Port_n,
                    a.add(((l_row1 - 1) + (l_col1 - 1) * lda) as usize),
                    &mut Port_ld,
                    &mut info,
                );
                if info != 0 {
                    Port_write!(output_unit, None; "Error in dpotrf");
                    mpierr = MPI_Abort((&raw mut ompi_mpi_comm_world).cast(), 1);
                }
                let mut nc = 0;
                for i in 1..=nblk {
                    for Port_r in 1..=i {
                        tmp1[(nc + Port_r - 1) as usize] =
                            Port_f2!(a,lda;l_row1 + Port_r - 1,l_col1 + i - 1);
                    }
                    nc = nc + i;
                }
            }
            mpierr = MPI_Bcast(
                tmp1.as_mut_ptr().cast(),
                nblk * (nblk + 1) / 2,
                MPI_REAL8,
                pcol(n),
                MPI_Comm_f2c(mpi_comm_cols),
            );
            let mut nc = 0;
            for i in 1..=nblk {
                for Port_r in 1..=i {
                    tmp2[(Port_r, i)] = tmp1[(nc + Port_r - 1) as usize];
                }
                nc = nc + i;
            }
            if l_cols - l_colx + 1 > 0 {
                dtrsm_(
                    b"L".as_ptr(),
                    b"U".as_ptr(),
                    b"T".as_ptr(),
                    b"N".as_ptr(),
                    &nblk,
                    &(l_cols - l_colx + 1),
                    &1.0,
                    tmp2.as_ptr(),
                    &tmp2.rows,
                    a.add(((l_row1 - 1) + (l_colx - 1) * lda) as usize),
                    &lda,
                    1,
                    1,
                    1,
                    1,
                );
            }
        }
        for i in 1..=nblk {
            if my_prow == prow(n) {
                for Port_c in l_colx..=l_cols {
                    tmatc[(Port_c, i)] = Port_f2!(a,lda;l_row1 + i - 1,Port_c);
                }
            }
            if l_cols - l_colx + 1 > 0 {
                mpierr = MPI_Bcast(
                    tmatc
                        .as_mut_ptr()
                        .add(((l_colx - 1) + (i - 1) * tmatc.rows) as usize)
                        .cast(),
                    l_cols - l_colx + 1,
                    MPI_REAL8,
                    prow(n),
                    MPI_Comm_f2c(mpi_comm_rows),
                );
            }
        }
        elpa_transpose_vectors(
            tmatc.as_ptr(),
            tmatc.rows,
            mpi_comm_cols,
            tmatr.as_mut_ptr(),
            tmatr.rows,
            mpi_comm_rows,
            n,
            na,
            nblk,
            nblk,
        );
        for i in 0..=(na - 1) / tile_size {
            let lcs = l_colx.max(i * l_cols_tile + 1);
            let lce = l_cols.min((i + 1) * l_cols_tile);
            let lrs = l_rowx;
            let lre = l_rows.min((i + 1) * l_rows_tile);
            if lce < lcs || lre < lrs {
                continue;
            }
            Port_dgemm(
                b'N',
                b'T',
                lre - lrs + 1,
                lce - lcs + 1,
                nblk,
                -1.0,
                tmatr.as_ptr().add((lrs - 1) as usize),
                tmatr.rows,
                tmatc.as_ptr().add((lcs - 1) as usize),
                tmatc.rows,
                1.0,
                a.add(((lrs - 1) + (lcs - 1) * lda) as usize),
                lda,
            );
        }
    }
    drop((tmp1, tmp2, tmatr, tmatc));
    for i in 1..=na {
        if my_pcol == pcol(i) {
            let l_col1 = local_index(i, my_pcol, np_cols, nblk, 1);
            let l_row1 = local_index(i + 1, my_prow, np_rows, nblk, 1);
            for Port_r in l_row1..=l_rows {
                Port_f2!(a,lda;Port_r,l_col1) = 0.0;
            }
        }
    }
}

pub(crate) unsafe fn invert_trm_real(
    na: i32,
    a: *mut f64,
    lda: i32,
    nblk: i32,
    mpi_comm_rows: i32,
    mpi_comm_cols: i32,
) {
    let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
    mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
    mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
    mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
    mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
    let (pcol, prow) = port_pcol_prow(nblk, np_cols, np_rows);
    let l_rows = local_index(na, my_prow, np_rows, nblk, -1);
    let l_cols = local_index(na, my_pcol, np_cols, nblk, -1);
    let mut tmp1 = Port_allocate::<f64>(&[nblk, nblk], Port_site(3115));
    let mut tmp2 = PortMatrix::Port_new(nblk, nblk, Port_site(3116));
    let mut tmat1 = PortMatrix::Port_new(l_rows, nblk, Port_site(3120));
    let mut tmat2 = PortMatrix::Port_new(nblk, l_cols, Port_site(3121));
    let mut info = 0;
    let ns = ((na - 1) / nblk) * nblk + 1;
    for n in Port_do(ns, 1, -nblk) {
        let l_row1 = local_index(n, my_prow, np_rows, nblk, 1);
        let l_col1 = local_index(n, my_pcol, np_cols, nblk, 1);
        let mut nb = nblk;
        if na - n + 1 < nblk {
            nb = na - n + 1;
        }
        let l_rowx = local_index(n + nb, my_prow, np_rows, nblk, 1);
        let l_colx = local_index(n + nb, my_pcol, np_cols, nblk, 1);
        if my_prow == prow(n) {
            if my_pcol == pcol(n) {
                dtrtri_(
                    b"U".as_ptr(),
                    b"N".as_ptr(),
                    &nb,
                    a.add(((l_row1 - 1) + (l_col1 - 1) * lda) as usize),
                    &lda,
                    &mut info,
                    1,
                    1,
                );
                if info != 0 {
                    Port_write!(output_unit, None; "Error in DTRTRI");
                    mpierr = MPI_Abort((&raw mut ompi_mpi_comm_world).cast(), 1);
                }
                let mut nc = 0;
                for i in 1..=nb {
                    for Port_r in 1..=i {
                        tmp1[(nc + Port_r - 1) as usize] =
                            Port_f2!(a,lda;l_row1 + Port_r - 1,l_col1 + i - 1);
                    }
                    nc = nc + i;
                }
            }
            mpierr = MPI_Bcast(
                tmp1.as_mut_ptr().cast(),
                nb * (nb + 1) / 2,
                MPI_REAL8,
                pcol(n),
                MPI_Comm_f2c(mpi_comm_cols),
            );
            let mut nc = 0;
            for i in 1..=nb {
                for Port_r in 1..=i {
                    tmp2[(Port_r, i)] = tmp1[(nc + Port_r - 1) as usize];
                }
                nc = nc + i;
            }
            if l_cols - l_colx + 1 > 0 {
                dtrmm_(
                    b"L".as_ptr(),
                    b"U".as_ptr(),
                    b"N".as_ptr(),
                    b"N".as_ptr(),
                    &nb,
                    &(l_cols - l_colx + 1),
                    &1.0,
                    tmp2.as_ptr(),
                    &tmp2.rows,
                    a.add(((l_row1 - 1) + (l_colx - 1) * lda) as usize),
                    &lda,
                    1,
                    1,
                    1,
                    1,
                );
            }
            if l_colx <= l_cols {
                for Port_c in l_colx..=l_cols {
                    for Port_r in 1..=nb {
                        tmat2[(Port_r, Port_c)] = Port_f2!(a,lda;l_row1 + Port_r - 1,Port_c);
                    }
                }
            }
            // tmp2 has the lower left triangle 0.
            if my_pcol == pcol(n) {
                for Port_c in 1..=nb {
                    for Port_r in 1..=nb {
                        tmat2[(Port_r, l_col1 + Port_c - 1)] = tmp2[(Port_r, Port_c)];
                    }
                }
            }
        }
        if l_row1 > 1 {
            if my_pcol == pcol(n) {
                for Port_c in 1..=nb {
                    for Port_r in 1..=l_row1 - 1 {
                        tmat1[(Port_r, Port_c)] = Port_f2!(a,lda;Port_r,l_col1 + Port_c - 1);
                        Port_f2!(a,lda;Port_r,l_col1 + Port_c - 1) = 0.0;
                    }
                }
            }
            for i in 1..=nb {
                mpierr = MPI_Bcast(
                    tmat1
                        .as_mut_ptr()
                        .add(((i - 1) * tmat1.rows) as usize)
                        .cast(),
                    l_row1 - 1,
                    MPI_REAL8,
                    pcol(n),
                    MPI_Comm_f2c(mpi_comm_cols),
                );
            }
        }
        if l_cols - l_col1 + 1 > 0 {
            mpierr = MPI_Bcast(
                tmat2
                    .as_mut_ptr()
                    .add(((l_col1 - 1) * tmat2.rows) as usize)
                    .cast(),
                (l_cols - l_col1 + 1) * nblk,
                MPI_REAL8,
                prow(n),
                MPI_Comm_f2c(mpi_comm_rows),
            );
        }
        if l_row1 > 1 && l_cols - l_col1 + 1 > 0 {
            Port_dgemm(
                b'N',
                b'N',
                l_row1 - 1,
                l_cols - l_col1 + 1,
                nb,
                -1.0,
                tmat1.as_ptr(),
                tmat1.rows,
                tmat2.as_ptr().add(((l_col1 - 1) * tmat2.rows) as usize),
                tmat2.rows,
                1.0,
                a.add(((l_col1 - 1) * lda) as usize),
                lda,
            );
        }
    }
}

pub(crate) unsafe fn cholesky_complex(
    na: i32,
    a: *mut PortPair,
    lda: i32,
    nblk: i32,
    mpi_comm_rows: i32,
    mpi_comm_cols: i32,
) {
    let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
    mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
    mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
    mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
    mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
    let (pcol, prow) = port_pcol_prow(nblk, np_cols, np_rows);
    let mut tile_size = nblk * least_common_multiple(np_rows, np_cols);
    tile_size = ((128 * np_rows.max(np_cols) - 1) / tile_size + 1) * tile_size;
    let l_rows_tile = tile_size / np_rows;
    let l_cols_tile = tile_size / np_cols;
    let l_rows = local_index(na, my_prow, np_rows, nblk, -1);
    let l_cols = local_index(na, my_pcol, np_cols, nblk, -1);
    let mut tmp1 = Port_allocate::<PortPair>(&[nblk, nblk], Port_site(3260));
    let mut tmp2 = PortZMatrix::Port_new(nblk, nblk, Port_site(3261));
    let mut tmatr = PortZMatrix::Port_new(l_rows, nblk, Port_site(3265));
    let mut tmatc = PortZMatrix::Port_new(l_cols, nblk, Port_site(3266));
    let mut info = 0;
    for n in Port_do(1, na, nblk) {
        let l_row1 = local_index(n, my_prow, np_rows, nblk, 1);
        let l_col1 = local_index(n, my_pcol, np_cols, nblk, 1);
        let l_rowx = local_index(n + nblk, my_prow, np_rows, nblk, 1);
        let l_colx = local_index(n + nblk, my_pcol, np_cols, nblk, 1);
        if n + nblk > na {
            if my_prow == prow(n) && my_pcol == pcol(n) {
                zpotrf_(
                    b"U".as_ptr(),
                    &(na - n + 1),
                    a.add(((l_row1 - 1) + (l_col1 - 1) * lda) as usize),
                    &lda,
                    &mut info,
                    1,
                );
                if info != 0 {
                    Port_write!(output_unit, None; "Error in zpotrf");
                    mpierr = MPI_Abort((&raw mut ompi_mpi_comm_world).cast(), 1);
                }
            }
            break;
        }
        if my_prow == prow(n) {
            if my_pcol == pcol(n) {
                zpotrf_(
                    b"U".as_ptr(),
                    &nblk,
                    a.add(((l_row1 - 1) + (l_col1 - 1) * lda) as usize),
                    &lda,
                    &mut info,
                    1,
                );
                if info != 0 {
                    Port_write!(output_unit, None; "Error in zpotrf");
                    mpierr = MPI_Abort((&raw mut ompi_mpi_comm_world).cast(), 1);
                }
                let mut nc = 0;
                for i in 1..=nblk {
                    for Port_r in 1..=i {
                        tmp1[(nc + Port_r - 1) as usize] =
                            Port_f2!(a,lda;l_row1 + Port_r - 1,l_col1 + i - 1);
                    }
                    nc = nc + i;
                }
            }
            mpierr = MPI_Bcast(
                tmp1.as_mut_ptr().cast(),
                nblk * (nblk + 1) / 2,
                MPI_COMPLEX16,
                pcol(n),
                MPI_Comm_f2c(mpi_comm_cols),
            );
            let mut nc = 0;
            for i in 1..=nblk {
                for Port_r in 1..=i {
                    tmp2[(Port_r, i)] = tmp1[(nc + Port_r - 1) as usize];
                }
                nc = nc + i;
            }
            if l_cols - l_colx + 1 > 0 {
                ztrsm_(
                    b"L".as_ptr(),
                    b"U".as_ptr(),
                    b"C".as_ptr(),
                    b"N".as_ptr(),
                    &nblk,
                    &(l_cols - l_colx + 1),
                    &PORT_CONE,
                    tmp2.as_ptr(),
                    &tmp2.rows,
                    a.add(((l_row1 - 1) + (l_colx - 1) * lda) as usize),
                    &lda,
                    1,
                    1,
                    1,
                    1,
                );
            }
        }
        for i in 1..=nblk {
            if my_prow == prow(n) {
                for Port_c in l_colx..=l_cols {
                    tmatc[(Port_c, i)] = Port_conjg(Port_f2!(a,lda;l_row1 + i - 1,Port_c));
                }
            }
            if l_cols - l_colx + 1 > 0 {
                mpierr = MPI_Bcast(
                    tmatc
                        .as_mut_ptr()
                        .add(((l_colx - 1) + (i - 1) * tmatc.rows) as usize)
                        .cast(),
                    l_cols - l_colx + 1,
                    MPI_COMPLEX16,
                    prow(n),
                    MPI_Comm_f2c(mpi_comm_rows),
                );
            }
        }
        elpa_transpose_vectors(
            tmatc.as_ptr().cast(),
            2 * tmatc.rows,
            mpi_comm_cols,
            tmatr.as_mut_ptr().cast(),
            2 * tmatr.rows,
            mpi_comm_rows,
            2 * n - 1,
            2 * na,
            nblk,
            2 * nblk,
        );
        for i in 0..=(na - 1) / tile_size {
            let lcs = l_colx.max(i * l_cols_tile + 1);
            let lce = l_cols.min((i + 1) * l_cols_tile);
            let lrs = l_rowx;
            let lre = l_rows.min((i + 1) * l_rows_tile);
            if lce < lcs || lre < lrs {
                continue;
            }
            Port_zgemm(
                b'N',
                b'C',
                lre - lrs + 1,
                lce - lcs + 1,
                nblk,
                PortPair { r: -1.0, i: 0.0 },
                tmatr.as_ptr().add((lrs - 1) as usize),
                tmatr.rows,
                tmatc.as_ptr().add((lcs - 1) as usize),
                tmatc.rows,
                PORT_CONE,
                a.add(((lrs - 1) + (lcs - 1) * lda) as usize),
                lda,
            );
        }
    }
    drop((tmp1, tmp2, tmatr, tmatc));
    for i in 1..=na {
        if my_pcol == pcol(i) {
            let l_col1 = local_index(i, my_pcol, np_cols, nblk, 1);
            let l_row1 = local_index(i + 1, my_prow, np_rows, nblk, 1);
            for Port_r in l_row1..=l_rows {
                Port_f2!(a,lda;Port_r,l_col1) = PORT_CZERO;
            }
        }
    }
}

pub(crate) unsafe fn invert_trm_complex(
    na: i32,
    a: *mut PortPair,
    lda: i32,
    nblk: i32,
    mpi_comm_rows: i32,
    mpi_comm_cols: i32,
) {
    let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
    mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
    mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
    mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
    mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
    let (pcol, prow) = port_pcol_prow(nblk, np_cols, np_rows);
    let l_rows = local_index(na, my_prow, np_rows, nblk, -1);
    let l_cols = local_index(na, my_pcol, np_cols, nblk, -1);
    let mut tmp1 = Port_allocate::<PortPair>(&[nblk, nblk], Port_site(3426));
    let mut tmp2 = PortZMatrix::Port_new(nblk, nblk, Port_site(3427));
    let mut tmat1 = PortZMatrix::Port_new(l_rows, nblk, Port_site(3431));
    let mut tmat2 = PortZMatrix::Port_new(nblk, l_cols, Port_site(3432));
    let mut info = 0;
    let ns = ((na - 1) / nblk) * nblk + 1;
    for n in Port_do(ns, 1, -nblk) {
        let l_row1 = local_index(n, my_prow, np_rows, nblk, 1);
        let l_col1 = local_index(n, my_pcol, np_cols, nblk, 1);
        let mut nb = nblk;
        if na - n + 1 < nblk {
            nb = na - n + 1;
        }
        let l_rowx = local_index(n + nb, my_prow, np_rows, nblk, 1);
        let l_colx = local_index(n + nb, my_pcol, np_cols, nblk, 1);
        if my_prow == prow(n) {
            if my_pcol == pcol(n) {
                ztrtri_(
                    b"U".as_ptr(),
                    b"N".as_ptr(),
                    &nb,
                    a.add(((l_row1 - 1) + (l_col1 - 1) * lda) as usize),
                    &lda,
                    &mut info,
                    1,
                    1,
                );
                if info != 0 {
                    Port_write!(output_unit, None; "Error in ZTRTRI");
                    mpierr = MPI_Abort((&raw mut ompi_mpi_comm_world).cast(), 1);
                }
                let mut nc = 0;
                for i in 1..=nb {
                    for Port_r in 1..=i {
                        tmp1[(nc + Port_r - 1) as usize] =
                            Port_f2!(a,lda;l_row1 + Port_r - 1,l_col1 + i - 1);
                    }
                    nc = nc + i;
                }
            }
            mpierr = MPI_Bcast(
                tmp1.as_mut_ptr().cast(),
                nb * (nb + 1) / 2,
                MPI_COMPLEX16,
                pcol(n),
                MPI_Comm_f2c(mpi_comm_cols),
            );
            let mut nc = 0;
            for i in 1..=nb {
                for Port_r in 1..=i {
                    tmp2[(Port_r, i)] = tmp1[(nc + Port_r - 1) as usize];
                }
                nc = nc + i;
            }
            if l_cols - l_colx + 1 > 0 {
                ztrmm_(
                    b"L".as_ptr(),
                    b"U".as_ptr(),
                    b"N".as_ptr(),
                    b"N".as_ptr(),
                    &nb,
                    &(l_cols - l_colx + 1),
                    &PORT_CONE,
                    tmp2.as_ptr(),
                    &tmp2.rows,
                    a.add(((l_row1 - 1) + (l_colx - 1) * lda) as usize),
                    &lda,
                    1,
                    1,
                    1,
                    1,
                );
            }
            if l_colx <= l_cols {
                for Port_c in l_colx..=l_cols {
                    for Port_r in 1..=nb {
                        tmat2[(Port_r, Port_c)] = Port_f2!(a,lda;l_row1 + Port_r - 1,Port_c);
                    }
                }
            }
            // tmp2 has the lower left triangle 0.
            if my_pcol == pcol(n) {
                for Port_c in 1..=nb {
                    for Port_r in 1..=nb {
                        tmat2[(Port_r, l_col1 + Port_c - 1)] = tmp2[(Port_r, Port_c)];
                    }
                }
            }
        }
        if l_row1 > 1 {
            if my_pcol == pcol(n) {
                for Port_c in 1..=nb {
                    for Port_r in 1..=l_row1 - 1 {
                        tmat1[(Port_r, Port_c)] = Port_f2!(a,lda;Port_r,l_col1 + Port_c - 1);
                        Port_f2!(a,lda;Port_r,l_col1 + Port_c - 1) = PORT_CZERO;
                    }
                }
            }
            for i in 1..=nb {
                mpierr = MPI_Bcast(
                    tmat1
                        .as_mut_ptr()
                        .add(((i - 1) * tmat1.rows) as usize)
                        .cast(),
                    l_row1 - 1,
                    MPI_COMPLEX16,
                    pcol(n),
                    MPI_Comm_f2c(mpi_comm_cols),
                );
            }
        }
        if l_cols - l_col1 + 1 > 0 {
            mpierr = MPI_Bcast(
                tmat2
                    .as_mut_ptr()
                    .add(((l_col1 - 1) * tmat2.rows) as usize)
                    .cast(),
                (l_cols - l_col1 + 1) * nblk,
                MPI_COMPLEX16,
                prow(n),
                MPI_Comm_f2c(mpi_comm_rows),
            );
        }
        if l_row1 > 1 && l_cols - l_col1 + 1 > 0 {
            Port_zgemm(
                b'N',
                b'N',
                l_row1 - 1,
                l_cols - l_col1 + 1,
                nb,
                PortPair { r: -1.0, i: 0.0 },
                tmat1.as_ptr(),
                tmat1.rows,
                tmat2.as_ptr().add(((l_col1 - 1) * tmat2.rows) as usize),
                tmat2.rows,
                PORT_CONE,
                a.add(((l_col1 - 1) * lda) as usize),
                lda,
            );
        }
    }
}

pub(crate) fn least_common_multiple(a: i32, b: i32) -> i32 {
    let mut least_common_multiple = a;
    while least_common_multiple <= a * (b - 1) {
        if least_common_multiple % b == 0 {
            break;
        }
        least_common_multiple = least_common_multiple + a;
    }
    least_common_multiple
}

pub(crate) fn hh_transform_real(alpha: &mut f64, xnorm_sq: f64, xf: &mut f64, tau: &mut f64) {
    let mut BETA;
    if xnorm_sq == 0.0 {
        if *alpha >= 0.0 {
            *tau = 0.0;
        } else {
            *tau = 2.0;
            *alpha = -*alpha;
        }
        *xf = 0.0;
    } else {
        BETA = (*alpha * *alpha + xnorm_sq).sqrt().copysign(*alpha);
        *alpha = *alpha + BETA;
        if BETA < 0.0 {
            BETA = -BETA;
            *tau = -*alpha / BETA;
        } else {
            *alpha = xnorm_sq / *alpha;
            *tau = *alpha / BETA;
            *alpha = -*alpha;
        }
        *xf = 1.0 / *alpha;
        *alpha = BETA;
    }
}

pub(crate) fn hh_transform_complex(
    alpha: &mut PortPair,
    xnorm_sq: f64,
    xf: &mut PortPair,
    tau: &mut PortPair,
) {
    let mut ALPHR = alpha.r;
    let ALPHI = alpha.i;
    let mut BETA;
    if xnorm_sq == 0.0 && ALPHI == 0.0 {
        if ALPHR >= 0.0 {
            *tau = PORT_CZERO;
        } else {
            *tau = PortPair { r: 2.0, i: 0.0 };
            *alpha = -*alpha;
        }
        *xf = PORT_CZERO;
    } else {
        BETA = (ALPHR * ALPHR + ALPHI * ALPHI + xnorm_sq)
            .sqrt()
            .copysign(ALPHR);
        // complex + real: only the real part is added.
        alpha.r = alpha.r + BETA;
        if BETA < 0.0 {
            BETA = -BETA;
            *tau = -*alpha / BETA;
        } else {
            ALPHR = ALPHI * (ALPHI / alpha.r);
            ALPHR = ALPHR + xnorm_sq / alpha.r;
            *tau = PortPair {
                r: ALPHR / BETA,
                i: -ALPHI / BETA,
            };
            *alpha = PortPair {
                r: -ALPHR,
                i: ALPHI,
            };
        }
        *xf = Port_cdiv(PORT_CONE, *alpha);
        *alpha = PortPair { r: BETA, i: 0.0 };
    }
}

pub(crate) unsafe fn elpa_transpose_vectors(
    vmat_s: *const f64,
    ld_s: i32,
    comm_s: i32,
    vmat_t: *mut f64,
    ld_t: i32,
    comm_t: i32,
    nvs: i32,
    nvr: i32,
    nvc: i32,
    nblk: i32,
) {
    let (mut myps, mut mypt, mut nps, mut npt, mut mpierr) = (0, 0, 0, 0, 0);
    mpi_comm_rank(comm_s, &mut myps, &mut mpierr);
    mpi_comm_size(comm_s, &mut nps, &mut mpierr);
    mpi_comm_rank(comm_t, &mut mypt, &mut mpierr);
    mpi_comm_size(comm_t, &mut npt, &mut mpierr);
    let lcm_s_t = least_common_multiple(nps, npt);
    let nblks_tot = (nvr + nblk - 1) / nblk;
    let nblks_skip = ((nvs - 1) / (nblk * lcm_s_t)) * lcm_s_t;
    let Port_dims = [(nblks_tot - nblks_skip + lcm_s_t - 1) / lcm_s_t, nblk, nvc];
    let mut aux = Port_allocate::<f64>(&Port_dims, Port_site(3690));
    for n in 0..=lcm_s_t - 1 {
        let ips = n % nps;
        let ipt = n % npt;
        if mypt == ipt {
            let nblks_comm = (nblks_tot - nblks_skip - n + lcm_s_t - 1) / lcm_s_t;
            if nblks_comm == 0 {
                continue;
            }
            if myps == ips {
                let mut k = 0;
                for lc in 1..=nvc {
                    let mut i = nblks_skip + n;
                    while i <= nblks_tot - 1 {
                        let ns = (i / nps) * nblk;
                        let nl = (nvr - i * nblk).min(nblk);
                        for Port_r in 1..=nl {
                            aux[(k + Port_r - 1) as usize] = Port_f2!(vmat_s,ld_s;ns + Port_r,lc);
                        }
                        k = k + nblk;
                        i += lcm_s_t;
                    }
                }
            }
            mpierr = MPI_Bcast(
                aux.as_mut_ptr().cast(),
                nblks_comm * nblk * nvc,
                MPI_REAL8,
                ips,
                MPI_Comm_f2c(comm_s),
            );
            let mut k = 0;
            for lc in 1..=nvc {
                let mut i = nblks_skip + n;
                while i <= nblks_tot - 1 {
                    let ns = (i / npt) * nblk;
                    let nl = (nvr - i * nblk).min(nblk);
                    for Port_r in 1..=nl {
                        Port_f2!(vmat_t,ld_t;ns + Port_r,lc) = aux[(k + Port_r - 1) as usize];
                    }
                    k = k + nblk;
                    i += lcm_s_t;
                }
            }
        }
    }
}

pub(crate) unsafe fn elpa_reduce_add_vectors(
    vmat_s: *const f64,
    ld_s: i32,
    comm_s: i32,
    vmat_t: *mut f64,
    ld_t: i32,
    comm_t: i32,
    nvr: i32,
    nvc: i32,
    nblk: i32,
) {
    let (mut myps, mut mypt, mut nps, mut npt, mut mpierr) = (0, 0, 0, 0, 0);
    mpi_comm_rank(comm_s, &mut myps, &mut mpierr);
    mpi_comm_size(comm_s, &mut nps, &mut mpierr);
    mpi_comm_rank(comm_t, &mut mypt, &mut mpierr);
    mpi_comm_size(comm_t, &mut npt, &mut mpierr);
    let lcm_s_t = least_common_multiple(nps, npt);
    let nblks_tot = (nvr + nblk - 1) / nblk;
    let Port_dims = [(nblks_tot + lcm_s_t - 1) / lcm_s_t, nblk, nvc];
    let mut aux1 = Port_allocate::<f64>(&Port_dims, Port_site(3788));
    let mut aux2 = Port_allocate::<f64>(&Port_dims, Port_site(3789));
    for n in 0..=lcm_s_t - 1 {
        let ips = n % nps;
        let ipt = n % npt;
        if myps == ips {
            let mut k = 0;
            for lc in 1..=nvc {
                let mut i = n;
                while i <= nblks_tot - 1 {
                    let ns = (i / nps) * nblk;
                    let nl = (nvr - i * nblk).min(nblk);
                    for Port_r in 1..=nl {
                        aux1[(k + Port_r - 1) as usize] = Port_f2!(vmat_s,ld_s;ns + Port_r,lc);
                    }
                    k = k + nblk;
                    i += lcm_s_t;
                }
            }
            if k > 0 {
                mpierr = MPI_Reduce(
                    aux1.as_ptr().cast(),
                    aux2.as_mut_ptr().cast(),
                    k,
                    MPI_REAL8,
                    MPI_SUM,
                    ipt,
                    MPI_Comm_f2c(comm_t),
                );
            }
            if mypt == ipt {
                k = 0;
                for lc in 1..=nvc {
                    let mut i = n;
                    while i <= nblks_tot - 1 {
                        let ns = (i / npt) * nblk;
                        let nl = (nvr - i * nblk).min(nblk);
                        for Port_r in 1..=nl {
                            let Port_t = vmat_t.add(((ns + Port_r - 1) + (lc - 1) * ld_t) as usize);
                            *Port_t = *Port_t + aux2[(k + Port_r - 1) as usize];
                        }
                        k = k + nblk;
                        i += lcm_s_t;
                    }
                }
            }
        }
    }
}

// Additional Rust-only GNU Fortran ABI adapters of the public ELPA1 module
// procedures that OpenMX never calls itself; tests/Port_unit_harness.c compares
// them with the original module procedures of the same symbols. No numerical body.
macro_rules! Port_square_adapter {
    ($symbol:literal, $adapter:ident, $routine:ident, $T:ty) => {
        /// # Safety
        /// Arguments follow the original module procedure (gfortran ABI).
        #[unsafe(export_name = $symbol)]
        pub unsafe extern "C" fn $adapter(
            na: *const i32,
            a: *mut f64,
            lda: *const i32,
            nblk: *const i32,
            mpi_comm_rows: *const i32,
            mpi_comm_cols: *const i32,
        ) {
            $routine(
                *na,
                a.cast::<$T>(),
                *lda,
                *nblk,
                *mpi_comm_rows,
                *mpi_comm_cols,
            );
        }
    };
}
Port_square_adapter!(
    "__elpa1_MOD_cholesky_real",
    Port_cholesky_real,
    cholesky_real,
    f64
);
Port_square_adapter!(
    "__elpa1_MOD_invert_trm_real",
    Port_invert_trm_real,
    invert_trm_real,
    f64
);
Port_square_adapter!(
    "__elpa1_MOD_cholesky_complex",
    Port_cholesky_complex,
    cholesky_complex,
    PortPair
);
Port_square_adapter!(
    "__elpa1_MOD_invert_trm_complex",
    Port_invert_trm_complex,
    invert_trm_complex,
    PortPair
);
macro_rules! Port_mult_adapter {
    ($symbol:literal, $adapter:ident, $routine:ident, $T:ty) => {
        /// # Safety
        /// Arguments follow the original module procedure (gfortran ABI, with
        /// the two hidden CHARACTER lengths last).
        #[unsafe(export_name = $symbol)]
        pub unsafe extern "C" fn $adapter(
            uplo_a: *const u8,
            uplo_c: *const u8,
            na: *const i32,
            ncb: *const i32,
            a: *mut f64,
            lda: *const i32,
            b: *mut f64,
            ldb: *const i32,
            nblk: *const i32,
            mpi_comm_rows: *const i32,
            mpi_comm_cols: *const i32,
            c: *mut f64,
            ldc: *const i32,
            Port_length_a: usize,
            Port_length_c: usize,
        ) {
            let _ = (Port_length_a, Port_length_c);
            $routine(
                *uplo_a,
                *uplo_c,
                *na,
                *ncb,
                a.cast::<$T>(),
                *lda,
                b.cast::<$T>(),
                *ldb,
                *nblk,
                *mpi_comm_rows,
                *mpi_comm_cols,
                c.cast::<$T>(),
                *ldc,
            );
        }
    };
}
Port_mult_adapter!(
    "__elpa1_MOD_mult_at_b_real",
    Port_mult_at_b_real,
    mult_at_b_real,
    f64
);
Port_mult_adapter!(
    "__elpa1_MOD_mult_ah_b_complex",
    Port_mult_ah_b_complex,
    mult_ah_b_complex,
    PortPair
);
