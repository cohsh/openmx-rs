//! Optional test-only entries (feature port-test-probes) for tests/Port_elpa_units.c: procedures of
//! the bundled ELPA under the symbol names and with the argument forms that GNU Fortran gives them.
//! An entry hands its arguments to the product body and contains no numerical statement.
#![allow(clippy::missing_safety_doc, clippy::too_many_arguments)]
use super::precision_kinds::{Port_complex_double, Port_real_double};
use super::{
    complex_template, compute_hh_trafo, elpa1_compute_real, elpa1_merge_systems_real_template,
    elpa1_tools_template, elpa2_compute_complex, elpa2_compute_real,
    elpa2_determine_workload::elpa2_workload, elpa_utilities, real_template, redist_band,
};
use crate::port_elpa::{PortArray4, PortPair, Port_extent};
use core::mem::MaybeUninit;

/// The array descriptor of libgfortran.so.5 (libgfortran.h). A dummy array `x(:,:)` arrives as one.
#[repr(C)]
pub struct Port_descriptor {
    Port_base: *mut u8,
    Port_offset: isize,
    Port_elem_len: usize,
    Port_version: i32,
    Port_rank: i8,
    Port_type: i8,
    Port_attribute: i16,
    Port_span: isize,
    /// Stride, lower bound and upper bound. The driver passes four, of which Port_rank have a meaning.
    Port_dim: [[isize; 3]; 4],
}
impl Port_descriptor {
    fn Port_extent(&self, Port_axis: usize) -> i32 {
        let [_, Port_lower, Port_upper] = self.Port_dim[Port_axis];
        Port_extent((Port_upper - Port_lower + 1) as i32)
    }
    /// The elements of a contiguous array.
    unsafe fn Port_elements<Port_rck: Copy>(&self) -> Vec<Port_rck> {
        let Port_len = (0..self.Port_rank as usize)
            .map(|Port_axis| self.Port_extent(Port_axis) as usize)
            .product();
        Port_copy(self.Port_base.cast(), Port_len)
    }
}
unsafe fn Port_copy<Port_rck: Copy>(Port_base: *const Port_rck, Port_len: usize) -> Vec<Port_rck> {
    (0..Port_len)
        .map(|Port_at| *Port_base.add(Port_at))
        .collect()
}
/// A character dummy argument with its hidden length.
unsafe fn Port_text<'a>(Port_base: *const u8, Port_len: usize) -> &'a str {
    core::str::from_utf8(core::slice::from_raw_parts(Port_base, Port_len)).unwrap()
}

/// How an entry receives a dummy argument of a kind.
macro_rules! Port_dummy {
    (integer) => { &i32 };
    (logical) => { &i32 };
    (success) => { &mut bool };
    (real8) => { &f64 };
    (complex16) => { &PortPair };
    (integer_array) => { *mut i32 };
    (integer8_array) => { *mut i64 };
    (real8_array) => { *mut f64 };
    (complex16_array) => { *mut PortPair };
    (descriptor) => { &mut Port_descriptor };
    (device) => { &mut MaybeUninit<isize> };
    (text) => { *const u8 };
    (length) => { usize };
}
/// One entry: its symbol and name, its dummy arguments behind their kinds, and its body.
macro_rules! Port_entry {
    ($Port_symbol:literal $Port_name:ident $([$Port_kind:ident $($Port_argument:ident)+])+ $Port_body:block) => {
        #[unsafe(export_name = $Port_symbol)]
        pub unsafe extern "C" fn $Port_name($($($Port_argument: Port_dummy!($Port_kind),)+)+) $Port_body
    };
}

