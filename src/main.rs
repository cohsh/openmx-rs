//! Rust executable boundary for the original openmx::main implementation.
mod Port_utility_main;

fn main() {
    // Original main owns MPI initialization/finalization and argument parsing;
    // the shared entry keeps them and all original work on its one thread.
    unsafe { Port_utility_main::Port_run(openmx_rs::source::src::openmx::main) }
}
