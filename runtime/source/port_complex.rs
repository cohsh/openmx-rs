//! C99 `double complex` arithmetic of the original C units.
//!
//! The translation converts each complex operation of an
//! original unit into a call of one helper here on the layout-identical OpenMX
//! `dcomplex`. Each helper has the value of the original build's code (GCC C
//! front end and -O2 lowering, C99 rules, no FMA contraction): a real operand
//! stays real (C99 Annex G), sums and differences are componentwise, and a
//! product with a NaN part is recomputed by libgcc's `__muldc3`.
#![deny(unsafe_op_in_unsafe_fn)]

/// OpenMX `dcomplex` (two binary64 fields), the C ABI of `double complex`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Port_dcomplex {
    pub r: f64,
    pub i: f64,
}

unsafe extern "C" {
    /// libgcc's C99 Annex G product, called by the original's lowered code.
    fn __muldc3(a: f64, b: f64, c: f64, d: f64) -> Port_dcomplex;
}

/// A real value converted to complex, (x, +0.0), and `I`, (0.0, 1.0).
#[no_mangle]
pub extern "C" fn Port_c(r: f64, i: f64) -> Port_dcomplex {
    Port_dcomplex { r, i }
}
/// complex + complex.
#[no_mangle]
pub extern "C" fn Port_cadd(a: Port_dcomplex, b: Port_dcomplex) -> Port_dcomplex {
    Port_dcomplex {
        r: a.r + b.r,
        i: a.i + b.i,
    }
}
/// complex - complex.
#[no_mangle]
pub extern "C" fn Port_csub(a: Port_dcomplex, b: Port_dcomplex) -> Port_dcomplex {
    Port_dcomplex {
        r: a.r - b.r,
        i: a.i - b.i,
    }
}
/// Use `__muldc3` if either component of the direct complex product is NaN.
#[no_mangle]
pub extern "C" fn Port_cmul(a: Port_dcomplex, b: Port_dcomplex) -> Port_dcomplex {
    let r = a.r * b.r - a.i * b.i;
    let i = a.r * b.i + a.i * b.r;
    if r.is_nan() || i.is_nan() {
        // SAFETY: a pure libgcc function of four values.
        unsafe { __muldc3(a.r, a.i, b.r, b.i) }
    } else {
        Port_dcomplex { r, i }
    }
}
/// real + complex.
#[no_mangle]
pub extern "C" fn Port_rcadd(x: f64, a: Port_dcomplex) -> Port_dcomplex {
    Port_dcomplex { r: x + a.r, i: a.i }
}
/// real - complex: the imaginary part is negated, not subtracted from zero.
#[no_mangle]
pub extern "C" fn Port_rcsub(x: f64, a: Port_dcomplex) -> Port_dcomplex {
    Port_dcomplex {
        r: x - a.r,
        i: -a.i,
    }
}
/// real * complex.
#[no_mangle]
pub extern "C" fn Port_rcmul(x: f64, a: Port_dcomplex) -> Port_dcomplex {
    Port_dcomplex {
        r: x * a.r,
        i: x * a.i,
    }
}
/// complex + real.
#[no_mangle]
pub extern "C" fn Port_cradd(a: Port_dcomplex, x: f64) -> Port_dcomplex {
    Port_dcomplex { r: a.r + x, i: a.i }
}
/// complex - real.
#[no_mangle]
pub extern "C" fn Port_crsub(a: Port_dcomplex, x: f64) -> Port_dcomplex {
    Port_dcomplex { r: a.r - x, i: a.i }
}
/// complex * real.
#[no_mangle]
pub extern "C" fn Port_crmul(a: Port_dcomplex, x: f64) -> Port_dcomplex {
    Port_dcomplex {
        r: a.r * x,
        i: a.i * x,
    }
}
/// complex / real.
#[no_mangle]
pub extern "C" fn Port_crdiv(a: Port_dcomplex, x: f64) -> Port_dcomplex {
    Port_dcomplex {
        r: a.r / x,
        i: a.i / x,
    }
}
/// Unary minus.
#[no_mangle]
pub extern "C" fn Port_cneg(a: Port_dcomplex) -> Port_dcomplex {
    Port_dcomplex { r: -a.r, i: -a.i }
}
/// `conj`.
#[no_mangle]
pub extern "C" fn Port_conj(a: Port_dcomplex) -> Port_dcomplex {
    Port_dcomplex { r: a.r, i: -a.i }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bits(a: Port_dcomplex) -> (u64, u64) {
        (a.r.to_bits(), a.i.to_bits())
    }
    #[test]
    fn mixed_operands_keep_zero_signs() {
        // r - c negates the imaginary part: -(+0.0) is -0.0, 0.0 - 0.0 is +0.0.
        assert_eq!(
            bits(Port_rcsub(1.0, Port_c(2.0, 0.0))),
            ((-1.0f64).to_bits(), (-0.0f64).to_bits())
        );
        // r + c keeps the imaginary part, even -0.0.
        assert_eq!(
            bits(Port_rcadd(1.0, Port_c(2.0, -0.0))),
            (3.0f64.to_bits(), (-0.0f64).to_bits())
        );
        // c * r scales both parts; the product with the complex (r, +0.0) does not.
        assert_eq!(
            bits(Port_crmul(Port_c(1.0, -1.0), -0.0)),
            ((-0.0f64).to_bits(), 0.0f64.to_bits())
        );
        let general = Port_cmul(Port_c(1.0, -1.0), Port_c(-0.0, 0.0));
        assert_eq!(bits(general), (0.0f64.to_bits(), 0.0f64.to_bits()));
    }
    #[test]
    fn products_with_nan_parts_use_libgcc() {
        // Direct multiplication yields two NaNs for (inf, NaN) * (1, 0). C99 recovers the real infinity.
        let p = Port_cmul(Port_c(f64::INFINITY, f64::NAN), Port_c(1.0, 0.0));
        assert_eq!(p.r, f64::INFINITY);
        let n = Port_cmul(Port_c(1.5, -2.0), Port_c(0.25, 4.0));
        assert_eq!(
            bits(n),
            (
                (1.5f64 * 0.25 - -2.0 * 4.0).to_bits(),
                (1.5f64 * 4.0 + -2.0 * 0.25).to_bits()
            )
        );
    }
}
