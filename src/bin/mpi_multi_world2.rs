#[path = "../Port_utility_main.rs"]
mod Port_utility_main;

fn main() {
    unsafe { Port_utility_main::Port_run(openmx_reference_tests::mpi_multi_world2::main) }
}
