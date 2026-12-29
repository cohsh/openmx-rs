//! Tests of `runtime/Port_link.rs`, the link and cfg settings that every build script under
//! `runtime/` shares: the instructions it writes for Cargo, and static checks that every
//! package under `runtime/` builds through it and that no source decides the same again.
#![allow(non_snake_case, non_camel_case_types)]

#[path = "../runtime/Port_link.rs"]
mod Port_link;

use Port_link::Port_library::*;
use Port_link::{PORT_PROFILE_NONE, Port_directives, Port_library, Port_profile};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

/// A Linux x86_64 build of a package; a test replaces these variables or adds others.
const PORT_LINUX: [(&str, &str); 3] = [
    ("CARGO_PKG_NAME", "openmx-test"),
    ("CARGO_CFG_TARGET_OS", "linux"),
    ("CARGO_CFG_TARGET_ARCH", "x86_64"),
];

/// Link flags in the form in which the compiler wrapper of Open MPI 4.1.1 reports them.
const PORT_OPEN_MPI: &str = "-pthread -Wl,-rpath -Wl,/mpi -Wl,--enable-new-dtags -L/mpi -lmpi\n";

/// The three variables whose change reruns a build script that links MPI and LAPACK.
const PORT_RERUN: [&str; 3] = [
    "cargo:rerun-if-env-changed=MPICC",
    "cargo:rerun-if-env-changed=OPENMX_SOURCE_LIB_DIRS",
    "cargo:rerun-if-env-changed=OPENMX_SOURCE_NUMERICAL_LIBS",
];

/// What `Port_directives` returned, the variables it read and the compiler wrappers it asked.
struct Port_outcome {
    Port_lines: Result<Vec<String>, String>,
    Port_read: Vec<String>,
    Port_asked: Vec<String>,
}

/// A profile that only links libraries.
fn Port_linking(Port_libraries: &'static [Port_library]) -> Port_profile {
    Port_profile {
        Port_libraries,
        ..PORT_PROFILE_NONE
    }
}

/// `Port_directives` with the variables of `Port_set` before those of `PORT_LINUX` and a
/// compiler wrapper that answers `Port_answer`.
fn Port_run(
    Port_declared: &Port_profile,
    Port_set: &[(&str, &str)],
    Port_answer: &str,
) -> Port_outcome {
    let Port_read = RefCell::new(Vec::new());
    let Port_asked = RefCell::new(Vec::new());
    let Port_variable = |Port_name: &str| {
        Port_read.borrow_mut().push(Port_name.to_string());
        let mut Port_all = Port_set.iter().chain(&PORT_LINUX);
        let Port_found = Port_all.find(|Port_entry| Port_entry.0 == Port_name)?;
        Some(Port_found.1.to_string())
    };
    let Port_query = |Port_compiler: &str| -> Result<String, String> {
        Port_asked.borrow_mut().push(Port_compiler.to_string());
        Ok(Port_answer.to_string())
    };
    let Port_lines = Port_directives(Port_declared, &Port_variable, &Port_query);
    Port_outcome {
        Port_lines,
        Port_read: Port_read.into_inner(),
        Port_asked: Port_asked.into_inner(),
    }
}

/// The instructions after the three of `PORT_RERUN`.
fn Port_after_rerun(Port_outcome: Port_outcome) -> Vec<String> {
    let Port_lines = Port_outcome.Port_lines.unwrap();
    assert_eq!(Port_lines[..3], PORT_RERUN);
    Port_lines[3..].to_vec()
}

/// The instructions of a profile that must neither read a setting nor ask a compiler wrapper,
/// although every setting is present.
fn Port_quiet(Port_declared: &Port_profile) -> Vec<String> {
    let Port_set = [
        ("MPICC", "/absent/mpicc"),
        ("OPENMX_SOURCE_LIB_DIRS", "/first"),
        ("OPENMX_SOURCE_NUMERICAL_LIBS", "other"),
    ];
    let Port_outcome = Port_run(Port_declared, &Port_set, "-lmpi");
    assert!(Port_outcome.Port_asked.is_empty());
    for Port_name in Port_outcome.Port_read {
        assert!(Port_name.starts_with("CARGO_"), "{Port_name} was read");
    }
    Port_outcome.Port_lines.unwrap()
}

/// The libraries of a profile with MPI and numerical libraries for a value of
/// `OPENMX_SOURCE_NUMERICAL_LIBS`.
fn Port_numerical(Port_declared: &Port_profile, Port_value: Option<&str>) -> Vec<String> {
    let Port_set = Port_value.map(|Port_names| ("OPENMX_SOURCE_NUMERICAL_LIBS", Port_names));
    Port_after_rerun(Port_run(Port_declared, Port_set.as_slice(), ""))
}

