#![allow(non_snake_case)]
#[path = "../Port_link.rs"]
mod Port_link;

fn main() {
    // The crate links nothing: this checks the platform, whose glibc and x86_64 ABI
    // Port_shell.rs calls directly.
    Port_link::Port_link(&Port_link::PORT_PROFILE_NONE);
}
