//! Rust-only driver shared by the ports of `source/sep_mpi` and `source/w2u`.
//!
//! Both originals are four-line shell scripts without a `#!` line (run by
//! the calling bash):
//!
//! ```text
//! ls *.c *.h *.dat > tmp_ls          (w2u: ls *.h *.c > tmp_ls)
//! ./sep_mpi.prl > tmp_command        (w2u: ./w2u.prl > tmp_command)
//! chmod 777 tmp_command
//! ./tmp_command
//! ```
//!
//! `ls` is the external listing product, called with the arguments bash
//! expands. The `.prl` step runs the linked Rust port of the Perl program
//! instead of a `./*.prl` file of the current directory. `chmod` and the
//! generated `tmp_command` script are executed here: each line must be one of
//! the command forms the `.prl` program writes for a plain file name
//! (`sed 's/MPI_Finalize/MPI_Finalize()/g' NAME > tmp_file`,
//! `cat NAME | tr -d '\r' > tmp_file`, `cp tmp_file NAME`, `rm tmp_file`).
//! A name that the shell would split, expand or read as an option is outside
//! the ported domain.
#![allow(non_snake_case)]

use crate::Port_shell::*;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

// Linux x86_64, as required by the crate.
const PORT_O_DIRECTORY: i32 = 0o200000;
const PORT_STALE: &[u8] = b"running tmp_command after its generation failed";

unsafe extern "C" {
    #[link_name = "euidaccess"]
    fn Port_euidaccess(Port_name: *const std::ffi::c_char, Port_mode: i32) -> i32;
}

/// The original script with its `ls` patterns and the port of its `.prl`
/// program. Only execute `./tmp_command` if this run generated it.
pub fn Port_driver(Port_patterns: &[&[u8]], Port_prl: fn(&mut dyn Write) -> i32) -> i32 {
    let Port_sh = Port_Sh::Port_new();
    // line 1: ls PATTERN... > tmp_ls
    let mut Port_words = vec![Port_W::Q(b"ls")];
    Port_words.extend(Port_patterns.iter().map(|Port_p| Port_W::U(Port_p)));
    Port_sh.Port_run_to(1, &Port_sh.Port_argv(&Port_words), b"tmp_ls");
    // line 2: ./X.prl > tmp_command
    let Port_target = Port_redirect_file(
        &Port_sh,
        2,
        b"tmp_command",
        Port_Redirect::Port_NoFollow,
        || Port_Out::Port_from(Port_prl),
    )
    // Line 2 has already reported the open error. Creation can be denied
    // while the lookup for chmod still reports a missing file.
    .map_err(|Port_e| fs::symlink_metadata("tmp_command").err().unwrap_or(Port_e));
    let (Port_file, Port_text) = match Port_target {
        Ok((Port_file, Port_out)) if Port_out.Port_status == 0 => {
            (Port_file, Some(Port_out.Port_data))
        }
        Err(Port_e) if Port_e.kind() == io::ErrorKind::NotFound => {
            return Port_execute(Port_sh, Err(Port_e), None);
        }
        Err(Port_e) if Port_e.kind() == io::ErrorKind::IsADirectory => {
            // Never follow a link or accept a file substituted after line 2.
            let Port_dir = fs::OpenOptions::new()
                .read(true)
                .custom_flags(PORT_O_DIRECTORY | PORT_O_NOFOLLOW)
                .open("tmp_command")
                .unwrap_or_else(|_| Port_outside(PORT_STALE));
            (Port_dir, None)
        }
        _ => Port_outside(PORT_STALE),
    };
    // line 3: chmod 777 tmp_command
    let Port_chmod = Port_file.set_permissions(fs::Permissions::from_mode(0o777));
    drop(Port_file);
    Port_execute(Port_sh, Port_chmod, Port_text.as_deref())
}