#[test]
fn Port_mpi_flags_become_search_paths_libraries_and_linker_arguments() {
    let Port_declared = Port_linking(&[Port_MPI, Port_LAPACK, Port_m]);
    let Port_outcome = Port_run(&Port_declared, &[], PORT_OPEN_MPI);
    assert_eq!(Port_outcome.Port_asked, ["mpicc"]);
    assert_eq!(
        Port_after_rerun(Port_outcome),
        [
            "cargo:rustc-link-arg=-pthread",
            "cargo:rustc-link-arg=-Wl,-rpath",
            "cargo:rustc-link-arg=-Wl,/mpi",
            "cargo:rustc-link-arg=-Wl,--enable-new-dtags",
            "cargo:rustc-link-search=native=/mpi",
            "cargo:rustc-link-lib=mpi",
            "cargo:rustc-link-lib=lapack",
            "cargo:rustc-link-lib=blas",
            "cargo:rustc-link-lib=m",
        ]
    );
}

#[test]
fn Port_MPICC_names_the_compiler_wrapper() {
    let Port_declared = Port_linking(&[Port_MPI]);
    let Port_outcome = Port_run(&Port_declared, &[("MPICC", "/opt/bin/mpicc")], "-lmpi");
    assert_eq!(Port_outcome.Port_asked, ["/opt/bin/mpicc"]);
    assert_eq!(
        Port_outcome.Port_lines.unwrap(),
        [
            "cargo:rerun-if-env-changed=MPICC",
            "cargo:rerun-if-env-changed=OPENMX_SOURCE_LIB_DIRS",
            "cargo:rustc-link-lib=mpi",
        ]
    );
}

#[test]
fn Port_order_of_the_instructions_does_not_follow_the_profile() {
    let Port_set = [("OPENMX_SOURCE_LIB_DIRS", "/first:/second")];
    let Port_ordered = Port_linking(&[
        Port_MPI,
        Port_FFTW3,
        Port_ScaLAPACK,
        Port_LAPACK,
        Port_MPI_F08,
        Port_gfortran,
        Port_OpenMP,
        Port_Python312,
        Port_m,
    ]);
    let Port_lines = Port_after_rerun(Port_run(&Port_ordered, &Port_set, "-L/mpi -lmpi"));
    assert_eq!(
        Port_lines,
        [
            "cargo:rustc-link-search=native=/mpi",
            "cargo:rustc-link-lib=mpi",
            "cargo:rustc-link-search=native=/first",
            "cargo:rustc-link-search=native=/second",
            "cargo:rustc-link-lib=fftw3",
            "cargo:rustc-link-lib=scalapack-openmpi",
            "cargo:rustc-link-lib=lapack",
            "cargo:rustc-link-lib=blas",
            "cargo:rustc-link-lib=mpi_usempif08",
            "cargo:rustc-link-lib=gfortran",
            "cargo:rustc-link-lib=gomp",
            "cargo:rustc-link-lib=python3.12",
            "cargo:rustc-link-lib=m",
        ]
    );
    let Port_mixed = Port_linking(&[
        Port_m,
        Port_Python312,
        Port_OpenMP,
        Port_gfortran,
        Port_MPI_F08,
        Port_LAPACK,
        Port_ScaLAPACK,
        Port_FFTW3,
        Port_MPI,
        Port_m,
    ]);
    let Port_same = Port_after_rerun(Port_run(&Port_mixed, &Port_set, "-L/mpi -lmpi"));
    assert_eq!(Port_same, Port_lines);
}

#[test]
fn Port_empty_elements_of_the_library_directories_are_skipped() {
    let Port_declared = Port_linking(&[Port_MPI]);
    let Port_searched = |Port_value: &str| {
        let Port_set = [("OPENMX_SOURCE_LIB_DIRS", Port_value)];
        Port_run(&Port_declared, &Port_set, "").Port_lines.unwrap()[2..].to_vec()
    };
    assert!(Port_searched("").is_empty());
    assert!(Port_searched(":").is_empty());
    for Port_value in ["/first:/second", "/first:/second:", ":/first::/second"] {
        assert_eq!(
            Port_searched(Port_value),
            [
                "cargo:rustc-link-search=native=/first",
                "cargo:rustc-link-search=native=/second",
            ]
        );
    }
}

