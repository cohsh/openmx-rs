//! Port of `source/w2u.prl` (Perl): for every name listed in `tmp_ls`, print
//! the three shell commands that delete the carriage returns of that file.
//!
//! ```text
//! $file = "tmp_ls";
//! open(INPUTFILE,$file);
//! while ($name = <INPUTFILE>){
//!  chop($name);
//!  print"cat $name | tr -d '\\r' > tmp_file\n";
//!  print"cp tmp_file $name\n";
//!  print"rm tmp_file\n";
//! }
//! close(INPUTFILE);
//! ```
//!
//! `'\\r'` in the Perl string prints the two characters `\r`. The unchecked
//! `open`, the implicit `defined` test and `chop` follow `sep_mpi.prl`.
#![allow(non_snake_case)]

use std::io::Write;

/// The original program writing to `Port_w`.
pub fn Port_run(Port_w: &mut dyn Write) -> i32 {
    let file = "tmp_ls";
    crate::Port_sep_mpi_prl::Port_commands(file, Port_w, |name| {
        crate::Port_shell::Port_cat(&[b"cat ", name, b" | tr -d '\\r' > tmp_file\n"])
    })
}

/// `./w2u.prl` on standard output.
pub fn Port_main() -> i32 {
    crate::Port_sep_mpi_prl::Port_perl_main(Port_run)
}
