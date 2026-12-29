// Original notice from elpa-2018.05.001/elpa1_merge_systems_real_template.F90:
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
//! Bundled ELPA elpa1_merge_systems_real_template.F90, see the ELPA terms in NOTICE.md.
//! Copyright: the original ELPA consortium; see the original COPYING.
//! Distributed merge with the original OpenMP workers. Contained procedures that
//! use host-associated variables become macros expanded in the host.
#![allow(
    non_snake_case,
    unused_assignments,
    unused_variables,
    clippy::too_many_arguments,
    clippy::missing_safety_doc,
    clippy::assign_op_pattern,
    clippy::manual_clamp
)]
use super::elpa1_tools_template::{solve_secular_equation_double, v_add_s_double};
use super::elpa_utilities::{local_index, prow};
use super::prow_pcol::port_block_owner;
use crate::port_elpa::*;
use crate::port_openmp::{parallel, port_for_static};

pub(crate) unsafe fn merge_systems_double(
    obj: i32,
    na: i32,
    nm: i32,
    d: *mut f64,
    e: f64,
    q: *mut f64,
    ldq: i32,
    nqoff: i32,
    nblk: i32,
    matrixCols: i32,
    mpi_comm_rows: i32,
    mpi_comm_cols: i32,
    l_col: *const i32,
    p_col: *const i32,
    l_col_out: *const i32,
    p_col_out: *const i32,
    npc_0: i32,
    npc_n: i32,
    useGPU: bool,
    wantDebug: bool,
    success: &mut bool,
    max_threads: i32,
) {
    let _ = matrixCols;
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
    // z_p(na,0:max_threads-1): thread my_thread is column my_thread+1.
    let mut z_p = Port_allocate_matrix!(
        PortMatrix(na, max_threads),
        "merge_systems: error when allocating z_p "
    );
    let mut info = 0;
    *success = true;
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
    check_monotony_double(obj, nm, &d[..nm as usize], "Input1", wantDebug, success);
    if !*success {
        return;
    }
    check_monotony_double(
        obj,
        na - nm,
        &d[nm as usize..],
        "Input2",
        wantDebug,
        success,
    );
    if !*success {
        return;
    }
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

    // Contained procedures. Each expansion reads and writes the host's own
    // variables in place, as host association does in the original.
    macro_rules! resort_ev_double {
        ($obj:expr, $idx_ev:expr, $nLength:expr) => {{
            let (_, nLength) = ($obj, $nLength);
            let idx_ev: &[i32] = &$idx_ev[..nLength as usize];
            if l_rows != 0 {
                let mut l_cols_out: i32 = 0;
                for i in 1..=na {
                    if p_col_out[(i - 1) as usize] == my_pcol {
                        l_cols_out += 1;
                    }
                }
                let mut qtmp = Port_allocate_matrix!(
                    PortMatrix(l_rows, l_cols_out),
                    "resort_ev: error when allocating qtmp "
                );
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
                                          l_rows, MPI_REAL8, pc1, i % 4096, MPI_Comm_f2c(mpi_comm_cols), core::ptr::null_mut());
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
                Port_deallocate(Some(qtmp), "resort_ev: error when deallocating qtmp ");
            }
        }};
    }
    macro_rules! transform_columns_double {
        ($obj:expr, $col1:expr, $col2:expr) => {{
            let (_, col1, col2) = ($obj, $col1, $col2);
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
                                              l_rows, MPI_REAL8, pc2, 1, MPI_Comm_f2c(mpi_comm_cols), core::ptr::null_mut());
                        for Port_r in 1..=l_rows {
                            Port_f2!(q,ldq;l_rqs + Port_r - 1,lc1) = Port_f2!(q,ldq;l_rqs + Port_r - 1,lc1) * qtrans[0]
                                + tmp[(Port_r - 1) as usize] * qtrans[1];
                        }
                    }
                } else if pc2 == my_pcol {
                    mpierr = MPI_Sendrecv(q.offset(Port_offset2(ldq, l_rqs, lc2)).cast(),
                                          l_rows, MPI_REAL8, pc1, 1, tmp.as_mut_ptr().cast(),
                                          l_rows, MPI_REAL8, pc1, 1, MPI_Comm_f2c(mpi_comm_cols), core::ptr::null_mut());
                    for Port_r in 1..=l_rows {
                        Port_f2!(q,ldq;l_rqs + Port_r - 1,lc2) = tmp[(Port_r - 1) as usize] * qtrans[2]
                            + Port_f2!(q,ldq;l_rqs + Port_r - 1,lc2) * qtrans[3];
                    }
                }
            }
        }};
    }
    macro_rules! global_gather_double {
        ($obj:expr, $z:expr, $n:expr) => {{
            let _ = $obj;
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
                            core::ptr::null_mut(),
                        );
                    }
                }
            }
        }};
    }
    macro_rules! global_product_double {
        ($obj:expr, $z:expr, $n:expr) => {{
            let _ = $obj;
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
                            core::ptr::null_mut(),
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
                        core::ptr::null_mut(),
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
    if prow(nqoff + nm, nblk, np_rows) == my_prow {
        for i in 1..=na {
            if p_col[(i - 1) as usize] == my_pcol {
                z[(i - 1) as usize] = Port_f2!(q,ldq;l_rqm,l_col[(i - 1) as usize]);
            }
        }
    }
    if port_block_owner(nqoff + nm, nblk, np_rows) == my_prow {
        for i in 1..=na {
            if p_col[(i - 1) as usize] == my_pcol {
                z[(i - 1) as usize] =
                    z[(i - 1) as usize] + sig * Port_f2!(q,ldq;l_rqm + 1,l_col[(i - 1) as usize]);
            }
        }
    }
    global_gather_double!(obj, z, na);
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
        resort_ev_double!(obj, idx, na);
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
                transform_columns_double!(obj, idx[(i - 1) as usize], idx1[(na1 - 1) as usize]);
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
    check_monotony_double(obj, na1, &d1, "Sorted1", wantDebug, success);
    if !*success {
        return;
    }
    check_monotony_double(obj, na2, &d2, "Sorted2", wantDebug, success);
    if !*success {
        return;
    }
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
            transform_columns_double!(obj, idx1[0], idx1[1]);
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
        resort_ev_double!(obj, idxq1, na);
    } else if na1 > 2 {
        for Port_r in 1..=na1 {
            z[(Port_r - 1) as usize] = 1.0;
        }
        for Port_c in 1..=max_threads {
            for Port_r in 1..=na1 {
                z_p[(Port_r, Port_c)] = 1.0;
            }
        }
        for Port_r in 1..=na1 {
            dbase[(Port_r - 1) as usize] = 0.0;
            ddiff[(Port_r - 1) as usize] = 0.0;
        }
        info = 0;
        {
            // The DO owns disjoint dbase/ddiff elements. Each worker owns one
            // z_p(:,my_thread), with its original zero-based second dimension.
            let z_p = z_p.as_mut_ptr();
            let dbase = dbase.as_mut_ptr();
            let ddiff = ddiff.as_mut_ptr();
            parallel(&|| {
                let my_thread = omp_get_thread_num();
                let mut delta = Port_zeros::<f64>(&[na]);
                let mut s = 0.0;
                let mut info = 0;
                port_for_static(
                    i64::from(my_proc + 1),
                    i64::from(na1 + 1),
                    i64::from(n_procs),
                    |port_first, port_last| {
                        for i in (port_first as i32..port_last as i32).step_by(n_procs as usize) {
                            dlaed4_(
                                &na1,
                                &i,
                                d1.as_ptr(),
                                z1.as_ptr(),
                                delta.as_mut_ptr(),
                                &rho,
                                &mut s,
                                &mut info,
                            );
                            if info != 0 {
                                solve_secular_equation_double(
                                    obj,
                                    na1,
                                    i,
                                    &d1[..na1 as usize],
                                    &z1[..na1 as usize],
                                    &mut delta[..na1 as usize],
                                    rho,
                                    &mut s,
                                );
                            }
                            for j in 1..=na1 {
                                if i != j {
                                    Port_f2!(z_p,na;j,my_thread + 1) = Port_f2!(z_p,na;j,my_thread + 1)
                                        * (delta[(j - 1) as usize]
                                            / (d1[(j - 1) as usize] - d1[(i - 1) as usize]));
                                }
                            }
                            Port_f2!(z_p,na;i,my_thread + 1) =
                                Port_f2!(z_p,na;i,my_thread + 1) * delta[(i - 1) as usize];
                            if i < na1 {
                                if delta[i as usize].abs() < delta[(i - 1) as usize].abs() {
                                    *dbase.add((i - 1) as usize) = d1[i as usize];
                                    *ddiff.add((i - 1) as usize) = delta[i as usize];
                                } else {
                                    *dbase.add((i - 1) as usize) = d1[(i - 1) as usize];
                                    *ddiff.add((i - 1) as usize) = delta[(i - 1) as usize];
                                }
                            } else {
                                *dbase.add((i - 1) as usize) = d1[(i - 1) as usize];
                                *ddiff.add((i - 1) as usize) = delta[(i - 1) as usize];
                            }
                        }
                    },
                );
            });
        }
        for i in 0..=max_threads - 1 {
            for Port_r in 1..=na1 {
                z[(Port_r - 1) as usize] = z[(Port_r - 1) as usize] * z_p[(Port_r, i + 1)];
            }
        }
        global_product_double!(obj, z, na1);
        for Port_r in 1..=na1 {
            z[(Port_r - 1) as usize] = (-z[(Port_r - 1) as usize])
                .sqrt()
                .copysign(z1[(Port_r - 1) as usize]);
        }
        global_gather_double!(obj, dbase, na1);
        global_gather_double!(obj, ddiff, na1);
        for Port_r in 1..=na1 {
            d[(Port_r - 1) as usize] = dbase[(Port_r - 1) as usize] - ddiff[(Port_r - 1) as usize];
        }
        for Port_r in 1..=na {
            ev_scale[(Port_r - 1) as usize] = 0.0;
        }
        {
            let ev_scale = ev_scale.as_mut_ptr();
            parallel(&|| {
                port_for_static(
                    i64::from(my_proc + 1),
                    i64::from(na1 + 1),
                    i64::from(n_procs),
                    |port_first, port_last| {
                        for i in (port_first as i32..port_last as i32).step_by(n_procs as usize) {
                            add_tmp_double(
                                obj,
                                &d1,
                                &dbase,
                                &ddiff,
                                &z,
                                &mut *ev_scale.add((i - 1) as usize),
                                na1,
                                i,
                            );
                        }
                    },
                );
            });
        }
        global_gather_double!(obj, ev_scale, na1);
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
        check_monotony_double(obj, na, d, "Output", wantDebug, success);
        if !*success {
            return;
        }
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
        let gemm_dim_k = 1i32.max(l_rows);
        let gemm_dim_l = max_local_cols;
        let gemm_dim_m = max_strip.min(1i32.max(nqcols1));
        // The allocations leave the zeros of `qtmp1 = 0` and `qtmp2 = 0`.
        let mut qtmp1 = Port_allocate_matrix!(
            PortMatrix(gemm_dim_k, gemm_dim_l),
            "merge_systems: error when allocating qtmp1 "
        );
        let mut ev = Port_allocate_matrix!(
            PortMatrix(gemm_dim_l, gemm_dim_m),
            "merge_systems: error when allocating ev "
        );
        let mut qtmp2 = Port_allocate_matrix!(
            PortMatrix(gemm_dim_k, gemm_dim_m),
            "merge_systems: error when allocating qtmp2 "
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
                    core::ptr::null_mut(),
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
                    v_add_s_double(obj, &mut tmp, nnzu, ddiff[(j - 1) as usize]);
                    for Port_r in 1..=nnzu {
                        ev[(Port_r, i)] = zu[(Port_r - 1) as usize] / tmp[(Port_r - 1) as usize]
                            * ev_scale[(j - 1) as usize];
                    }
                }
                if l_rnm > 0 && ncnt > 0 && nnzu > 0 {
                    if useGPU {
                        Port_failure(
                            "merge_systems: error when allocating qtmp2 wwith useGPU",
                            b"",
                        )
                    }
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
                    v_add_s_double(obj, &mut tmp, nnzl, ddiff[(j - 1) as usize]);
                    for Port_r in 1..=nnzl {
                        ev[(Port_r, i)] = zl[(Port_r - 1) as usize] / tmp[(Port_r - 1) as usize]
                            * ev_scale[(j - 1) as usize];
                    }
                }
                if l_rows - l_rnm > 0 && ncnt > 0 && nnzl > 0 {
                    if useGPU {
                        Port_failure("merge_systems: error when allocating qtmp2 ", b"")
                    }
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
        Port_deallocate(
            Some((ev, qtmp1, qtmp2)),
            "merge_systems: error when deallocating ev ",
        );
    }
    Port_deallocate(Some(z_p), "merge_systems: error when deallocating z_p ");
}

pub(crate) fn add_tmp_double(
    obj: i32,
    d1: &[f64],
    dbase: &[f64],
    ddiff: &[f64],
    z: &[f64],
    ev_scale_value: &mut f64,
    na1: i32,
    i: i32,
) {
    let mut tmp = Port_zeros::<f64>(&[na1]);
    for Port_r in 1..=na1 {
        tmp[(Port_r - 1) as usize] = d1[(Port_r - 1) as usize] - dbase[(i - 1) as usize];
    }
    v_add_s_double(obj, &mut tmp, na1, ddiff[(i - 1) as usize]);
    for Port_r in 1..=na1 {
        tmp[(Port_r - 1) as usize] = z[(Port_r - 1) as usize] / tmp[(Port_r - 1) as usize];
    }
    // dot_product(tmp(1:na1),tmp(1:na1)): the inline sum runs upward from zero.
    let mut Port_dot = 0.0;
    for Port_r in 1..=na1 {
        Port_dot = Port_dot + tmp[(Port_r - 1) as usize] * tmp[(Port_r - 1) as usize];
    }
    *ev_scale_value = 1.0 / Port_dot.sqrt();
}

pub(crate) fn check_monotony_double(
    obj: i32,
    n: i32,
    d: &[f64],
    text: &str,
    wantDebug: bool,
    success: &mut bool,
) {
    let _ = obj;
    *success = true;
    for i in 1..=n - 1 {
        if d[i as usize] < d[(i - 1) as usize] {
            if wantDebug {
                Port_write!(
                    error_unit,
                    Some("(a,a,i8,2g25.17)");
                    "ELPA1_check_monotony: Monotony error on ",
                    text,
                    i,
                    d[(i - 1) as usize],
                    d[i as usize]
                );
            }
            *success = false;
            return;
        }
    }
}