#[test]
fn Port_numerical_libraries_are_replaced_as_one_set() {
    let Port_scalapack = Port_linking(&[Port_MPI, Port_ScaLAPACK, Port_m]);
    let Port_lapack = Port_linking(&[Port_MPI, Port_LAPACK, Port_m]);
    let Port_default = [
        "cargo:rustc-link-lib=scalapack-openmpi",
        "cargo:rustc-link-lib=lapack",
        "cargo:rustc-link-lib=blas",
        "cargo:rustc-link-lib=m",
    ];
    // Not set: the default of each profile.
    assert_eq!(Port_numerical(&Port_scalapack, None), Port_default);
    assert_eq!(Port_numerical(&Port_lapack, None), Port_default[1..]);
    // Set: the same names for both profiles; an empty name is skipped.
    let Port_explicit = Some("scalapack-openmpi,lapack,,blas");
    assert_eq!(Port_numerical(&Port_scalapack, Port_explicit), Port_default);
    assert_eq!(Port_numerical(&Port_lapack, Port_explicit), Port_default);
    let Port_other = Some("mkl_scalapack_lp64,mkl_gf_lp64,mkl-core+x");
    let Port_named = [
        "cargo:rustc-link-lib=mkl_scalapack_lp64",
        "cargo:rustc-link-lib=mkl_gf_lp64",
        "cargo:rustc-link-lib=mkl-core+x",
        "cargo:rustc-link-lib=m",
    ];
    assert_eq!(Port_numerical(&Port_scalapack, Port_other), Port_named);
    assert_eq!(Port_numerical(&Port_lapack, Port_other), Port_named);
    // Empty: no numerical library.
    assert_eq!(Port_numerical(&Port_scalapack, Some("")), Port_default[3..]);
    assert_eq!(Port_numerical(&Port_lapack, Some("")), Port_default[3..]);
    // A name with another character fails.
    let Port_set = [("OPENMX_SOURCE_NUMERICAL_LIBS", "lapack,a;b")];
    for Port_declared in [&Port_scalapack, &Port_lapack] {
        let Port_outcome = Port_run(Port_declared, &Port_set, "");
        assert_eq!(
            Port_outcome.Port_lines.unwrap_err(),
            "OPENMX_SOURCE_NUMERICAL_LIBS: invalid numerical library name `a;b`"
        );
    }
}

#[test]
fn Port_libm_and_cfg_names_read_no_setting_and_ask_no_compiler_wrapper() {
    assert_eq!(
        Port_quiet(&Port_linking(&[Port_m])),
        ["cargo:rustc-link-lib=m"]
    );
    let Port_declared = Port_profile {
        Port_check_cfg: &["DECLARED", "DECLARED_TOO"],
        Port_cfg: &["SET"],
        ..PORT_PROFILE_NONE
    };
    assert_eq!(
        Port_quiet(&Port_declared),
        [
            "cargo:rustc-check-cfg=cfg(DECLARED)",
            "cargo:rustc-check-cfg=cfg(DECLARED_TOO)",
            "cargo:rustc-check-cfg=cfg(SET)",
            "cargo:rustc-cfg=SET",
        ]
    );
}

#[test]
fn Port_cfg_names_follow_the_rerun_instructions() {
    let Port_declared = Port_profile {
        Port_libraries: &[Port_MPI, Port_LAPACK, Port_m],
        Port_check_cfg: &["DECLARED"],
        ..PORT_PROFILE_NONE
    };
    let Port_lines = Port_after_rerun(Port_run(&Port_declared, &[], "-lmpi"));
    assert_eq!(
        Port_lines[..2],
        [
            "cargo:rustc-check-cfg=cfg(DECLARED)",
            "cargo:rustc-link-lib=mpi",
        ]
    );
}

