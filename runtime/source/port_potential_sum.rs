// Diagonal B-grid potentials from source/Set_Vpot.c (T. Ozaki).
// The noncollinear XC-only stores follow this call in Set_Vpot.
use super::super::Set_XC_Grid::Port_xc_grid::spin_limit;
use super::CGlobals;

// Defer each optional product, including the grid address and the flag.
// Adding a zero in place of an absent term can change the sign of zero.
#[inline]
fn ordered_sum(
    hartree: f64,
    xc: f64,
    use_vna: bool,
    use_field: bool,
    vna: impl FnOnce() -> f64,
    field: impl FnOnce() -> f64,
) -> f64 {
    let mut sum = hartree + xc;
    if use_vna {
        sum += vna();
    }
    if use_field {
        sum += field();
    }
    sum
}

pub(super) unsafe fn diagonal() {
    let spinmax = match CGlobals::SpinP_switch {
        spin @ (0 | 1 | 3) => spin_limit(spin),
        // The original else arm uses the supplied bound for any other value.
        other => other,
    };
    for spin in 0..=spinmax as isize {
        for mn in 0..CGlobals::My_NumGridB_AB as isize {
            *(*CGlobals::Vpot_Grid_B.offset(spin)).offset(mn) = value(spin, mn, true);
        }
    }
}

// Both B-grid output and C-grid derivatives use the same ordered products.
// Read optional grids only when the original selects them.
unsafe fn value(spin: isize, mn: isize, b_grid: bool) -> f64 {
    let hartree = if b_grid {
        CGlobals::dVHart_Grid_B
    } else {
        CGlobals::dVHart_Grid
    };
    let xc = if b_grid {
        CGlobals::Vxc_Grid_B
    } else {
        CGlobals::Vxc_Grid
    };
    ordered_sum(
        CGlobals::F_dVHart_flag as f64 * *hartree.offset(mn),
        CGlobals::F_Vxc_flag as f64 * *(*xc.offset(spin)).offset(mn),
        CGlobals::ProExpn_VNA == 0,
        CGlobals::E_Field_switch == 1,
        || {
            let vna = if b_grid {
                CGlobals::VNA_Grid_B
            } else {
                CGlobals::VNA_Grid
            };
            CGlobals::F_VNA_flag as f64 * *vna.offset(mn)
        },
        || {
            let field = if b_grid {
                CGlobals::VEF_Grid_B
            } else {
                CGlobals::VEF_Grid
            };
            CGlobals::F_VEF_flag as f64 * *field.offset(mn)
        },
    )
}