/// The entries of one case: the module of its kinds, the kind of its arrays, the module of its
/// procedures, the names and symbols of the entries, and the arguments of the real case only.
macro_rules! Port_case_entries {
    (
        $Port_kinds:ident $Port_array:ident $Port_module:ident;
        $Port_bandred:ident = $bandred:ident $bandred_symbol:literal;
        $Port_band_to_full:ident = $band_to_full:ident $band_to_full_symbol:literal;
        $Port_tridiag_band:ident = $tridiag_band:ident $tridiag_band_symbol:literal;
        $Port_tridi_to_band:ident = $tridi_to_band:ident $tridi_to_band_symbol:literal;
        $Port_redist_band:ident = $redist_band:ident $redist_band_symbol:literal;
        $Port_compute_hh_trafo:ident = $compute_hh_trafo:ident $compute_hh_trafo_symbol:literal;
        $($useQR:ident $hh_dot_dev:ident)?
    ) => {
        Port_entry! {
            $bandred_symbol $Port_bandred
            [integer obj na] [$Port_array a_mat] [device a_dev]
            [integer lda nblk nbw matrixCols numBlocks mpi_comm_rows mpi_comm_cols] [$Port_array tmat]
            [device tmat_dev] [logical wantDebug useGPU] [success success] $([logical $useQR])? [integer max_threads]
            {
                let dims = [*nbw, *nbw, *numBlocks, 1];
                let data = Port_copy(tmat, (nbw * nbw * numBlocks) as usize);
                let mut Port_tmat = PortArray4 { dims, data };
                $Port_module::$bandred(
                    *obj, *na, a_mat, a_dev, *lda, *nblk, *nbw, *matrixCols, *numBlocks, *mpi_comm_rows,
                    *mpi_comm_cols, &mut Port_tmat, tmat_dev, *wantDebug != 0, *useGPU != 0, success,
                    $(*$useQR != 0,)? *max_threads,
                );
                tmat.copy_from_nonoverlapping(Port_tmat.data.as_ptr(), Port_tmat.data.len());
            }
        }

        Port_entry! {
            $band_to_full_symbol $Port_band_to_full
            [integer obj na nqc nblk nbw] [$Port_array a_mat] [device a_dev] [integer lda] [$Port_array tmat]
            [device tmat_dev] [$Port_array q_mat] [device q_dev]
            [integer ldq matrixCols numBlocks mpi_comm_rows mpi_comm_cols] [logical useGPU $($useQR)?]
            {
                let dims = [*nbw, *nbw, *numBlocks, 1];
                let data = Port_copy(tmat, (nbw * nbw * numBlocks) as usize);
                let mut Port_tmat = PortArray4 { dims, data };
                $Port_module::$band_to_full(
                    *obj, *na, *nqc, *nblk, *nbw, a_mat, a_dev, *lda, &mut Port_tmat, tmat_dev, q_mat, q_dev,
                    *ldq, *matrixCols, *numBlocks, *mpi_comm_rows, *mpi_comm_cols, *useGPU != 0,
                    $(*$useQR != 0,)?
                );
                tmat.copy_from_nonoverlapping(Port_tmat.data.as_ptr(), Port_tmat.data.len());
            }
        }

        Port_entry! {
            $tridiag_band_symbol $Port_tridiag_band
            [integer obj na nb nblk] [$Port_array a_mat] [device a_dev] [integer lda] [real8_array d e]
            [integer matrixCols] [descriptor hh_trans] [integer mpi_comm_rows mpi_comm_cols communicator]
            [logical useGPU wantDebug] [integer nrThreads]
            {
                let mut Port_hh_trans = None;
                $Port_module::$tridiag_band(
                    *obj, *na, *nb, *nblk, a_mat, a_dev, *lda, d, e, *matrixCols, &mut Port_hh_trans,
                    *mpi_comm_rows, *mpi_comm_cols, *communicator, *useGPU != 0, *wantDebug != 0, *nrThreads,
                );
                // The array that the original allocates for its caller.
                let Port_hh_trans = Port_hh_trans.unwrap();
                let (rows, cols) = (Port_hh_trans.rows as isize, Port_hh_trans.cols as isize);
                hh_trans.Port_dim[0] = [1, 1, rows];
                hh_trans.Port_dim[1] = [rows, 1, cols];
                hh_trans.Port_offset = -1 - rows;
                hh_trans.Port_base = Port_hh_trans.data.leak().as_mut_ptr().cast();
            }
        }

        Port_entry! {
            $tridi_to_band_symbol $Port_tridi_to_band
            [integer obj na nev nblk nbw] [$Port_array Port_q] [device q_dev] [integer ldq matrixCols]
            [descriptor hh_trans] [integer mpi_comm_rows mpi_comm_cols] [logical wantDebug useGPU]
            [integer max_threads] [success success] [integer kernel]
            {
                let Port_hh_trans = $Port_kinds::Port_matrix {
                    rows: hh_trans.Port_extent(0),
                    cols: hh_trans.Port_extent(1),
                    data: hh_trans.Port_elements(),
                };
                $Port_module::$tridi_to_band(
                    *obj, *na, *nev, *nblk, *nbw, Port_q, q_dev, *ldq, *matrixCols, &Port_hh_trans,
                    *mpi_comm_rows, *mpi_comm_cols, *wantDebug != 0, *useGPU != 0, *max_threads, success, *kernel,
                );
            }
        }

        Port_entry! {
            $redist_band_symbol $Port_redist_band
            [integer obj] [$Port_array a_mat] [device a_dev]
            [integer lda na nblk nbw matrixCols mpi_comm_rows mpi_comm_cols communicator] [descriptor Port_ab]
            [logical useGPU]
            {
                let mut Port_ab_matrix = $Port_kinds::Port_matrix {
                    rows: Port_ab.Port_extent(0),
                    cols: Port_ab.Port_extent(1),
                    data: Port_ab.Port_elements(),
                };
                redist_band::$redist_band(
                    *obj, a_mat, a_dev, *lda, *na, *nblk, *nbw, *matrixCols, *mpi_comm_rows, *mpi_comm_cols,
                    *communicator, &mut Port_ab_matrix, *useGPU != 0,
                );
                let Port_data = &Port_ab_matrix.data;
                let Port_base = Port_ab.Port_base.cast::<$Port_kinds::Port_rck>();
                Port_base.copy_from_nonoverlapping(Port_data.as_ptr(), Port_data.len());
            }
        }

        Port_entry! {
            $compute_hh_trafo_symbol $Port_compute_hh_trafo
            [integer obj] [logical useGPU wantDebug] [descriptor a] [device a_dev]
            [integer stripe_width a_dim2 stripe_count max_threads l_nev a_off nbw max_blk_size]
            [$Port_array bcast_buffer] [device bcast_buffer_dev $($hh_dot_dev)? hh_tau_dev]
            [integer8_array kernel_flops] [real8_array kernel_time] [integer_array n_times]
            [integer off ncols istripe my_thread thread_width kernel]
            {
                let Port_bcast_buffer = $Port_kinds::Port_matrix {
                    rows: *nbw,
                    cols: *max_blk_size,
                    data: Port_copy(bcast_buffer, (nbw * max_blk_size) as usize),
                };
                compute_hh_trafo::$compute_hh_trafo(
                    *obj, *useGPU != 0, *wantDebug != 0, a.Port_base.cast(), a_dev, *stripe_width, *a_dim2,
                    *stripe_count, *max_threads, *l_nev, *a_off, *nbw, *max_blk_size, &Port_bcast_buffer,
                    bcast_buffer_dev, $($hh_dot_dev,)? hh_tau_dev, kernel_flops, kernel_time, n_times, *off,
                    *ncols, *istripe, *my_thread, *thread_width, *kernel,
                );
            }
        }
    };
}
Port_case_entries! {
    Port_real_double real8_array elpa2_compute_real;
    Port_bandred_real_double = bandred_real_double "__elpa2_compute_real_MOD_bandred_real_double";
    Port_trans_ev_band_to_full_real_double = trans_ev_band_to_full_real_double
        "__elpa2_compute_real_MOD_trans_ev_band_to_full_real_double";
    Port_tridiag_band_real_double = tridiag_band_real_double
        "__elpa2_compute_real_MOD_tridiag_band_real_double";
    Port_trans_ev_tridi_to_band_real_double = trans_ev_tridi_to_band_real_double
        "__elpa2_compute_real_MOD_trans_ev_tridi_to_band_real_double";
    Port_redist_band_real_double = redist_band_real_double "__redist_real_MOD_redist_band_real_double";
    Port_compute_hh_trafo_real_openmp_double = compute_hh_trafo_real_openmp_double
        "__compute_hh_trafo_real_MOD_compute_hh_trafo_real_openmp_double";
    useQR hh_dot_dev
}
Port_case_entries! {
    Port_complex_double complex16_array elpa2_compute_complex;
    Port_bandred_complex_double = bandred_complex_double
        "__elpa2_compute_complex_MOD_bandred_complex_double";
    Port_trans_ev_band_to_full_complex_double = trans_ev_band_to_full_complex_double
        "__elpa2_compute_complex_MOD_trans_ev_band_to_full_complex_double";
    Port_tridiag_band_complex_double = tridiag_band_complex_double
        "__elpa2_compute_complex_MOD_tridiag_band_complex_double";
    Port_trans_ev_tridi_to_band_complex_double = trans_ev_tridi_to_band_complex_double
        "__elpa2_compute_complex_MOD_trans_ev_tridi_to_band_complex_double";
    Port_redist_band_complex_double = redist_band_complex_double
        "__redist_complex_MOD_redist_band_complex_double";
    Port_compute_hh_trafo_complex_openmp_double = compute_hh_trafo_complex_openmp_double
        "__compute_hh_trafo_complex_MOD_compute_hh_trafo_complex_openmp_double";
}