#[test]
fn Port_feature_adds_its_libraries() {
    let Port_declared = Port_profile {
        Port_libraries: &[Port_m],
        Port_feature_libraries: &[("with-fft", &[Port_FFTW3])],
        ..PORT_PROFILE_NONE
    };
    let Port_without = Port_run(&Port_declared, &[], "");
    assert_eq!(Port_without.Port_lines.unwrap(), ["cargo:rustc-link-lib=m"]);
    let Port_with = Port_run(&Port_declared, &[("CARGO_FEATURE_WITH_FFT", "1")], "");
    assert_eq!(
        Port_with.Port_lines.unwrap(),
        [
            "cargo:rerun-if-env-changed=OPENMX_SOURCE_LIB_DIRS",
            "cargo:rustc-link-lib=fftw3",
            "cargo:rustc-link-lib=m",
        ]
    );

    let Port_python = Port_profile {
        Port_feature_libraries: &[("embed", &[Port_Python312])],
        Port_cfg: &["PY_SSIZE_T_CLEAN"],
        ..PORT_PROFILE_NONE
    };
    let Port_extension = [
        "cargo:rustc-check-cfg=cfg(PY_SSIZE_T_CLEAN)",
        "cargo:rustc-cfg=PY_SSIZE_T_CLEAN",
    ];
    assert_eq!(Port_quiet(&Port_python), Port_extension);
    let Port_embed = Port_run(&Port_python, &[("CARGO_FEATURE_EMBED", "1")], "");
    assert_eq!(
        Port_embed.Port_lines.unwrap(),
        [
            PORT_RERUN[1],
            Port_extension[0],
            Port_extension[1],
            "cargo:rustc-link-lib=python3.12",
        ]
    );
}

#[test]
fn Port_package_cfg_is_declared_for_every_package_and_set_for_its_own() {
    let Port_declared = Port_profile {
        Port_package_cfg: &[("first", &[]), ("second", &["ONLY_SECOND"])],
        ..PORT_PROFILE_NONE
    };
    let Port_first = Port_run(&Port_declared, &[("CARGO_PKG_NAME", "first")], "");
    assert_eq!(
        Port_first.Port_lines.unwrap(),
        ["cargo:rustc-check-cfg=cfg(ONLY_SECOND)"]
    );
    let Port_second = Port_run(&Port_declared, &[("CARGO_PKG_NAME", "second")], "");
    assert_eq!(
        Port_second.Port_lines.unwrap(),
        [
            "cargo:rustc-check-cfg=cfg(ONLY_SECOND)",
            "cargo:rustc-cfg=ONLY_SECOND",
        ]
    );
}

#[test]
fn Port_package_outside_the_profile_fails_before_the_compiler_wrapper() {
    let Port_declared = Port_profile {
        Port_libraries: &[Port_MPI],
        Port_package_cfg: &[("first", &[]), ("second", &[])],
        ..PORT_PROFILE_NONE
    };
    let Port_outcome = Port_run(&Port_declared, &[("CARGO_PKG_NAME", "third")], "-lmpi");
    assert_eq!(
        Port_outcome.Port_lines.unwrap_err(),
        "third: the profile of this build script does not name the package"
    );
    assert!(Port_outcome.Port_asked.is_empty());
}

#[test]
fn Port_another_target_fails_before_the_compiler_wrapper() {
    let Port_declared = Port_linking(&[Port_MPI, Port_ScaLAPACK, Port_m]);
    let Port_targets = [
        ("macos", "aarch64"),
        ("linux", "aarch64"),
        ("windows", "x86_64"),
    ];
    let Port_reason = "openmx-test: this port requires a Linux x86_64 target";
    for (Port_os, Port_arch) in Port_targets {
        let Port_set = [
            ("CARGO_CFG_TARGET_OS", Port_os),
            ("CARGO_CFG_TARGET_ARCH", Port_arch),
            ("MPICC", "/absent/mpicc"),
        ];
        let Port_outcome = Port_run(&Port_declared, &Port_set, PORT_OPEN_MPI);
        let Port_message = Port_outcome.Port_lines.unwrap_err();
        assert_eq!(
            Port_message,
            format!("{Port_reason}, not {Port_os} {Port_arch}")
        );
        assert!(Port_outcome.Port_asked.is_empty());
        for Port_name in Port_outcome.Port_read {
            assert!(Port_name.starts_with("CARGO_"), "{Port_name} was read");
        }
    }
}

/// Packages under `runtime/` without a build script. There is none: such a package would be
/// compiled without the target check of `Port_link`.
const PORT_WITHOUT_BUILD_SCRIPT: [&str; 0] = [];

/// The files below a directory of the repository whose path has the given ending, outside build
/// output directories. Cargo runs a test in the folder of its package, so the paths of this file
/// are relative. `CARGO_MANIFEST_DIR` would name the tree in which the test was compiled: another
/// checkout, when two of them share a target directory.
fn Port_files(Port_directory: &str, Port_ending: &str) -> Vec<PathBuf> {
    let mut Port_pending = vec![PathBuf::from(Port_directory)];
    let mut Port_found = Vec::new();
    while let Some(Port_path) = Port_pending.pop() {
        if Port_path.is_dir() && !Port_path.ends_with("target") {
            let Port_entries = std::fs::read_dir(&Port_path).unwrap();
            Port_pending.extend(Port_entries.map(|Port_entry| Port_entry.unwrap().path()));
        } else if Port_path.to_str().unwrap().ends_with(Port_ending) {
            Port_found.push(Port_path);
        }
    }
    assert!(
        !Port_found.is_empty(),
        "no {Port_ending} in {Port_directory}"
    );
    Port_found.sort();
    Port_found
}

