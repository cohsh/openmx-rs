// Shared operations of Set_XC_Grid.c in the OpenMX 4.0 CPU release.
use super::{pow, CGlobals, Inverse, XC_EX, XC_PW92C};

type Matrix = *mut *mut f64;
type Samples = [f64; 30];
type Uniform<'a> = (&'a mut [f64; 1], &'a mut [f64; 2]);

// The matrix rows and the samples must enumerate the same 27 neighbours.
fn points(mut visit: impl FnMut(i32, i32, i32, i32)) {
    let mut p = 0;
    for i1 in -1..=1 {
        for j1 in -1..=1 {
            for k1 in -1..=1 {
                visit(p, i1, j1, k1);
                p += 1;
            }
        }
    }
}

// Each pass resets its own flag before the MN loop. Only the first eligible
// interior point builds the inverse, even if earlier densities were nonzero.
pub(super) unsafe fn gather(
    inv_calc_flag: &mut i32,
    Mat: Matrix,
    InvMat: Matrix,
    [i, j, k]: [i32; 3],
    [Ng2, Ng3]: [i32; 2],
    mut sample: impl FnMut(i32, i32),
) {
    if *inv_calc_flag == 0 {
        points(|p, i1, j1, k1| {
            let coordinate = |axis: usize| {
                i1 as f64 * CGlobals::gtv[1][axis]
                    + j1 as f64 * CGlobals::gtv[2][axis]
                    + k1 as f64 * CGlobals::gtv[3][axis]
            };
            let x = coordinate(1);
            let y = coordinate(2);
            let z = coordinate(3);
            let mut q = 0;
            for i2 in 0..=2 {
                let x1 = pow(x, i2 as f64);
                for j2 in 0..=2 {
                    let y1 = pow(y, j2 as f64);
                    for k2 in 0..=2 {
                        let z1 = pow(z, k2 as f64);
                        *(*Mat.offset(p as isize)).offset(q) = x1 * y1 * z1;
                        q += 1;
                    }
                }
            }
        });
        Inverse(26, Mat, InvMat);
        *inv_calc_flag = 1;
    }

    points(|p, i1, j1, k1| {
        let i2 = i + i1;
        let j2 = j + j1;
        let k2 = k + k1;
        let MN2 = i2 * Ng2 * Ng3 + j2 * Ng3 + k2;
        sample(p, MN2);
    });
}

// Rows for the linear terms x, y and z in the original monomial order.
const ROWS: [isize; 3] = [9, 3, 1];

unsafe fn accumulate(
    InvMat: Matrix,
    p: isize,
    (up, dn): (&Samples, &Samples),
    (mut sum0, mut sum1): (f64, f64),
) -> (f64, f64) {
    for q in 0..27 {
        sum0 += *(*InvMat.offset(p)).offset(q as isize) * up[q];
        sum1 += *(*InvMat.offset(p)).offset(q as isize) * dn[q];
    }
    (sum0, sum1)
}

pub(super) unsafe fn gradient(
    InvMat: Matrix,
    fden0: &Samples,
    fden1: &Samples,
    dDen_Grid: *mut *mut *mut f64,
    MN: i32,
) {
    for (axis, p) in ROWS.into_iter().enumerate() {
        let (sum0, sum1) = accumulate(InvMat, p, (fden0, fden1), (0.0, 0.0));
        *(*(*dDen_Grid).add(axis)).offset(MN as isize) = sum0;
        *(*(*dDen_Grid.add(1)).add(axis)).offset(MN as isize) = sum1;
    }
}

pub(super) unsafe fn divergence(
    inv_calc_flag: &mut i32,
    Mat: Matrix,
    InvMat: Matrix,
    point: [i32; 3],
    extents: [i32; 2],
    dEXC_dGD: *mut *mut *mut f64,
    mut fields: [[&mut Samples; 3]; 2],
) -> (f64, f64) {
    // Set_XC_Grid.c 949–955 reads x, y, z for spin up, then for spin down.
    gather(inv_calc_flag, Mat, InvMat, point, extents, |p, MN2| {
        for (spin, axes) in fields.iter_mut().enumerate() {
            for (axis, row) in axes.iter_mut().enumerate() {
                row[p as usize] = *(*(*dEXC_dGD.add(spin)).add(axis)).offset(MN2 as isize);
            }
        }
    });

    // Carry both running sums across axes, including the rounding of each addition.
    let [up, dn] = fields;
    let mut sums = (0.0, 0.0);
    for (p, (up, dn)) in ROWS.into_iter().zip(up.into_iter().zip(dn)) {
        sums = accumulate(InvMat, p, (up, dn), sums);
    }
    sums
}

