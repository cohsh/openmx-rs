//! Optional test-only observation of actual product declarations; no duplicate parameter values.
#![allow(non_snake_case)]
use super::super::{fortran_constants, mod_precision::precision};
pub fn Port_values(Port_profile: usize) -> Vec<(String, u64)> {
    let mut Port_values = vec![
        ("C_FLOAT".into(), precision::C_FLOAT as i64 as u64),
        ("C_DOUBLE".into(), precision::C_DOUBLE as i64 as u64),
        (
            "C_FLOAT_COMPLEX".into(),
            precision::C_FLOAT_COMPLEX as i64 as u64,
        ),
        (
            "C_DOUBLE_COMPLEX".into(),
            precision::C_DOUBLE_COMPLEX as i64 as u64,
        ),
        ("C_INT32_T".into(), precision::C_INT32_T as i64 as u64),
        ("C_INT64_T".into(), precision::C_INT64_T as i64 as u64),
        ("C_INT".into(), precision::C_INT as i64 as u64),
        ("rk8".into(), precision::rk8 as i64 as u64),
        ("rk4".into(), precision::rk4 as i64 as u64),
        ("ck8".into(), precision::ck8 as i64 as u64),
        ("ck4".into(), precision::ck4 as i64 as u64),
        ("ik".into(), precision::ik as i64 as u64),
        ("lik".into(), precision::lik as i64 as u64),
        ("ELPA_OK".into(), fortran_constants::ELPA_OK as i64 as u64),
        (
            "ELPA_ERROR".into(),
            fortran_constants::ELPA_ERROR as i64 as u64,
        ),
        (
            "ELPA_ERROR_ENTRY_NOT_FOUND".into(),
            fortran_constants::ELPA_ERROR_ENTRY_NOT_FOUND as i64 as u64,
        ),
        (
            "ELPA_ERROR_ENTRY_INVALID_VALUE".into(),
            fortran_constants::ELPA_ERROR_ENTRY_INVALID_VALUE as i64 as u64,
        ),
        (
            "ELPA_ERROR_ENTRY_ALREADY_SET".into(),
            fortran_constants::ELPA_ERROR_ENTRY_ALREADY_SET as i64 as u64,
        ),
        (
            "ELPA_ERROR_ENTRY_NO_STRING_REPRESENTATION".into(),
            fortran_constants::ELPA_ERROR_ENTRY_NO_STRING_REPRESENTATION as i64 as u64,
        ),
        (
            "ELPA_ERROR_ENTRY_READONLY".into(),
            fortran_constants::ELPA_ERROR_ENTRY_READONLY as i64 as u64,
        ),
        (
            "ELPA_SOLVER_1STAGE".into(),
            fortran_constants::ELPA_SOLVER_1STAGE as i64 as u64,
        ),
        (
            "ELPA_SOLVER_2STAGE".into(),
            fortran_constants::ELPA_SOLVER_2STAGE as i64 as u64,
        ),
        (
            "ELPA_NUMBER_OF_SOLVERS".into(),
            fortran_constants::ELPA_NUMBER_OF_SOLVERS as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_GENERIC".into(),
            fortran_constants::ELPA_2STAGE_REAL_GENERIC as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_GENERIC_SIMPLE".into(),
            fortran_constants::ELPA_2STAGE_REAL_GENERIC_SIMPLE as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_BGP".into(),
            fortran_constants::ELPA_2STAGE_REAL_BGP as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_BGQ".into(),
            fortran_constants::ELPA_2STAGE_REAL_BGQ as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_SSE_ASSEMBLY".into(),
            fortran_constants::ELPA_2STAGE_REAL_SSE_ASSEMBLY as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_SSE_BLOCK2".into(),
            fortran_constants::ELPA_2STAGE_REAL_SSE_BLOCK2 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_SSE_BLOCK4".into(),
            fortran_constants::ELPA_2STAGE_REAL_SSE_BLOCK4 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_SSE_BLOCK6".into(),
            fortran_constants::ELPA_2STAGE_REAL_SSE_BLOCK6 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_AVX_BLOCK2".into(),
            fortran_constants::ELPA_2STAGE_REAL_AVX_BLOCK2 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_AVX_BLOCK4".into(),
            fortran_constants::ELPA_2STAGE_REAL_AVX_BLOCK4 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_AVX_BLOCK6".into(),
            fortran_constants::ELPA_2STAGE_REAL_AVX_BLOCK6 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_AVX2_BLOCK2".into(),
            fortran_constants::ELPA_2STAGE_REAL_AVX2_BLOCK2 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_AVX2_BLOCK4".into(),
            fortran_constants::ELPA_2STAGE_REAL_AVX2_BLOCK4 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_AVX2_BLOCK6".into(),
            fortran_constants::ELPA_2STAGE_REAL_AVX2_BLOCK6 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_AVX512_BLOCK2".into(),
            fortran_constants::ELPA_2STAGE_REAL_AVX512_BLOCK2 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_AVX512_BLOCK4".into(),
            fortran_constants::ELPA_2STAGE_REAL_AVX512_BLOCK4 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_AVX512_BLOCK6".into(),
            fortran_constants::ELPA_2STAGE_REAL_AVX512_BLOCK6 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_GPU".into(),
            fortran_constants::ELPA_2STAGE_REAL_GPU as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_SPARC64_BLOCK2".into(),
            fortran_constants::ELPA_2STAGE_REAL_SPARC64_BLOCK2 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_SPARC64_BLOCK4".into(),
            fortran_constants::ELPA_2STAGE_REAL_SPARC64_BLOCK4 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_SPARC64_BLOCK6".into(),
            fortran_constants::ELPA_2STAGE_REAL_SPARC64_BLOCK6 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_VSX_BLOCK2".into(),
            fortran_constants::ELPA_2STAGE_REAL_VSX_BLOCK2 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_VSX_BLOCK4".into(),
            fortran_constants::ELPA_2STAGE_REAL_VSX_BLOCK4 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_VSX_BLOCK6".into(),
            fortran_constants::ELPA_2STAGE_REAL_VSX_BLOCK6 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_INVALID".into(),
            fortran_constants::ELPA_2STAGE_REAL_INVALID as i64 as u64,
        ),
        (
            "ELPA_2STAGE_REAL_DEFAULT".into(),
            fortran_constants::ELPA_2STAGE_REAL_DEFAULT as i64 as u64,
        ),
        (
            "ELPA_2STAGE_NUMBER_OF_REAL_KERNELS".into(),
            fortran_constants::ELPA_2STAGE_NUMBER_OF_REAL_KERNELS as i64 as u64,
        ),
        (
            "ELPA_2STAGE_COMPLEX_GENERIC".into(),
            fortran_constants::ELPA_2STAGE_COMPLEX_GENERIC as i64 as u64,
        ),
        (
            "ELPA_2STAGE_COMPLEX_GENERIC_SIMPLE".into(),
            fortran_constants::ELPA_2STAGE_COMPLEX_GENERIC_SIMPLE as i64 as u64,
        ),
        (
            "ELPA_2STAGE_COMPLEX_BGP".into(),
            fortran_constants::ELPA_2STAGE_COMPLEX_BGP as i64 as u64,
        ),
        (
            "ELPA_2STAGE_COMPLEX_BGQ".into(),
            fortran_constants::ELPA_2STAGE_COMPLEX_BGQ as i64 as u64,
        ),
        (
            "ELPA_2STAGE_COMPLEX_SSE_ASSEMBLY".into(),
            fortran_constants::ELPA_2STAGE_COMPLEX_SSE_ASSEMBLY as i64 as u64,
        ),
        (
            "ELPA_2STAGE_COMPLEX_SSE_BLOCK1".into(),
            fortran_constants::ELPA_2STAGE_COMPLEX_SSE_BLOCK1 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_COMPLEX_SSE_BLOCK2".into(),
            fortran_constants::ELPA_2STAGE_COMPLEX_SSE_BLOCK2 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_COMPLEX_AVX_BLOCK1".into(),
            fortran_constants::ELPA_2STAGE_COMPLEX_AVX_BLOCK1 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_COMPLEX_AVX_BLOCK2".into(),
            fortran_constants::ELPA_2STAGE_COMPLEX_AVX_BLOCK2 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_COMPLEX_AVX2_BLOCK1".into(),
            fortran_constants::ELPA_2STAGE_COMPLEX_AVX2_BLOCK1 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_COMPLEX_AVX2_BLOCK2".into(),
            fortran_constants::ELPA_2STAGE_COMPLEX_AVX2_BLOCK2 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_COMPLEX_AVX512_BLOCK1".into(),
            fortran_constants::ELPA_2STAGE_COMPLEX_AVX512_BLOCK1 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_COMPLEX_AVX512_BLOCK2".into(),
            fortran_constants::ELPA_2STAGE_COMPLEX_AVX512_BLOCK2 as i64 as u64,
        ),
        (
            "ELPA_2STAGE_COMPLEX_GPU".into(),
            fortran_constants::ELPA_2STAGE_COMPLEX_GPU as i64 as u64,
        ),
        (
            "ELPA_2STAGE_COMPLEX_INVALID".into(),
            fortran_constants::ELPA_2STAGE_COMPLEX_INVALID as i64 as u64,
        ),
        (
            "ELPA_2STAGE_COMPLEX_DEFAULT".into(),
            fortran_constants::ELPA_2STAGE_COMPLEX_DEFAULT as i64 as u64,
        ),
        (
            "ELPA_2STAGE_NUMBER_OF_COMPLEX_KERNELS".into(),
            fortran_constants::ELPA_2STAGE_NUMBER_OF_COMPLEX_KERNELS as i64 as u64,
        ),
        (
            "ELPA_AUTOTUNE_NOT_TUNABLE".into(),
            fortran_constants::ELPA_AUTOTUNE_NOT_TUNABLE as i64 as u64,
        ),
        (
            "ELPA_AUTOTUNE_FAST".into(),
            fortran_constants::ELPA_AUTOTUNE_FAST as i64 as u64,
        ),
        (
            "ELPA_AUTOTUNE_MEDIUM".into(),
            fortran_constants::ELPA_AUTOTUNE_MEDIUM as i64 as u64,
        ),
        (
            "ELPA_AUTOTUNE_DOMAIN_REAL".into(),
            fortran_constants::ELPA_AUTOTUNE_DOMAIN_REAL as i64 as u64,
        ),
        (
            "ELPA_AUTOTUNE_DOMAIN_COMPLEX".into(),
            fortran_constants::ELPA_AUTOTUNE_DOMAIN_COMPLEX as i64 as u64,
        ),
        (
            "ELPA_AUTOTUNE_DOMAIN_ANY".into(),
            fortran_constants::ELPA_AUTOTUNE_DOMAIN_ANY as i64 as u64,
        ),
    ];
    match Port_profile {
        0 => {
            use super::Port_real_double::*;
            Port_values.push(("rk".into(), rk as u64));
            Port_values.push(("rck".into(), rck as u64));
            Port_values.push((
                "storage_size".into(),
                (core::mem::size_of::<Port_rck>() * 8) as u64,
            ));
            Port_values.push(("ZERO".into(), (ZERO).to_bits()));
            Port_values.push(("ONE".into(), (ONE).to_bits()));
            Port_values.push(("-ONE".into(), (-ONE).to_bits()));
        }
        1 => {
            use super::Port_real_single::*;
            Port_values.push(("rk".into(), rk as u64));
            Port_values.push(("rck".into(), rck as u64));
            Port_values.push((
                "storage_size".into(),
                (core::mem::size_of::<Port_rck>() * 8) as u64,
            ));
            Port_values.push(("ZERO".into(), (ZERO).to_bits() as u64));
            Port_values.push(("ONE".into(), (ONE).to_bits() as u64));
            Port_values.push(("-ONE".into(), (-ONE).to_bits() as u64));
        }
        2 => {
            use super::Port_complex_double::*;
            Port_values.push(("rk".into(), rk as u64));
            Port_values.push(("rck".into(), rck as u64));
            Port_values.push(("ck".into(), ck as u64));
            Port_values.push((
                "storage_size".into(),
                (core::mem::size_of::<Port_rck>() * 8) as u64,
            ));
            Port_values.push(("ZERO.r".into(), (ZERO).r.to_bits()));
            Port_values.push(("ZERO.i".into(), (ZERO).i.to_bits()));
            Port_values.push(("ONE.r".into(), (ONE).r.to_bits()));
            Port_values.push(("ONE.i".into(), (ONE).i.to_bits()));
            Port_values.push(("-ONE.r".into(), (-ONE).r.to_bits()));
            Port_values.push(("-ONE.i".into(), (-ONE).i.to_bits()));
        }
        3 => {
            use super::Port_complex_single::*;
            Port_values.push(("rk".into(), rk as u64));
            Port_values.push(("rck".into(), rck as u64));
            Port_values.push(("ck".into(), ck as u64));
            Port_values.push((
                "storage_size".into(),
                (core::mem::size_of::<Port_rck>() * 8) as u64,
            ));
            Port_values.push(("ZERO.r".into(), (ZERO).r.to_bits() as u64));
            Port_values.push(("ZERO.i".into(), (ZERO).i.to_bits() as u64));
            Port_values.push(("ONE.r".into(), (ONE).r.to_bits() as u64));
            Port_values.push(("ONE.i".into(), (ONE).i.to_bits() as u64));
            Port_values.push(("-ONE.r".into(), (-ONE).r.to_bits() as u64));
            Port_values.push(("-ONE.i".into(), (-ONE).i.to_bits() as u64));
        }
        _ => panic!("unknown profile"),
    }
    Port_values
}
