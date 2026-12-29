//! Original entry `work/MX_TRAP.sh` (and its byte-identical copy
//! `work/work4.0/MX_TRAP.sh`); Cargo bin `MX_TRAP_sh`, installed under the
//! original file name. Run as `bash MX_TRAP.sh` in the original workflow.

fn main() {
    std::process::exit(openmx_scripts_build::MX_TRAP::Port_main());
}
