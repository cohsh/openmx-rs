// Original notice from source/elpa-2018.05.001/precision_kinds.F90:

//! Original source/elpa-2018.05.001/precision_kinds.F90 (ELPA).
//! Rust-only profile namespaces represent the original include instantiations. A
//! namespace also holds the names that precision_macros.h gives a template of its case.
// Keep the original 0.0_rk and 1.0_rk kind selection even when it is f64.
#![allow(clippy::unnecessary_cast)]
use super::mod_precision::precision;
use crate::port_elpa::PortPair;

/// `#if REALCASE == 1` and `#if COMPLEXCASE == 1` of an original template. The block of the
/// case that the template is instantiated for takes the place of the call, without its braces.
macro_rules! Port_case {
    (REALCASE, { $($Port_real:tt)* }, { $($Port_complex:tt)* }) => { $($Port_real)* };
    (COMPLEXCASE, { $($Port_real:tt)* }, { $($Port_complex:tt)* }) => { $($Port_complex)* };
}
pub(crate) use Port_case;

/// `x` of REALCASE and `conjg(x)` of COMPLEXCASE; also the first factor of a `dot_product`.
macro_rules! Port_case_conjg {
    (REALCASE, $Port_x:expr) => {
        $Port_x
    };
    (COMPLEXCASE, $Port_x:expr) => {
        Port_conjg($Port_x)
    };
}
pub(crate) use Port_case_conjg;

/// A text of an original template that has `MATH_DATATYPE` between two parts.
macro_rules! Port_case_text {
    (REALCASE, $Port_before:expr, $Port_after:expr) => {
        concat!($Port_before, "real", $Port_after)
    };
    (COMPLEXCASE, $Port_before:expr, $Port_after:expr) => {
        concat!($Port_before, "complex", $Port_after)
    };
}
pub(crate) use Port_case_text;

/// The vector templates are included by the elpa1_compute compilation unit.
macro_rules! Port_vector_allocation {
    ($Port_CASE:ident, $Port_line:literal) => {
        $crate::port_elpa::Port_allocate_at(
            $crate::elpa2018::precision_kinds::Port_case_text!(
                $Port_CASE,
                "./elpa-2018.05.001/elpa1_compute_",
                ".F90"
            ),
            $Port_line,
        )
    };
}
pub(crate) use Port_vector_allocation;

pub(crate) struct Port_real_kind<const Port_kind: i32>;
pub(crate) struct Port_complex_kind<const Port_kind: i32>;
pub(crate) trait Port_kind_type {
    type Port_value;
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Port_complex32 {
    pub r: f32,
    pub i: f32,
}
impl core::ops::Neg for Port_complex32 {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            r: -self.r,
            i: -self.i,
        }
    }
}

impl Port_kind_type for Port_real_kind<{ precision::rk8 }> {
    type Port_value = f64;
}
impl Port_kind_type for Port_real_kind<{ precision::rk4 }> {
    type Port_value = f32;
}
impl Port_kind_type for Port_complex_kind<{ precision::ck8 }> {
    type Port_value = PortPair;
}
impl Port_kind_type for Port_complex_kind<{ precision::ck4 }> {
    type Port_value = Port_complex32;
}

pub(crate) mod Port_real_double {
    use super::*;
    pub const rk: i32 = precision::C_DOUBLE;
    pub const rck: i32 = precision::C_DOUBLE;
    pub type Port_rk = <Port_real_kind<rk> as Port_kind_type>::Port_value;
    pub type Port_rck = <Port_real_kind<rck> as Port_kind_type>::Port_value;
    pub const ZERO: Port_rck = 0.0 as Port_rk;
    pub const ONE: Port_rck = 1.0 as Port_rk;
    // precision_macros.h with REALCASE and DOUBLE_PRECISION.
    pub const BLAS_TRANS_OR_CONJ: &[u8; 1] = b"T";
    pub const THRESHOLD: Port_rk = 1e-11;
    pub(crate) use crate::port_elpa::{
        dgemv_ as PRECISION_GEMV, dgeqrf_ as PRECISION_GEQRF, dsymm_ as PRECISION_SYMM,
        dsymv_ as PRECISION_SYMV, dsyr2_ as PRECISION_SYR2, dsyr2k_ as PRECISION_SYR2K,
        dsyrk_ as PRECISION_SYRK, dtrmm_ as PRECISION_TRMM, dtrmv_ as PRECISION_TRMV,
        Port_dgemm as PRECISION_GEMM, MPI_REAL8 as MPI_MATH_DATATYPE_PRECISION,
        MPI_REAL8 as MPI_MATH_DATATYPE_PRECISION_EXPL, MPI_REAL8 as MPI_REAL_PRECISION,
    };
    // The matrix with elements of Port_rck.
    pub(crate) use crate::port_elpa::PortMatrix as Port_matrix;
}

