//! Bundled ELPA map_global_to_local.F90 (included by the elpa_utilities
//! module), see the ELPA terms in NOTICE.md. Copyright: the original ELPA consortium; see the
//! original COPYING. OpenMX's own calls never reach it.
use super::prow_pcol::{pcol, prow};

/// Local indices of a global matrix element, when this process owns it.
#[allow(clippy::too_many_arguments)]
pub fn map_global_array_index_to_local_index(
    iGLobal: i32,
    jGlobal: i32,
    iLocal: &mut i32,
    jLocal: &mut i32,
    nblk: i32,
    np_rows: i32,
    np_cols: i32,
    my_prow: i32,
    my_pcol: i32,
) -> bool {
    let mut possible = true;
    *iLocal = 0;
    *jLocal = 0;

    let pi = prow(iGLobal, nblk, np_rows);

    if my_prow != pi {
        possible = false;
        return possible;
    }

    let pj = pcol(jGlobal, nblk, np_cols);

    if my_pcol != pj {
        possible = false;
        return possible;
    }
    let li = (iGLobal - 1) / (np_rows * nblk); // block number for rows
    let lj = (jGlobal - 1) / (np_cols * nblk); // block number for columns

    let xi = ((iGLobal - 1) % nblk) + 1; // offset in block li
    let xj = ((jGlobal - 1) % nblk) + 1; // offset in block lj

    *iLocal = li * nblk + xi;
    *jLocal = lj * nblk + xj;
    possible
}

// Rust-only optional test entry.
#[cfg(feature = "port-test-probes")]
pub mod port_test_probe;
