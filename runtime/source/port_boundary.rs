//! Unsupported operations and unmet preconditions produce a diagnostic on standard error.
//! The port then terminates with status 78. These calls never return.

use core::ffi::c_int;

#[path = "../port_boundary.rs"]
mod port_exit;

unsafe extern "C" {
    fn omp_get_max_threads() -> c_int;
}

/// Report the unsupported operation and terminate the process.
pub(crate) fn Port_unported(Port_reason: &str) -> ! {
    Port_unported_after(Port_reason, |_| ())
}

/// Pass the exit status to the final action after reporting the error and before exiting.
pub(crate) fn Port_unported_after(Port_reason: &str, Port_last: impl FnOnce(c_int)) -> ! {
    eprintln!("openmx-rs: {Port_reason}");
    port_exit::port_exit_after(Port_last)
}

/// Reject multiple OpenMP workers for a unit translated for serial execution.
pub(crate) fn port_require_single_worker(Port_unit: &str) {
    if unsafe { omp_get_max_threads() } != 1 {
        Port_unported(&format!("unported multiworker profile: {Port_unit}"));
    }
}
