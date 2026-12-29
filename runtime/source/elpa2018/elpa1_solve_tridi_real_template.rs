// Original notice from elpa-2018.05.001/elpa1_solve_tridi_real_template.F90:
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
//! Bundled ELPA elpa1_solve_tridi_real_template.F90, see the ELPA terms in NOTICE.md.
//! Copyright: the original ELPA consortium; see the original COPYING.
//! Original distributed subdivision and recursive merge. The original module elpa1_compute_real
//! includes this template twice, with PRECISION_AND_SUFFIX `double` and `double_impl`.

/// The three subroutines of the template, named for one PRECISION_AND_SUFFIX.
macro_rules! Port_solve_tridi {
    (
        $Port_solve_tridi:ident,
        $Port_solve_tridi_col:ident,
        $Port_solve_tridi_single_problem:ident
    ) => {
        #[allow(clippy::too_many_arguments)]
        pub(crate) unsafe fn $Port_solve_tridi_single_problem(
            obj: i32,
            nlen: i32,
            d: *mut f64,
            e: *mut f64,
            q: *mut f64,
            ldq: i32,
            wantDebug: bool,
            success: &mut bool,
        ) {
            use crate::port_elpa::*;
            let _ = obj;
            *success = true;
            let mut ds: Vec<f64> =
                Port_allocate(&[nlen], "solve_tridi_single: error when allocating ds ");
            let mut es: Vec<f64> =
                Port_allocate(&[nlen], "solve_tridi_single: error when allocating ds ");
            for i in 0..nlen {
                ds[i as usize] = *d.offset(i as isize);
                es[i as usize] = *e.offset(i as isize);
            }
            let lwork = 1 + 4 * nlen + nlen * nlen;
            let liwork = 3 + 5 * nlen;
            let mut work: Vec<f64> =
                Port_allocate(&[lwork], "solve_tridi_single: error when allocating work ");
            let mut iwork: Vec<i32> =
                Port_allocate(&[liwork], "solve_tridi_single: error when allocating work ");
            let mut info = 0;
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
                for i in 0..nlen {
                    *d.offset(i as isize) = ds[i as usize];
                    *e.offset(i as isize) = es[i as usize];
                }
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
                    // Original: only the success store is conditional on wantDebug;
                    // the return follows the failed DSTEQR regardless of that flag.
                    if wantDebug {
                        *success = false;
                    }
                    return;
                }
            }
            Port_deallocate(
                Some((work, iwork, ds, es)),
                "solve_tridi_single: error when deallocating ds ",
            );
            for i in 1..nlen {
                if *d.offset(i as isize) < *d.offset((i - 1) as isize) {
                    let Port_text = "solve_tridi_single: error when deallocating qtmp ";
                    let Port_report = || Port_write!(output_unit, None; Port_text);
                    // The original evaluates the relative difference even though
                    // both branches have the same PRINT statement.
                    #[allow(clippy::if_same_then_else)]
                    if (*d.offset(i as isize) - *d.offset((i - 1) as isize)).abs()
                        / (*d.offset(i as isize) + *d.offset((i - 1) as isize)).abs()
                        > 1e-14_f64
                    {
                        Port_report();
                    } else {
                        Port_report();
                    }
                    let mut qtmp: Vec<f64> =
                        Port_allocate(&[nlen], "solve_tridi_single: error when allocating qtmp ");
                    let dtmp = *d.offset(i as isize);
                    for Port_r in 1..=nlen {
                        qtmp[(Port_r - 1) as usize] = Port_f2!(q,ldq;Port_r,i+1);
                    }
                    let mut j = i;
                    while j >= 1 {
                        if dtmp < *d.offset((j - 1) as isize) {
                            *d.offset(j as isize) = *d.offset((j - 1) as isize);
                            for Port_r in 1..=nlen {
                                Port_f2!(q,ldq;Port_r,j+1) = Port_f2!(q,ldq;Port_r,j);
                            }
                        } else {
                            break;
                        }
                        j -= 1;
                    }
                    *d.offset(j as isize) = dtmp;
                    for Port_r in 1..=nlen {
                        Port_f2!(q,ldq;Port_r,j+1) = qtmp[(Port_r - 1) as usize];
                    }
                    Port_deallocate(Some(qtmp), Port_text);
                }
            }
        }

        #[allow(clippy::too_many_arguments)]
        pub(crate) unsafe fn $Port_solve_tridi_col(
            obj: i32,
            na: i32,
            nev: i32,
            nqoff: i32,
            d: *mut f64,
            e: *mut f64,
            q: *mut f64,
            ldq: i32,
            nblk: i32,
            matrixCols: i32,
            mpi_comm_rows: i32,
            useGPU: bool,
            wantDebug: bool,
            success: &mut bool,
            max_threads: i32,
        ) {
            use super::elpa1_merge_systems_real_template::merge_systems_double;
            use super::elpa1_tools_template::distribute_global_column_double;
            use crate::port_elpa::*;
            let (mut my_prow, mut np_rows, mut mpierr) = (0, 0, 0);
            mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
            mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
            *success = true;
            let min_submatrix_size = 16;
            let mut n = na;
            let mut ndiv = 1;
            while 2 * ndiv <= np_rows && n > 2 * min_submatrix_size {
                n = ((n + 3) / 4) * 2;
                ndiv *= 2;
            }
            if np_rows == 1 && nev < na && na > 2 * min_submatrix_size {
                ndiv = 2;
            }
            let mut limits: Vec<i32> =
                Port_allocate(&[ndiv + 1], "solve_tridi_col: error when allocating limits ");
            limits[0] = 0;
            limits[ndiv as usize] = na;
            n = ndiv;
            while n > 1 {
                n = n / 2;
                let mut i = 0;
                while i <= ndiv - 1 {
                    limits[(i + n) as usize] = limits[i as usize]
                        + ((limits[(i + 2 * n) as usize] - limits[i as usize] + 3) / 4) * 2;
                    i += 2 * n;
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
                for n in 0..ndiv {
                    let noff = limits[n as usize];
                    let nlen = limits[(n + 1) as usize] - noff;
                    $Port_solve_tridi_single_problem(
                        obj,
                        nlen,
                        d.offset(noff as isize),
                        e.offset(noff as isize),
                        q.offset(Port_offset2(ldq, nqoff + noff + 1, noff + 1)),
                        ldq,
                        wantDebug,
                        success,
                    );
                    if !*success {
                        return;
                    }
                }
            } else {
                // The allocation leaves the zeros of `qmat1 = 0`.
                let mut qmat1 = Port_allocate_matrix!(
                    PortMatrix(max_size, max_size),
                    "solve_tridi_col: error when allocating qmat1 "
                );
                let mut qmat2 = Port_allocate_matrix!(
                    PortMatrix(max_size, max_size),
                    "solve_tridi_col: error when allocating qmat2 "
                );
                if my_prow < ndiv {
                    let noff = limits[my_prow as usize];
                    let nlen = limits[(my_prow + 1) as usize] - noff;
                    $Port_solve_tridi_single_problem(
                        obj,
                        nlen,
                        d.add(noff as usize),
                        e.add(noff as usize),
                        qmat1.as_mut_ptr(),
                        max_size,
                        wantDebug,
                        success,
                    );
                    if !*success {
                        return;
                    }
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
                        distribute_global_column_double(
                            obj,
                            qmat2.as_ptr().offset(Port_offset2(max_size, 1, i)),
                            // A rank with no local rows passes the column but never reads it.
                            q.wrapping_offset(Port_offset2(ldq, 1, noff + i)),
                            nqoff + noff,
                            nlen,
                            my_prow,
                            np_rows,
                            nblk,
                        );
                    }
                }
                Port_deallocate(
                    Some((qmat1, qmat2)),
                    "solve_tridi_col: error when deallocating qmat2 ",
                );
            }
            let mut l_col: Vec<i32> =
                Port_allocate(&[na], "solve_tridi_col: error when allocating l_col ");
            let mut p_col_i: Vec<i32> =
                Port_allocate(&[na], "solve_tridi_col: error when allocating l_col ");
            let mut p_col_o: Vec<i32> =
                Port_allocate(&[na], "solve_tridi_col: error when allocating l_col ");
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
                    merge_systems_double(
                        obj,
                        nlen,
                        nmid,
                        d.offset(noff as isize),
                        *e.offset((noff + nmid - 1) as isize),
                        q,
                        ldq,
                        nqoff + noff,
                        nblk,
                        matrixCols,
                        mpi_comm_rows,
                        mpi_comm_self,
                        l_col.as_ptr().offset(noff as isize),
                        p_col_i.as_ptr().offset(noff as isize),
                        l_col.as_ptr().offset(noff as isize),
                        p_col_o.as_ptr().offset(noff as isize),
                        0,
                        1,
                        useGPU,
                        wantDebug,
                        success,
                        max_threads,
                    );
                    if !*success {
                        return;
                    }
                    i += 2 * n;
                }
                n = 2 * n;
            }
            Port_deallocate(
                Some((limits, l_col, p_col_i, p_col_o)),
                "solve_tridi_col: error when deallocating l_col ",
            );
        }

        #[allow(clippy::too_many_arguments)]
        pub(crate) unsafe fn $Port_solve_tridi(
            obj: i32,
            na: i32,
            nev: i32,
            d: *mut f64,
            e: *mut f64,
            q: *mut f64,
            ldq: i32,
            nblk: i32,
            matrixCols: i32,
            mpi_comm_rows: i32,
            mpi_comm_cols: i32,
            useGPU: bool,
            wantDebug: bool,
            success: &mut bool,
            max_threads: i32,
        ) {
            use super::elpa1_merge_systems_real_template::merge_systems_double;
            use super::elpa_utilities::local_index;
            use crate::port_elpa::*;
            let gpuString = if useGPU { "_gpu" } else { "" };
            let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
            mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
            mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
            mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
            mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
            *success = true;
            let l_rows = local_index(na, my_prow, np_rows, nblk, -1);
            let l_cols = local_index(na, my_pcol, np_cols, nblk, -1);
            for Port_c in 1..=l_cols {
                for Port_r in 1..=l_rows {
                    Port_f2!(q,ldq;Port_r,Port_c) = 0.0;
                }
            }
            let mut limits: Vec<i32> =
                Port_allocate(&[np_cols + 1], "solve_tridi: error when allocating limits ");
            limits[0] = 0;
            for np in 0..=np_cols - 1 {
                let nc = local_index(na, np, np_cols, nblk, -1);
                if nc == 0 {
                    *success = false;
                    return;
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
            $Port_solve_tridi_col(
                obj,
                l_cols,
                nev1,
                nc,
                d.offset(nc as isize),
                e.offset(nc as isize),
                q,
                ldq,
                nblk,
                matrixCols,
                mpi_comm_rows,
                useGPU,
                wantDebug,
                success,
                max_threads,
            );
            if !*success {
                return;
            }
            if np_cols == 1 {
                Port_deallocate(Some(limits), "solve_tridi: error when deallocating limits ");
                return;
            }
            let mut l_col: Vec<i32> =
                Port_allocate(&[na], "solve_tridi: error when allocating l_col ");
            let mut p_col: Vec<i32> =
                Port_allocate(&[na], "solve_tridi: error when allocating p_col ");
            let mut n = 0;
            for np in 0..np_cols {
                let nc = local_index(na, np, np_cols, nblk, -1);
                for i in 1..=nc {
                    n += 1;
                    l_col[(n - 1) as usize] = i;
                    p_col[(n - 1) as usize] = np;
                }
            }
            let mut l_col_bc: Vec<i32> =
                Port_allocate(&[na], "solve_tridi: error when allocating l_col_bc ");
            let mut p_col_bc: Vec<i32> =
                Port_allocate(&[na], "solve_tridi: error when allocating p_col_bc ");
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
            let mut merge_recursive_double =
                |obj: i32, np_off: i32, nprocs: i32, useGPU: bool, wantDebug: bool, success: &mut bool| {
                    *success = true;
                    if nprocs <= 1 {
                        *success = false;
                        return;
                    }
                    let np1 = nprocs / 2;
                    let noff = limits[np_off as usize];
                    let nmid = limits[(np_off + np1) as usize] - noff;
                    let nlen = limits[(np_off + nprocs) as usize] - noff;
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
                            core::ptr::null_mut(),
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
                            core::ptr::null_mut(),
                        );
                    }
                    if nprocs == np_cols {
                        merge_systems_double(
                            obj,
                            nlen,
                            nmid,
                            d.add(noff as usize),
                            *e.add((noff + nmid - 1) as usize),
                            q,
                            ldq,
                            noff,
                            nblk,
                            matrixCols,
                            mpi_comm_rows,
                            mpi_comm_cols,
                            l_col.as_ptr(),
                            p_col.as_ptr(),
                            l_col_bc.as_ptr(),
                            p_col_bc.as_ptr(),
                            np_off,
                            nprocs,
                            useGPU,
                            wantDebug,
                            success,
                            max_threads,
                        );
                    } else {
                        merge_systems_double(
                            obj,
                            nlen,
                            nmid,
                            d.add(noff as usize),
                            *e.add((noff + nmid - 1) as usize),
                            q,
                            ldq,
                            noff,
                            nblk,
                            matrixCols,
                            mpi_comm_rows,
                            mpi_comm_cols,
                            l_col.as_ptr().add(noff as usize),
                            p_col.as_ptr().add(noff as usize),
                            l_col.as_ptr().add(noff as usize),
                            p_col.as_ptr().add(noff as usize),
                            np_off,
                            nprocs,
                            useGPU,
                            wantDebug,
                            success,
                            max_threads,
                        );
                    }
                };
            if !Port_merge_tree(0, np_cols, &mut |np_off, nprocs| {
                merge_recursive_double(obj, np_off, nprocs, useGPU, wantDebug, success);
                *success
            }) {
                return;
            }
            Port_deallocate(
                Some((limits, l_col, p_col, l_col_bc, p_col_bc)),
                "solve_tridi: error when deallocating l_col ",
            );
        }
    };
}
pub(crate) use Port_solve_tridi;
