//! Original entry `work/MX_TRAP2.sh` (and its byte-identical copy
//! `work/work4.0/MX_TRAP2.sh`); Cargo bin `MX_TRAP2_sh`, installed under the
//! original file name. Run as `bash MX_TRAP2.sh` in the original workflow.

fn main() {
    std::process::exit(openmx_scripts_build::MX_TRAP2::Port_main());
}