/// How an entry of `Port_entries!` hands a dummy argument on.
macro_rules! Port_actual {
    (integer $Port_value:ident) => {
        *$Port_value
    };
    (logical $Port_value:ident) => {
        *$Port_value != 0
    };
    (success $Port_value:ident) => {
        $Port_value
    };
    (real8 $Port_value:ident) => {
        *$Port_value
    };
    (complex16 $Port_value:ident) => {
        *$Port_value
    };
    (integer_array $Port_value:ident) => {
        $Port_value
    };
    (real8_array $Port_value:ident) => {
        $Port_value
    };
    (complex16_array $Port_value:ident) => {
        $Port_value
    };
}
macro_rules! Port_entries {
    ($(
        $Port_symbol:literal $Port_name:ident = $Port_body:path:
        $([$Port_kind:ident $($Port_argument:ident)+])+;
    )+) => {$(
        Port_entry! {
            $Port_symbol $Port_name $([$Port_kind $($Port_argument)+])+
            { $Port_body($($(Port_actual!($Port_kind $Port_argument)),+),+) }
        }
    )+};
}
Port_entries! {
    "__elpa1_compute_real_MOD_distribute_global_column_double" Port_distribute_global_column_double =
        elpa1_tools_template::distribute_global_column_double:
        [integer obj] [real8_array g_col l_col] [integer noff nlen my_prow np_rows nblk];
    "__elpa2_compute_real_MOD_band_band_real_double" Port_band_band_real_double =
        elpa2_compute_real::band_band_real_double:
        [integer obj na nb nbCol nb2 nb2Col] [real8_array Port_ab ab2 d e] [integer communicator];
    "__elpa2_compute_real_MOD_wy_gen_double" Port_wy_gen_double = elpa2_compute_real::wy_gen_double:
        [integer obj n nb] [real8_array W Port_Y tau mem] [integer lda];
    "__elpa2_compute_real_MOD_wy_left_double" Port_wy_left_double = elpa2_compute_real::wy_left_double:
        [integer obj n m nb] [real8_array A] [integer lda] [real8_array W Port_Y mem] [integer lda2];
    "__elpa2_compute_real_MOD_wy_right_double" Port_wy_right_double = elpa2_compute_real::wy_right_double:
        [integer obj n m nb] [real8_array A] [integer lda] [real8_array W Port_Y mem] [integer lda2];
    "__elpa2_compute_real_MOD_wy_symm_double" Port_wy_symm_double = elpa2_compute_real::wy_symm_double:
        [integer obj n nb] [real8_array A] [integer lda] [real8_array W Port_Y mem mem2] [integer lda2];
    "__elpa1_compute_real_MOD_solve_tridi_double" Port_solve_tridi_double =
        elpa1_compute_real::solve_tridi_double:
        [integer obj na nev] [real8_array d e Port_q] [integer ldq nblk matrixCols mpi_comm_rows mpi_comm_cols]
        [logical useGPU wantDebug] [success success] [integer max_threads];
    "__elpa1_compute_real_MOD_solve_tridi_double_impl" Port_solve_tridi_double_impl =
        elpa1_compute_real::solve_tridi_double_impl:
        [integer obj na nev] [real8_array d e Port_q] [integer ldq nblk matrixCols mpi_comm_rows mpi_comm_cols]
        [logical useGPU wantDebug] [success success] [integer max_threads];
    "__elpa1_compute_real_MOD_merge_systems_double" Port_merge_systems_double =
        elpa1_merge_systems_real_template::merge_systems_double:
        [integer obj na nm] [real8_array d] [real8 e] [real8_array Port_q]
        [integer ldq nqoff nblk matrixCols mpi_comm_rows mpi_comm_cols]
        [integer_array l_col p_col l_col_out p_col_out] [integer npc_0 npc_n] [logical useGPU wantDebug]
        [success success] [integer max_threads];
    "double_hh_trafo_real_generic_double_" Port_double_hh_trafo_real_generic_double =
        real_template::double_hh_trafo_real_generic_double:
        [real8_array Port_q hh] [integer nb nq ldq ldh];
    "single_hh_trafo_complex_generic_double_" Port_single_hh_trafo_complex_generic_double =
        complex_template::single_hh_trafo_complex_generic_double:
        [complex16_array Port_q hh] [integer nb nq ldq];
    "double_hh_trafo_complex_generic_double_" Port_double_hh_trafo_complex_generic_double =
        complex_template::double_hh_trafo_complex_generic_double:
        [complex16_array Port_q hh] [integer nb nq ldq ldh];
    "hh_trafo_complex_kernel_12_2hv_double_" Port_hh_trafo_complex_kernel_12_2hv_double =
        complex_template::hh_trafo_complex_kernel_12_2hv_double:
        [complex16_array Port_q hh] [integer nb ldq ldh] [complex16 s];
    "hh_trafo_complex_kernel_8_2hv_double_" Port_hh_trafo_complex_kernel_8_2hv_double =
        complex_template::hh_trafo_complex_kernel_8_2hv_double:
        [complex16_array Port_q hh] [integer nb ldq ldh] [complex16 s];
    "hh_trafo_complex_kernel_4_2hv_double_" Port_hh_trafo_complex_kernel_4_2hv_double =
        complex_template::hh_trafo_complex_kernel_4_2hv_double:
        [complex16_array Port_q hh] [integer nb ldq ldh] [complex16 s];
    "__elpa1_MOD_solve_tridi" Port_solve_tridi = crate::elpa1::solve_tridi:
        [integer na nev] [real8_array d e Port_q] [integer ldq nblk mpi_comm_rows mpi_comm_cols];
    "__elpa1_MOD_solve_tridi_single_dsteqr" Port_solve_tridi_single_dsteqr =
        crate::elpa1::solve_tridi_single_dsteqr:
        [integer nlen] [real8_array d e Port_q] [integer ldq];
    "__elpa1_MOD_solve_tridi_single_dstedc" Port_solve_tridi_single_dstedc =
        crate::elpa1::solve_tridi_single_dstedc:
        [integer nlen] [real8_array d e Port_q] [integer ldq];
    "__elpa1_MOD_solve_tridi_single_dstegr" Port_solve_tridi_single_dstegr =
        crate::elpa1::solve_tridi_single_dstegr:
        [integer nlen] [real8_array d e Port_q] [integer ldq];
    "__elpa1_MOD_merge_systems" Port_merge_systems = crate::elpa1::merge_systems:
        [integer na nm] [real8_array d] [real8 e] [real8_array Port_q]
        [integer ldq nqoff nblk mpi_comm_rows mpi_comm_cols] [integer_array l_col p_col l_col_out p_col_out]
        [integer npc_0 npc_n];
}

