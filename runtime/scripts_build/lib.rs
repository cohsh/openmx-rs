//! Rust ports of OpenMX's bundled scripts (`scripts_build` workstream).
//!
//! Each original file keeps its own Rust file named after the original file
//! name (`filA3.py.rs` for `source/filA3.py`, `work/MX_TRAP.sh.rs` for
//! `work/MX_TRAP.sh`); the module takes the original stem. `sep_mpi.prl` and
//! `w2u.prl` share their stems with the shell drivers `sep_mpi` and `w2u`, so
//! their modules are `Port_sep_mpi_prl` and `Port_w2u_prl`. Every script
//! module exposes `Port_main()`, the original top-level statements, called by
//! its executable in `src/bin/`; Cargo target names cannot contain `.`, so the
//! executables are installed under the original file names (`filA3.py`,
//! `run.dat`, `MX_TRAP.sh`, ...). Byte-identical copies under `work/work4.0/`
//! use the same module.
//!
//! `Port_shell` holds the behaviour of bash and of the tools that the shell
//! scripts and the recipes of the makefile call, `Port_python2` that of
//! CPython 2.7; a script module holds only the processing of its original.
#![allow(non_snake_case)]

#[path = "../port_boundary.rs"]
mod port_exit;

pub mod Port_python2;
pub mod Port_shell;

#[path = "filA1.py.rs"]
pub mod filA1;
#[path = "filA3.py.rs"]
pub mod filA3;
#[path = "run.dat.rs"]
pub mod run;

#[path = "sep_mpi.prl.rs"]
pub mod Port_sep_mpi_prl;
pub mod Port_tmp_command;
#[path = "w2u.prl.rs"]
pub mod Port_w2u_prl;
pub mod sep_mpi;
pub mod w2u;

#[path = "../Port_link.rs"]
mod Port_link;
pub mod makefile;

#[path = "work/MX_TRAP.sh.rs"]
pub mod MX_TRAP;
#[path = "work/MX_TRAP2.sh.rs"]
pub mod MX_TRAP2;
#[path = "work/Port_MX_TRAP.rs"]
pub mod Port_MX_TRAP;
#[path = "work/calc_RCP.sh.rs"]
pub mod calc_RCP;
