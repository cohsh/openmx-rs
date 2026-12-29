//! Bundled ELPA mod_single_hh_trafo_real.F90, see the ELPA terms in NOTICE.md.
//! Copyright: the original ELPA consortium; see the original COPYING.
#![allow(non_snake_case, clippy::assign_op_pattern, clippy::missing_safety_doc)]
use crate::port_elpa::*;
pub mod single_hh_trafo_real {
    use super::*;
    pub unsafe fn single_hh_trafo_real_cpu_openmp_double(
        q: *mut f64,
        hh: *const f64,
        nb: i32,
        nq: i32,
        ldq: i32,
    ) {
        let mut v = Port_zeros::<f64>(&[nq]);
        for Port_r in 1..=nq {
            v[(Port_r - 1) as usize] = Port_f2!(q,ldq;Port_r,1);
        }
        for i in 2..=nb {
            for Port_r in 1..=nq {
                v[(Port_r - 1) as usize] = v[(Port_r - 1) as usize]
                    + Port_f2!(q,ldq;Port_r,i) * *hh.offset((i - 1) as isize);
            }
        }
        for Port_r in 1..=nq {
            v[(Port_r - 1) as usize] = v[(Port_r - 1) as usize] * *hh;
        }
        for Port_r in 1..=nq {
            Port_f2!(q,ldq;Port_r,1) = Port_f2!(q,ldq;Port_r,1) - v[(Port_r - 1) as usize];
        }
        for i in 2..=nb {
            for Port_r in 1..=nq {
                Port_f2!(q,ldq;Port_r,i) = Port_f2!(q,ldq;Port_r,i)
                    - v[(Port_r - 1) as usize] * *hh.offset((i - 1) as isize);
            }
        }
    }
}
