//! Original-name Python entry connected to the Rust OpenMX implementation.
//! The present external runtime ABI is release CPython 3.12 on Linux x86_64.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
mod Port_Python;
#[cfg(feature = "loader")]
#[path = "work/dft_forOpenMXloader.py.rs"]
mod dft_forOpenMXloader;
#[cfg(feature = "embed")]
#[path = "example_openmx_api.py.rs"]
pub mod example_openmx_api;
#[cfg(feature = "loader")]
#[path = "work/io_forOpenMXloader.py.rs"]
mod io_forOpenMXloader;
pub mod pyopenmx_api;
