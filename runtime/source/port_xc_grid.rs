// Set_XC_Grid.c:1034-1086 uses the angles and off-diagonal potential
// together. truncation.c:3258-3284 allocates only two slots for
// collinear densities and potentials.
pub(crate) struct Components {
    pub(crate) transverse: bool,
}

pub(crate) fn components(SpinP_switch: i32, XC_P_switch: i32) -> Components {
    Components {
        transverse: SpinP_switch == 3 && matches!(XC_P_switch, 1 | 2),
    }
}

impl Components {
    // Defer the entire pointer expression, including its offset. A null
    // argument denotes an unused C parameter and supplies no grid values.
    pub(crate) fn optional(&self, read: impl FnOnce() -> *mut f64) -> *mut f64 {
        if self.transverse {
            read()
        } else {
            core::ptr::null_mut()
        }
    }
}

type Gradient = *mut *mut *mut f64;

// Read only allocated slots. The CPU pressure derivative supplies gradients
// instead of potential planes, even when the spin is noncollinear.
pub(crate) unsafe fn apply(iteration: i32, mode: i32, gradients: Option<(Gradient, Gradient)>) {
    use super::CGlobals;
    use core::ptr::null_mut;
    let active = components(CGlobals::SpinP_switch, mode);
    let planes = |grid: *mut *mut f64| {
        [
            *grid,
            *grid.add(1),
            active.optional(|| *grid.add(2)),
            active.optional(|| *grid.add(3)),
        ]
    };
    let [d0, d1, d2, d3] = planes(CGlobals::Density_Grid_D);
    let [v0, v1, v2, v3] = if gradients.is_some() {
        [null_mut(); 4]
    } else {
        planes(CGlobals::Vxc_Grid_D)
    };
    let (exc, density) = gradients.unwrap_or((null_mut(), null_mut()));
    super::Set_XC_Grid(
        iteration,
        mode,
        CGlobals::XC_switch,
        d0,
        d1,
        d2,
        d3,
        v0,
        v1,
        v2,
        v3,
        exc,
        density,
    );
}

// Read corresponding entries of the caller's parallel index tables.
pub(crate) unsafe fn indices<const N: usize>(
    row: isize,
    slot: isize,
    tables: [*mut *mut i32; N],
) -> [i32; N] {
    tables.map(|table| *(*table.offset(row)).offset(slot))
}

// The D grid has two layers of halo cells on each face. Both the potential
// and the stress derivative transfer use the same local receive order.
unsafe fn interior(rank: i32, mut store: impl FnMut(isize, isize)) {
    use super::CGlobals;
    let [n1, n2, n3] = [1, 2, 3]
        .map(|axis| CGlobals::Max_Grid_Index_D[axis] - CGlobals::Min_Grid_Index_D[axis] + 1);
    for n in 0..*CGlobals::Num_Rcv_Grid_B2D.offset(rank as isize) {
        let [dn, bn] = indices(
            rank as isize,
            n as isize,
            [CGlobals::Index_Rcv_Grid_B2D, CGlobals::Index_Snd_Grid_B2D],
        );
        let i = dn / (n2 * n3);
        let j = (dn - i * n2 * n3) / n3;
        let k = dn - i * n2 * n3 - j * n3;
        if i > 1 && i < n1 - 2 && j > 1 && j < n2 - 2 && k > 1 && k < n3 - 2 {
            store(bn as isize, dn as isize);
        }
    }
}

// Upper channel index in the two energy sums, also for noncollinear spin.
pub(crate) fn spin_limit(spin: i32) -> i32 {
    i32::from(matches!(spin, 1 | 3))
}

pub(crate) unsafe fn potential(iteration: i32, mode: i32, rank: i32) {
    apply(iteration, mode, None);
    use super::CGlobals;
    interior(rank, |bn, dn| {
        for spin in 0..=CGlobals::SpinP_switch as isize {
            let src = (*CGlobals::Vxc_Grid_D.offset(spin)).offset(dn);
            // Energy-density calls may leave transverse planes unwritten.
            // Copy their storage without evaluating a possibly unset double.
            src.copy_to((*CGlobals::Vxc_Grid_B.offset(spin)).offset(bn), 1);
        }
    });
}

pub(crate) unsafe fn copy_gradients(rank: i32, spin: i32, fields: [(Gradient, Gradient); 2]) {
    interior(rank, |bn, dn| {
        for (dst, src) in fields {
            for axis in 0..3 {
                let row = |table: Gradient| *(*table.offset(spin as isize)).offset(axis);
                *row(dst).offset(bn) = *row(src).offset(dn);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{components, spin_limit};

    #[test]
    fn energy_uses_only_the_diagonal_channels() {
        assert_eq!([0, 1, 3].map(spin_limit), [0, 1, 1]);
    }

    #[test]
    fn unused_slots_are_never_evaluated() {
        for spin in [0, 1, 3] {
            for mode in 0..=3 {
                let grid = components(spin, mode);
                if [(3, 1), (3, 2)].contains(&(spin, mode)) {
                    let mut value = 1.25;
                    let ptr = &raw mut value;
                    assert_eq!(grid.optional(|| ptr), ptr);
                } else {
                    assert!(grid.optional(|| panic!("unused grid slot")).is_null());
                }
            }
        }
    }
}