/// The two bisection solvers of the secular equation, whose arrays have n elements.
macro_rules! Port_secular_entries {
    ($($Port_symbol:literal $Port_name:ident = $Port_body:path: $($Port_obj:ident)?;)+) => {$(
        Port_entry! {
            $Port_symbol $Port_name
            [integer $($Port_obj)? n i] [real8_array d z delta] [real8 rho] [real8_array dlam]
            {
                let Port_len = *n as usize;
                let (d, z) = (Port_copy(d, Port_len), Port_copy(z, Port_len));
                let delta = core::slice::from_raw_parts_mut(delta, Port_len);
                $Port_body($(*$Port_obj,)? *n, *i, &d, &z, delta, *rho, &mut *dlam)
            }
        }
    )+};
}
Port_secular_entries! {
    "__elpa1_MOD_solve_secular_equation" Port_solve_secular_equation =
        crate::elpa1::solve_secular_equation: ;
    "__elpa1_compute_real_MOD_solve_secular_equation_double" Port_solve_secular_equation_double =
        elpa1_tools_template::solve_secular_equation_double: obj;
}

#[unsafe(export_name = "__elpa1_MOD_local_index")]
pub unsafe extern "C" fn Port_local_index(
    idx: &i32,
    my_proc: &i32,
    Port_num_procs: &i32,
    nblk: &i32,
    iflag: &i32,
) -> i32 {
    crate::elpa1::local_index(*idx, *my_proc, *Port_num_procs, *nblk, *iflag)
}

