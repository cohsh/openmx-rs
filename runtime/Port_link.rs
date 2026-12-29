//! Rust-only link and cfg settings of every build script under `runtime/`.
//!
//! The original keeps the site settings of its link lines in one place: `CC`, `FC` and `LIB` of
//! `source/makefile`. Here the build script of each crate declares that crate's libraries and
//! cfg names as a `Port_profile` and calls `Port_link`. Only this file reads the variables
//! below, runs the MPI compiler wrapper, names a library for the linker (no source has a
//! `link` attribute) or writes an instruction for Cargo.
//!
//! Environment (this text is the description of record):
//! - `MPICC`, default `mpicc`: the Open MPI C compiler wrapper, one program name without
//!   arguments. A profile with `Port_MPI` runs it with `PORT_MPICC_LINK_QUERY`. Each `-L` word
//!   of its answer becomes a library search path, each `-l` word a library and every other
//!   word a linker argument. Cargo applies a linker argument to the executables of the package
//!   that owns the build script, not to those of a package that depends on it.
//! - `OPENMX_SOURCE_LIB_DIRS`: further library search directories, separated like `PATH`, for
//!   every profile that links a library other than libm. An empty element is skipped.
//! - `OPENMX_SOURCE_NUMERICAL_LIBS`: comma-separated library names that replace, as one set,
//!   the numerical libraries of every profile that has any. The defaults are
//!   `scalapack-openmpi,lapack,blas` with `Port_ScaLAPACK` and `lapack,blas` with `Port_LAPACK`
//!   alone. As with `LIB` of the original makefile, one set serves all programs, so every name
//!   must be linkable by each of them. An empty value links no numerical library.
//!
//! The port supports the Linux x86_64 ABI only. The target is checked before anything else, so
//! another target reaches neither the compiler wrapper nor the crate.
#![allow(dead_code, non_snake_case, non_camel_case_types)]

use std::{env, process::Command};

pub const PORT_ENV_MPICC: &str = "MPICC";
pub const PORT_ENV_LIB_DIRS: &str = "OPENMX_SOURCE_LIB_DIRS";
pub const PORT_ENV_NUMERICAL_LIBS: &str = "OPENMX_SOURCE_NUMERICAL_LIBS";
/// Argument with which the Open MPI compiler wrapper prints its link flags.
pub const PORT_MPICC_LINK_QUERY: &str = "--showme:link";

/// External libraries of a link line, in the order in which they are linked.
#[derive(Clone, Copy, PartialEq)]
pub enum Port_library {
    /// What the MPI compiler wrapper reports.
    Port_MPI,
    /// Before the numerical libraries, as `-lfftw3` in `LIB` of the original makefile: some of
    /// them, MKL for one, define `fftw_*` too, and the linker takes the first definition.
    Port_FFTW3,
    /// ScaLAPACK with BLACS, LAPACK and BLAS.
    Port_ScaLAPACK,
    /// LAPACK and BLAS.
    Port_LAPACK,
    /// Fortran 2008 MPI bindings of Open MPI.
    Port_MPI_F08,
    Port_gfortran,
    /// GCC OpenMP runtime of the original `-fopenmp` build.
    Port_OpenMP,
    /// Interpreter supplied by an embedding application.
    Port_Python312,
    Port_m,
}

/// What one build script declares. It names the fields it needs and takes the others from
/// `PORT_PROFILE_NONE`. A cfg name is a preprocessor name of the original in its own spelling
/// or, for a condition that only the port has, a name with the prefix `port_`.
pub struct Port_profile {
    /// Libraries of every build.
    pub Port_libraries: &'static [Port_library],
    /// Libraries added while a Cargo feature of the package is enabled.
    pub Port_feature_libraries: &'static [(&'static str, &'static [Port_library])],
    /// cfg names that the Rust code tests and no build of the package sets.
    pub Port_check_cfg: &'static [&'static str],
    /// cfg names set in every build.
    pub Port_cfg: &'static [&'static str],
    /// The packages that share the build script, each with the cfg names set for it alone.
    /// When this is not empty, a package that it does not name fails.
    pub Port_package_cfg: &'static [(&'static str, &'static [&'static str])],
}

