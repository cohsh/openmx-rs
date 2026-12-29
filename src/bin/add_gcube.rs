#[path = "../Port_utility_main.rs"]
mod Port_utility_main;

fn main() {
    unsafe { Port_utility_main::Port_run(openmx_postprocess::add_gcube::main) }
}