// ELPA1 re-exports the same local_index implementation as the 2018 module.
#[unsafe(export_name = "__elpa_utilities_MOD_local_index")]
pub unsafe extern "C" fn Port_utilities_local_index(
    idx: &i32,
    my_proc: &i32,
    num_procs: &i32,
    nblk: &i32,
    iflag: &i32,
) -> i32 {
    Port_local_index(idx, my_proc, num_procs, nblk, iflag)
}

#[unsafe(export_name = "__elpa_utilities_MOD_least_common_multiple")]
pub unsafe extern "C" fn Port_least_common_multiple(a: &i32, b: &i32) -> i32 {
    elpa_utilities::least_common_multiple(*a, *b)
}

/// The two procedures of elpa2_workload, whose last argument has one element more than processes.
macro_rules! Port_workload_entries {
    ($($Port_symbol:literal $Port_name:ident = $Port_body:ident: $($Port_argument:ident)+;)+) => {$(
        Port_entry! {
            $Port_symbol $Port_name [integer $($Port_argument)+ n_pes] [integer_array limits]
            {
                let limits = core::slice::from_raw_parts_mut(limits, *n_pes as usize + 1);
                elpa2_workload::$Port_body($(*$Port_argument,)+ *n_pes, limits)
            }
        }
    )+};
}
Port_workload_entries! {
    "__elpa2_workload_MOD_determine_workload" Port_determine_workload = determine_workload: obj na nb;
    "__elpa2_workload_MOD_divide_band" Port_divide_band = divide_band: obj nblocks_total;
}

