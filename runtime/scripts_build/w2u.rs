//! Port of `source/w2u`, the shell driver that deletes the carriage returns
//! of every `*.h` and `*.c` file of the current directory (Windows to Unix
//! line ends):
//!
//! ```text
//! ls *.h *.c > tmp_ls
//! ./w2u.prl > tmp_command
//! chmod 777 tmp_command
//! ./tmp_command
//! ```
//!
//! The steps and their boundaries are described in `Port_tmp_command`.
#![allow(non_snake_case)]

pub fn Port_main() -> i32 {
    crate::Port_tmp_command::Port_driver(&[b"*.h", b"*.c"], crate::Port_w2u_prl::Port_run)
}
