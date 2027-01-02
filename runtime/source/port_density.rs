// The force and stress derivatives use the same spin, atom, neighbour and
// contracted-orbital layout. Atom zero owns a single one-by-one block.
use super::CGlobals;
use crate::native::{
    port_array, port_counts, port_free, port_free_counts, port_free_matrix, port_matrix,
};

type Blocks = *mut *mut *mut *mut *mut f64;
type Counts = [*mut i32; 2];

unsafe fn width(global: isize) -> i32 {
    let species = *CGlobals::WhatSpecies.offset(global) as isize;
    *CGlobals::Spe_Total_CNO.offset(species)
}

unsafe fn atom(mc: isize) -> (isize, i32, isize) {
    let (gc, rows) = if mc == 0 {
        (0, 1)
    } else {
        let gc = *CGlobals::F_M2G.offset(mc) as isize;
        (gc, width(gc))
    };
    (gc, rows, *CGlobals::FNAN.offset(gc) as isize + 1)
}

type Exchange = (Blocks, Counts, i32);

pub(crate) unsafe fn setup(
    ranks: i32,
    constrained: impl FnOnce(i32) -> bool,
) -> (Exchange, Exchange) {
    let real = allocate(CGlobals::SpinP_switch, ranks);
    let imag = if imaginary(constrained) {
        allocate(1, ranks)
    } else {
        (core::ptr::null_mut(), [core::ptr::null_mut(); 2], 0)
    };
    (real, imag)
}

unsafe fn allocate(last: i32, ranks: i32) -> Exchange {
    let channels = last as isize + 1;
    let count = (CGlobals::Matomnum + CGlobals::MatomnumF) as isize + 1;
    let data: Blocks = port_array(channels as usize);
    let mut size = 0;
    for k in 0..channels {
        *data.offset(k) = port_array(count as usize);
        let atoms = *data.offset(k);
        *CGlobals::FNAN = 0;
        for mc in 0..count {
            let (gc, rows, n) = atom(mc);
            *atoms.offset(mc) = port_array(n as usize);
            let neighbors = *atoms.offset(mc);
            for h in 0..n {
                let cols = if mc == 0 {
                    1
                } else {
                    width(*(*CGlobals::natn.offset(gc)).offset(h) as isize)
                };
                *neighbors.offset(h) = port_matrix(rows, |_| cols as usize);
                size += rows * cols;
            }
        }
    }
    (data, port_counts(ranks), size)
}

unsafe fn release(data: Blocks, last: i32, counts: Counts) {
    for k in 0..=last as isize {
        *CGlobals::FNAN = 0;
        let atoms = *data.offset(k);
        for mc in 0..=(CGlobals::Matomnum + CGlobals::MatomnumF) as isize {
            let (_, rows, n) = atom(mc);
            let neighbors = *atoms.offset(mc);
            for h in 0..n {
                port_free_matrix(*neighbors.offset(h), rows);
            }
            port_free(neighbors.cast());
        }
        port_free(atoms.cast());
    }
    port_free(data.cast());
    port_free_counts(counts);
}

// Force accepts all positive constraint modes, Stress only mode one.
pub(crate) unsafe fn imaginary(constrained: impl FnOnce(i32) -> bool) -> bool {
    CGlobals::SO_switch == 1
        || CGlobals::Hub_U_switch == 1 && CGlobals::SpinP_switch == 3
        || constrained(CGlobals::Constraint_NCS_switch)
        || CGlobals::Zeeman_NCS_switch == 1
        || CGlobals::Zeeman_NCO_switch == 1
}

pub(crate) unsafe fn finish(
    real: (Blocks, Counts),
    imag: impl FnOnce() -> (Blocks, Counts),
    constrained: impl FnOnce(i32) -> bool,
    start: f64,
) -> f64 {
    release(real.0, CGlobals::SpinP_switch, real.1);
    if imaginary(constrained) {
        let (data, counts) = imag();
        release(data, 1, counts);
    }
    crate::native::port_elapsed_after_barrier(CGlobals::mpi_comm_level1.cast(), start)
}
