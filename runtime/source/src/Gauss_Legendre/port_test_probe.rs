//! Optional test entry; the original private function and its body stay private.

/// C ABI entry to the original private table procedure for the function-level
/// comparison (tests/Port_unit_harness.c, whose C side reaches the original
/// private function through tests/Port_unit_harness_Gauss_Legendre1.c).
///
/// # Safety
/// Uphold the crate raw-source contract for every reached read/store: ncof and
/// flag are writable, and x and w have at least max(n, 2*ncof) writable cells.
/// An unsupported positive n mirrors the caller's lower half of x and w, so
/// that half is initialized.
#[no_mangle]
pub unsafe extern "C" fn Port_Gauss_Legendre1(
    n: ::core::ffi::c_int,
    x: *mut ::core::ffi::c_double,
    w: *mut ::core::ffi::c_double,
    ncof: *mut ::core::ffi::c_int,
    flag: *mut ::core::ffi::c_int,
) {
    unsafe { super::Gauss_Legendre1(n, x, w, ncof, flag) }
}