// Each worker visits the local atoms in order. Only the point loop is
// partitioned. The original master or reduction follows the implicit barrier.
pub(crate) unsafe fn worker(
    grid: *mut *mut f64,
    gradients: *mut *mut *mut f64,
    displacement: Option<*mut *mut f64>,
    mut accumulate: impl FnMut(i32, i32, i32, *mut f64),
) {
    use crate::native::{port_array, port_dtime, port_free, port_free_matrix, port_matrix};
    use crate::src::Get_dOrbitals::{Get_dOrbitals_free, Get_dOrbitals_init, Get_dOrbitals_work};
    let count = CGlobals::List_YOUSO[7] as usize;
    let values = port_matrix(4, |_| count);
    let vector = port_array(count);
    let mut work = core::mem::zeroed();
    Get_dOrbitals_init(&raw mut work);
    let mut totals = [0.0; 2];
    let mut last = 0.0;
    let mut lap = |stage: usize, previous: &mut f64| {
        let mut now = 0.0;
        port_dtime(&mut now);
        totals[stage] += now - *previous;
        *previous = now;
    };
    for mc in 1..=CGlobals::Matomnum {
        let gc = *CGlobals::M2G.offset(mc as isize);
        let species = *CGlobals::WhatSpecies.offset(gc as isize);
        let orbitals = *CGlobals::Spe_Total_CNO.offset(species as isize);
        crate::port_openmp::port_barrier();
        port_dtime(&mut last);
        let points = *CGlobals::GridN_Atom.offset(gc as isize);
        crate::port_openmp::port_for_static(0, points as _, 1, |begin, end| {
            for nc in begin..end {
                let [gn, cell, mn] = super::super::Set_XC_Grid::Port_xc_grid::indices(
                    mc as isize,
                    nc as isize,
                    [
                        CGlobals::GridListAtom,
                        CGlobals::CellListAtom,
                        CGlobals::MGridListAtom,
                    ],
                );
                let mut xyz = [0.0; 4];
                super::Get_Grid_XYZ(gn, xyz.as_mut_ptr());
                let world = [1, 2, 3]
                    .map(|j| xyz[j] + *(*CGlobals::atv.offset(cell as isize)).offset(j as isize));
                let [x, y, z] = [0, 1, 2].map(|j| {
                    world[j] - *(*CGlobals::Gxyz.offset(gc as isize)).offset(j as isize + 1)
                });
                if let Some(rows) = displacement {
                    for (j, v) in [x, y, z].into_iter().enumerate() {
                        *(*rows.offset(nc as isize)).offset(j as isize) = v;
                    }
                }
                if CGlobals::Cnt_switch == 0 {
                    Get_dOrbitals_work(species, x, y, z, values, work);
                } else {
                    crate::src::Get_Cnt_dOrbitals::Get_Cnt_dOrbitals(mc, x, y, z, values);
                }
                derivative(grid, nc as i32, mn, orbitals, gradients, values);
            }
        });
        lap(0, &mut last);
        accumulate(mc, gc, orbitals, vector);
        lap(1, &mut last);
    }
    port_free(vector.cast());
    port_free_matrix(values, 4);
    Get_dOrbitals_free(work);
}

// Force3 and Stress3 scale the same local potential. A negative grid index
// has no C-grid point and contributes positive zero to each active plane.
unsafe fn derivative(
    grid: *mut *mut f64,
    nc: i32,
    mnc: i32,
    orbitals: i32,
    gradients: *mut *mut *mut f64,
    values: *mut *mut f64,
) {
    // The orbital routine stores the value in row zero, then x, y and z.
    for k in 0..3 {
        for i in 0..orbitals as isize {
            *(*(*gradients.offset(nc as isize)).offset(i)).offset(k) =
                *(*values.offset(k + 1)).offset(i);
        }
    }
    let mode = CGlobals::SpinP_switch;
    let mn = mnc as isize;
    let store = |spin: isize, v| *(*grid.offset(spin)).offset(nc as isize) = v;
    let diagonal = |spin| if mn < 0 { 0.0 } else { value(spin, mn, false) };
    if mode == 0 || mode == 1 {
        let factor = if mode == 0 { 4.0 } else { 2.0 };
        for spin in 0..=mode as isize {
            store(spin, factor * diagonal(spin));
        }
    } else if mode == 3 {
        let up = diagonal(0);
        let down = diagonal(1);
        let (re, im) = if mn < 0 {
            (0.0, 0.0)
        } else {
            let xc = |spin: isize| *(*CGlobals::Vxc_Grid.offset(spin)).offset(mn);
            (
                CGlobals::F_Vxc_flag as f64 * xc(2),
                (-CGlobals::F_Vxc_flag) as f64 * xc(3),
            )
        };
        store(0, 2.0 * up);
        store(1, 2.0 * down);
        store(2, 4.0 * re);
        store(3, 4.0 * im);
    }
}

#[cfg(test)]
mod tests {
    use super::ordered_sum;

    #[test]
    fn absent_terms_are_neither_read_nor_added() {
        let absent = || -> f64 { panic!("read from an inactive grid") };
        let zero = ordered_sum(-0.0, -0.0, false, false, absent, absent);
        assert_eq!(zero.to_bits(), (-0.0f64).to_bits());
        assert_eq!(ordered_sum(1.0, 2.0, true, false, || 4.0, absent), 7.0);
        assert_eq!(ordered_sum(1.0, 2.0, false, true, absent, || 8.0), 11.0);
    }

    #[test]
    fn cancellation_precedes_the_field() {
        let large = 1.0e20;
        assert_eq!(ordered_sum(large, 1.0, true, true, || -large, || 2.0), 2.0);
    }
}
