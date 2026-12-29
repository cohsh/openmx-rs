//! Original `source/makefile` as a build and distribution driver on Cargo
//! (`makefile [DESTDIR=dir] [CC=command] [LIB=options] [TARGET]...`, default
//! target `openmx`).

fn main() {
    std::process::exit(openmx_scripts_build::makefile::Port_main());
}