/// The profile that links nothing and sets nothing.
pub const PORT_PROFILE_NONE: Port_profile = Port_profile {
    Port_libraries: &[],
    Port_feature_libraries: &[],
    Port_check_cfg: &[],
    Port_cfg: &[],
    Port_package_cfg: &[],
};

/// Entry of a build script: print the instructions of `Port_directives` for the environment of
/// the process, or fail with its message.
pub fn Port_link(Port_profile: &Port_profile) {
    let Port_variable = |Port_name: &str| env::var(Port_name).ok();
    let Port_query = |Port_compiler: &str| -> Result<String, String> {
        let Port_wrapper = format!("{PORT_ENV_MPICC} `{Port_compiler}` (Open MPI is required)");
        let Port_output = Command::new(Port_compiler)
            .arg(PORT_MPICC_LINK_QUERY)
            .output()
            .map_err(|Port_error| format!("cannot run {Port_wrapper}: {Port_error}"))?;
        if !Port_output.status.success() {
            return Err(format!(
                "{Port_wrapper} failed on {PORT_MPICC_LINK_QUERY}: {}",
                Port_output.status
            ));
        }
        String::from_utf8(Port_output.stdout)
            .map_err(|_| format!("the link flags of {Port_wrapper} are not UTF-8"))
    };
    match Port_directives(Port_profile, &Port_variable, &Port_query) {
        Ok(Port_lines) => {
            for Port_line in Port_lines {
                println!("{Port_line}");
            }
        }
        Err(Port_message) => panic!("{Port_message}"),
    }
}