fn Port_execute(Port_sh: Port_Sh, Port_chmod: io::Result<()>, Port_text: Option<&[u8]>) -> i32 {
    const PORT_COMMAND: &std::ffi::CStr = c"./tmp_command";
    const PORT_R_OK: i32 = 4;
    const PORT_X_OK: i32 = 1;
    let Port_start_err =
        |Port_e: &io::Error| Port_sh.Port_start_err(4, PORT_COMMAND.to_bytes(), Port_e);
    if let Err(Port_e) = Port_chmod {
        let Port_missing = Port_e.kind() == io::ErrorKind::NotFound;
        let Port_what = if Port_missing {
            "cannot access"
        } else {
            "changing permissions of"
        };
        Port_sh.Port_file_err("chmod", Port_what, b"tmp_command", &Port_e);
        if Port_missing {
            return Port_start_err(&Port_e);
        }
    }
    let Some(Port_text) = Port_text else {
        return Port_start_err(&io::ErrorKind::IsADirectory.into());
    };
    // Line 4 needs read and execute permission. Interpret only the bytes written
    // by this invocation, never a replacement or a later edit of tmp_command.
    // SAFETY: the path is a NUL-terminated literal. Check the effective credentials.
    if unsafe { Port_euidaccess(PORT_COMMAND.as_ptr(), PORT_R_OK | PORT_X_OK) } != 0 {
        return Port_start_err(&io::Error::last_os_error());
    }
    let Port_script = Port_Sh {
        Port_argv0: PORT_COMMAND.to_bytes().to_vec(),
        ..Port_sh
    };
    let mut Port_status = 0;
    for (Port_n, Port_line) in (1..).zip(Port_lines(Port_text).0) {
        Port_status = Port_command(&Port_script, Port_n, Port_line).unwrap_or_else(|| {
            Port_outside(&Port_cat(&[
                b"the command `",
                Port_line,
                b"' of tmp_command (not one of the generated forms with a plain file name)",
            ]))
        });
    }
    Port_status
}

/// Run one line of `tmp_command` and return its exit status, or `None` for a
/// line that has none of the four forms.
fn Port_command(Port_sh: &Port_Sh, Port_n: u32, Port_line: &[u8]) -> Option<i32> {
    let Port_name = |Port_before: &[u8], Port_after: &[u8]| {
        Port_line
            .strip_prefix(Port_before)?
            .strip_suffix(Port_after)
            .filter(|name| Port_plain(name))
    };
    if Port_line == b"rm tmp_file" {
        return Some(Port_rm(Port_sh, "", &[b"tmp_file".to_vec()]));
    }
    if let Some(name) = Port_name(b"cp tmp_file ", b"") {
        return Some(Port_cp(Port_sh, &[b"tmp_file".to_vec(), name.to_vec()]));
    }
    if let Some(name) = Port_name(b"sed 's/MPI_Finalize/MPI_Finalize()/g' ", b" > tmp_file") {
        return Some(Port_filter(Port_sh, Port_n, "sed", name, |Port_data| {
            Port_sed_replace_all(Port_data, b"MPI_Finalize", b"MPI_Finalize()")
        }));
    }
    let name = Port_name(b"cat ", b" | tr -d '\\r' > tmp_file")?;
    Some(Port_filter(Port_sh, Port_n, "cat", name, Port_tr_d_cr))
}

/// A name that the generated command lines carry as one operand: bash neither
/// splits nor expands it, and it is not an option.
fn Port_plain(Port_name: &[u8]) -> bool {
    !Port_name.is_empty()
        && Port_name[0] != b'-'
        && Port_name
            .iter()
            .all(|&Port_c| Port_c.is_ascii_alphanumeric() || b"._+,/:@%^=-".contains(&Port_c))
}

/// `TOOL NAME > tmp_file`, for `cat` with `| tr -d '\r'` between the two.
fn Port_filter(
    Port_sh: &Port_Sh,
    Port_n: u32,
    Port_tool: &str,
    name: &[u8],
    Port_f: fn(&[u8]) -> Port_Bytes,
) -> i32 {
    Port_redirect(Port_sh, Port_n, b"tmp_file", false, || {
        match Port_read_operand(Port_sh, Port_tool, name, None) {
            Ok(Port_data) => Port_Out::Port_ok(Port_f(&Port_data)),
            // The exit status of the pipeline is that of tr.
            Err(_) if Port_tool == "cat" => Port_Out::Port_ok(Vec::new()),
            Err(Port_status) => Port_Out::Port_fail(Port_status),
        }
    })
}

