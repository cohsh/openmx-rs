#[path = "../Port_utility_main.rs"]
mod Port_utility_main;

fn main() {
    unsafe { Port_utility_main::Port_run(pyopenmx_api::example_openmx_api::Port_main) }
}
