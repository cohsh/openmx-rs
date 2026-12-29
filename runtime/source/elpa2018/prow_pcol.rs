//! Bundled ELPA prow_pcol.F90 (included by the elpa_utilities module),
//! see the ELPA terms in NOTICE.md. Copyright: the original ELPA consortium; see the
//! original COPYING.
#![allow(clippy::let_and_return)] // Keep the Fortran RESULT names.

/// Process owning a row or column given its zero-based offset.
pub(crate) fn port_block_owner(port_offset: i32, nblk: i32, port_np: i32) -> i32 {
    (port_offset / nblk) % port_np
}

/// Processor col for global col number.
pub fn pcol(global_col: i32, nblk: i32, np_cols: i32) -> i32 {
    let local_col = port_block_owner(global_col - 1, nblk, np_cols);
    local_col
}

/// Processor row for global row number.
pub fn prow(global_row: i32, nblk: i32, np_rows: i32) -> i32 {
    let local_row = port_block_owner(global_row - 1, nblk, np_rows);
    local_row
}
