//! Port of `source/run.dat`, the bash driver of the `filA3.py` checker:
//!
//! ```text
//! #!/bin/bash
//! rm -f p
//! for name in *.c
//! do echo "FILE=" $name >>p ; /lib/cpp $name |  python filA3.py >>p
//! done
//! ```
//!
//! The loop, the `FILE=` lines, the unquoted `$name` expansions and the
//! redirections keep bash's behaviour; `/lib/cpp` is the external C
//! preprocessor product. The original's `python filA3.py` stage (a Python 2
//! interpreter running the `filA3.py` found in the current directory) is the
//! Rust port of `filA3.py` run in this process on the preprocessor's pipe.
#![allow(non_snake_case)]

use crate::Port_shell::*;
use std::io::{self, BufRead, BufReader};
use std::process::Stdio;

/// `/lib/cpp $name |  python filA3.py >>p` (line 4); returns the status of
/// the pipeline's last command.
fn Port_pipeline(Port_sh: &Port_Sh, name: &[u8]) -> i32 {
    let Port_cpp = Port_sh.Port_argv(&[Port_W::Q(b"/lib/cpp"), Port_W::U(name)]);
    let mut Port_child = Port_sh.Port_start(4, &Port_cpp, Stdio::piped()).ok();
    let mut Port_in: Box<dyn BufRead> =
        match Port_child.as_mut().and_then(|Port_c| Port_c.stdout.take()) {
            Some(Port_pipe) => Box::new(BufReader::new(Port_pipe)),
            None => Box::new(io::empty()),
        };
    // When the redirection fails, in the process of the second command, the
    // preprocessor still runs and finds its pipe closed.
    let Port_status = Port_redirect(Port_sh, 4, b"p", true, || {
        Port_Out::Port_from(|Port_w| crate::filA3::Port_run(&mut Port_in, Port_w))
    });
    drop(Port_in);
    if let Some(mut Port_c) = Port_child {
        let _ = Port_c.wait();
    }
    Port_status
}

pub fn Port_main() -> i32 {
    let Port_sh = Port_Sh::Port_new();
    // line 2: rm -f p
    Port_rm(&Port_sh, "-f", &[b"p".to_vec()]);
    // line 3: for name in *.c
    let mut Port_status = 0;
    for name in Port_sh.Port_argv(&[Port_W::U(b"*.c")]) {
        // line 4: echo "FILE=" $name >>p
        let Port_args = Port_sh.Port_argv(&[Port_W::Q(b"FILE="), Port_W::U(&name)]);
        Port_redirect(&Port_sh, 4, b"p", true, || {
            Port_Out::Port_ok(Port_echo(&Port_args))
        });
        // line 4: /lib/cpp $name |  python filA3.py >>p
        Port_status = Port_pipeline(&Port_sh, &name);
    }
    Port_status
}