Port_entry! {
    "__elpa_utilities_MOD_check_alloc" Port_check_alloc
    [text function_name variable_name] [integer istat] [text errorMessage]
    [length Port_len_function Port_len_variable Port_len_message]
    {
        elpa_utilities::check_alloc(
            Port_text(function_name, Port_len_function),
            Port_text(variable_name, Port_len_variable),
            *istat,
            core::slice::from_raw_parts(errorMessage, Port_len_message),
        )
    }
}
macro_rules! Port_check_entries {
    ($($Port_symbol:literal $Port_name:ident = $Port_body:ident;)+) => {$(
        Port_entry! {
            $Port_symbol $Port_name [text Port_file_name] [integer line] [logical successCUDA] [length Port_len]
            { elpa_utilities::$Port_body(Port_text(Port_file_name, Port_len), *line, *successCUDA != 0) }
        }
    )+};
}
Port_check_entries! {
    "__elpa_utilities_MOD_check_alloc_cuda_f" Port_check_alloc_CUDA_f = check_alloc_CUDA_f;
    "__elpa_utilities_MOD_check_dealloc_cuda_f" Port_check_dealloc_CUDA_f = check_dealloc_CUDA_f;
    "__elpa_utilities_MOD_check_memcpy_cuda_f" Port_check_memcpy_CUDA_f = check_memcpy_CUDA_f;
}