/// The build script that the `[package]` table of a manifest names. The manifests of this
/// repository write one `key = value` on a line.
fn Port_named_script(Port_text: &str) -> Option<&str> {
    Port_text
        .lines()
        .map(str::trim)
        .skip_while(|Port_line| *Port_line != "[package]")
        .skip(1)
        .take_while(|Port_line| !Port_line.starts_with('['))
        .filter_map(|Port_line| Port_line.split_once('='))
        .find(|Port_pair| Port_pair.0.trim() == "build")
        .map(|Port_pair| Port_pair.1.trim().trim_matches('"'))
}

/// The path of the shared file in a build script that is that module and one call of it with
/// lists of names. A script with any other code, which could write a setting of its own or pass
/// the call by, gives `None`.
fn Port_shared_file(Port_code: &str) -> Option<String> {
    let Port_words: Vec<&str> = Port_code
        .lines()
        .map(|Port_line| Port_line.split("//").next().unwrap())
        .flat_map(str::split_whitespace)
        .collect();
    let Port_text = Port_words.join(" ");
    let Port_text = Port_text.strip_prefix("#![allow(non_snake_case)] #[path = \"")?;
    let (Port_path, Port_text) = Port_text.split_once("\"] mod Port_link; ")?;
    let Port_text = Port_text
        .strip_prefix("use Port_link::Port_library::*; ")
        .unwrap_or(Port_text);
    let Port_text = Port_text.strip_prefix("fn main() { Port_link::Port_link(&Port_link::")?;
    let Port_text = Port_text.strip_suffix("); }")?;
    let Port_lists = match Port_text.strip_prefix("Port_profile { ") {
        Some(Port_fields) => Port_fields.strip_suffix(" ..Port_link::PORT_PROFILE_NONE }")?,
        None => Port_text.strip_prefix("PORT_PROFILE_NONE")?,
    };
    let Port_marks = "_-\"&[](),: ";
    let Port_plain = |Port_one: char| Port_one.is_alphanumeric() || Port_marks.contains(Port_one);
    let Port_only_names = Port_lists.chars().all(Port_plain) && !Port_lists.contains("::");
    Port_only_names.then(|| Port_path.to_string())
}

#[test]
fn Port_every_package_under_runtime_builds_through_Port_link() {
    let Port_shared = Path::new("runtime/Port_link.rs").canonicalize().unwrap();
    for Port_manifest in Port_files("runtime", "/Cargo.toml") {
        let Port_package = Port_manifest.parent().unwrap();
        let Port_name = Port_package.to_str().unwrap();
        let Port_text = std::fs::read_to_string(&Port_manifest).unwrap();
        let Port_script = Port_package.join(Port_named_script(&Port_text).unwrap_or("build.rs"));
        if !Port_script.is_file() {
            let Port_excepted = PORT_WITHOUT_BUILD_SCRIPT.contains(&Port_name);
            assert!(Port_excepted, "{Port_name} has no build script");
            continue;
        }
        let Port_code = std::fs::read_to_string(&Port_script).unwrap();
        let Port_file = Port_shared_file(&Port_code).unwrap_or_else(|| {
            panic!("{Port_name}: the build script is not one call of Port_link with lists of names")
        });
        let Port_file = Port_script.parent().unwrap().join(Port_file);
        assert_eq!(
            Port_file.canonicalize().unwrap(),
            Port_shared,
            "{Port_name}"
        );
    }
}

/// What only `runtime/Port_link.rs` decides, as a source would write it: a library to link (an
/// attribute, or one inside `cfg_attr`) and the supported target.
const PORT_DECIDED: [&str; 4] = ["#[link(", "link(name", "target_os", "target_arch"];

#[test]
fn Port_no_source_names_a_library_or_a_target() {
    for Port_directory in ["runtime", "src"] {
        for Port_path in Port_files(Port_directory, ".rs") {
            let Port_code = std::fs::read_to_string(&Port_path).unwrap();
            for Port_one in PORT_DECIDED {
                assert!(
                    !Port_code.contains(Port_one),
                    "{}: {Port_one} is for runtime/Port_link.rs to decide",
                    Port_path.display()
                );
            }
        }
    }
}