/// Cargo directives follow a fixed order regardless of the order in the build profile.
/// Environment triggers precede configuration declarations and settings, MPI flags,
/// library search paths, FFTW3, numerical libraries, Fortran MPI bindings,
/// libgfortran, libgomp, libpython and libm.
/// `Port_variable` reads environment variables. `Port_query` obtains link flags
/// from the specified compiler wrapper. Tests supply both functions.
pub fn Port_directives(
    Port_profile: &Port_profile,
    Port_variable: &dyn Fn(&str) -> Option<String>,
    Port_query: &dyn Fn(&str) -> Result<String, String>,
) -> Result<Vec<String>, String> {
    use Port_library::*;
    let Port_package = Port_variable("CARGO_PKG_NAME").unwrap_or_default();
    let Port_os = Port_variable("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let Port_arch = Port_variable("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    if Port_os != "linux" || Port_arch != "x86_64" {
        return Err(format!(
            "{Port_package}: this port requires a Linux x86_64 target, not {Port_os} {Port_arch}"
        ));
    }
    let Port_packages = Port_profile.Port_package_cfg;
    let mut Port_named = Port_packages.is_empty();
    for (Port_owner, _) in Port_packages {
        Port_named |= *Port_owner == Port_package;
    }
    if !Port_named {
        return Err(format!(
            "{Port_package}: the profile of this build script does not name the package"
        ));
    }
    let mut Port_libraries = Port_profile.Port_libraries.to_vec();
    for (Port_feature, Port_added) in Port_profile.Port_feature_libraries {
        let Port_enabled = Port_feature.to_uppercase().replace('-', "_");
        if Port_variable(&format!("CARGO_FEATURE_{Port_enabled}")).is_some() {
            Port_libraries.extend_from_slice(Port_added);
        }
    }
    let Port_has = |Port_one: Port_library| Port_libraries.contains(&Port_one);
    let Port_beyond_m = Port_libraries.iter().any(|Port_one| *Port_one != Port_m);
    let Port_numerical = if Port_has(Port_ScaLAPACK) {
        Some("scalapack-openmpi,lapack,blas")
    } else if Port_has(Port_LAPACK) {
        Some("lapack,blas")
    } else {
        None
    };
    let mut Port_lines = Vec::new();
    let Port_settings = [
        (Port_has(Port_MPI), PORT_ENV_MPICC),
        (Port_beyond_m, PORT_ENV_LIB_DIRS),
        (Port_numerical.is_some(), PORT_ENV_NUMERICAL_LIBS),
    ];
    for (Port_read, Port_name) in Port_settings {
        if Port_read {
            Port_lines.push(format!("cargo:rerun-if-env-changed={Port_name}"));
        }
    }
    for Port_name in Port_profile.Port_check_cfg {
        Port_lines.push(format!("cargo:rustc-check-cfg=cfg({Port_name})"));
    }
    for Port_name in Port_profile.Port_cfg {
        Port_lines.push(format!("cargo:rustc-check-cfg=cfg({Port_name})"));
        Port_lines.push(format!("cargo:rustc-cfg={Port_name}"));
    }
    for (Port_owner, Port_names) in Port_packages {
        for Port_name in *Port_names {
            Port_lines.push(format!("cargo:rustc-check-cfg=cfg({Port_name})"));
            if *Port_owner == Port_package {
                Port_lines.push(format!("cargo:rustc-cfg={Port_name}"));
            }
        }
    }
    if Port_has(Port_MPI) {
        let Port_compiler = Port_variable(PORT_ENV_MPICC).unwrap_or_else(|| "mpicc".into());
        for Port_flag in Port_query(&Port_compiler)?.split_whitespace() {
            let Port_line = if let Some(Port_path) = Port_flag.strip_prefix("-L") {
                format!("cargo:rustc-link-search=native={Port_path}")
            } else if let Some(Port_name) = Port_flag.strip_prefix("-l") {
                format!("cargo:rustc-link-lib={Port_name}")
            } else {
                format!("cargo:rustc-link-arg={Port_flag}")
            };
            Port_lines.push(Port_line);
        }
    }
    if Port_beyond_m {
        let Port_set = Port_variable(PORT_ENV_LIB_DIRS);
        for Port_path in Port_set.iter().flat_map(env::split_paths) {
            if Port_path.as_os_str().is_empty() {
                continue;
            }
            let Port_path = Port_path.display();
            Port_lines.push(format!("cargo:rustc-link-search=native={Port_path}"));
        }
    }
    if Port_has(Port_FFTW3) {
        Port_lines.push("cargo:rustc-link-lib=fftw3".into());
    }
    if let Some(Port_default) = Port_numerical {
        let Port_set = Port_variable(PORT_ENV_NUMERICAL_LIBS);
        for Port_name in Port_set.as_deref().unwrap_or(Port_default).split(',') {
            if Port_name.is_empty() {
                continue;
            }
            if !Port_library_name(Port_name) {
                return Err(format!(
                    "{PORT_ENV_NUMERICAL_LIBS}: invalid numerical library name `{Port_name}`"
                ));
            }
            Port_lines.push(format!("cargo:rustc-link-lib={Port_name}"));
        }
    }
    let Port_fixed = [
        (Port_MPI_F08, "mpi_usempif08"),
        (Port_gfortran, "gfortran"),
        (Port_OpenMP, "gomp"),
        (Port_Python312, "python3.12"),
        (Port_m, "m"),
    ];
    for (Port_one, Port_name) in Port_fixed {
        if Port_has(Port_one) {
            Port_lines.push(format!("cargo:rustc-link-lib={Port_name}"));
        }
    }
    Ok(Port_lines)
}

/// Whether a library name consists of ASCII letters, digits, `_`, `-` and `+`.
fn Port_library_name(Port_name: &str) -> bool {
    Port_name
        .bytes()
        .all(|Port_byte| Port_byte.is_ascii_alphanumeric() || b"_-+".contains(&Port_byte))
}
