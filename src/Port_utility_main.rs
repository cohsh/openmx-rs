//! Rust-only process boundary. Original argument parsing and calculation remain
//! in each source module's original main(argc, argv).
#![allow(non_snake_case)]
use std::os::unix::ffi::OsStringExt;

/// # Safety
/// Process arguments and referenced files meet the original entry's defined
/// domain. Its MPI initialization, calls and finalization stay on one thread.
pub unsafe fn Port_run(Port_entry: unsafe fn(i32, *mut *mut std::ffi::c_char) -> i32) -> ! {
    let Port_thread = std::thread::Builder::new()
        .name("openmx-utility".into())
        .stack_size(PORT_ORIGINAL_STACK_MIB << 20)
        .spawn(move || {
            let mut Port_arguments: Vec<Vec<u8>> = std::env::args_os()
                .map(|Port_arg| {
                    let mut Port_bytes = Port_arg.into_vec();
                    assert!(!Port_bytes.contains(&0));
                    Port_bytes.push(0);
                    Port_bytes
                })
                .collect();
            let Port_argc = i32::try_from(Port_arguments.len()).unwrap();
            let mut Port_argv: Vec<*mut std::ffi::c_char> = Port_arguments
                .iter_mut()
                .map(|Port_arg| Port_arg.as_mut_ptr().cast())
                .chain(std::iter::once(std::ptr::null_mut()))
                .collect();
            let Port_code = unsafe { Port_entry(Port_argc, Port_argv.as_mut_ptr()) };
            std::mem::forget((Port_arguments, Port_argv)); // live until exit, as C arguments are
            Port_code
        })
        .expect("cannot start the original utility thread");
    std::process::exit(Port_thread.join().unwrap_or(101)); // a Rust panic is already reported
}

/// Stack, in MiB, of the thread on which [`Port_run`] runs an original main:
/// the openmx program, the utilities and the examples that call it. The translated
/// bodies keep every original local, including the 2 MiB `fp_bsize` setvbuf
/// buffers that the original declares in each output routine (three in
/// `OutData` alone); nested output calls need about 10 MiB, beyond the default
/// 8 MiB main-thread stack.
const PORT_ORIGINAL_STACK_MIB: usize = 256;
