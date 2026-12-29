#[path = "../Port_utility_main.rs"]
mod Port_utility_main;

fn main() {
    unsafe { Port_utility_main::Port_run(openmx_rs::source::example_openmx_api_f08::Port_main) }
}