/// `tr -d '\r'`.
fn Port_tr_d_cr(Port_data: &[u8]) -> Port_Bytes {
    Port_data
        .iter()
        .copied()
        .filter(|&Port_c| Port_c != b'\r')
        .collect()
}

#[cfg(test)]
fn Port_stale_tmp_command(Port_main: fn() -> i32) {
    use std::os::unix::fs::{symlink, DirBuilderExt};
    use std::{env, path::Path, process};

    // Isolate this test in a separate working directory because `Port_outside` exits the process.
    const PORT_CHILD: &str = "PORT_TEST_STALE_TMP_COMMAND";
    const PORT_SCRIPT: &str = "cp tmp_file a.c\nrm tmp_file\n";
    let Port_thread = std::thread::current();
    let Port_test = Port_thread.name().unwrap();
    if env::var(PORT_CHILD).as_deref() == Ok(Port_test) {
        process::exit(match env::var("PORT_TEST_STAGE").as_deref() {
            Ok("driver") => Port_main(),
            Ok("failed-write") => Port_driver(&[b"*.c"], |Port_w| {
                Port_w.write_all(PORT_SCRIPT.as_bytes()).unwrap();
                1
            }),
            // Replace the path after the redirect opened the file, before line 3.
            Ok("replace") => Port_driver(&[b"*.c"], |Port_w| {
                fs::rename("replacement", "tmp_command").unwrap();
                Port_w.write_all(b"cp tmp_file current.c\n").unwrap();
                0
            }),
            // Substitute only chmod's EPERM. The permission check uses the actual file.
            Ok("chmod") => Port_execute(
                Port_Sh::Port_new(),
                Err(io::Error::from_raw_os_error(1)),
                Some(PORT_SCRIPT.as_bytes()),
            ),
            _ => unreachable!(),
        });
    }

    let Port_dir = Path::new(env!("OUT_DIR")).join(format!("{Port_test}-{}", process::id()));
    let Port_private =
        |Port_path: &Path| fs::DirBuilder::new().mode(0o700).create(Port_path).unwrap();
    Port_private(&Port_dir);
    let Port_files = [
        ("tmp_command", PORT_SCRIPT),
        ("tmp_file", "stale replacement\n"),
        ("a.c", "MPI_Finalize\r\n"),
        ("a.h", ""),
        ("a.dat", ""),
    ];
    for (Port_name, Port_text) in Port_files {
        fs::write(Port_dir.join(Port_name), Port_text).unwrap();
    }
    let Port_old = Port_dir.join("tmp_command");
    let Port_run = |Port_stage: &str, Port_mode| {
        if let Some(Port_mode) = Port_mode {
            fs::set_permissions(&Port_old, fs::Permissions::from_mode(Port_mode)).unwrap();
        }
        process::Command::new(env::current_exe().unwrap())
            .args(["--exact", Port_test])
            .env(PORT_CHILD, Port_test)
            .env("PORT_TEST_STAGE", Port_stage)
            .current_dir(&Port_dir)
            .output()
            .unwrap()
    };
    let Port_snapshot = || Port_files.map(|(Port_name, _)| fs::read(Port_dir.join(Port_name)));
    let Port_output = Port_run("driver", Some(0o444));
    let Port_mode =
        |Port_path: &Path| fs::metadata(Port_path).unwrap().permissions().mode() & 0o777;
    let Port_old_mode = Port_mode(&Port_old);
    let Port_stale = Port_snapshot();
    let Port_failed = Port_run("failed-write", Some(0o700));
    let Port_partial = Port_snapshot();
    let Port_denied = Port_run("chmod", Some(0o600));
    let Port_after = Port_snapshot();
    let Port_replacement = Port_dir.join("replacement");
    fs::write(&Port_replacement, PORT_SCRIPT).unwrap();
    fs::set_permissions(&Port_replacement, fs::Permissions::from_mode(0o700)).unwrap();
    let Port_replaced = Port_run("replace", None);
    let Port_replaced_mode = Port_mode(&Port_old);
    let Port_current = fs::read(Port_dir.join("current.c"));
    let Port_replaced_files = Port_snapshot();
    let Port_allowed = Port_run("chmod", Some(0o700));
    let Port_copied = fs::read(Port_dir.join("a.c"));
    let Port_removed = !Port_dir.join("tmp_file").exists();
    let Port_run_link = |Port_name: &str| {
        fs::remove_file(&Port_old).unwrap();
        symlink(Port_name, &Port_old).unwrap();
        Port_run("driver", None)
    };
    let Port_missing = Port_run_link("missing/command");
    let Port_file_link = Port_run_link("a.c");
    let Port_link_data = fs::read(Port_dir.join("a.c"));
    let Port_other = Port_dir.join("other");
    Port_private(&Port_other);
    let Port_link = Port_run_link("other");
    let Port_link_mode = Port_mode(&Port_other);
    fs::remove_file(&Port_old).unwrap();
    fs::rename(&Port_other, &Port_old).unwrap();
    let Port_directory = Port_run("driver", None);
    let Port_dir_mode = Port_mode(&Port_old);
    fs::remove_dir_all(Port_dir).unwrap();

    assert_eq!(Port_output.status.code(), Some(78), "{Port_output:?}");
    let Port_err = String::from_utf8_lossy(&Port_output.stderr);
    assert!(Port_err.contains("line 2: tmp_command:"), "{Port_err}");
    assert!(Port_err.contains("PORT: running tmp_command"), "{Port_err}");
    assert_eq!(Port_old_mode, 0o444);
    assert_eq!(Port_failed.status.code(), Some(78), "{Port_failed:?}");
    assert_eq!(Port_denied.status.code(), Some(126), "{Port_denied:?}");
    let Port_chmod = "chmod: changing permissions of 'tmp_command': Operation not permitted\n";
    let Port_err = String::from_utf8_lossy(&Port_denied.stderr);
    assert!(Port_err.starts_with(Port_chmod), "{Port_err}");
    assert!(
        Port_err.ends_with(": line 4: ./tmp_command: Permission denied\n"),
        "{Port_err}"
    );
    assert_eq!(Port_replaced.status.code(), Some(0), "{Port_replaced:?}");
    assert_eq!(Port_replaced_mode, 0o700);
    assert_eq!(Port_current.unwrap(), b"stale replacement\n");
    for Port_snapshot in [Port_stale, Port_partial, Port_after, Port_replaced_files] {
        for ((Port_name, Port_text), Port_data) in Port_files.into_iter().zip(Port_snapshot) {
            assert_eq!(Port_data.unwrap(), Port_text.as_bytes(), "{Port_name}");
        }
    }
    assert_eq!(Port_allowed.status.code(), Some(0), "{Port_allowed:?}");
    assert_eq!(Port_allowed.stderr, Port_chmod.as_bytes());
    assert_eq!(Port_copied.unwrap(), b"stale replacement\n");
    assert!(Port_removed);
    assert_eq!(Port_missing.status.code(), Some(127), "{Port_missing:?}");
    assert_eq!(Port_file_link.status.code(), Some(78), "{Port_file_link:?}");
    assert_eq!(Port_link_data.unwrap(), b"stale replacement\n");
    assert_eq!(Port_link.status.code(), Some(78), "{Port_link:?}");
    assert_eq!(Port_link_mode, 0o700);
    assert_eq!(
        Port_directory.status.code(),
        Some(126),
        "{Port_directory:?}"
    );
    assert_eq!(Port_dir_mode, 0o777);
    let Port_err = String::from_utf8_lossy(&Port_directory.stderr);
    assert!(
        Port_err.contains(": line 2: tmp_command: Is a directory\n"),
        "{Port_err}"
    );
    assert!(
        Port_err.ends_with(": line 4: ./tmp_command: Is a directory\n"),
        "{Port_err}"
    );
}

#[test]
fn Port_sep_mpi_old_tmp() {
    Port_stale_tmp_command(crate::sep_mpi::Port_main);
}

#[test]
fn Port_w2u_old_tmp() {
    Port_stale_tmp_command(crate::w2u::Port_main);
}
