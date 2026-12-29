//! Termination shared by the source and script crates. Each caller writes its own diagnostic first.

/// Give the final action the exit status, then exit if the action returns.
pub(crate) fn port_exit_after(Port_last: impl FnOnce(core::ffi::c_int)) -> ! {
    const PORT_UNPORTED_STATUS: core::ffi::c_int = 78;
    Port_last(PORT_UNPORTED_STATUS);
    std::process::exit(PORT_UNPORTED_STATUS)
}
