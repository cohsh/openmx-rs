//! Port of `source/sep_mpi.prl` (Perl): for every name listed in `tmp_ls`,
//! print the three shell commands that rewrite `MPI_Finalize` to
//! `MPI_Finalize()` in that file.
//!
//! ```text
//! $file = "tmp_ls";
//! open(INPUTFILE,$file);
//! while ($name = <INPUTFILE>){
//!  chop($name);
//!  print"sed 's/MPI_Finalize/MPI_Finalize()/g' $name > tmp_file\n";
//!  print"cp tmp_file $name\n";
//!  print"rm tmp_file\n";
//! }
//! close(INPUTFILE);
//! ```
//!
//! The original's unchecked `open` and Perl's implicit `defined` test of
//! `while ($name = <INPUTFILE>)` are kept: a missing `tmp_ls` prints nothing,
//! and a last line without a newline (even `0`) is processed with `chop`
//! removing its last byte.
#![allow(non_snake_case)]

use crate::Port_shell::{Port_Bytes, Port_cat, Port_eprint, Port_stdio, Port_strerror};
use std::fs::File;
use std::io::{BufRead, BufReader, Write};

/// The loop over `INPUTFILE` with `chop`; `Port_print` receives each `$name`.
pub fn Port_names(file: &str, Port_print: &mut dyn FnMut(&[u8])) {
    let Ok(Port_handle) = File::open(file) else {
        return;
    };
    let mut INPUTFILE = BufReader::new(Port_handle);
    loop {
        let mut name = Vec::new();
        match INPUTFILE.read_until(b'\n', &mut name) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        // chop($name)
        name.pop();
        Port_print(&name);
    }
}

/// Both Perl scripts differ only in the filter before cp and rm.
pub(crate) fn Port_commands(
    file: &str,
    Port_w: &mut dyn Write,
    Port_filter: impl Fn(&[u8]) -> Port_Bytes,
) -> i32 {
    Port_names(file, &mut |name| {
        let _ = Port_w.write_all(&Port_filter(name));
        let _ = Port_w.write_all(&Port_cat(&[b"cp tmp_file ", name, b"\n"]));
        let _ = Port_w.write_all(b"rm tmp_file\n");
    });
    0
}

/// The original program writing to `Port_w`.
pub fn Port_run(Port_w: &mut dyn Write) -> i32 {
    let file = "tmp_ls";
    Port_commands(file, Port_w, |name| {
        Port_cat(&[
            b"sed 's/MPI_Finalize/MPI_Finalize()/g' ",
            name,
            b" > tmp_file\n",
        ])
    })
}

/// Perl reports the underlying error when flushing stdout at process exit.
pub(crate) fn Port_perl_main(Port_f: fn(&mut dyn Write) -> i32) -> i32 {
    Port_stdio(
        |_, Port_w| Port_f(Port_w),
        |Port_e, _| {
            Port_eprint(&Port_cat(&[
                b"Unable to flush stdout: ",
                &Port_strerror(Port_e),
                b"\n",
            ]));
            1
        },
    )
}

/// `./sep_mpi.prl` on standard output.
pub fn Port_main() -> i32 {
    Port_perl_main(Port_run)
}
