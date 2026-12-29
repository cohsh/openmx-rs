#[path = "../Port_utility_main.rs"]
mod Port_utility_main;

fn main() {
    // The original main has no parameters; the process arguments are not used.
    unsafe { Port_utility_main::Port_run(|_, _| openmx_standalone_tools::find_Emin_withS::main()) }
}
