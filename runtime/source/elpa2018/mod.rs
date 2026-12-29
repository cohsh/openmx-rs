//! Original bundled ELPA-2018 source units: the real and complex two-stage solvers.
#![allow(
    dead_code,
    unused_imports,
    private_interfaces,
    clippy::needless_range_loop,
    clippy::ptr_offset_with_cast,
    clippy::assign_op_pattern,
    clippy::manual_div_ceil,
    clippy::useless_vec,
    clippy::collapsible_if,
    // Original loop bounds such as `do ns = 0, nqcols1-1` stay `<= n - 1`.
    clippy::int_plus_one
)]
// What both stages use, and the tridiagonal solver of one stage.
pub mod aligned_mem;
pub mod elpa1_compute_complex;
pub mod elpa1_compute_real;
pub mod elpa1_merge_systems_real_template;
pub mod elpa1_solve_tridi_real_template;
pub mod elpa1_tools_template;
pub mod elpa_reduce_add_vectors;
pub mod elpa_transpose_vectors;
pub mod elpa_utilities;
pub mod fortran_constants;
pub mod map_global_to_local;
pub mod mod_precision;
pub mod precision_kinds;
pub mod prow_pcol;

// The entries for tests/Port_elpa_units.c.
#[cfg(feature = "port-test-probes")]
pub mod Port_test_probe;

// The two-stage solver.
pub mod complex_template;
pub mod compute_hh_trafo;
pub mod elpa2_bandred_template;
pub mod elpa2_compute_complex;
pub mod elpa2_compute_real;
pub mod elpa2_determine_workload;
pub mod elpa2_herm_matrix_allreduce_complex_template;
pub mod elpa2_symm_matrix_allreduce_real_template;
pub mod elpa2_trans_ev_band_to_full_template;
pub mod elpa2_trans_ev_tridi_to_band_template;
pub mod elpa2_tridiag_band_template;
pub mod elpa_solve_evp_complex_2stage_double_impl;
pub mod elpa_solve_evp_real_2stage_double_impl;
pub mod mod_single_hh_trafo_real;
pub mod pack_unpack_cpu;
pub mod real_template;
pub mod redist_band;
pub mod simple_template_real;