pub(crate) mod Port_real_single {
    use super::*;
    pub const rk: i32 = precision::C_FLOAT;
    pub const rck: i32 = precision::C_FLOAT;
    pub type Port_rk = <Port_real_kind<rk> as Port_kind_type>::Port_value;
    pub type Port_rck = <Port_real_kind<rck> as Port_kind_type>::Port_value;
    pub const ZERO: Port_rck = 0.0 as Port_rk;
    pub const ONE: Port_rck = 1.0 as Port_rk;
}

pub(crate) mod Port_complex_double {
    use super::*;
    pub const rk: i32 = precision::C_DOUBLE;
    pub const ck: i32 = precision::C_DOUBLE_COMPLEX;
    pub const rck: i32 = precision::C_DOUBLE_COMPLEX;
    pub type Port_rk = <Port_real_kind<rk> as Port_kind_type>::Port_value;
    pub type Port_ck = <Port_complex_kind<ck> as Port_kind_type>::Port_value;
    pub type Port_rck = <Port_complex_kind<rck> as Port_kind_type>::Port_value;
    pub const ZERO: Port_rck = PortPair {
        r: 0.0 as Port_rk,
        i: 0.0 as Port_rk,
    };
    pub const ONE: Port_rck = PortPair {
        r: 1.0 as Port_rk,
        i: 0.0 as Port_rk,
    };
    // precision_macros.h with COMPLEXCASE and DOUBLE_PRECISION.
    pub const BLAS_TRANS_OR_CONJ: &[u8; 1] = b"C";
    pub const THRESHOLD: Port_rk = 1e-11;
    pub(crate) use crate::port_elpa::{
        zgemv_ as PRECISION_GEMV, zhemv_ as PRECISION_HEMV, zher2_ as PRECISION_HER2,
        zherk_ as PRECISION_HERK, ztrmm_ as PRECISION_TRMM, ztrmv_ as PRECISION_TRMV,
        Port_zgemm as PRECISION_GEMM, MPI_COMPLEX16 as MPI_MATH_DATATYPE_PRECISION_EXPL,
        MPI_DOUBLE_COMPLEX as MPI_COMPLEX_PRECISION,
        MPI_DOUBLE_COMPLEX as MPI_MATH_DATATYPE_PRECISION,
    };
    // The matrix with elements of Port_rck.
    pub(crate) use crate::port_elpa::PortZMatrix as Port_matrix;
}

pub(crate) mod Port_complex_single {
    use super::*;
    pub const rk: i32 = precision::C_FLOAT;
    pub const ck: i32 = precision::C_FLOAT_COMPLEX;
    pub const rck: i32 = precision::C_FLOAT_COMPLEX;
    pub type Port_rk = <Port_real_kind<rk> as Port_kind_type>::Port_value;
    pub type Port_ck = <Port_complex_kind<ck> as Port_kind_type>::Port_value;
    pub type Port_rck = <Port_complex_kind<rck> as Port_kind_type>::Port_value;
    pub const ZERO: Port_rck = Port_complex32 {
        r: 0.0 as Port_rk,
        i: 0.0 as Port_rk,
    };
    pub const ONE: Port_rck = Port_complex32 {
        r: 1.0 as Port_rk,
        i: 0.0 as Port_rk,
    };
}

#[cfg(feature = "port-test-probes")]
#[path = "precision_kinds/Port_test_probe.rs"]
pub mod Port_test_probe;
