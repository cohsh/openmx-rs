// Original notice from source/elpa-2018.05.001/fortran_constants.F90:

//! Original source/elpa-2018.05.001/fortran_constants.F90 (ELPA).
#![allow(unused_parens, clippy::identity_op)]

pub const ELPA_OK: core::ffi::c_int = 0;
pub const ELPA_ERROR: core::ffi::c_int = -1;
pub const ELPA_ERROR_ENTRY_NOT_FOUND: core::ffi::c_int = -2;
pub const ELPA_ERROR_ENTRY_INVALID_VALUE: core::ffi::c_int = -3;
pub const ELPA_ERROR_ENTRY_ALREADY_SET: core::ffi::c_int = -4;
pub const ELPA_ERROR_ENTRY_NO_STRING_REPRESENTATION: core::ffi::c_int = -5;
pub const ELPA_ERROR_ENTRY_READONLY: core::ffi::c_int = -6;
pub const ELPA_SOLVER_1STAGE: core::ffi::c_int = 1;
pub const ELPA_SOLVER_2STAGE: core::ffi::c_int = 2;
pub const ELPA_NUMBER_OF_SOLVERS: core::ffi::c_int = (0 + 1 + 1);
pub const ELPA_2STAGE_REAL_GENERIC: core::ffi::c_int = 1;
pub const ELPA_2STAGE_REAL_GENERIC_SIMPLE: core::ffi::c_int = 2;
pub const ELPA_2STAGE_REAL_BGP: core::ffi::c_int = 3;
pub const ELPA_2STAGE_REAL_BGQ: core::ffi::c_int = 4;
pub const ELPA_2STAGE_REAL_SSE_ASSEMBLY: core::ffi::c_int = 5;
pub const ELPA_2STAGE_REAL_SSE_BLOCK2: core::ffi::c_int = 6;
pub const ELPA_2STAGE_REAL_SSE_BLOCK4: core::ffi::c_int = 7;
pub const ELPA_2STAGE_REAL_SSE_BLOCK6: core::ffi::c_int = 8;
pub const ELPA_2STAGE_REAL_AVX_BLOCK2: core::ffi::c_int = 9;
pub const ELPA_2STAGE_REAL_AVX_BLOCK4: core::ffi::c_int = 10;
pub const ELPA_2STAGE_REAL_AVX_BLOCK6: core::ffi::c_int = 11;
pub const ELPA_2STAGE_REAL_AVX2_BLOCK2: core::ffi::c_int = 12;
pub const ELPA_2STAGE_REAL_AVX2_BLOCK4: core::ffi::c_int = 13;
pub const ELPA_2STAGE_REAL_AVX2_BLOCK6: core::ffi::c_int = 14;
pub const ELPA_2STAGE_REAL_AVX512_BLOCK2: core::ffi::c_int = 15;
pub const ELPA_2STAGE_REAL_AVX512_BLOCK4: core::ffi::c_int = 16;
pub const ELPA_2STAGE_REAL_AVX512_BLOCK6: core::ffi::c_int = 17;
pub const ELPA_2STAGE_REAL_GPU: core::ffi::c_int = 18;
pub const ELPA_2STAGE_REAL_SPARC64_BLOCK2: core::ffi::c_int = 19;
pub const ELPA_2STAGE_REAL_SPARC64_BLOCK4: core::ffi::c_int = 20;
pub const ELPA_2STAGE_REAL_SPARC64_BLOCK6: core::ffi::c_int = 21;
pub const ELPA_2STAGE_REAL_VSX_BLOCK2: core::ffi::c_int = 22;
pub const ELPA_2STAGE_REAL_VSX_BLOCK4: core::ffi::c_int = 23;
pub const ELPA_2STAGE_REAL_VSX_BLOCK6: core::ffi::c_int = 24;
pub const ELPA_2STAGE_REAL_INVALID: core::ffi::c_int = -1;
pub const ELPA_2STAGE_REAL_DEFAULT: core::ffi::c_int = 15;
pub const ELPA_2STAGE_NUMBER_OF_REAL_KERNELS: core::ffi::c_int = (0
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1);
pub const ELPA_2STAGE_COMPLEX_GENERIC: core::ffi::c_int = 1;
pub const ELPA_2STAGE_COMPLEX_GENERIC_SIMPLE: core::ffi::c_int = 2;
pub const ELPA_2STAGE_COMPLEX_BGP: core::ffi::c_int = 3;
pub const ELPA_2STAGE_COMPLEX_BGQ: core::ffi::c_int = 4;
pub const ELPA_2STAGE_COMPLEX_SSE_ASSEMBLY: core::ffi::c_int = 5;
pub const ELPA_2STAGE_COMPLEX_SSE_BLOCK1: core::ffi::c_int = 6;
pub const ELPA_2STAGE_COMPLEX_SSE_BLOCK2: core::ffi::c_int = 7;
pub const ELPA_2STAGE_COMPLEX_AVX_BLOCK1: core::ffi::c_int = 8;
pub const ELPA_2STAGE_COMPLEX_AVX_BLOCK2: core::ffi::c_int = 9;
pub const ELPA_2STAGE_COMPLEX_AVX2_BLOCK1: core::ffi::c_int = 10;
pub const ELPA_2STAGE_COMPLEX_AVX2_BLOCK2: core::ffi::c_int = 11;
pub const ELPA_2STAGE_COMPLEX_AVX512_BLOCK1: core::ffi::c_int = 12;
pub const ELPA_2STAGE_COMPLEX_AVX512_BLOCK2: core::ffi::c_int = 13;
pub const ELPA_2STAGE_COMPLEX_GPU: core::ffi::c_int = 14;
pub const ELPA_2STAGE_COMPLEX_INVALID: core::ffi::c_int = -1;
pub const ELPA_2STAGE_COMPLEX_DEFAULT: core::ffi::c_int = 12;
pub const ELPA_2STAGE_NUMBER_OF_COMPLEX_KERNELS: core::ffi::c_int =
    (0 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1);
pub const ELPA_AUTOTUNE_NOT_TUNABLE: core::ffi::c_int = 0;
pub const ELPA_AUTOTUNE_FAST: core::ffi::c_int = 1;
pub const ELPA_AUTOTUNE_MEDIUM: core::ffi::c_int = 2;
pub const ELPA_AUTOTUNE_DOMAIN_REAL: core::ffi::c_int = 1;
pub const ELPA_AUTOTUNE_DOMAIN_COMPLEX: core::ffi::c_int = 2;
pub const ELPA_AUTOTUNE_DOMAIN_ANY: core::ffi::c_int = 3;
