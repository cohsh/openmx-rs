//! Optional test entry with the symbol and the GNU Fortran ABI of the original
//! elpa_utilities module function, for the function-level comparison
//! (tests/Port_unit_harness.c). It contains no numerical body.

/// # Safety
/// Every argument points to a live initialized Fortran INTEGER; iLocal and
/// jLocal are writable.
#[allow(clippy::too_many_arguments)]
#[unsafe(export_name = "__elpa_utilities_MOD_map_global_array_index_to_local_index")]
pub unsafe extern "C" fn Port_map_global_array_index_to_local_index(
    iGLobal: *const i32,
    jGlobal: *const i32,
    iLocal: *mut i32,
    jLocal: *mut i32,
    nblk: *const i32,
    np_rows: *const i32,
    np_cols: *const i32,
    my_prow: *const i32,
    my_pcol: *const i32,
) -> i32 {
    // GNU Fortran LOGICAL(4): .true. is 1, .false. is 0.
    super::map_global_array_index_to_local_index(
        *iGLobal,
        *jGlobal,
        &mut *iLocal,
        &mut *jLocal,
        *nblk,
        *np_rows,
        *np_cols,
        *my_prow,
        *my_pcol,
    ) as i32
}