// Set_XC_Grid.c 532–616. Retain the worker's private arrays. XC_PW92C can
// change ED, so form both exchange arguments only after it returns.
pub(super) unsafe fn lsda_pw(
    SCF_iter: i32,
    XC_P_switch: i32,
    ED: &mut [f64; 2],
    (Ec_unif, Vc_unif): Uniform<'_>,
    (Ex_unif, Vx_unif): Uniform<'_>,
    (Exc, Vxc): (&mut [f64; 2], &mut [f64; 2]),
    (Vxc0, Vxc1, MN): (*mut f64, *mut f64, i32),
) {
    if !matches!(XC_P_switch, 0..=2) {
        return;
    }
    XC_PW92C(
        SCF_iter,
        ED.as_mut_ptr(),
        Ec_unif.as_mut_ptr(),
        Vc_unif.as_mut_ptr(),
    );
    // Mode 1 initializes both output planes before adding exchange. They
    // may alias. Modes 0 and 2 use the local Vxc until the final stores.
    let output = [Vxc0.offset(MN as isize), Vxc1.offset(MN as isize)];
    let energy = XC_P_switch != 1;
    let potentials = if energy {
        let base = Vxc.as_mut_ptr();
        [base, base.add(1)]
    } else {
        output
    };
    *potentials[0] = Vc_unif[0];
    *potentials[1] = Vc_unif[1];
    if energy {
        Exc[0] = Ec_unif[0];
    }
    let charge_only = matches!(CGlobals::dc_Type, 3 | 4) && SCF_iter > 1;
    for spin in 0..2 {
        let density = if charge_only {
            ED[0] + ED[1]
        } else {
            2.0 * ED[spin]
        };
        XC_EX(
            1,
            density,
            ED.as_mut_ptr(),
            Ex_unif.as_mut_ptr(),
            Vx_unif.as_mut_ptr(),
        );
        *potentials[spin] += Vx_unif[0];
        if energy {
            let weight = if charge_only {
                2.0 * ((ED[0] + ED[1]) / 2.0)
            } else {
                2.0 * ED[spin]
            };
            let term = weight * Ex_unif[0];
            if spin == 0 {
                Exc[1] = term;
            } else {
                Exc[1] += term;
            }
        }
    }
    if energy {
        Exc[1] = 0.5 * Exc[1] / (ED[0] + ED[1]);
        for spin in 0..2 {
            let value = Exc[0] + Exc[1];
            *output[spin] = if XC_P_switch == 2 {
                value - Vxc[spin]
            } else {
                value
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::divergence;

    #[test]
    fn divergence_keeps_the_six_rows_and_carries_both_sums() {
        // An already prepared inverse selects the first and last neighbours.
        // The up-spin unit term survives only if x cancels y before adding it.
        let mut inverse = [[0.0; 27]; 27];
        inverse[9][0] = 1.0;
        inverse[3][0] = 1.0;
        inverse[3][1] = 1.0;
        inverse[1][26] = 1.0;
        let mut matrix = inverse.each_mut().map(|row| row.as_mut_ptr());
        let mut fields = [[[0.0; 27]; 3]; 2];
        fields[0][0][0] = 1.0e16;
        fields[0][1][0] = -1.0e16;
        fields[0][1][1] = 1.0;
        fields[0][2][26] = 2.0;
        fields[1][0][0] = 4.0;
        fields[1][1][0] = 8.0;
        fields[1][1][1] = 16.0;
        fields[1][2][26] = 32.0;
        let mut rows = fields
            .each_mut()
            .map(|axes| axes.each_mut().map(|row| row.as_mut_ptr()));
        let mut planes = rows.each_mut().map(|axes| axes.as_mut_ptr());
        let mut samples = [[[-1.0; 30]; 3]; 2];
        let mut ready = 1;
        let sums = unsafe {
            divergence(
                &mut ready,
                core::ptr::null_mut(),
                matrix.as_mut_ptr(),
                [1, 1, 1],
                [3, 3],
                planes.as_mut_ptr(),
                samples.each_mut().map(|axes| axes.each_mut()),
            )
        };
        assert_eq!(sums, (3.0, 60.0));
        for (row, source) in samples.iter().flatten().zip(fields.iter().flatten()) {
            assert_eq!(&row[..27], source);
            assert_eq!(row[27..], [-1.0; 3]);
        }
    }
}
