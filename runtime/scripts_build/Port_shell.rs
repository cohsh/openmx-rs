//! Rust-only bash and text-tool layer shared by the ports of the shell
//! scripts: `work/MX_TRAP.sh`, `work/MX_TRAP2.sh`, `work/calc_RCP.sh`,
//! `source/sep_mpi`, `source/w2u` and `source/run.dat`, and by the `cp` and
//! `rm` recipes of `source/makefile`.
//!
//! The originals express their processing as shell control flow plus grep,
//! sed, cut, paste, awk, sort, wc, head, tail, expr, seq, more, expand, cat,
//! cp, rm, touch, mkdir and the bash builtins echo, read, test, cd and pwd.
//! Each of those steps is implemented here once, reproducing the observable
//! behaviour of the reference platform (bash 5.2.21, GNU coreutils 9.4, GNU
//! sed 4.9, GNU grep 3.11, GNU Awk 5.2.1 as `/usr/bin/awk`, util-linux 2.39.3
//! `more`) with the messages of the C locale, for exactly the forms the
//! scripts use. Pathname expansion sorts in the locale of the environment, as
//! bash does.
//!
//! The scripts share handlers for shell operations and errors. These include
//! Bash diagnostics with source line numbers ([`Port_Sh::Port_line_err`]),
//! redirections (`Port_Sh::Port_open`), external commands such as `ls`,
//! `/lib/cpp`, `mpirun` and `conda` ([`Port_Sh::Port_start`]), file operands
//! ([`Port_read_operand`]), partial read or write failures ([`Port_done`]) and
//! inputs outside the supported domain ([`Port_outside`]). Each script module
//! retains its own sed and awk programs and pipelines. The build logic in
//! `makefile.rs` invokes Cargo directly in place of the original compilers.
//! This invocation is separate from the translated shell commands.
#![allow(non_snake_case, non_camel_case_types)]

use std::ffi::{CStr, CString, OsStr};
use std::fs;
use std::io::{self, BufRead, IsTerminal, Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};

pub type Port_Bytes = Vec<u8>;

unsafe extern "C" {
    fn setlocale(Port_category: i32, Port_locale: *const std::ffi::c_char)
        -> *mut std::ffi::c_char;
    fn strcoll(Port_a: *const std::ffi::c_char, Port_b: *const std::ffi::c_char) -> i32;
    fn strerror(Port_errnum: i32) -> *const std::ffi::c_char;
    fn access(Port_name: *const std::ffi::c_char, Port_mode: i32) -> i32;
    fn utimes(Port_name: *const std::ffi::c_char, Port_times: *const std::ffi::c_void) -> i32;
}

/// glibc `LC_COLLATE` of the Linux x86_64 target that the build script requires.
const PORT_LC_COLLATE: i32 = 3;
const PORT_W_OK: i32 = 2;
pub(crate) const PORT_O_NOFOLLOW: i32 = 0o400000;
const PORT_ENOEXEC: i32 = 8;
const PORT_ENOTDIR: i32 = 20;

/// glibc message text of an errno value (the reference tools run in the C locale).
pub fn Port_strerror(Port_error: &io::Error) -> Port_Bytes {
    match Port_error.raw_os_error() {
        Some(Port_code) => unsafe { CStr::from_ptr(strerror(Port_code)) }
            .to_bytes()
            .to_vec(),
        None => Port_error.to_string().into_bytes(),
    }
}

/// Result of one emulated command: standard output bytes and exit status.
pub struct Port_Out {
    pub Port_data: Port_Bytes,
    pub Port_status: i32,
}

/// A generated script must not follow a link when opening its output.
#[allow(clippy::enum_variant_names)]
pub(crate) enum Port_Redirect {
    Port_Write,
    Port_Append,
    Port_NoFollow,
}

impl Port_Out {
    pub fn Port_ok(Port_data: Port_Bytes) -> Port_Out {
        Port_Out {
            Port_data,
            Port_status: 0,
        }
    }

    /// A ported program that writes its standard output to the given stream.
    pub fn Port_from(Port_program: impl FnOnce(&mut dyn Write) -> i32) -> Port_Out {
        let mut Port_data = Vec::new();
        let Port_status = Port_program(&mut Port_data);
        Port_Out {
            Port_data,
            Port_status,
        }
    }

    /// A command that failed before it wrote anything to standard output.
    pub fn Port_fail(Port_status: i32) -> Port_Out {
        Port_Out {
            Port_data: Vec::new(),
            Port_status,
        }
    }
}

/// A word of a simple command: quoted (one literal word) or unquoted
/// (IFS field splitting and pathname expansion apply).
pub enum Port_W<'a> {
    Q(&'a [u8]),
    U(&'a [u8]),
}

/// Concatenate byte pieces.
pub fn Port_cat(Port_parts: &[&[u8]]) -> Port_Bytes {
    Port_parts.concat()
}

/// `$(...)`: command substitution removes all trailing newlines.
pub fn Port_subst(Port_data: &[u8]) -> Port_Bytes {
    let mut Port_end = Port_data.len();
    while Port_end > 0 && Port_data[Port_end - 1] == b'\n' {
        Port_end -= 1;
    }
    Port_data[..Port_end].to_vec()
}

/// Lines of a byte stream without their terminators, and whether the final
/// line ended with a newline (an empty stream has no lines).
pub fn Port_lines(Port_data: &[u8]) -> (Vec<&[u8]>, bool) {
    if Port_data.is_empty() {
        return (Vec::new(), true);
    }
    let Port_body = Port_data.strip_suffix(b"\n");
    let Port_terminated = Port_body.is_some();
    (
        Port_body
            .unwrap_or(Port_data)
            .split(|&Port_c| Port_c == b'\n')
            .collect(),
        Port_terminated,
    )
}

/// The default `$IFS` of bash, also the default field separator of awk.
pub fn Port_is_ifs(Port_c: u8) -> bool {
    Port_c == b' ' || Port_c == b'\t' || Port_c == b'\n'
}

/// isspace(3) of the C locale, also the whitespace of CPython 2.7 strings.
pub fn Port_isspace(Port_c: u8) -> bool {
    Port_is_ifs(Port_c) || matches!(Port_c, 0x0b | 0x0c | b'\r')
}

/// The non-empty fields between runs of the separator bytes: IFS splitting of
/// an unquoted expansion, default-FS awk fields and Python's `str.split()`.
pub fn Port_split(Port_value: &[u8], Port_separator: fn(u8) -> bool) -> Vec<Port_Bytes> {
    Port_value
        .split(|&Port_c| Port_separator(Port_c))
        .filter(|Port_f| !Port_f.is_empty())
        .map(|Port_f| Port_f.to_vec())
        .collect()
}

fn Port_path(Port_name: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(Port_name))
}

/// `FOLDER/NAME` with one slash between them, or NAME for the empty folder.
fn Port_below(Port_folder: &[u8], Port_name: &[u8]) -> Port_Bytes {
    let Port_slash: &[u8] = if Port_folder.is_empty() || Port_folder.ends_with(b"/") {
        b""
    } else {
        b"/"
    };
    Port_cat(&[Port_folder, Port_slash, Port_name])
}

/// The C escape of a byte that is not printable: a letter or three octal digits.
fn Port_c_escape(Port_c: u8) -> Port_Bytes {
    match Port_c {
        7..=13 => vec![b'\\', b"abtnvfr"[usize::from(Port_c) - 7]],
        _ => format!("\\{Port_c:03o}").into_bytes(),
    }
}

/// Shell quoting of a name in a coreutils message (gnulib `quotearg` in the C
/// locale). `quoteaf` always quotes (`Port_always`); `quotef` leaves a name
/// without quotes unless a character of it is special to some shell or `:`.
pub fn Port_quote(Port_name: &[u8], Port_always: bool) -> Port_Bytes {
    let Port_printable = |Port_c: u8| (b' '..0x7f).contains(&Port_c);
    let mut Port_special = Port_always || Port_name.is_empty();
    // An apostrophe selects double quotes when no other character needs care.
    let mut Port_double = Port_name.contains(&b'\'');
    for (Port_k, &Port_c) in Port_name.iter().enumerate() {
        Port_special |= match Port_c {
            b'#' | b'~' => Port_k == 0,
            b'{' | b'}' => Port_name.len() == 1,
            _ => !Port_printable(Port_c) || b" !\"$&'()*:;<=>?[\\^`|".contains(&Port_c),
        };
        Port_double &= match Port_c {
            b'#' | b'~' => Port_k == 0,
            _ => Port_c.is_ascii_alphanumeric() || b" %'+,-./:@]_".contains(&Port_c),
        };
    }
    if !Port_special {
        return Port_name.to_vec();
    }
    if Port_double {
        return Port_cat(&[b"\"", Port_name, b"\""]);
    }
    let mut Port_out = vec![b'\''];
    let mut Port_escaped = false;
    for &Port_c in Port_name {
        if Port_printable(Port_c) {
            if Port_c == b'\'' {
                Port_out.extend_from_slice(b"'\\''");
            } else {
                if Port_escaped {
                    Port_out.extend_from_slice(b"''");
                }
                Port_out.push(Port_c);
            }
            Port_escaped = false;
            continue;
        }
        if !Port_escaped {
            Port_out.extend_from_slice(b"'$'");
            Port_escaped = true;
        }
        Port_out.extend(Port_c_escape(Port_c));
    }
    Port_out.push(b'\'');
    Port_out
}

/// The other quoting of the coreutils messages (gnulib `quote` in the C
/// locale), for an argument that need not be a file: C escapes in apostrophes.
fn Port_quote_word(Port_word: &[u8]) -> Port_Bytes {
    let mut Port_out = vec![b'\''];
    for &Port_c in Port_word {
        match Port_c {
            b'\'' | b'\\' => Port_out.extend([b'\\', Port_c]),
            b' '..=b'~' => Port_out.push(Port_c),
            _ => Port_out.extend(Port_c_escape(Port_c)),
        }
    }
    Port_out.push(b'\'');
    Port_out
}

// ---------------------------------------------------------------------------
// Standard streams of the process
// ---------------------------------------------------------------------------

thread_local! {
    /// Standard output and error of the emulated commands of this thread
    /// while [`Port_capture`] runs.
    static PORT_CAPTURE: std::cell::RefCell<Option<[Port_Bytes; 2]>> =
        const { std::cell::RefCell::new(None) };
}

/// Run `Port_f` and return what its emulated commands wrote to standard
/// output and error in this thread.
pub fn Port_capture(Port_f: impl FnOnce()) -> [Port_Bytes; 2] {
    PORT_CAPTURE.set(Some(Default::default()));
    Port_f();
    PORT_CAPTURE.take().unwrap_or_default()
}

/// Append to the current thread's capture (0 = stdout, 1 = stderr); false
/// when the thread is not capturing.
fn Port_captured(Port_stream: usize, Port_bytes: &[u8]) -> bool {
    PORT_CAPTURE.with_borrow_mut(|Port_c| match Port_c {
        Some(Port_buffers) => {
            Port_buffers[Port_stream].extend_from_slice(Port_bytes);
            true
        }
        None => false,
    })
}

/// Stop at an input outside the ported domain, after writing what this
/// thread has captured. The exit status 78 is that of every unported branch
/// of this repository.
pub fn Port_outside(Port_what: &[u8]) -> ! {
    if let Some([Port_out, Port_err]) = PORT_CAPTURE.take() {
        let _ = io::stdout().lock().write_all(&Port_out);
        let _ = io::stderr().lock().write_all(&Port_err);
    }
    let _ = io::stdout().lock().flush();
    let _ = io::stderr().lock().write_all(&Port_cat(&[
        b"PORT: ",
        Port_what,
        b" is outside the ported domain\n",
    ]));
    crate::port_exit::port_exit_after(|_| ())
}

/// The value of a read or a write. Every command has its own answer to one
/// that fails (a full disk, a closed pipe, a folder as standard input), so a
/// failure is outside the ported domain.
pub fn Port_done<T>(Port_name: &[u8], Port_result: io::Result<T>) -> T {
    Port_result.unwrap_or_else(|Port_e| {
        Port_outside(&Port_cat(&[
            b"the error `",
            &Port_strerror(&Port_e),
            b"' of ",
            Port_name,
        ]))
    })
}

pub(crate) fn Port_eprint(Port_bytes: &[u8]) {
    if Port_captured(1, Port_bytes) {
        return;
    }
    let mut Port_e = io::stderr().lock();
    let _ = Port_e.write_all(Port_bytes);
    let _ = Port_e.flush();
}

/// The scripts ignore the result of print. Record the first failure at the
/// interface they use, including write_all's own errors such as WriteZero.
struct Port_Output<W> {
    Port_writer: W,
    Port_first: Option<io::Error>,
}

impl<W> Port_Output<W> {
    fn Port_record<T>(&mut self, Port_op: impl FnOnce(&mut W) -> io::Result<T>) -> io::Result<T> {
        Port_op(&mut self.Port_writer).map_err(|Port_e| {
            if self.Port_first.is_some() {
                return Port_e;
            }
            // io::Error is not Clone. Keep the original for the interpreter.
            let Port_copy = match Port_e.raw_os_error() {
                Some(Port_errno) => io::Error::from_raw_os_error(Port_errno),
                None => io::Error::new(Port_e.kind(), Port_e.to_string()),
            };
            self.Port_first = Some(Port_e);
            Port_copy
        })
    }
}

impl<W: Write> Write for Port_Output<W> {
    fn write(&mut self, Port_bytes: &[u8]) -> io::Result<usize> {
        self.Port_record(|Port_w| Port_w.write(Port_bytes))
    }

    fn write_all(&mut self, Port_bytes: &[u8]) -> io::Result<()> {
        self.Port_record(|Port_w| Port_w.write_all(Port_bytes))
    }

    fn flush(&mut self) -> io::Result<()> {
        self.Port_record(Write::flush)
    }
}

/// Run a standalone program. Its interpreter decides how an output failure
/// affects the diagnostic and the script's exit status.
pub fn Port_stdio(
    Port_f: impl FnOnce(&mut dyn BufRead, &mut dyn Write) -> i32,
    Port_output_error: impl FnOnce(&io::Error, i32) -> i32,
) -> i32 {
    Port_stdio_to(
        io::BufWriter::new(io::stdout().lock()),
        |Port_w| Port_f(&mut io::stdin().lock(), Port_w),
        Port_output_error,
    )
}

fn Port_stdio_to<W: Write>(
    Port_writer: io::BufWriter<W>,
    Port_f: impl FnOnce(&mut dyn Write) -> i32,
    Port_output_error: impl FnOnce(&io::Error, i32) -> i32,
) -> i32 {
    let mut Port_w = Port_Output {
        Port_writer,
        Port_first: None,
    };
    let Port_status = Port_f(&mut Port_w);
    let _ = Port_w.flush();
    // Do not retry a failed final flush when dropping the buffer.
    drop(Port_w.Port_writer.into_parts());
    match Port_w.Port_first {
        Some(Port_e) => Port_output_error(&Port_e, Port_status),
        None => Port_status,
    }
}

// ---------------------------------------------------------------------------
// Shell state, builtins, redirections and external commands
// ---------------------------------------------------------------------------

pub struct Port_Sh {
    /// `$0` used in bash diagnostics.
    pub Port_argv0: Port_Bytes,
    /// Logical working directory (`$PWD`).
    pub Port_pwd: Port_Bytes,
    /// `$OLDPWD`, where bash has one for its commands.
    pub Port_oldpwd: Option<Port_Bytes>,
}

/// bash `sh_canonpath` for absolute paths: drop `.`, resolve `..` lexically,
/// collapse slashes.
fn Port_canonpath(Port_name: &[u8]) -> Port_Bytes {
    let mut Port_parts: Vec<&[u8]> = Vec::new();
    for Port_part in Port_name.split(|&Port_c| Port_c == b'/') {
        match Port_part {
            b"" | b"." => {}
            b".." => {
                Port_parts.pop();
            }
            _ => Port_parts.push(Port_part),
        }
    }
    let mut Port_out = Vec::new();
    for Port_part in Port_parts {
        Port_out.push(b'/');
        Port_out.extend_from_slice(Port_part);
    }
    if Port_out.is_empty() {
        Port_out.push(b'/');
    }
    Port_out
}

fn Port_same_file(Port_a: &Path, Port_b: &Path) -> bool {
    match (fs::metadata(Port_a), fs::metadata(Port_b)) {
        (Ok(Port_x), Ok(Port_y)) => Port_x.dev() == Port_y.dev() && Port_x.ino() == Port_y.ino(),
        _ => false,
    }
}

impl Port_Sh {
    #[allow(clippy::new_without_default)]
    pub fn Port_new() -> Port_Sh {
        let Port_argv0 = std::env::args_os()
            .next()
            .map(|Port_a| Port_a.as_bytes().to_vec())
            .unwrap_or_default();
        // bash imports an absolute $PWD naming the current directory, else getcwd.
        let Port_env = std::env::var_os("PWD").map(|Port_v| Port_v.as_bytes().to_vec());
        let Port_pwd = match Port_env {
            Some(Port_v)
                if Port_v.first() == Some(&b'/')
                    && Port_same_file(Port_path(&Port_v), Path::new(".")) =>
            {
                Port_canonpath(&Port_v)
            }
            _ => std::env::current_dir()
                .map(|Port_p| Port_p.as_os_str().as_bytes().to_vec())
                .unwrap_or_default(),
        };
        // bash keeps an $OLDPWD that names a directory.
        let Port_oldpwd = std::env::var_os("OLDPWD")
            .filter(|Port_v| Path::new(Port_v).is_dir())
            .map(|Port_v| Port_v.as_bytes().to_vec());
        Port_Sh {
            Port_argv0,
            Port_pwd,
            Port_oldpwd,
        }
    }

    pub fn Port_print(&self, Port_bytes: &[u8]) {
        if Port_captured(0, Port_bytes) {
            return;
        }
        let mut Port_o = io::stdout().lock();
        let Port_written = Port_o.write_all(Port_bytes).and_then(|()| Port_o.flush());
        Port_done(b"standard output", Port_written);
    }

    pub fn Port_eprint(&self, Port_bytes: &[u8]) {
        Port_eprint(Port_bytes);
    }

    /// `tool: message` diagnostic of an external tool.
    pub fn Port_tool_err(&self, Port_tool: &str, Port_msg: &[u8]) {
        self.Port_eprint(&Port_cat(&[Port_tool.as_bytes(), b": ", Port_msg, b"\n"]));
    }

    /// `tool: WHAT 'NAME': error` diagnostic of a coreutils command on a file.
    pub fn Port_file_err(
        &self,
        Port_tool: &str,
        Port_what: &str,
        Port_name: &[u8],
        Port_error: &io::Error,
    ) {
        self.Port_tool_err(
            Port_tool,
            &Port_cat(&[
                Port_what.as_bytes(),
                b" ",
                &Port_quote(Port_name, true),
                b": ",
                &Port_strerror(Port_error),
            ]),
        );
    }

    /// Usage error of a coreutils tool: the message and the pointer to `--help`.
    fn Port_usage_err(&self, Port_tool: &str, Port_msg: &[u8]) {
        self.Port_tool_err(
            Port_tool,
            &Port_cat(&[
                Port_msg,
                b"\nTry '",
                Port_tool.as_bytes(),
                b" --help' for more information.",
            ]),
        );
    }

    /// bash diagnostic of a script line, `$0: line N: NAME: message`, where
    /// NAME is a builtin, a redirection target or a command.
    pub fn Port_line_err(&self, Port_line: u32, Port_name: &[u8], Port_msg: &[u8]) {
        self.Port_eprint(&Port_cat(&[
            &self.Port_argv0,
            b": line ",
            Port_line.to_string().as_bytes(),
            b": ",
            Port_name,
            b": ",
            Port_msg,
            b"\n",
        ]));
    }

    /// Expand and open an unquoted redirect target. Report a failure once,
    /// before the command runs, and retain the error for the caller.
    fn Port_open(
        &self,
        Port_line: u32,
        Port_name: &[u8],
        Port_mode: Port_Redirect,
    ) -> io::Result<fs::File> {
        let [Port_name] = &self.Port_argv(&[Port_W::U(Port_name)])[..] else {
            Port_outside(&Port_cat(&[b"the ambiguous redirection to ", Port_name]))
        };
        let Port_target = Port_path(Port_name);
        let (Port_append, Port_flags) = match Port_mode {
            Port_Redirect::Port_Write => (false, 0),
            Port_Redirect::Port_Append => (true, 0),
            Port_Redirect::Port_NoFollow => (false, PORT_O_NOFOLLOW),
        };
        fs::OpenOptions::new()
            .write(true)
            .create(true)
            .append(Port_append)
            .truncate(!Port_append)
            .mode(0o666)
            .custom_flags(Port_flags)
            .open(Port_target)
            .map_err(|Port_e| {
                // Preserve the missing-target diagnostic for a dangling link.
                if Port_flags & PORT_O_NOFOLLOW == 0 || !Port_target.is_symlink() {
                    return Port_e;
                }
                match fs::metadata(Port_target) {
                    Err(Port_missing) if Port_missing.kind() == io::ErrorKind::NotFound => {
                        Port_missing
                    }
                    _ => Port_e,
                }
            })
            .inspect_err(|Port_e| self.Port_line_err(Port_line, Port_name, &Port_strerror(Port_e)))
    }

    /// bash's diagnostic for a command that it cannot start; the exit status
    /// is 127 for one that does not exist and 126 otherwise.
    pub fn Port_start_err(&self, Port_line: u32, Port_name: &[u8], Port_error: &io::Error) -> i32 {
        let Port_p = Port_path(Port_name);
        let Port_by_path = Port_name.contains(&b'/');
        let Port_absent = Port_error.kind() == io::ErrorKind::NotFound;
        if Port_error.raw_os_error() == Some(PORT_ENOEXEC) {
            // bash reads such a file as a script of its own.
            Port_outside(&Port_cat(&[
                b"the command without an interpreter ",
                Port_name,
            ]));
        }
        let Port_msg = if Port_absent && !Port_by_path {
            b"command not found".to_vec()
        } else if Port_absent && Port_p.exists() {
            // The interpreter of the command is missing.
            b"cannot execute: required file not found".to_vec()
        } else if Port_by_path && Port_p.is_dir() {
            b"Is a directory".to_vec()
        } else {
            Port_strerror(Port_error)
        };
        self.Port_line_err(Port_line, Port_name, &Port_msg);
        if Port_absent {
            127
        } else {
            126
        }
    }

    /// Start the external command of a script line with bash's `PWD` and
    /// `OLDPWD`, or return the exit status of a command that does not start.
    pub fn Port_start(
        &self,
        Port_line: u32,
        Port_argv: &[Port_Bytes],
        Port_stdout: Stdio,
    ) -> Result<Child, i32> {
        let Some((Port_name, Port_args)) = Port_argv.split_first() else {
            return Err(0);
        };
        let mut Port_command = Command::new(OsStr::from_bytes(Port_name));
        Port_command
            .args(Port_args.iter().map(|Port_a| OsStr::from_bytes(Port_a)))
            .stdout(Port_stdout)
            .env("PWD", OsStr::from_bytes(&self.Port_pwd));
        match &self.Port_oldpwd {
            Some(Port_old) => Port_command.env("OLDPWD", OsStr::from_bytes(Port_old)),
            None => Port_command.env_remove("OLDPWD"),
        };
        let _ = io::stdout().lock().flush();
        Port_command
            .spawn()
            .map_err(|Port_e| self.Port_start_err(Port_line, Port_name, &Port_e))
    }

    /// Run the external command of a script line; the exit status is 128+N
    /// for a command ended by signal N.
    pub fn Port_run(&self, Port_line: u32, Port_argv: &[Port_Bytes], Port_stdout: Stdio) -> i32 {
        match self.Port_start(Port_line, Port_argv, Port_stdout) {
            Ok(mut Port_child) => Port_child.wait().map_or(127, |Port_s| {
                Port_s
                    .code()
                    .unwrap_or_else(|| 128 + Port_s.signal().unwrap_or(0))
            }),
            Err(Port_status) => Port_status,
        }
    }

    /// `COMMAND > FILE` with an external command.
    pub fn Port_run_to(&self, Port_line: u32, Port_argv: &[Port_Bytes], Port_name: &[u8]) -> i32 {
        match self.Port_open(Port_line, Port_name, Port_Redirect::Port_Write) {
            Ok(Port_file) => self.Port_run(Port_line, Port_argv, Port_file.into()),
            Err(_) => 1,
        }
    }

    /// Expand the words of a simple command.
    pub fn Port_argv(&self, Port_words: &[Port_W]) -> Vec<Port_Bytes> {
        let mut Port_out = Vec::new();
        for Port_word in Port_words {
            match Port_word {
                Port_W::Q(Port_v) => Port_out.push(Port_v.to_vec()),
                Port_W::U(Port_v) => {
                    for Port_field in Port_split(Port_v, Port_is_ifs) {
                        Port_out.extend(Port_glob(&Port_field));
                    }
                }
            }
        }
        Port_out
    }

    /// bash `read NAME` (no -r) on standard input: backslash escapes and line
    /// continuation, leading/trailing IFS whitespace removed.
    pub fn Port_read(&self) -> Port_Bytes {
        let mut Port_raw = Vec::new();
        let mut Port_escaped = Vec::new();
        let mut Port_byte = [0u8; 1];
        let mut Port_lock = io::stdin().lock();
        let mut Port_pending_backslash = false;
        while Port_done(b"standard input", Port_lock.read(&mut Port_byte)) == 1 {
            let Port_c = Port_byte[0];
            if Port_c == 0 {
                continue;
            }
            if Port_pending_backslash {
                Port_pending_backslash = false;
                if Port_c == b'\n' {
                    continue;
                }
                Port_raw.push(Port_c);
                Port_escaped.push(true);
                continue;
            }
            if Port_c == b'\\' {
                Port_pending_backslash = true;
                continue;
            }
            if Port_c == b'\n' {
                break;
            }
            Port_raw.push(Port_c);
            Port_escaped.push(false);
        }
        let mut Port_start = 0;
        while Port_start < Port_raw.len()
            && !Port_escaped[Port_start]
            && Port_is_ifs(Port_raw[Port_start])
        {
            Port_start += 1;
        }
        let mut Port_end = Port_raw.len();
        while Port_end > Port_start
            && !Port_escaped[Port_end - 1]
            && Port_is_ifs(Port_raw[Port_end - 1])
        {
            Port_end -= 1;
        }
        Port_raw[Port_start..Port_end].to_vec()
    }

    /// What is left of the script's standard input, or `None` for a terminal.
    pub fn Port_rest_of_stdin(&self) -> Option<Port_Bytes> {
        let mut Port_lock = io::stdin().lock();
        if Port_lock.is_terminal() {
            return None;
        }
        let mut Port_rest = Vec::new();
        Port_done(b"standard input", Port_lock.read_to_end(&mut Port_rest));
        Some(Port_rest)
    }

    /// bash `cd DIR`.
    pub fn Port_cd(&mut self, Port_line: u32, Port_args: &[Port_Bytes]) -> i32 {
        if Port_args.len() > 1 {
            self.Port_line_err(Port_line, b"cd", b"too many arguments");
            return 1;
        }
        let Some(Port_dir) = Port_args.first() else {
            Port_outside(b"cd without a directory");
        };
        let Port_abs = if Port_dir.first() == Some(&b'/') {
            Port_dir.clone()
        } else {
            Port_cat(&[&self.Port_pwd, b"/", Port_dir])
        };
        let Port_target = Port_canonpath(&Port_abs);
        match std::env::set_current_dir(Port_path(&Port_target)) {
            Ok(()) => {
                self.Port_oldpwd = Some(std::mem::replace(&mut self.Port_pwd, Port_target));
                0
            }
            Err(Port_e) => {
                let Port_plain = Port_dir.iter().all(|Port_c| (b' '..=b'~').contains(Port_c));
                let Port_shown = if Port_plain {
                    Port_dir.clone()
                } else {
                    Port_cat(&[b"$", &Port_quote_word(Port_dir)])
                };
                self.Port_line_err(
                    Port_line,
                    b"cd",
                    &Port_cat(&[&Port_shown, b": ", &Port_strerror(&Port_e)]),
                );
                1
            }
        }
    }

    /// bash builtin `pwd`.
    pub fn Port_pwd_out(&self) -> Port_Bytes {
        Port_cat(&[&self.Port_pwd, b"\n"])
    }

    /// bash `test`/`[` (the caller passes the words between `[` and `]`).
    pub fn Port_test(&self, Port_line: u32, Port_args: &[Port_Bytes]) -> i32 {
        let mut Port_t = Port_Test {
            Port_argv: Port_args,
            Port_pos: 0,
        };
        match Port_t.Port_run() {
            Ok(Port_v) => i32::from(!Port_v),
            Err(Port_msg) => {
                self.Port_line_err(Port_line, b"[", &Port_msg);
                2
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Pathname expansion
// ---------------------------------------------------------------------------

fn Port_has_glob(Port_word: &[u8]) -> bool {
    Port_word
        .iter()
        .any(|&Port_c| matches!(Port_c, b'*' | b'?' | b'['))
}

/// fnmatch(3) without FNM_PATHNAME subtleties (components are matched alone).
fn Port_fnmatch(Port_p: &[u8], Port_s: &[u8]) -> bool {
    if Port_p.is_empty() {
        return Port_s.is_empty();
    }
    match Port_p[0] {
        b'*' => {
            for Port_k in 0..=Port_s.len() {
                if Port_fnmatch(&Port_p[1..], &Port_s[Port_k..]) {
                    return true;
                }
            }
            false
        }
        b'?' => !Port_s.is_empty() && Port_fnmatch(&Port_p[1..], &Port_s[1..]),
        b'[' => {
            if Port_s.is_empty() {
                return false;
            }
            match Port_bracket(&Port_p[1..], Port_s[0]) {
                Some((Port_hit, Port_used)) => {
                    Port_hit && Port_fnmatch(&Port_p[1 + Port_used..], &Port_s[1..])
                }
                None => Port_s[0] == b'[' && Port_fnmatch(&Port_p[1..], &Port_s[1..]),
            }
        }
        b'\\' if Port_p.len() > 1 => {
            !Port_s.is_empty() && Port_s[0] == Port_p[1] && Port_fnmatch(&Port_p[2..], &Port_s[1..])
        }
        Port_c => {
            !Port_s.is_empty() && Port_s[0] == Port_c && Port_fnmatch(&Port_p[1..], &Port_s[1..])
        }
    }
}

/// Bracket expression after `[`: (matched, bytes consumed including `]`).
fn Port_bracket(Port_p: &[u8], Port_c: u8) -> Option<(bool, usize)> {
    let mut Port_i = 0;
    let Port_negate = matches!(Port_p.first(), Some(b'!') | Some(b'^'));
    if Port_negate {
        Port_i += 1;
    }
    let mut Port_hit = false;
    let mut Port_first = true;
    while Port_i < Port_p.len() {
        if Port_p[Port_i] == b']' && !Port_first {
            return Some((Port_hit != Port_negate, Port_i + 1));
        }
        Port_first = false;
        if Port_p[Port_i] == b'[' && Port_p.get(Port_i + 1) == Some(&b':') {
            if let Some(Port_end) = Port_p[Port_i + 2..]
                .windows(2)
                .position(|Port_w| Port_w == b":]")
            {
                let Port_class = &Port_p[Port_i + 2..Port_i + 2 + Port_end];
                if Port_class_match(Port_class, Port_c) {
                    Port_hit = true;
                }
                Port_i += Port_end + 4;
                continue;
            }
        }
        let Port_lo = Port_p[Port_i];
        if Port_p.get(Port_i + 1) == Some(&b'-')
            && Port_p.get(Port_i + 2).is_some_and(|&Port_x| Port_x != b']')
        {
            let Port_hi = Port_p[Port_i + 2];
            if Port_lo <= Port_c && Port_c <= Port_hi {
                Port_hit = true;
            }
            Port_i += 3;
        } else {
            if Port_lo == Port_c {
                Port_hit = true;
            }
            Port_i += 1;
        }
    }
    None
}

fn Port_class_match(Port_class: &[u8], Port_c: u8) -> bool {
    match Port_class {
        b"alpha" => Port_c.is_ascii_alphabetic(),
        b"digit" => Port_c.is_ascii_digit(),
        b"alnum" => Port_c.is_ascii_alphanumeric(),
        b"upper" => Port_c.is_ascii_uppercase(),
        b"lower" => Port_c.is_ascii_lowercase(),
        b"space" => Port_isspace(Port_c),
        b"blank" => Port_c == b' ' || Port_c == b'\t',
        b"punct" => Port_c.is_ascii_punctuation(),
        b"print" => (0x20..0x7f).contains(&Port_c),
        b"graph" => (0x21..0x7f).contains(&Port_c),
        b"cntrl" => Port_c < 0x20 || Port_c == 0x7f,
        b"xdigit" => Port_c.is_ascii_hexdigit(),
        _ => false,
    }
}

/// bash pathname expansion of one field (no nullglob): an unmatched pattern
/// stays literal, a pattern that ends with `/` matches folders, and the
/// matches are sorted as bash's `strvec_posixcmp` does, by `strcoll` in the
/// environment's `LC_COLLATE`, ties bytewise. bash drops the backslashes of a
/// pattern by rules of its own: such a word is outside the ported domain.
fn Port_glob(Port_word: &[u8]) -> Vec<Port_Bytes> {
    if !Port_has_glob(Port_word) {
        return vec![Port_word.to_vec()];
    }
    if Port_word.contains(&b'\\') {
        Port_outside(b"a backslash in a pattern");
    }
    let Port_parts: Vec<&[u8]> = Port_word
        .split(|&Port_c| Port_c == b'/')
        .filter(|Port_p| !Port_p.is_empty())
        .collect();
    let Port_folders = Port_word.ends_with(b"/");
    let mut Port_candidates: Vec<Port_Bytes> = vec![if Port_word.first() == Some(&b'/') {
        b"/".to_vec()
    } else {
        Vec::new()
    }];
    for (Port_index, Port_part) in Port_parts.iter().enumerate() {
        let Port_last = Port_index + 1 == Port_parts.len();
        let mut Port_next = Vec::new();
        for Port_prefix in &Port_candidates {
            let Port_names: Vec<Port_Bytes> = if Port_has_glob(Port_part) {
                let Port_dir: &[u8] = if Port_prefix.is_empty() {
                    b"."
                } else {
                    Port_prefix
                };
                let Ok(Port_entries) = fs::read_dir(Port_path(Port_dir)) else {
                    continue;
                };
                Port_entries
                    .filter_map(|Port_e| Port_e.ok())
                    .map(|Port_e| Port_e.file_name().as_bytes().to_vec())
                    .filter(|Port_n| Port_part.starts_with(b".") || !Port_n.starts_with(b"."))
                    .filter(|Port_n| Port_fnmatch(Port_part, Port_n))
                    .collect()
            } else {
                vec![Port_part.to_vec()]
            };
            for Port_name in Port_names {
                let mut Port_joined = Port_below(Port_prefix, &Port_name);
                let Port_p = Port_path(&Port_joined);
                if Port_p.is_dir() {
                    if Port_last && Port_folders {
                        Port_joined.push(b'/');
                    }
                    Port_next.push(Port_joined);
                } else if Port_last && !Port_folders && Port_p.symlink_metadata().is_ok() {
                    Port_next.push(Port_joined);
                }
            }
        }
        Port_candidates = Port_next;
    }
    if Port_candidates.is_empty() {
        return vec![Port_word.to_vec()];
    }
    static PORT_COLLATE: std::sync::Once = std::sync::Once::new();
    PORT_COLLATE.call_once(|| {
        unsafe { setlocale(PORT_LC_COLLATE, c"".as_ptr()) };
    });
    let mut Port_paths: Vec<CString> = Port_candidates
        .into_iter()
        .filter_map(|Port_p| CString::new(Port_p).ok())
        .collect();
    Port_paths.sort_by(|Port_a, Port_b| {
        unsafe { strcoll(Port_a.as_ptr(), Port_b.as_ptr()) }
            .cmp(&0)
            .then_with(|| Port_a.cmp(Port_b))
    });
    Port_paths.into_iter().map(CString::into_bytes).collect()
}

// ---------------------------------------------------------------------------
// echo
// ---------------------------------------------------------------------------

/// bash `echo` (xpg_echo off): leading `-n`/`-e`/`-E` option words, then the
/// arguments joined by spaces.
pub fn Port_echo(Port_args: &[Port_Bytes]) -> Port_Bytes {
    let mut Port_newline = true;
    let mut Port_escapes = false;
    let mut Port_i = 0;
    while Port_i < Port_args.len() {
        let Port_a = &Port_args[Port_i];
        if Port_a.len() > 1
            && Port_a[0] == b'-'
            && Port_a[1..]
                .iter()
                .all(|&Port_c| matches!(Port_c, b'n' | b'e' | b'E'))
        {
            for &Port_c in &Port_a[1..] {
                match Port_c {
                    b'n' => Port_newline = false,
                    b'e' => Port_escapes = true,
                    _ => Port_escapes = false,
                }
            }
            Port_i += 1;
        } else {
            break;
        }
    }
    let mut Port_out = Vec::new();
    for (Port_k, Port_a) in Port_args[Port_i..].iter().enumerate() {
        if Port_k > 0 {
            Port_out.push(b' ');
        }
        if Port_escapes {
            if Port_echo_escapes(Port_a, &mut Port_out) {
                return Port_out;
            }
        } else {
            Port_out.extend_from_slice(Port_a);
        }
    }
    if Port_newline {
        Port_out.push(b'\n');
    }
    Port_out
}

/// The value and the number of the digits of an escape: up to `Port_max` of
/// them from `Port_i` on.
fn Port_escape_digits(
    Port_a: &[u8],
    Port_i: &mut usize,
    Port_radix: u32,
    Port_max: usize,
) -> (u32, usize) {
    let Port_digits: Vec<u32> = Port_a[*Port_i..]
        .iter()
        .take(Port_max)
        .map_while(|&Port_c| char::from(Port_c).to_digit(Port_radix))
        .collect();
    *Port_i += Port_digits.len();
    let Port_value = Port_digits
        .iter()
        .fold(0, |Port_v, Port_d| Port_v * Port_radix + Port_d);
    (Port_value, Port_digits.len())
}

/// `echo -e` escape processing; returns true at `\c`.
fn Port_echo_escapes(Port_a: &[u8], Port_out: &mut Port_Bytes) -> bool {
    let mut Port_i = 0;
    while Port_i < Port_a.len() {
        let Port_c = Port_a[Port_i];
        if Port_c != b'\\' || Port_i + 1 >= Port_a.len() {
            Port_out.push(Port_c);
            Port_i += 1;
            continue;
        }
        let Port_e = Port_a[Port_i + 1];
        Port_i += 2;
        match Port_e {
            b'a' => Port_out.push(7),
            b'b' => Port_out.push(8),
            b'e' | b'E' => Port_out.push(27),
            b'f' => Port_out.push(12),
            b'n' => Port_out.push(b'\n'),
            b'r' => Port_out.push(b'\r'),
            b't' => Port_out.push(b'\t'),
            b'v' => Port_out.push(11),
            b'\\' => Port_out.push(b'\\'),
            b'c' => return true,
            b'0' => Port_out.push(Port_escape_digits(Port_a, &mut Port_i, 8, 3).0 as u8),
            b'x' => match Port_escape_digits(Port_a, &mut Port_i, 16, 2) {
                (_, 0) => Port_out.extend_from_slice(b"\\x"),
                (Port_v, _) => Port_out.push(Port_v as u8),
            },
            b'u' | b'U' => Port_outside(b"echo -e with a Unicode escape"),
            _ => {
                Port_out.push(b'\\');
                Port_out.push(Port_e);
            }
        }
    }
    false
}

// ---------------------------------------------------------------------------
// test / [
// ---------------------------------------------------------------------------

struct Port_Test<'a> {
    Port_argv: &'a [Port_Bytes],
    Port_pos: usize,
}

fn Port_is_binop(Port_op: &[u8]) -> bool {
    matches!(
        Port_op,
        b"=" | b"<"
            | b">"
            | b"=="
            | b"!="
            | b"=~"
            | b"!~"
            | b"-nt"
            | b"-ot"
            | b"-lt"
            | b"-gt"
            | b"-eq"
            | b"-ef"
            | b"-ne"
            | b"-ge"
            | b"-le"
    )
}

fn Port_is_unop(Port_op: &[u8]) -> bool {
    Port_op.len() == 2 && Port_op[0] == b'-' && b"abcdefghknoprstuvwxzGLNORS".contains(&Port_op[1])
}

impl Port_Test<'_> {
    fn Port_argc(&self) -> usize {
        self.Port_argv.len()
    }

    fn Port_at(&self, Port_i: usize) -> &[u8] {
        &self.Port_argv[Port_i]
    }

    fn Port_run(&mut self) -> Result<bool, Port_Bytes> {
        let Port_argc = self.Port_argc();
        if Port_argc == 0 {
            return Ok(false);
        }
        let Port_value = match Port_argc {
            1 => {
                self.Port_pos = Port_argc;
                !self.Port_at(0).is_empty()
            }
            2 => {
                let Port_v = self.Port_two(0)?;
                self.Port_pos = Port_argc;
                Port_v
            }
            3 => self.Port_three(0)?,
            4 if self.Port_at(0) == b"!" => {
                self.Port_pos = 1;
                !self.Port_three(1)?
            }
            4 if self.Port_at(0) == b"(" && self.Port_at(3) == b")" => {
                self.Port_pos = Port_argc;
                self.Port_two(1)?
            }
            _ => self.Port_expr()?,
        };
        if self.Port_pos != Port_argc {
            let Port_arg = self.Port_at(self.Port_pos).to_vec();
            if Port_arg.first() == Some(&b'-') {
                return Err(Port_cat(&[b"syntax error: `", &Port_arg, b"' unexpected"]));
            }
            return Err(b"too many arguments".to_vec());
        }
        Ok(Port_value)
    }

    fn Port_two(&mut self, Port_p: usize) -> Result<bool, Port_Bytes> {
        let Port_a = self.Port_at(Port_p).to_vec();
        if Port_a == b"!" {
            return Ok(self.Port_at(Port_p + 1).is_empty());
        }
        if Port_is_unop(&Port_a) {
            let Port_operand = self.Port_at(Port_p + 1).to_vec();
            return Port_unary(&Port_a, &Port_operand);
        }
        Err(Port_cat(&[&Port_a, b": unary operator expected"]))
    }

    fn Port_three(&mut self, Port_p: usize) -> Result<bool, Port_Bytes> {
        let Port_argc = self.Port_argc();
        let Port_mid = self.Port_at(Port_p + 1).to_vec();
        let Port_v = if Port_is_binop(&Port_mid) {
            Port_binary(self.Port_at(Port_p), &Port_mid, self.Port_at(Port_p + 2))?
        } else if Port_mid == b"-a" || Port_mid == b"-o" {
            let Port_l = !self.Port_at(Port_p).is_empty();
            let Port_r = !self.Port_at(Port_p + 2).is_empty();
            if Port_mid == b"-a" {
                Port_l && Port_r
            } else {
                Port_l || Port_r
            }
        } else if self.Port_at(Port_p) == b"!" {
            !self.Port_two(Port_p + 1)?
        } else if self.Port_at(Port_p) == b"(" && self.Port_at(Port_p + 2) == b")" {
            !self.Port_at(Port_p + 1).is_empty()
        } else {
            return Err(Port_cat(&[&Port_mid, b": binary operator expected"]));
        };
        self.Port_pos = Port_argc;
        Ok(Port_v)
    }

    fn Port_expr(&mut self) -> Result<bool, Port_Bytes> {
        if self.Port_pos >= self.Port_argc() {
            return Err(b"argument expected".to_vec());
        }
        self.Port_or()
    }

    fn Port_or(&mut self) -> Result<bool, Port_Bytes> {
        let Port_value = self.Port_and()?;
        if self.Port_pos < self.Port_argc() && self.Port_at(self.Port_pos) == b"-o" {
            self.Port_pos += 1;
            let Port_v2 = self.Port_or()?;
            return Ok(Port_value || Port_v2);
        }
        Ok(Port_value)
    }

    fn Port_and(&mut self) -> Result<bool, Port_Bytes> {
        let Port_value = self.Port_term()?;
        if self.Port_pos < self.Port_argc() && self.Port_at(self.Port_pos) == b"-a" {
            self.Port_pos += 1;
            let Port_v2 = self.Port_and()?;
            return Ok(Port_value && Port_v2);
        }
        Ok(Port_value)
    }

    fn Port_advance(&mut self, Port_f: bool) -> Result<(), Port_Bytes> {
        self.Port_pos += 1;
        if Port_f && self.Port_pos >= self.Port_argc() {
            return Err(b"argument expected".to_vec());
        }
        Ok(())
    }

    fn Port_term(&mut self) -> Result<bool, Port_Bytes> {
        let Port_argc = self.Port_argc();
        if self.Port_pos >= Port_argc {
            return Err(b"argument expected".to_vec());
        }
        if self.Port_at(self.Port_pos) == b"!" {
            let mut Port_value = false;
            while self.Port_pos < Port_argc && self.Port_at(self.Port_pos) == b"!" {
                self.Port_advance(true)?;
                Port_value = !Port_value;
            }
            let Port_t = self.Port_term()?;
            return Ok(if Port_value { !Port_t } else { Port_t });
        }
        if self.Port_at(self.Port_pos) == b"(" {
            self.Port_advance(true)?;
            let Port_value = self.Port_expr()?;
            // The word after the last argument is the `]` of the command.
            let Port_word = self.Port_argv.get(self.Port_pos);
            let Port_found = Port_word.map_or(&b"]"[..], |Port_w| &Port_w[..]);
            if Port_found != b")" {
                return Err(Port_cat(&[b"`)' expected, found ", Port_found]));
            }
            self.Port_pos += 1;
            return Ok(Port_value);
        }
        if self.Port_pos + 3 <= Port_argc && Port_is_binop(self.Port_at(self.Port_pos + 1)) {
            let Port_v = Port_binary(
                self.Port_at(self.Port_pos),
                self.Port_at(self.Port_pos + 1),
                self.Port_at(self.Port_pos + 2),
            )?;
            self.Port_pos += 3;
            return Ok(Port_v);
        }
        let Port_a = self.Port_at(self.Port_pos).to_vec();
        if self.Port_pos + 2 <= Port_argc && Port_is_unop(&Port_a) {
            let Port_operand = self.Port_at(self.Port_pos + 1).to_vec();
            self.Port_pos += 2;
            return Port_unary(&Port_a, &Port_operand);
        }
        self.Port_pos += 1;
        Ok(!Port_a.is_empty())
    }
}

fn Port_legal_number(Port_s: &[u8]) -> Option<i64> {
    let Port_t = std::str::from_utf8(Port_s)
        .ok()?
        .trim_matches(|Port_c: char| Port_c == ' ' || Port_c == '\t');
    Port_t.parse::<i64>().ok()
}

fn Port_binary(Port_l: &[u8], Port_op: &[u8], Port_r: &[u8]) -> Result<bool, Port_Bytes> {
    let Port_int = |Port_s: &[u8]| -> Result<i64, Port_Bytes> {
        Port_legal_number(Port_s)
            .ok_or_else(|| Port_cat(&[Port_s, b": integer expression expected"]))
    };
    Ok(match Port_op {
        b"=" | b"==" => Port_l == Port_r,
        b"!=" => Port_l != Port_r,
        b"<" => Port_l < Port_r,
        b">" => Port_l > Port_r,
        b"-eq" => Port_int(Port_l)? == Port_int(Port_r)?,
        b"-ne" => Port_int(Port_l)? != Port_int(Port_r)?,
        b"-lt" => Port_int(Port_l)? < Port_int(Port_r)?,
        b"-le" => Port_int(Port_l)? <= Port_int(Port_r)?,
        b"-gt" => Port_int(Port_l)? > Port_int(Port_r)?,
        b"-ge" => Port_int(Port_l)? >= Port_int(Port_r)?,
        _ => Port_outside(&Port_cat(&[b"the test operator ", Port_op])),
    })
}

fn Port_unary(Port_op: &[u8], Port_arg: &[u8]) -> Result<bool, Port_Bytes> {
    let Port_p = Port_path(Port_arg);
    Ok(match Port_op {
        b"-n" => !Port_arg.is_empty(),
        b"-z" => Port_arg.is_empty(),
        b"-e" | b"-a" => fs::metadata(Port_p).is_ok(),
        b"-f" => fs::metadata(Port_p)
            .map(|Port_m| Port_m.is_file())
            .unwrap_or(false),
        b"-d" => fs::metadata(Port_p)
            .map(|Port_m| Port_m.is_dir())
            .unwrap_or(false),
        b"-s" => fs::metadata(Port_p)
            .map(|Port_m| Port_m.len() > 0)
            .unwrap_or(false),
        b"-h" | b"-L" => fs::symlink_metadata(Port_p)
            .map(|Port_m| Port_m.file_type().is_symlink())
            .unwrap_or(false),
        _ => Port_outside(&Port_cat(&[b"the test operator ", Port_op])),
    })
}

// ---------------------------------------------------------------------------
// File operands of the text tools
// ---------------------------------------------------------------------------

/// Stop at an operand that the tool reads as an option: a script line gives
/// a tool only the options that its function here takes.
fn Port_no_option(Port_tool: &str, Port_names: &[Port_Bytes]) {
    for Port_name in Port_names {
        if Port_name.len() > 1 && Port_name[0] == b'-' {
            Port_outside(&Port_cat(&[
                Port_tool.as_bytes(),
                b" with the option ",
                Port_name,
            ]));
        }
    }
}

/// Read a file operand of a tool ("-" is standard input, where the caller has
/// one), or write the tool's diagnostic and return the exit status that the
/// tool ends with.
pub fn Port_read_operand(
    Port_sh: &Port_Sh,
    Port_tool: &str,
    Port_name: &[u8],
    Port_stdin: Option<&[u8]>,
) -> Result<Port_Bytes, i32> {
    if Port_name == b"-" {
        let Port_data = Port_stdin.unwrap_or_else(|| {
            Port_outside(&Port_cat(&[Port_tool.as_bytes(), b" of standard input"]))
        });
        return Ok(Port_data.to_vec());
    }
    Port_no_option(Port_tool, &[Port_name.to_vec()]);
    let Port_error = match fs::read(Port_path(Port_name)) {
        // sed and cat copy a NUL byte; the other tools treat it as binary data.
        Ok(Port_data) if Port_data.contains(&0) && !matches!(Port_tool, "sed" | "cat") => {
            Port_outside(&Port_cat(&[b"the NUL byte in ", Port_name]))
        }
        Ok(Port_data) => return Ok(Port_data),
        Err(Port_e) => Port_e,
    };
    let Port_directory = Port_error.kind() == io::ErrorKind::IsADirectory;
    let Port_raw = Port_name.to_vec();
    let (Port_before, Port_shown, Port_after, Port_status) = match Port_tool {
        "grep" => ("", Port_raw, "", 2),
        // `sed` stops on a directory but continues after a missing file.
        "sed" if Port_directory => ("read error on ", Port_raw, "", 4),
        "sed" => ("can't read ", Port_raw, "", 2),
        "head" | "tail" if Port_directory => ("error reading ", Port_quote(Port_name, true), "", 1),
        "head" | "tail" => (
            "cannot open ",
            Port_quote(Port_name, true),
            " for reading",
            1,
        ),
        "sort" if Port_directory => ("read failed: ", Port_quote(Port_name, false), "", 2),
        "sort" => ("cannot read: ", Port_quote(Port_name, false), "", 2),
        "awk" | PORT_AWK_RUNNING if Port_directory => {
            Port_outside(&Port_cat(&[b"awk on the directory ", Port_name]))
        }
        "awk" | PORT_AWK_RUNNING => ("fatal: cannot open file `", Port_raw, "' for reading", 2),
        "more" => ("cannot open ", Port_raw, "", 0),
        _ => ("", Port_quote(Port_name, false), "", 1),
    };
    Port_sh.Port_tool_err(
        Port_tool,
        &Port_cat(&[
            Port_before.as_bytes(),
            &Port_shown,
            Port_after.as_bytes(),
            b": ",
            &Port_strerror(&Port_error),
        ]),
    );
    Err(Port_status)
}

// ---------------------------------------------------------------------------
// grep (BRE subset used by the scripts)
// ---------------------------------------------------------------------------

// Port_ prefixes are required by the naming contract for Rust-only names.
#[allow(clippy::enum_variant_names)]
#[derive(Clone, Copy, PartialEq)]
enum Port_Atom {
    Port_Lit(u8),
    Port_Any,
    Port_Space,
    Port_NonSpace,
}

/// A compiled pattern.
pub struct Port_Re {
    Port_atoms: Vec<(Port_Atom, bool)>,
    Port_bol: bool,
    Port_eol: bool,
    /// The literal bytes when every atom is a plain literal (no `.`, `\s`,
    /// `\S` or `*`): matched without backtracking.
    Port_lit: Option<Port_Bytes>,
}

/// Compile a pattern of literals, `.`, `*`, `\s`, `\S`, a leading `^` and a
/// final `$`; another construct is outside the ported domain.
pub fn Port_compile(Port_p: &[u8]) -> Port_Re {
    let mut Port_atoms: Vec<(Port_Atom, bool)> = Vec::new();
    let mut Port_i = 0;
    let mut Port_bol = false;
    let mut Port_eol = false;
    if Port_p.first() == Some(&b'^') {
        Port_bol = true;
        Port_i = 1;
    }
    while Port_i < Port_p.len() {
        let Port_c = Port_p[Port_i];
        match Port_c {
            b'$' if Port_i + 1 == Port_p.len() => {
                Port_eol = true;
                Port_i += 1;
            }
            b'.' => {
                Port_atoms.push((Port_Atom::Port_Any, false));
                Port_i += 1;
            }
            b'*' => {
                match Port_atoms.last_mut() {
                    Some(Port_last) => Port_last.1 = true,
                    None => Port_atoms.push((Port_Atom::Port_Lit(b'*'), false)),
                }
                Port_i += 1;
            }
            b'\\' if Port_i + 1 < Port_p.len() => {
                let Port_e = Port_p[Port_i + 1];
                let Port_atom = match Port_e {
                    b's' => Port_Atom::Port_Space,
                    b'S' => Port_Atom::Port_NonSpace,
                    b'.' | b'*' | b'[' | b']' | b'^' | b'$' | b'\\' | b'/' => {
                        Port_Atom::Port_Lit(Port_e)
                    }
                    _ => Port_outside(&Port_cat(&[b"the pattern ", Port_p])),
                };
                Port_atoms.push((Port_atom, false));
                Port_i += 2;
            }
            b'[' | b'\\' => Port_outside(&Port_cat(&[b"the pattern ", Port_p])),
            _ => {
                Port_atoms.push((Port_Atom::Port_Lit(Port_c), false));
                Port_i += 1;
            }
        }
    }
    let Port_lit = Port_atoms
        .iter()
        .map(|&(Port_a, Port_star)| match Port_a {
            Port_Atom::Port_Lit(Port_c) if !Port_star => Some(Port_c),
            _ => None,
        })
        .collect();
    Port_Re {
        Port_atoms,
        Port_bol,
        Port_eol,
        Port_lit,
    }
}

fn Port_atom_match(Port_a: Port_Atom, Port_c: u8) -> bool {
    match Port_a {
        Port_Atom::Port_Lit(Port_l) => Port_l == Port_c,
        Port_Atom::Port_Any => Port_c != b'\n',
        Port_Atom::Port_Space => Port_isspace(Port_c),
        Port_Atom::Port_NonSpace => !Port_isspace(Port_c),
    }
}

fn Port_match_here(Port_atoms: &[(Port_Atom, bool)], Port_eol: bool, Port_s: &[u8]) -> bool {
    match Port_atoms.first() {
        None => !Port_eol || Port_s.is_empty(),
        Some(&(Port_a, true)) => {
            let mut Port_k = 0;
            while Port_k < Port_s.len() && Port_atom_match(Port_a, Port_s[Port_k]) {
                Port_k += 1;
            }
            loop {
                if Port_match_here(&Port_atoms[1..], Port_eol, &Port_s[Port_k..]) {
                    return true;
                }
                if Port_k == 0 {
                    return false;
                }
                Port_k -= 1;
            }
        }
        Some(&(Port_a, false)) => {
            !Port_s.is_empty()
                && Port_atom_match(Port_a, Port_s[0])
                && Port_match_here(&Port_atoms[1..], Port_eol, &Port_s[1..])
        }
    }
}

impl Port_Re {
    pub fn Port_search(&self, Port_line: &[u8]) -> bool {
        if let Some(Port_lit) = &self.Port_lit {
            return match (self.Port_bol, self.Port_eol) {
                (true, true) => Port_line == &Port_lit[..],
                (true, false) => Port_line.starts_with(&Port_lit[..]),
                (false, true) => Port_line.ends_with(&Port_lit[..]),
                (false, false) => {
                    Port_lit.is_empty()
                        || Port_line
                            .windows(Port_lit.len())
                            .any(|Port_w| Port_w == &Port_lit[..])
                }
            };
        }
        if self.Port_bol {
            return Port_match_here(&self.Port_atoms, self.Port_eol, Port_line);
        }
        (0..=Port_line.len())
            .any(|Port_k| Port_match_here(&self.Port_atoms, self.Port_eol, &Port_line[Port_k..]))
    }
}

/// strtoimax-based non-negative context length (GNU grep).
fn Port_context_len(Port_s: &[u8]) -> Option<usize> {
    let Port_t = std::str::from_utf8(Port_s).ok()?;
    let Port_t = Port_t.trim_start_matches(|Port_c: char| Port_c.is_ascii_whitespace());
    let Port_digits = Port_t.strip_prefix('+').unwrap_or(Port_t);
    if Port_digits.is_empty() || !Port_digits.bytes().all(|Port_c| Port_c.is_ascii_digit()) {
        return None;
    }
    Some(Port_digits.parse::<usize>().unwrap_or(usize::MAX))
}

const PORT_GREP_USAGE: &[u8] =
    b"Usage: grep [OPTION]... PATTERNS [FILE]...\nTry 'grep --help' for more information.\n";

/// The other options of GNU grep 3.11 (`-` begins a long one).
const PORT_GREP_OPTIONS: &[u8] = b"-0123456789CDEFGHILPTUVXabcdefhilmnoqRrsuwxyZz";

/// GNU grep with the options -A NUM, -B NUM and -v.
pub fn Port_grep(
    Port_sh: &Port_Sh,
    Port_argv: &[Port_Bytes],
    Port_stdin: Option<&[u8]>,
) -> Port_Out {
    let mut Port_after = 0usize;
    let mut Port_before = 0usize;
    let mut Port_groups = false;
    let mut Port_invert = false;
    let mut Port_operands: Vec<Port_Bytes> = Vec::new();
    let Port_wrong_option = |Port_what: &[u8], Port_c: u8| {
        let Port_shown = Port_cat(&[Port_what, b" -- '", &[Port_c], b"'"]);
        Port_sh.Port_tool_err("grep", &Port_shown);
        Port_sh.Port_eprint(PORT_GREP_USAGE);
        Port_Out::Port_fail(2)
    };
    let mut Port_i = 0;
    let mut Port_only_operands = false;
    while Port_i < Port_argv.len() {
        let Port_a = &Port_argv[Port_i];
        Port_i += 1;
        if Port_only_operands || Port_a.len() < 2 || Port_a[0] != b'-' {
            Port_operands.push(Port_a.clone());
            continue;
        }
        if Port_a == b"--" {
            Port_only_operands = true;
            continue;
        }
        let mut Port_k = 1;
        while Port_k < Port_a.len() {
            let Port_c = Port_a[Port_k];
            Port_k += 1;
            match Port_c {
                b'v' => Port_invert = true,
                b'A' | b'B' => {
                    let Port_value = if Port_k < Port_a.len() {
                        let Port_v = Port_a[Port_k..].to_vec();
                        Port_k = Port_a.len();
                        Port_v
                    } else if Port_i < Port_argv.len() {
                        Port_i += 1;
                        Port_argv[Port_i - 1].clone()
                    } else {
                        return Port_wrong_option(b"option requires an argument", Port_c);
                    };
                    match Port_context_len(&Port_value) {
                        Some(Port_n) => {
                            Port_groups = true;
                            if Port_c == b'A' {
                                Port_after = Port_n;
                            } else {
                                Port_before = Port_n;
                            }
                        }
                        None => {
                            Port_sh.Port_tool_err(
                                "grep",
                                &Port_cat(&[&Port_value, b": invalid context length argument"]),
                            );
                            return Port_Out::Port_fail(2);
                        }
                    }
                }
                _ if PORT_GREP_OPTIONS.contains(&Port_c) => {
                    Port_outside(&Port_cat(&[b"grep with the option ", Port_a]))
                }
                _ => return Port_wrong_option(b"invalid option", Port_c),
            }
        }
    }
    if Port_operands.is_empty() {
        Port_sh.Port_eprint(PORT_GREP_USAGE);
        return Port_Out::Port_fail(2);
    }
    let Port_pattern = Port_operands.remove(0);
    let Port_re = Port_compile(&Port_pattern);
    if Port_operands.is_empty() {
        Port_operands.push(b"-".to_vec());
    }
    let Port_prefix = Port_operands.len() > 1;
    let mut Port_out = Vec::new();
    let mut Port_selected_any = false;
    let mut Port_error = false;
    let mut Port_printed_any = false;
    for Port_name in &Port_operands {
        let Ok(Port_data) = Port_read_operand(Port_sh, "grep", Port_name, Port_stdin) else {
            Port_error = true;
            continue;
        };
        let (Port_lines, _) = Port_lines(&Port_data);
        let Port_label: &[u8] = if Port_name == b"-" {
            b"(standard input)"
        } else {
            Port_name
        };
        let Port_put = |Port_out: &mut Port_Bytes, Port_mark: &[u8], Port_line: &[u8]| {
            if Port_prefix {
                Port_out.extend([Port_label, Port_mark].concat());
            }
            Port_out.extend([Port_line, b"\n"].concat());
        };
        let mut Port_last: Option<usize> = None;
        let mut Port_pending = 0usize;
        for (Port_n, Port_line) in Port_lines.iter().enumerate() {
            let Port_sel = Port_re.Port_search(Port_line) != Port_invert;
            if Port_sel {
                Port_selected_any = true;
                let Port_floor = Port_last.map(|Port_l| Port_l + 1).unwrap_or(0);
                let Port_start = Port_n.saturating_sub(Port_before).max(Port_floor);
                let Port_gap = match Port_last {
                    Some(Port_l) => Port_start > Port_l + 1,
                    None => Port_printed_any,
                };
                if Port_gap && Port_groups {
                    Port_out.extend_from_slice(b"--\n");
                }
                for Port_prev in &Port_lines[Port_start..Port_n] {
                    Port_put(&mut Port_out, b"-", Port_prev);
                }
                Port_put(&mut Port_out, b":", Port_line);
                Port_last = Some(Port_n);
                Port_printed_any = true;
                Port_pending = Port_after;
            } else if Port_pending > 0 {
                Port_put(&mut Port_out, b"-", Port_line);
                Port_last = Some(Port_n);
                Port_pending -= 1;
            }
        }
    }
    let Port_status = if Port_error {
        2
    } else if Port_selected_any {
        0
    } else {
        1
    };
    Port_Out {
        Port_data: Port_out,
        Port_status,
    }
}

// ---------------------------------------------------------------------------
// sed engine
// ---------------------------------------------------------------------------

/// Apply `Port_f` to the number and the text of every line; `None` deletes
/// the line. A missing final newline stays missing, as in GNU sed.
pub fn Port_sed_lines(
    Port_data: &[u8],
    Port_f: &mut dyn FnMut(usize, &[u8]) -> Option<Port_Bytes>,
) -> Port_Bytes {
    let (Port_lines, Port_terminated) = Port_lines(Port_data);
    let mut Port_out = Vec::with_capacity(Port_data.len());
    let Port_count = Port_lines.len();
    for (Port_n, Port_line) in Port_lines.into_iter().enumerate() {
        if let Some(Port_new) = Port_f(Port_n + 1, Port_line) {
            Port_out.extend_from_slice(&Port_new);
            if Port_n + 1 < Port_count || Port_terminated {
                Port_out.push(b'\n');
            }
        }
    }
    Port_out
}

/// `sed 's/FROM/TO/g'` for literal FROM/TO.
pub fn Port_sed_replace_all(Port_data: &[u8], Port_from: &[u8], Port_to: &[u8]) -> Port_Bytes {
    Port_sed_lines(Port_data, &mut |_, Port_line| {
        let mut Port_new = Vec::with_capacity(Port_line.len());
        let mut Port_i = 0;
        while Port_i < Port_line.len() {
            if Port_line[Port_i..].starts_with(Port_from) {
                Port_new.extend_from_slice(Port_to);
                Port_i += Port_from.len();
            } else {
                Port_new.push(Port_line[Port_i]);
                Port_i += 1;
            }
        }
        Some(Port_new)
    })
}

/// For `sed -i SCRIPT FILE...`, write each replacement to a temporary file in the
/// same directory. Preserve the original permission bits and rename the file into place.
/// Continue after an unreadable file and stop on a directory.
pub fn Port_sed_in_place(
    Port_sh: &Port_Sh,
    Port_files: &[Port_Bytes],
    Port_f: &dyn Fn(&[u8]) -> Port_Bytes,
) -> i32 {
    let mut Port_status = 0;
    for Port_name in Port_files {
        let Port_p = Port_path(Port_name);
        let Port_meta = fs::metadata(Port_p);
        if Port_meta.as_ref().is_ok_and(|Port_m| !Port_m.is_file()) {
            Port_sh.Port_tool_err(
                "sed",
                &Port_cat(&[b"couldn't edit ", Port_name, b": not a regular file"]),
            );
            return 4;
        }
        let Port_new = match Port_read_operand(Port_sh, "sed", Port_name, None) {
            Ok(Port_data) => Port_f(&Port_data),
            Err(Port_s) => {
                Port_status = Port_s.max(Port_status);
                continue;
            }
        };
        let Port_tmp = Port_p
            .parent()
            .filter(|Port_d| !Port_d.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
            .join(format!("sed{:06}", std::process::id() % 1_000_000));
        let Port_opened = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&Port_tmp);
        let mut Port_file = match Port_opened {
            Ok(Port_file) => Port_file,
            Err(Port_e) => {
                Port_sh.Port_tool_err(
                    "sed",
                    &Port_cat(&[
                        b"couldn't open temporary file ",
                        Port_tmp.as_os_str().as_bytes(),
                        b": ",
                        &Port_strerror(&Port_e),
                    ]),
                );
                return 4;
            }
        };
        let Port_replaced = Port_file
            .write_all(&Port_new)
            .and_then(|()| Port_file.set_permissions(Port_meta?.permissions()))
            .and_then(|()| fs::rename(&Port_tmp, Port_p));
        if Port_replaced.is_err() {
            let _ = fs::remove_file(&Port_tmp);
        }
        Port_done(Port_name, Port_replaced);
    }
    Port_status
}

// ---------------------------------------------------------------------------
// cut, paste, head, tail, wc, sort, cat, more, expand
// ---------------------------------------------------------------------------

/// One range of a GNU cut list (`N`, `N-M`, `N-` or `-M`).
fn Port_cut_range(Port_item: &str) -> Option<(usize, usize)> {
    let (Port_lo, Port_hi) = match Port_item.split_once('-') {
        Some((Port_a, "")) => (Port_a.parse().ok()?, usize::MAX),
        Some(("", Port_b)) => (1, Port_b.parse().ok()?),
        Some((Port_a, Port_b)) => (Port_a.parse().ok()?, Port_b.parse().ok()?),
        None => {
            let Port_v = Port_item.parse().ok()?;
            (Port_v, Port_v)
        }
    };
    (1 <= Port_lo && Port_lo <= Port_hi).then_some((Port_lo, Port_hi))
}

/// The items whose places, counted from 1, are in the list of cut.
fn Port_listed<T>(
    Port_ranges: &[(usize, usize)],
    Port_items: impl IntoIterator<Item = T>,
) -> Vec<T> {
    let Port_in_list = |Port_n: usize| {
        Port_ranges
            .iter()
            .any(|&(Port_lo, Port_hi)| Port_lo <= Port_n && Port_n <= Port_hi)
    };
    (1..)
        .zip(Port_items)
        .filter_map(|(Port_n, Port_item)| Port_in_list(Port_n).then_some(Port_item))
        .collect()
}

/// GNU cut with `-f LIST` or `-c LIST` and `-d DELIM`.
pub fn Port_cut(
    Port_sh: &Port_Sh,
    Port_argv: &[Port_Bytes],
    Port_stdin: Option<&[u8]>,
) -> Port_Out {
    let mut Port_chars = false;
    let mut Port_ranges = Vec::new();
    let mut Port_delim = b'\t';
    let mut Port_files = Vec::new();
    let mut Port_args = Port_argv.iter();
    while let Some(Port_a) = Port_args.next() {
        let [b'-', Port_option @ (b'f' | b'c' | b'd'), Port_value @ ..] = &Port_a[..] else {
            Port_files.push(Port_a.clone());
            continue;
        };
        let Port_value = if Port_value.is_empty() {
            Port_args.next().map_or(&b""[..], |Port_v| &Port_v[..])
        } else {
            Port_value
        };
        if *Port_option == b'd' && Port_value.len() == 1 {
            Port_delim = Port_value[0];
            continue;
        }
        Port_chars = *Port_option == b'c';
        Port_ranges = std::str::from_utf8(Port_value)
            .ok()
            .and_then(|Port_v| Port_v.split(',').map(Port_cut_range).collect())
            .filter(|_| *Port_option != b'd')
            .unwrap_or_else(|| {
                Port_outside(&Port_cat(&[
                    b"the cut option -",
                    &[*Port_option],
                    b" ",
                    Port_value,
                ]))
            });
    }
    if Port_files.is_empty() {
        Port_files.push(b"-".to_vec());
    }
    let mut Port_out = Vec::new();
    let mut Port_status = 0;
    for Port_name in &Port_files {
        let Port_data = match Port_read_operand(Port_sh, "cut", Port_name, Port_stdin) {
            Ok(Port_data) => Port_data,
            Err(Port_s) => {
                Port_status = Port_s;
                continue;
            }
        };
        for Port_line in Port_lines(&Port_data).0 {
            if Port_chars {
                Port_out.extend(Port_listed(&Port_ranges, Port_line));
            } else if !Port_line.contains(&Port_delim) {
                Port_out.extend_from_slice(Port_line);
            } else {
                let Port_fields = Port_line.split(|&Port_c| Port_c == Port_delim);
                Port_out.extend(Port_listed(&Port_ranges, Port_fields).join(&Port_delim));
            }
            Port_out.push(b'\n');
        }
    }
    Port_Out {
        Port_data: Port_out,
        Port_status,
    }
}

/// GNU paste (parallel mode) with an optional single `-d` delimiter.
pub fn Port_paste(Port_sh: &Port_Sh, Port_argv: &[Port_Bytes]) -> Port_Out {
    let (Port_delim, Port_files) = match Port_argv {
        [Port_option, Port_value, Port_files @ ..] if Port_option == b"-d" => {
            if Port_value.len() != 1 {
                Port_outside(&Port_cat(&[b"the paste delimiter list ", Port_value]));
            }
            (Port_value[0], Port_files)
        }
        _ => (b'\t', Port_argv),
    };
    let Port_read = |Port_name| Port_read_operand(Port_sh, "paste", Port_name, None);
    // GNU paste opens every file before it reads the first: one that does not
    // open ends it.
    for Port_name in Port_files {
        if fs::File::open(Port_path(Port_name)).is_err() {
            if let Err(Port_status) = Port_read(Port_name) {
                return Port_Out::Port_fail(Port_status);
            }
        }
    }
    let mut Port_status = 0;
    let mut Port_columns: Vec<Port_Bytes> = Vec::new();
    for Port_name in Port_files {
        // A directory opens and reads as an empty column.
        Port_columns.push(Port_read(Port_name).unwrap_or_else(|Port_s| {
            Port_status = Port_s;
            Vec::new()
        }));
    }
    let Port_columns: Vec<Vec<&[u8]>> = Port_columns
        .iter()
        .map(|Port_data| Port_lines(Port_data).0)
        .collect();
    let Port_rows = Port_columns.iter().map(Vec::len).max().unwrap_or(0);
    let mut Port_out = Vec::new();
    for Port_r in 0..Port_rows {
        let Port_row: Vec<&[u8]> = Port_columns
            .iter()
            .map(|Port_c| Port_c.get(Port_r).copied().unwrap_or_default())
            .collect();
        Port_out.extend_from_slice(&Port_row.join(&Port_delim));
        Port_out.push(b'\n');
    }
    Port_Out {
        Port_data: Port_out,
        Port_status,
    }
}

/// Parse a line count for `head` or `tail` using gnulib conventions. The count
/// may omit either the decimal number or the size suffix. On failure the caller
/// appends the returned diagnostic to the rejected count.
fn Port_count_arg(Port_s: &[u8]) -> Result<u64, &'static str> {
    let Port_past = |Port_from: usize, Port_f: fn(u8) -> bool| {
        let Port_rest = Port_s[Port_from..].iter();
        Port_from + Port_rest.take_while(|&&Port_c| Port_f(Port_c)).count()
    };
    let Port_start = Port_past(0, Port_isspace);
    let Port_end = Port_past(Port_start, |Port_c| Port_c.is_ascii_digit());
    // Without a digit the white space belongs to the suffix.
    let (Port_digits, Port_suffix) = if Port_start == Port_end {
        (&b"1"[..], Port_s)
    } else {
        (&Port_s[Port_start..Port_end], &Port_s[Port_end..])
    };
    let (Port_radix, Port_power) = match Port_suffix {
        [] if Port_start < Port_end => (1, 0),
        [b'b'] => (512, 1),
        [Port_letter, Port_unit @ ..] => {
            let Port_radix = match Port_unit {
                [] | b"iB" => 1024,
                b"B" | b"D" => 1000,
                _ => return Err(""),
            };
            let Port_powers: [&[u8]; 10] =
                [b"kK", b"mM", b"G", b"T", b"P", b"E", b"Z", b"Y", b"R", b"Q"];
            let Port_power = Port_powers
                .iter()
                .position(|Port_p| Port_p.contains(Port_letter));
            (Port_radix, Port_power.ok_or("")? + 1)
        }
        [] => return Err(""),
    };
    let Port_digit = |Port_n: u64, &Port_c: &u8| {
        let Port_tens = Port_n.checked_mul(10)?;
        Port_tens.checked_add(u64::from(Port_c - b'0'))
    };
    Port_digits
        .iter()
        .try_fold(0, Port_digit)
        .and_then(|Port_n| {
            (0..Port_power).try_fold(Port_n, |Port_n, _| Port_n.checked_mul(Port_radix))
        })
        .ok_or(": Value too large for defined data type")
}

/// The operands of `head -n N [FILE]` and `tail -n N [FILE]`: N and the data,
/// or the exit status after the tool's diagnostic.
fn Port_line_count_opt(
    Port_sh: &Port_Sh,
    Port_tool: &str,
    Port_argv: &[Port_Bytes],
    Port_stdin: Option<&[u8]>,
) -> Result<(u64, Port_Bytes), i32> {
    let mut Port_n: u64 = 10;
    let mut Port_files = Vec::new();
    let mut Port_args = Port_argv.iter();
    while let Some(Port_a) = Port_args.next() {
        let Some(Port_value) = Port_a.strip_prefix(b"-n") else {
            Port_no_option(Port_tool, std::slice::from_ref(Port_a));
            Port_files.push(Port_a);
            continue;
        };
        let Port_value = if Port_value.is_empty() {
            let Some(Port_v) = Port_args.next() else {
                Port_sh.Port_usage_err(Port_tool, b"option requires an argument -- 'n'");
                return Err(1);
            };
            &Port_v[..]
        } else {
            Port_value
        };
        if matches!(Port_value.first(), Some(b'+' | b'-')) {
            Port_outside(&Port_cat(&[b"the signed line count ", Port_value]));
        }
        Port_n = Port_count_arg(Port_value).map_err(|Port_reason| {
            Port_sh.Port_tool_err(
                Port_tool,
                &Port_cat(&[
                    b"invalid number of lines: ",
                    &Port_quote_word(Port_value),
                    Port_reason.as_bytes(),
                ]),
            );
            1
        })?;
    }
    let Port_name = match Port_files[..] {
        [] => &b"-"[..],
        [Port_name] => &Port_name[..],
        _ => Port_outside(&Port_cat(&[
            Port_tool.as_bytes(),
            b" with more than one file",
        ])),
    };
    // For no line tail opens no file, and head does not read the one it opens.
    if Port_n == 0 && (Port_tool == "tail" || fs::File::open(Port_path(Port_name)).is_ok()) {
        return Ok((0, Vec::new()));
    }
    Ok((
        Port_n,
        Port_read_operand(Port_sh, Port_tool, Port_name, Port_stdin)?,
    ))
}

/// GNU head -n N.
pub fn Port_head(
    Port_sh: &Port_Sh,
    Port_argv: &[Port_Bytes],
    Port_stdin: Option<&[u8]>,
) -> Port_Out {
    let (Port_n, mut Port_data) = match Port_line_count_opt(Port_sh, "head", Port_argv, Port_stdin)
    {
        Ok(Port_v) => Port_v,
        Err(Port_s) => return Port_Out::Port_fail(Port_s),
    };
    let mut Port_seen: u64 = 0;
    let mut Port_end = 0;
    while Port_end < Port_data.len() && Port_seen < Port_n {
        if Port_data[Port_end] == b'\n' {
            Port_seen += 1;
        }
        Port_end += 1;
    }
    Port_data.truncate(Port_end);
    Port_Out::Port_ok(Port_data)
}

/// GNU tail -n N.
pub fn Port_tail(
    Port_sh: &Port_Sh,
    Port_argv: &[Port_Bytes],
    Port_stdin: Option<&[u8]>,
) -> Port_Out {
    let (Port_n, Port_data) = match Port_line_count_opt(Port_sh, "tail", Port_argv, Port_stdin) {
        Ok(Port_v) => Port_v,
        Err(Port_s) => return Port_Out::Port_fail(Port_s),
    };
    let mut Port_start = Port_data.len();
    let mut Port_seen: u64 = 0;
    while Port_start > 0 && Port_n > 0 {
        // The newline of the last line does not start another one.
        if Port_data[Port_start - 1] == b'\n' && Port_start < Port_data.len() {
            Port_seen += 1;
            if Port_seen == Port_n {
                break;
            }
        }
        Port_start -= 1;
    }
    Port_Out::Port_ok(Port_data[Port_start..].to_vec())
}

fn Port_wc_counts(Port_data: &[u8]) -> [u64; 3] {
    let mut Port_lines = 0u64;
    let mut Port_words = 0u64;
    let mut Port_in_word = false;
    for &Port_c in Port_data {
        match Port_c {
            b'\n' | b'\r' | 0x0c | b'\t' | b' ' | 0x0b => {
                if Port_c == b'\n' {
                    Port_lines += 1;
                }
                if Port_in_word {
                    Port_words += 1;
                }
                Port_in_word = false;
            }
            _ => {
                if (0x21..0x7f).contains(&Port_c) {
                    Port_in_word = true;
                }
            }
        }
    }
    if Port_in_word {
        Port_words += 1;
    }
    [Port_lines, Port_words, Port_data.len() as u64]
}

/// GNU wc (lines, words, bytes) of standard input (a pipe: width 7) or of
/// files (the width of their total size, 7 when one is a directory).
pub fn Port_wc(Port_sh: &Port_Sh, Port_argv: &[Port_Bytes], Port_stdin: Option<&[u8]>) -> Port_Out {
    let mut Port_rows = Vec::new();
    let mut Port_status = 0;
    let mut Port_total = [0u64; 3];
    if Port_argv.is_empty() {
        Port_rows.push((Port_wc_counts(Port_stdin.unwrap_or_default()), &b""[..]));
    }
    for Port_name in Port_argv {
        if Port_name.is_empty() {
            Port_sh.Port_tool_err("wc", b"invalid zero-length file name");
            Port_status = 1;
            continue;
        }
        let Port_counts = match Port_read_operand(Port_sh, "wc", Port_name, Port_stdin) {
            Ok(Port_data) => Port_wc_counts(&Port_data),
            Err(Port_s) => {
                Port_status = Port_s;
                if !Port_path(Port_name).is_dir() {
                    continue;
                }
                [0; 3]
            }
        };
        for (Port_t, Port_c) in Port_total.iter_mut().zip(Port_counts) {
            *Port_t += Port_c;
        }
        Port_rows.push((Port_counts, &Port_name[..]));
    }
    // The columns are as wide as the size of all regular files together, and
    // at least seven with a pipe, a directory or a device.
    let mut Port_width = if Port_argv.is_empty() { 7 } else { 1 };
    let mut Port_size = 0;
    for Port_name in Port_argv {
        match fs::metadata(Port_path(Port_name)) {
            Ok(Port_m) if Port_m.is_file() => Port_size += Port_m.len(),
            Err(_) if Port_name != b"-" => {}
            _ => Port_width = 7,
        }
    }
    Port_width = Port_width.max(Port_size.to_string().len());
    if Port_argv.len() > 1 {
        Port_rows.push((Port_total, &b"total"[..]));
    }
    let mut Port_out = Vec::new();
    for ([Port_l, Port_w, Port_b], Port_name) in Port_rows {
        Port_out.extend_from_slice(
            format!("{Port_l:>Port_width$} {Port_w:>Port_width$} {Port_b:>Port_width$}").as_bytes(),
        );
        if !Port_name.is_empty() {
            Port_out.push(b' ');
            Port_out.extend_from_slice(Port_name);
        }
        Port_out.push(b'\n');
    }
    Port_Out {
        Port_data: Port_out,
        Port_status,
    }
}

/// The number at the start of a line for `sort -n` (C locale): whether it is
/// below zero, and the digits before and after its point without the zeros that
/// do not count.
fn Port_sort_number(Port_line: &[u8]) -> (bool, &[u8], &[u8]) {
    let Port_count = |Port_s: &[u8], Port_f: fn(u8) -> bool| {
        Port_s.iter().take_while(|&&Port_c| Port_f(Port_c)).count()
    };
    let Port_text = &Port_line[Port_count(Port_line, Port_is_ifs)..];
    let Port_digits = Port_text.strip_prefix(b"-").unwrap_or(Port_text);
    let Port_digit = |Port_c: u8| Port_c.is_ascii_digit();
    let (mut Port_whole, Port_rest) = Port_digits.split_at(Port_count(Port_digits, Port_digit));
    let Port_rest = Port_rest.strip_prefix(b".").unwrap_or_default();
    let mut Port_part = &Port_rest[..Port_count(Port_rest, Port_digit)];
    while let [b'0', Port_shorter @ ..] = Port_whole {
        Port_whole = Port_shorter;
    }
    while let [Port_shorter @ .., b'0'] = Port_part {
        Port_part = Port_shorter;
    }
    let Port_minus = Port_digits.len() < Port_text.len();
    let Port_zero = Port_whole.is_empty() && Port_part.is_empty();
    (Port_minus && !Port_zero, Port_whole, Port_part)
}

/// The order of two lines for `sort -n`: their numbers, then their bytes.
fn Port_sort_order(Port_x: &[u8], Port_y: &[u8]) -> std::cmp::Ordering {
    let [(Port_below_x, Port_a, Port_b), (Port_below_y, Port_c, Port_d)] =
        [Port_x, Port_y].map(Port_sort_number);
    let Port_size = (Port_a.len(), Port_a, Port_b).cmp(&(Port_c.len(), Port_c, Port_d));
    match (Port_below_x, Port_below_y) {
        (false, false) => Port_size,
        (true, true) => Port_size.reverse(),
        _ => Port_below_y.cmp(&Port_below_x),
    }
    .then_with(|| Port_x.cmp(Port_y))
}

/// GNU sort -n FILE (numeric key, then the last-resort byte comparison).
pub fn Port_sort_n(Port_sh: &Port_Sh, Port_file: &[u8]) -> Port_Out {
    let Port_data = match Port_read_operand(Port_sh, "sort", Port_file, None) {
        Ok(Port_data) => Port_data,
        Err(Port_s) => return Port_Out::Port_fail(Port_s),
    };
    let mut Port_sorted = Port_lines(&Port_data).0;
    Port_sorted.sort_by(|Port_x, Port_y| Port_sort_order(Port_x, Port_y));
    let mut Port_out = Vec::with_capacity(Port_data.len() + 1);
    for Port_line in Port_sorted {
        Port_out.extend_from_slice(Port_line);
        Port_out.push(b'\n');
    }
    Port_Out::Port_ok(Port_out)
}

/// cat FILE... (operands that cannot be read are reported and skipped).
pub fn Port_cat_files(Port_sh: &Port_Sh, Port_files: &[Port_Bytes]) -> Port_Out {
    let mut Port_out = Vec::new();
    let mut Port_status = 0;
    for Port_name in Port_files {
        match Port_read_operand(Port_sh, "cat", Port_name, None) {
            Ok(Port_data) => Port_out.extend_from_slice(&Port_data),
            Err(Port_s) => Port_status = Port_s,
        }
    }
    Port_Out {
        Port_data: Port_out,
        Port_status,
    }
}

/// util-linux 2.39.3 `more FILE` with standard output not a terminal. With
/// `Port_stdin`, what is left of a standard input that is not a terminal, it
/// writes that and then the file below a `::::::::::::::` banner with its
/// name; with a terminal (`None`) it writes the file alone.
pub fn Port_more(Port_sh: &Port_Sh, Port_name: &[u8], Port_stdin: Option<&[u8]>) -> Port_Out {
    let mut Port_out = Port_stdin.unwrap_or_default().to_vec();
    if Port_path(Port_name).is_dir() {
        Port_out.extend(Port_cat(&[b"\n*** ", Port_name, b": directory ***\n\n"]));
        return Port_Out::Port_ok(Port_out);
    }
    match Port_read_operand(Port_sh, "more", Port_name, None) {
        Ok(Port_data) => {
            if Port_stdin.is_some() {
                let Port_rule = b"::::::::::::::\n";
                Port_out.extend(Port_cat(&[Port_rule, Port_name, b"\n", Port_rule]));
            }
            Port_out.extend(Port_data);
            Port_Out::Port_ok(Port_out)
        }
        Err(Port_status) => Port_Out {
            Port_data: Port_out,
            Port_status,
        },
    }
}

/// `expand -t 1`: every tab becomes one space (tab stops at each column).
pub fn Port_expand_t1(Port_data: &[u8]) -> Port_Bytes {
    Port_data
        .iter()
        .map(|&Port_c| if Port_c == b'\t' { b' ' } else { Port_c })
        .collect()
}

// ---------------------------------------------------------------------------
// GNU Awk number semantics for the scripts' programs
// ---------------------------------------------------------------------------

/// Longest strtod(3) decimal prefix of `Port_s` (no hex/inf/nan forms).
fn Port_strtod_prefix(Port_s: &[u8]) -> (f64, usize) {
    let mut Port_i = 0;
    if matches!(Port_s.first(), Some(b'+') | Some(b'-')) {
        Port_i = 1;
    }
    let Port_int_start = Port_i;
    while Port_i < Port_s.len() && Port_s[Port_i].is_ascii_digit() {
        Port_i += 1;
    }
    let mut Port_digits = Port_i - Port_int_start;
    if Port_i < Port_s.len() && Port_s[Port_i] == b'.' {
        let Port_frac_start = Port_i + 1;
        let mut Port_j = Port_frac_start;
        while Port_j < Port_s.len() && Port_s[Port_j].is_ascii_digit() {
            Port_j += 1;
        }
        Port_digits += Port_j - Port_frac_start;
        if Port_digits > 0 {
            Port_i = Port_j;
        }
    }
    if Port_digits == 0 {
        return (0.0, 0);
    }
    if Port_i < Port_s.len() && (Port_s[Port_i] == b'e' || Port_s[Port_i] == b'E') {
        let mut Port_j = Port_i + 1;
        if Port_j < Port_s.len() && (Port_s[Port_j] == b'+' || Port_s[Port_j] == b'-') {
            Port_j += 1;
        }
        let Port_exp_start = Port_j;
        while Port_j < Port_s.len() && Port_s[Port_j].is_ascii_digit() {
            Port_j += 1;
        }
        if Port_j > Port_exp_start {
            Port_i = Port_j;
        }
    }
    let Port_text = std::str::from_utf8(&Port_s[..Port_i]).unwrap_or("0");
    (Port_text.parse::<f64>().unwrap_or(0.0), Port_i)
}

/// GNU Awk `r_force_number` (non-POSIX mode): numeric value and whether the
/// whole string is a number (a strnum).
pub fn Port_awk_number(Port_s: &[u8]) -> (f64, bool) {
    let Port_start = Port_s
        .iter()
        .take_while(|&&Port_c| Port_isspace(Port_c))
        .count();
    if Port_start == Port_s.len() {
        return (0.0, false);
    }
    let mut Port_end = Port_s.len();
    while Port_isspace(Port_s[Port_end - 1]) {
        Port_end -= 1;
    }
    let Port_t = &Port_s[Port_start..Port_end];
    if Port_t[0].is_ascii_alphabetic() {
        return (0.0, false);
    }
    if Port_t.len() >= 4
        && (Port_t[0] == b'+' || Port_t[0] == b'-')
        && (Port_t[1..4].eq_ignore_ascii_case(b"inf") || Port_t[1..4].eq_ignore_ascii_case(b"nan"))
    {
        if Port_t.len() != 4 {
            return (0.0, false);
        }
        let Port_v = if Port_t[1..4].eq_ignore_ascii_case(b"inf") {
            f64::INFINITY
        } else {
            f64::NAN
        };
        return (if Port_t[0] == b'-' { -Port_v } else { Port_v }, true);
    }
    let Port_unsigned = if Port_t[0] == b'+' || Port_t[0] == b'-' {
        &Port_t[1..]
    } else {
        Port_t
    };
    if Port_unsigned.len() >= 2
        && Port_unsigned[0] == b'0'
        && (Port_unsigned[1] == b'x' || Port_unsigned[1] == b'X')
    {
        return (0.0, false);
    }
    if Port_t.len() == 1 {
        return if Port_t[0].is_ascii_digit() {
            (f64::from(Port_t[0] - b'0'), true)
        } else {
            (0.0, false)
        };
    }
    let (Port_v, Port_used) = Port_strtod_prefix(Port_t);
    (Port_v, Port_used == Port_t.len())
}

/// `printf("%.6g")` (awk's default OFMT/CONVFMT).
fn Port_general6(Port_v: f64) -> String {
    if Port_v == 0.0 {
        return if Port_v.is_sign_negative() {
            "-0".into()
        } else {
            "0".into()
        };
    }
    let Port_sci = format!("{Port_v:.5e}");
    let (Port_mant, Port_exp) = Port_sci.split_once('e').unwrap_or((&Port_sci, "0"));
    let Port_x: i32 = Port_exp.parse().unwrap_or(0);
    if (-4..6).contains(&Port_x) {
        let Port_prec = (5 - Port_x).max(0) as usize;
        let Port_f = format!("{Port_v:.Port_prec$}");
        if Port_f.contains('.') {
            Port_f
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string()
        } else {
            Port_f
        }
    } else {
        let Port_m = if Port_mant.contains('.') {
            Port_mant.trim_end_matches('0').trim_end_matches('.')
        } else {
            Port_mant
        };
        let Port_sign = if Port_x < 0 { '-' } else { '+' };
        format!("{Port_m}e{Port_sign}{:02}", Port_x.abs())
    }
}

/// GNU Awk `format_val` for output: integral values as integers, others with
/// OFMT (`Port_ofmt_fixed` = Some(14) for "%.14f", None for the default "%.6g").
pub fn Port_awk_format(Port_v: f64, Port_ofmt_fixed: Option<usize>) -> String {
    if Port_v.is_nan() {
        return if Port_v.is_sign_negative() {
            "-nan".into()
        } else {
            "+nan".into()
        };
    }
    if Port_v.is_infinite() {
        return if Port_v < 0.0 {
            "-inf".into()
        } else {
            "+inf".into()
        };
    }
    let Port_t = Port_v.trunc();
    if Port_t == Port_v {
        if Port_t > i64::MIN as f64 && Port_t < i64::MAX as f64 {
            return format!("{}", Port_t as i64);
        }
        return format!("{Port_v:.0}");
    }
    match Port_ofmt_fixed {
        Some(Port_p) => format!("{Port_v:.Port_p$}"),
        None => Port_general6(Port_v),
    }
}

/// awk once a rule of its one-line program has run: its messages name the line.
const PORT_AWK_RUNNING: &str = "awk: cmd. line:1";

/// Does awk take the operand `NAME=VALUE` for an assignment to a variable?
fn Port_awk_assigns(Port_name: &[u8]) -> bool {
    let Port_word = |Port_c: &u8| Port_c.is_ascii_alphanumeric() || *Port_c == b'_';
    let Port_equals = Port_name.iter().position(|&Port_c| Port_c == b'=');
    match &Port_name[..Port_equals.unwrap_or(0)] {
        [] => false,
        [Port_first, Port_rest @ ..] => {
            Port_word(Port_first)
                && !Port_first.is_ascii_digit()
                && Port_rest
                    .iter()
                    .all(|Port_c| Port_word(Port_c) || *Port_c == b':')
        }
    }
}

/// The records of `awk PROGRAM FILE...`, a line each; awk stops at the first
/// file that it cannot read.
pub fn Port_awk_input(Port_sh: &Port_Sh, Port_files: &[Port_Bytes]) -> Port_Out {
    let mut Port_data = Vec::new();
    for Port_name in Port_files {
        if Port_name.is_empty() || Port_awk_assigns(Port_name) {
            Port_outside(&Port_cat(&[
                b"the awk operand ",
                &Port_quote_word(Port_name),
            ]));
        }
        // awk forgets the line of its program at an operand with `=`.
        let Port_tool = if Port_data.is_empty() || Port_name.contains(&b'=') {
            "awk"
        } else {
            PORT_AWK_RUNNING
        };
        match Port_read_operand(Port_sh, Port_tool, Port_name, None) {
            Ok(Port_text) => Port_data.extend_from_slice(&Port_text),
            Err(Port_status) => {
                return Port_Out {
                    Port_data,
                    Port_status,
                }
            }
        }
        if !Port_data.is_empty() && !Port_data.ends_with(b"\n") {
            Port_data.push(b'\n');
        }
    }
    Port_Out::Port_ok(Port_data)
}

// ---------------------------------------------------------------------------
// expr and seq
// ---------------------------------------------------------------------------

#[derive(Clone)]
enum Port_Val {
    Port_I(i128),
    Port_S(Port_Bytes),
}

/// GNU expr calculates with integers of any size.
const PORT_EXPR_LIMIT: &[u8] = b"expr with an integer beyond 128 bits";

/// The value of an integer token (an optional `-` and digits).
fn Port_looks_int(Port_s: &[u8]) -> Option<i128> {
    let Port_d = Port_s.strip_prefix(b"-").unwrap_or(Port_s);
    if Port_d.is_empty() || !Port_d.iter().all(|Port_c| Port_c.is_ascii_digit()) {
        return None;
    }
    let Port_value = std::str::from_utf8(Port_s).ok()?.parse::<i128>();
    Some(Port_value.unwrap_or_else(|_| Port_outside(PORT_EXPR_LIMIT)))
}

impl Port_Val {
    fn Port_text(&self) -> Port_Bytes {
        match self {
            Port_Val::Port_I(Port_i) => Port_i.to_string().into_bytes(),
            Port_Val::Port_S(Port_s) => Port_s.clone(),
        }
    }
    fn Port_int(&self) -> Option<i128> {
        match self {
            Port_Val::Port_I(Port_i) => Some(*Port_i),
            Port_Val::Port_S(Port_s) => Port_looks_int(Port_s),
        }
    }
    fn Port_null(&self) -> bool {
        match self {
            Port_Val::Port_I(Port_i) => *Port_i == 0,
            Port_Val::Port_S(Port_s) => {
                Port_s.is_empty() || {
                    let Port_d = Port_s.strip_prefix(b"-").unwrap_or(Port_s);
                    !Port_d.is_empty() && Port_d.iter().all(|&Port_c| Port_c == b'0')
                }
            }
        }
    }
}

struct Port_Expr<'a> {
    Port_args: &'a [Port_Bytes],
    Port_i: usize,
}

type Port_ExprResult = Result<Port_Val, Port_Bytes>;

impl Port_Expr<'_> {
    fn Port_more_args(&self) -> bool {
        self.Port_i < self.Port_args.len()
    }
    fn Port_next_is(&self, Port_s: &[u8]) -> bool {
        self.Port_more_args() && self.Port_args[self.Port_i] == Port_s
    }
    fn Port_missing_after(&self) -> Port_Bytes {
        Port_cat(&[
            b"syntax error: missing argument after ",
            &Port_quote_word(&self.Port_args[self.Port_i - 1]),
        ])
    }
    /// The next argument as a value.
    fn Port_token(&mut self) -> Port_ExprResult {
        let Port_s = self.Port_args.get(self.Port_i).cloned();
        self.Port_i += usize::from(Port_s.is_some());
        Port_s
            .map(Port_Val::Port_S)
            .ok_or_else(|| self.Port_missing_after())
    }

    /// `+ TOKEN`, `( EXPRESSION )` or a token.
    fn Port_operand(&mut self) -> Port_ExprResult {
        for Port_kw in [&b"length"[..], b"substr", b"index", b"match"] {
            if self.Port_next_is(Port_kw) {
                Port_outside(&Port_cat(&[b"the expr keyword ", Port_kw]));
            }
        }
        if self.Port_next_is(b"+") {
            self.Port_i += 1;
            return self.Port_token();
        }
        if self.Port_next_is(b")") {
            return Err(b"syntax error: unexpected ')'".to_vec());
        }
        if !self.Port_next_is(b"(") {
            return self.Port_token();
        }
        self.Port_i += 1;
        let Port_v = self.Port_eval()?;
        let (Port_text, Port_shown) = match self.Port_args.get(self.Port_i) {
            Some(Port_close) if Port_close == b")" => {
                self.Port_i += 1;
                return Ok(Port_v);
            }
            Some(Port_other) => (&b"instead of "[..], Port_other),
            None => (&b"after "[..], &self.Port_args[self.Port_i - 1]),
        };
        Err(Port_cat(&[
            b"syntax error: expecting ')' ",
            Port_text,
            &Port_quote_word(Port_shown),
        ]))
    }

    /// Operands that `Port_next` reads, joined by `Port_operators` from the left.
    fn Port_level(
        &mut self,
        Port_operators: &[&[u8]],
        Port_next: fn(&mut Self) -> Port_ExprResult,
    ) -> Port_ExprResult {
        let mut Port_l = Port_next(self)?;
        while let Some(Port_op) = Port_operators
            .iter()
            .find(|Port_o| self.Port_next_is(Port_o))
        {
            self.Port_i += 1;
            let Port_r = Port_next(self)?;
            let (Some(Port_a), Some(Port_b)) = (Port_l.Port_int(), Port_r.Port_int()) else {
                return Err(b"non-integer argument".to_vec());
            };
            if matches!(*Port_op, b"/" | b"%") && Port_b == 0 {
                return Err(b"division by zero".to_vec());
            }
            let Port_v = match *Port_op {
                b"*" => Port_a.checked_mul(Port_b),
                b"/" => Port_a.checked_div(Port_b),
                b"%" => Port_a.checked_rem(Port_b),
                b"+" => Port_a.checked_add(Port_b),
                _ => Port_a.checked_sub(Port_b),
            };
            Port_l = Port_Val::Port_I(Port_v.unwrap_or_else(|| Port_outside(PORT_EXPR_LIMIT)));
        }
        Ok(Port_l)
    }

    fn Port_product(&mut self) -> Port_ExprResult {
        self.Port_level(&[b"*", b"/", b"%"], |Port_e| {
            let Port_v = Port_e.Port_operand()?;
            Port_e.Port_no_operator(&[b":"]);
            Ok(Port_v)
        })
    }

    fn Port_eval(&mut self) -> Port_ExprResult {
        let Port_v = self.Port_level(&[b"+", b"-"], Self::Port_product)?;
        self.Port_no_operator(&[b"<", b"<=", b"=", b"==", b"!=", b">=", b">", b"&", b"|"]);
        Ok(Port_v)
    }

    fn Port_no_operator(&self, Port_operators: &[&[u8]]) {
        for Port_op in Port_operators {
            if self.Port_next_is(Port_op) {
                Port_outside(&Port_cat(&[b"the expr operator ", Port_op]));
            }
        }
    }
}

/// GNU expr with integer arithmetic, `+ TOKEN` and parentheses.
pub fn Port_expr(Port_sh: &Port_Sh, Port_args: &[Port_Bytes]) -> Port_Out {
    if Port_args.is_empty() {
        Port_sh.Port_usage_err("expr", b"missing operand");
        return Port_Out::Port_fail(2);
    }
    let mut Port_e = Port_Expr {
        Port_args,
        Port_i: 0,
    };
    let Port_result = Port_e.Port_eval().and_then(|Port_v| {
        if Port_e.Port_more_args() {
            Err(Port_cat(&[
                b"syntax error: unexpected argument ",
                &Port_quote_word(&Port_args[Port_e.Port_i]),
            ]))
        } else {
            Ok(Port_v)
        }
    });
    match Port_result {
        Ok(Port_v) => Port_Out {
            Port_data: Port_cat(&[&Port_v.Port_text(), b"\n"]),
            Port_status: i32::from(Port_v.Port_null()),
        },
        Err(Port_msg) => {
            Port_sh.Port_tool_err("expr", &Port_msg);
            Port_Out::Port_fail(2)
        }
    }
}

/// GNU seq with integer operands (`seq LAST`, `seq FIRST LAST`).
pub fn Port_seq(Port_sh: &Port_Sh, Port_args: &[Port_Bytes]) -> Port_Out {
    if Port_args.len() > 2 {
        Port_outside(b"seq with an increment");
    }
    let mut Port_values = Vec::new();
    for Port_a in Port_args {
        let Port_t = std::str::from_utf8(Port_a).unwrap_or_default();
        let Port_v = Port_t.parse::<i64>().ok();
        // An option, a number that is not an integer, or -0, which stays so.
        if Port_v.unwrap_or(0) == 0 && Port_a.starts_with(b"-")
            || Port_v.is_none() && Port_awk_number(Port_a).1
        {
            Port_outside(&Port_cat(&[b"the seq operand ", Port_a]));
        }
        let Some(Port_v) = Port_v else {
            Port_sh.Port_usage_err(
                "seq",
                &Port_cat(&[
                    b"invalid floating point argument: ",
                    &Port_quote_word(Port_a),
                ]),
            );
            return Port_Out::Port_fail(1);
        };
        Port_values.push(Port_v);
    }
    let Port_range = match Port_values[..] {
        [] => {
            Port_sh.Port_usage_err("seq", b"missing operand");
            return Port_Out::Port_fail(1);
        }
        [Port_last] => 1..=Port_last,
        [Port_first, Port_last, ..] => Port_first..=Port_last,
    };
    Port_Out::Port_ok(
        Port_range
            .flat_map(|Port_v| format!("{Port_v}\n").into_bytes())
            .collect(),
    )
}

// ---------------------------------------------------------------------------
// File-system commands and redirections
// ---------------------------------------------------------------------------

/// `COMMAND > FILE` or `COMMAND >> FILE` of an emulated command. As in bash
/// the file is opened first, and a command without its file does not run.
pub fn Port_redirect(
    Port_sh: &Port_Sh,
    Port_line: u32,
    Port_name: &[u8],
    Port_append: bool,
    Port_command: impl FnOnce() -> Port_Out,
) -> i32 {
    let Port_mode = if Port_append {
        Port_Redirect::Port_Append
    } else {
        Port_Redirect::Port_Write
    };
    Port_redirect_file(Port_sh, Port_line, Port_name, Port_mode, Port_command)
        .map_or(1, |(_, Port_out)| Port_out.Port_status)
}

/// Keep the written file and the command's own bytes for subsequent script lines.
pub(crate) fn Port_redirect_file(
    Port_sh: &Port_Sh,
    Port_line: u32,
    Port_name: &[u8],
    Port_mode: Port_Redirect,
    Port_command: impl FnOnce() -> Port_Out,
) -> io::Result<(fs::File, Port_Out)> {
    let mut Port_file = Port_sh.Port_open(Port_line, Port_name, Port_mode)?;
    let Port_out = Port_command();
    Port_done(Port_name, Port_file.write_all(&Port_out.Port_data));
    Ok((Port_file, Port_out))
}

/// coreutils touch: create with 0666 & ~umask, or give the file the present
/// time, which needs write access or ownership.
pub fn Port_touch(Port_sh: &Port_Sh, Port_files: &[Port_Bytes]) -> i32 {
    Port_no_option("touch", Port_files);
    if Port_files.is_empty() {
        Port_sh.Port_usage_err("touch", b"missing file operand");
        return 1;
    }
    let mut Port_status = 0;
    for Port_name in Port_files {
        let Port_opened = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o666)
            .open(Port_path(Port_name));
        let Port_c_name = CString::new(&Port_name[..]).unwrap_or_default();
        if unsafe { utimes(Port_c_name.as_ptr(), std::ptr::null()) } == 0 {
            continue;
        }
        let Port_utimes = io::Error::last_os_error();
        let (Port_what, Port_error) = match Port_opened {
            Err(Port_e) if Port_e.kind() != io::ErrorKind::IsADirectory => ("cannot touch", Port_e),
            _ => ("setting times of", Port_utimes),
        };
        Port_sh.Port_file_err("touch", Port_what, Port_name, &Port_error);
        Port_status = 1;
    }
    Port_status
}

/// coreutils `rm OPTIONS FILE...` with the options "", "-r" or "-f".
pub fn Port_rm(Port_sh: &Port_Sh, Port_options: &str, Port_files: &[Port_Bytes]) -> i32 {
    let Port_force = Port_options == "-f";
    Port_no_option("rm", Port_files);
    if Port_files.is_empty() && !Port_force {
        Port_sh.Port_usage_err("rm", b"missing operand");
        return 1;
    }
    Port_files.iter().fold(0, |Port_status, Port_name| {
        i32::from(!Port_remove(Port_sh, Port_options, Port_name)).max(Port_status)
    })
}

/// Remove an operand of rm, with `-r` a folder after its entries; false when
/// something stays, for which rm has written a message.
fn Port_remove(Port_sh: &Port_Sh, Port_options: &str, Port_name: &[u8]) -> bool {
    let Port_p = Port_path(Port_name);
    let Port_force = Port_options == "-f";
    let Port_removed = fs::symlink_metadata(Port_p).and_then(|Port_m| {
        let Port_recurse = Port_m.is_dir() && Port_options == "-r";
        if !Port_force && (Port_recurse || Port_m.is_file()) && io::stdin().is_terminal() {
            let Port_c_name = CString::new(Port_name).unwrap_or_default();
            if unsafe { access(Port_c_name.as_ptr(), PORT_W_OK) } != 0 {
                Port_outside(&Port_cat(&[
                    b"the question of rm about the write-protected ",
                    Port_name,
                ]));
            }
        }
        if !Port_recurse {
            return fs::remove_file(Port_p).map(|()| true);
        }
        match Port_basename(Port_name) {
            b"." | b".." => {
                let Port_shown = Port_quote(Port_name, true);
                let Port_refused = b"refusing to remove '.' or '..' directory: skipping ";
                Port_sh.Port_tool_err("rm", &Port_cat(&[Port_refused, &Port_shown]));
                return Ok(false);
            }
            b"/" => Port_outside(b"rm -r of the root directory"),
            _ => {}
        }
        let Port_entries = fs::read_dir(Port_p).map(|Port_e| Port_e.flatten().collect::<Vec<_>>());
        let Port_empty = Port_entries
            .iter()
            .flatten()
            .fold(true, |Port_all, Port_e| {
                let Port_entry = Port_below(Port_name, Port_e.file_name().as_bytes());
                Port_remove(Port_sh, Port_options, &Port_entry) && Port_all
            });
        if !Port_empty {
            return Ok(false);
        }
        fs::remove_dir(Port_p)
            .map(|()| true)
            .map_err(|Port_e| Port_entries.err().unwrap_or(Port_e))
    });
    Port_removed.unwrap_or_else(|Port_e| {
        let Port_kind = Port_e.kind();
        let Port_ignored = Port_force
            && (Port_kind == io::ErrorKind::NotFound || Port_kind == io::ErrorKind::NotADirectory);
        if !Port_ignored {
            Port_sh.Port_file_err("rm", "cannot remove", Port_name, &Port_e);
        }
        Port_ignored
    })
}

fn Port_copy_one(Port_sh: &Port_Sh, Port_src: &[u8], Port_dst: &[u8]) -> i32 {
    let Port_meta = match fs::metadata(Port_path(Port_src)) {
        Ok(Port_m) => Port_m,
        Err(Port_e) => {
            Port_sh.Port_file_err("cp", "cannot stat", Port_src, &Port_e);
            return 1;
        }
    };
    let Port_quoted = Port_quote(Port_src, true);
    if Port_meta.is_dir() {
        Port_sh.Port_tool_err(
            "cp",
            &Port_cat(&[b"-r not specified; omitting directory ", &Port_quoted]),
        );
        return 1;
    }
    let Port_p = Port_path(Port_dst);
    let (Port_absent, Port_folder) = match fs::metadata(Port_p) {
        Ok(Port_m) => (false, Port_m.is_dir()),
        Err(Port_e) if Port_e.kind() == io::ErrorKind::NotFound => (true, false),
        Err(Port_e) => {
            Port_sh.Port_file_err("cp", "cannot stat", Port_dst, &Port_e);
            return 1;
        }
    };
    if Port_same_file(Port_path(Port_src), Port_p) {
        Port_sh.Port_tool_err(
            "cp",
            &Port_cat(&[
                &Port_quoted,
                b" and ",
                &Port_quote(Port_dst, true),
                b" are the same file",
            ]),
        );
        return 1;
    }
    if Port_folder {
        Port_sh.Port_tool_err(
            "cp",
            &Port_cat(&[
                b"cannot overwrite directory ",
                &Port_quote(Port_dst, true),
                b" with non-directory",
            ]),
        );
        return 1;
    }
    let Port_data = match fs::read(Port_path(Port_src)) {
        Ok(Port_d) => Port_d,
        Err(Port_e) => {
            Port_sh.Port_tool_err(
                "cp",
                &Port_cat(&[
                    b"cannot open ",
                    &Port_quoted,
                    b" for reading: ",
                    &Port_strerror(&Port_e),
                ]),
            );
            return 1;
        }
    };
    if Port_absent && Port_p.is_symlink() {
        let Port_shown = Port_quote(Port_dst, true);
        Port_sh.Port_tool_err(
            "cp",
            &Port_cat(&[b"not writing through dangling symlink ", &Port_shown]),
        );
        return 1;
    }
    let Port_opened = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(Port_meta.mode() & 0o777)
        .open(Port_p);
    match Port_opened {
        Ok(mut Port_file) => {
            Port_done(Port_dst, Port_file.write_all(&Port_data));
            0
        }
        Err(mut Port_e) => {
            // For a missing destination ending in `/`, `cp` reports `ENOTDIR`.
            if Port_absent
                && Port_dst.ends_with(b"/")
                && Port_e.kind() == io::ErrorKind::IsADirectory
            {
                Port_e = io::Error::from_raw_os_error(PORT_ENOTDIR);
            }
            Port_sh.Port_file_err("cp", "cannot create regular file", Port_dst, &Port_e);
            1
        }
    }
}

/// The last component of a path without its trailing slashes.
fn Port_basename(Port_name: &[u8]) -> &[u8] {
    Port_name
        .rsplit(|&Port_c| Port_c == b'/')
        .find(|Port_part| !Port_part.is_empty())
        .unwrap_or(b"/")
}

/// coreutils `cp SOURCE... DEST` (no options).
pub fn Port_cp(Port_sh: &Port_Sh, Port_args: &[Port_Bytes]) -> i32 {
    Port_no_option("cp", Port_args);
    let (Port_dest, Port_sources) = match Port_args {
        [] => {
            Port_sh.Port_usage_err("cp", b"missing file operand");
            return 1;
        }
        [Port_source] => {
            Port_sh.Port_usage_err(
                "cp",
                &Port_cat(&[
                    b"missing destination file operand after ",
                    &Port_quote(Port_source, true),
                ]),
            );
            return 1;
        }
        [Port_sources @ .., Port_dest] => (Port_dest, Port_sources),
    };
    if !Port_path(Port_dest).is_dir() {
        if let [Port_source] = Port_sources {
            return Port_copy_one(Port_sh, Port_source, Port_dest);
        }
        if let Err(Port_e) = fs::read_dir(Port_path(Port_dest)) {
            Port_sh.Port_file_err("cp", "target", Port_dest, &Port_e);
        }
        return 1;
    }
    let mut Port_names: Vec<&[u8]> = Port_sources
        .iter()
        .map(|Port_s| Port_basename(Port_s))
        .collect();
    Port_names.sort();
    if Port_names
        .windows(2)
        .any(|Port_pair| Port_pair[0] == Port_pair[1])
    {
        Port_outside(b"cp of two files with one name");
    }
    Port_sources.iter().fold(0, |Port_status, Port_source| {
        let Port_target = Port_below(Port_dest, Port_basename(Port_source));
        Port_copy_one(Port_sh, Port_source, &Port_target).max(Port_status)
    })
}

/// coreutils `mkdir DIR...`.
pub fn Port_mkdir(Port_sh: &Port_Sh, Port_dirs: &[Port_Bytes]) -> i32 {
    Port_no_option("mkdir", Port_dirs);
    if Port_dirs.is_empty() {
        Port_sh.Port_usage_err("mkdir", b"missing operand");
        return 1;
    }
    let mut Port_status = 0;
    for Port_name in Port_dirs {
        let Port_made = fs::DirBuilder::new()
            .mode(0o777)
            .create(Port_path(Port_name));
        if let Err(Port_e) = Port_made {
            let Port_shown = Port_quote_word(Port_name);
            let Port_msg = [b"cannot create directory ", &Port_shown[..], b": "];
            let Port_reason = Port_strerror(&Port_e);
            Port_sh.Port_tool_err("mkdir", &Port_cat(&[&Port_msg.concat(), &Port_reason]));
            Port_status = 1;
        }
    }
    Port_status
}

#[cfg(test)]
mod Port_tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn Port_stdio_keeps_the_first_output_error() {
        #[derive(Default)]
        struct Port_Intermittent {
            Port_writes: usize,
            Port_flushes: usize,
            Port_fail_first_flush: bool,
        }

        impl Write for Port_Intermittent {
            fn write(&mut self, Port_bytes: &[u8]) -> io::Result<usize> {
                self.Port_writes += 1;
                if self.Port_writes == 2 {
                    return Err(io::Error::from_raw_os_error(28));
                }
                Ok(Port_bytes.len())
            }

            fn flush(&mut self) -> io::Result<()> {
                self.Port_flushes += 1;
                if self.Port_fail_first_flush && self.Port_flushes == 1 {
                    return Err(io::Error::from_raw_os_error(5));
                }
                Ok(())
            }
        }

        for Port_fail_first_flush in [false, true] {
            let mut Port_sink = Port_Intermittent {
                Port_fail_first_flush,
                ..Default::default()
            };
            let Port_status = Port_stdio_to(
                io::BufWriter::with_capacity(1, &mut Port_sink),
                |Port_w| {
                    Port_w.write_all(b"first").unwrap();
                    if Port_fail_first_flush {
                        assert!(Port_w.flush().is_err());
                    }
                    assert!(Port_w.write_all(b"second").is_err());
                    Port_w.write_all(b"third").unwrap();
                    0
                },
                |Port_e, Port_result| {
                    assert_eq!(Port_result, 0);
                    Port_e.raw_os_error().unwrap()
                },
            );
            assert_eq!(Port_status, if Port_fail_first_flush { 5 } else { 28 });
            assert_eq!(Port_sink.Port_writes, 3);
            assert_eq!(
                Port_sink.Port_flushes,
                if Port_fail_first_flush { 2 } else { 1 }
            );
        }
    }

    fn Port_words(Port_v: &[&str]) -> Vec<Port_Bytes> {
        Port_v
            .iter()
            .map(|Port_s| Port_s.as_bytes().to_vec())
            .collect()
    }

    /// A private folder of one test, with the folder `d` in it.
    struct Port_Folder(std::path::PathBuf);

    impl Port_Folder {
        fn Port_new(Port_test: &str) -> Port_Folder {
            let Port_dir = std::env::temp_dir().join(format!("{Port_test}-{}", std::process::id()));
            fs::create_dir_all(Port_dir.join("d")).unwrap();
            Port_Folder(Port_dir)
        }

        fn Port_file(&self, Port_name: &str) -> Port_Bytes {
            self.0.join(Port_name).as_os_str().as_bytes().to_vec()
        }
    }

    impl Drop for Port_Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// The status of `Port_f` and what it wrote to standard error.
    fn Port_diagnostic(Port_f: impl FnOnce(&Port_Sh) -> i32) -> (i32, String) {
        let Port_sh = Port_Sh {
            Port_argv0: b"s.sh".to_vec(),
            ..Port_Sh::Port_new()
        };
        let mut Port_status = -1;
        let [_, Port_err] = Port_capture(|| Port_status = Port_f(&Port_sh));
        (Port_status, String::from_utf8(Port_err).unwrap())
    }

    #[test]
    fn Port_operand_diagnostics_match_the_tools() {
        // Texts and exit statuses observed from GNU sed 4.9, grep 3.11,
        // coreutils 9.4, gawk 5.2.1 and util-linux 2.39.3 for a directory (d)
        // and a missing file (n).
        let Port_folder = Port_Folder::Port_new("Port_operand");
        for (Port_tool, Port_name, Port_status, Port_text) in [
            ("sed", "d", 4, "read error on {}: Is a directory"),
            ("sed", "n", 2, "can't read {}: No such file or directory"),
            ("grep", "d", 2, "{}: Is a directory"),
            ("grep", "n", 2, "{}: No such file or directory"),
            ("cat", "d", 1, "{}: Is a directory"),
            ("cut", "n", 1, "{}: No such file or directory"),
            ("head", "d", 1, "error reading '{}': Is a directory"),
            (
                "tail",
                "n",
                1,
                "cannot open '{}' for reading: No such file or directory",
            ),
            ("sort", "d", 2, "read failed: {}: Is a directory"),
            ("sort", "n", 2, "cannot read: {}: No such file or directory"),
            (
                "awk",
                "n",
                2,
                "fatal: cannot open file `{}' for reading: No such file or directory",
            ),
            ("more", "n", 0, "cannot open {}: No such file or directory"),
        ] {
            let Port_file = Port_folder.Port_file(Port_name);
            let Port_expected = Port_text.replace("{}", std::str::from_utf8(&Port_file).unwrap());
            assert_eq!(
                Port_diagnostic(|Port_sh| {
                    Port_read_operand(Port_sh, Port_tool, &Port_file, None).unwrap_err()
                }),
                (Port_status, format!("{Port_tool}: {Port_expected}\n"))
            );
        }
    }

    #[test]
    fn Port_sed_in_place_statuses() {
        let Port_folder = Port_Folder::Port_new("Port_sed_i");
        let Port_file = Port_folder.Port_file("f");
        fs::write(Port_path(&Port_file), b"aXbX\nX").unwrap();
        let Port_edit = |Port_d: &[u8]| Port_sed_replace_all(Port_d, b"X", b"yy");
        let (Port_status, Port_err) = Port_diagnostic(|Port_sh| {
            let Port_files = ["n", "f", "d", "g"].map(|Port_n| Port_folder.Port_file(Port_n));
            fs::write(Port_path(&Port_files[3]), b"X").unwrap();
            Port_sed_in_place(Port_sh, &Port_files, &Port_edit)
        });
        assert_eq!(Port_status, 4);
        let Port_text: Vec<&str> = Port_err.lines().collect();
        assert!(Port_text[0].starts_with("sed: can't read "));
        assert!(Port_text[1].starts_with("sed: couldn't edit "));
        assert!(Port_text[1].ends_with(": not a regular file"));
        assert_eq!(fs::read(Port_path(&Port_file)).unwrap(), b"ayybyy\nyy");
        let Port_after = Port_folder.Port_file("g");
        assert_eq!(fs::read(Port_path(&Port_after)).unwrap(), b"X");
    }

    #[test]
    fn Port_redirect_opens_its_file_first() {
        let Port_folder = Port_Folder::Port_new("Port_redirect");
        let Port_name = Port_folder.Port_file("none/f");
        let (Port_status, Port_err) = Port_diagnostic(|Port_sh| {
            Port_redirect(Port_sh, 7, &Port_name, true, || panic!("the command ran"))
        });
        assert_eq!(Port_status, 1);
        assert!(Port_err.starts_with("s.sh: line 7: "));
        assert!(Port_err.ends_with("/none/f: No such file or directory\n"));
    }

    #[test]
    fn Port_awk_assignment_operands() {
        for (Port_name, Port_assigned) in [
            ("a=b.out", true),
            ("_x:1=", true),
            ("1=2.out", false),
            ("sub/a=b.out", false),
            ("a.out", false),
            ("=a", false),
        ] {
            assert_eq!(Port_awk_assigns(Port_name.as_bytes()), Port_assigned);
        }
    }

    #[test]
    fn Port_quote_matches_coreutils() {
        // Names in the messages of `cut` (quotef) and `rm` (quoteaf).
        for Port_plain in [
            "x.y", "x#y", "x~y", "x{y", "x]y", "x#", "x~", "-x", "x@%+,/_",
        ] {
            assert_eq!(
                Port_quote(Port_plain.as_bytes(), false),
                Port_plain.as_bytes()
            );
        }
        for (Port_name, Port_shown) in [
            (&b"x.y"[..], &b"'x.y'"[..]),
            (b"", b"''"),
            (b"x:y", b"'x:y'"),
            (b"x^y", b"'x^y'"),
            (b"x=y", b"'x=y'"),
            (b"x[y", b"'x[y'"),
            (b"#x", b"'#x'"),
            (b"{", b"'{'"),
            (b"x'y", b"\"x'y\""),
            (b"x'y\"", b"'x'\\''y\"'"),
            (b"x\"y", b"'x\"y'"),
            (b"x\\y", b"'x\\y'"),
            (b"x\ty", b"'x'$'\\t''y'"),
            (b"x\xc3\xa9y", b"'x'$'\\303\\251''y'"),
        ] {
            assert_eq!(Port_quote(Port_name, true), Port_shown);
            if Port_name != b"x.y" {
                assert_eq!(Port_quote(Port_name, false), Port_shown);
            }
        }
    }

    #[test]
    fn Port_missing_operands() {
        for (Port_command, Port_text) in [
            (
                Port_mkdir as fn(&Port_Sh, &[Port_Bytes]) -> i32,
                "mkdir: missing operand\nTry 'mkdir --help' for more information.\n",
            ),
            (
                Port_cp,
                "cp: missing file operand\nTry 'cp --help' for more information.\n",
            ),
            (
                Port_touch,
                "touch: missing file operand\nTry 'touch --help' for more information.\n",
            ),
            (
                |Port_sh, Port_files| Port_rm(Port_sh, "", Port_files),
                "rm: missing operand\nTry 'rm --help' for more information.\n",
            ),
        ] {
            assert_eq!(
                Port_diagnostic(|Port_sh| Port_command(Port_sh, &[])),
                (1, Port_text.to_string())
            );
        }
        assert_eq!(
            Port_diagnostic(|Port_sh| Port_cp(Port_sh, &Port_words(&["x"]))),
            (
                1,
                "cp: missing destination file operand after 'x'\nTry 'cp --help' for more information.\n"
                    .to_string()
            )
        );
        assert_eq!(
            Port_diagnostic(|Port_sh| Port_rm(Port_sh, "-f", &[])),
            (0, String::new())
        );
    }

    #[test]
    fn Port_rm_options() {
        let Port_folder = Port_Folder::Port_new("Port_rm");
        let Port_missing = [Port_folder.Port_file("n")];
        let Port_directory = [Port_folder.Port_file("d")];
        let (Port_status, Port_err) =
            Port_diagnostic(|Port_sh| Port_rm(Port_sh, "", &Port_missing));
        assert_eq!(Port_status, 1);
        assert!(Port_err.ends_with("n': No such file or directory\n"));
        assert_eq!(
            Port_diagnostic(|Port_sh| Port_rm(Port_sh, "-f", &Port_missing)),
            (0, String::new())
        );
        let (Port_status, Port_err) =
            Port_diagnostic(|Port_sh| Port_rm(Port_sh, "-f", &Port_directory));
        assert_eq!(Port_status, 1);
        assert!(Port_err.starts_with("rm: cannot remove '"));
        assert!(Port_err.ends_with("d': Is a directory\n"));
        assert_eq!(
            Port_diagnostic(|Port_sh| Port_rm(Port_sh, "-r", &Port_directory)),
            (0, String::new())
        );
    }

    #[test]
    fn Port_command_statuses() {
        let Port_folder = Port_Folder::Port_new("Port_run");
        let Port_run = |Port_name: &str| {
            Port_diagnostic(|Port_sh| Port_sh.Port_run(3, &Port_words(&[Port_name]), Stdio::null()))
        };
        assert_eq!(
            Port_run("no-such-command"),
            (
                127,
                "s.sh: line 3: no-such-command: command not found\n".to_string()
            )
        );
        let Port_missing = String::from_utf8(Port_folder.Port_file("n")).unwrap();
        assert_eq!(
            Port_run(&Port_missing),
            (
                127,
                format!("s.sh: line 3: {Port_missing}: No such file or directory\n")
            )
        );
        let Port_directory = String::from_utf8(Port_folder.Port_file("d")).unwrap();
        assert_eq!(
            Port_run(&Port_directory),
            (
                126,
                format!("s.sh: line 3: {Port_directory}: Is a directory\n")
            )
        );
        assert_eq!(
            Port_diagnostic(|Port_sh| Port_sh.Port_run_to(
                4,
                &Port_words(&["true"]),
                Port_directory.as_bytes()
            )),
            (
                1,
                format!("s.sh: line 4: {Port_directory}: Is a directory\n")
            )
        );
        let Port_kill = Port_words(&["sh", "-c", "kill -TERM $$"]);
        assert_eq!(
            Port_diagnostic(|Port_sh| Port_sh.Port_run(5, &Port_kill, Stdio::null())),
            (143, String::new())
        );
    }

    #[test]
    fn Port_paste_and_wc_of_a_directory() {
        let Port_folder = Port_Folder::Port_new("Port_paste");
        let Port_directory = Port_folder.Port_file("d");
        let Port_file = Port_folder.Port_file("f");
        fs::write(Port_path(&Port_file), b"a b\nc").unwrap();
        Port_diagnostic(|Port_sh| {
            let Port_p = Port_paste(Port_sh, &[Port_directory.clone(), Port_file.clone()]);
            assert_eq!(
                (Port_p.Port_status, &Port_p.Port_data[..]),
                (1, &b"\ta b\n\tc\n"[..])
            );
            let Port_w = Port_wc(Port_sh, std::slice::from_ref(&Port_directory), None);
            assert_eq!(Port_w.Port_status, 1);
            assert!(Port_w.Port_data.starts_with(b"      0       0       0 "));
            let Port_w = Port_wc(Port_sh, std::slice::from_ref(&Port_file), None);
            assert_eq!(Port_w.Port_status, 0);
            assert!(Port_w.Port_data.starts_with(b"1 3 5 "));
            let Port_w = Port_wc(Port_sh, &[], Some(b"a b\nc"));
            assert_eq!(Port_w.Port_data, b"      1       3       5\n");
            0
        });
    }

    #[test]
    fn Port_head_and_tail() {
        let Port_sh = Port_Sh::Port_new();
        let Port_input = b"1\n2\n3";
        for (Port_n, Port_first, Port_final) in [
            ("0", &b""[..], &b""[..]),
            ("1", b"1\n", b"3"),
            ("2", b"1\n2\n", b"2\n3"),
            ("9", b"1\n2\n3", b"1\n2\n3"),
        ] {
            let Port_args = Port_words(&["-n", Port_n]);
            let Port_h = Port_head(&Port_sh, &Port_args, Some(Port_input));
            assert_eq!(Port_h.Port_data, Port_first);
            let Port_t = Port_tail(&Port_sh, &Port_args, Some(Port_input));
            assert_eq!(Port_t.Port_data, Port_final);
        }
        let Port_t = Port_tail(&Port_sh, &Port_words(&["-n1"]), Some(b"a\nb\n"));
        assert_eq!(Port_t.Port_data, b"b\n");
        assert_eq!(
            Port_diagnostic(|Port_sh| Port_head(Port_sh, &Port_words(&["-n"]), None).Port_status),
            (
                1,
                "head: option requires an argument -- 'n'\nTry 'head --help' for more information.\n"
                    .to_string()
            )
        );
        assert_eq!(
            Port_diagnostic(
                |Port_sh| Port_head(Port_sh, &Port_words(&["-n", "x"]), None).Port_status
            ),
            (1, "head: invalid number of lines: 'x'\n".to_string())
        );
        for (Port_text, Port_count) in [
            (" 007", Ok(7)),
            ("K", Ok(1024)),
            ("2MB", Ok(2_000_000)),
            ("0Q", Ok(0)),
            (" K", Err("")),
            ("1Ki", Err("")),
            ("1Z", Err(": Value too large for defined data type")),
        ] {
            assert_eq!(Port_count_arg(Port_text.as_bytes()), Port_count);
        }
    }

    #[test]
    fn Port_test_takes_an_unknown_option_for_a_text() {
        for (Port_operands, Port_status, Port_message) in [
            ("-1", 0, ""),
            ("-1 f", 2, "s.sh: line 1: [: -1: unary operator expected\n"),
            ("-1 -o a = b", 0, ""),
            (
                "-1 -z -o -f",
                2,
                "s.sh: line 1: [: syntax error: `-z' unexpected\n",
            ),
        ] {
            let Port_argv: Vec<&str> = Port_operands.split(' ').collect();
            assert_eq!(
                Port_diagnostic(|Port_sh| Port_sh.Port_test(1, &Port_words(&Port_argv))),
                (Port_status, Port_message.to_string())
            );
        }
    }

    #[test]
    fn Port_awk_format_matches_gawk() {
        // Values observed from GNU Awk 5.2.1 on the reference node.
        assert_eq!(
            Port_awk_format(-1.48675409760504 * 2.0, Some(14)),
            "-2.97350819521008"
        );
        assert_eq!(
            Port_awk_format(0.000_015_258_789_062_5 * 2.0, Some(14)),
            "0.00003051757812"
        );
        assert_eq!(Port_awk_format(-0.0, Some(14)), "0");
        assert_eq!(Port_awk_format(3.0, Some(14)), "3");
        assert_eq!(
            Port_awk_format(2.8250 * 1.889725989, Some(14)),
            "5.33847591892500"
        );
        assert_eq!(Port_awk_format(1234567.5, None), "1.23457e+06");
        assert_eq!(Port_awk_format(27.001, None), "27.001");
        assert_eq!(Port_awk_format(f64::INFINITY, None), "+inf");
    }

    #[test]
    fn Port_awk_number_rules() {
        assert_eq!(Port_awk_number(b"  7  "), (7.0, true));
        assert_eq!(Port_awk_number(b"12abc"), (12.0, false));
        assert_eq!(Port_awk_number(b"0x10"), (0.0, false));
        assert_eq!(Port_awk_number(b""), (0.0, false));
        assert!(Port_awk_number(b"-nan").0.is_nan());
    }

    #[test]
    fn Port_sort_n_matches_gnu() {
        let Port_folder = Port_Folder::Port_new("Port_sort");
        let Port_file = Port_folder.Port_file("f");
        let Port_input = [
            "-1.5",
            "-1.50000000000000",
            "0",
            "-0",
            "2",
            "10",
            "-0.00000000000000",
            "0.00000000000000",
            "1e3",
            "abc",
            "",
            "-2",
            "-10",
        ];
        fs::write(Port_path(&Port_file), Port_input.join("\n")).unwrap();
        let Port_sorted = Port_sort_n(&Port_Sh::Port_new(), &Port_file);
        assert_eq!(
            Port_lines(&Port_sorted.Port_data).0,
            Port_words(&[
                "-10",
                "-2",
                "-1.5",
                "-1.50000000000000",
                "",
                "-0",
                "-0.00000000000000",
                "0",
                "0.00000000000000",
                "abc",
                "1e3",
                "2",
                "10"
            ])
        );
    }

    #[test]
    fn Port_grep_context_matches_gnu() {
        // Outputs observed from GNU grep 3.11 on the reference node.
        let Port_sh = Port_Sh::Port_new();
        let Port_input = b"kloop=1\nA\nB\nkloop=2\nC\nD\n \t\n\nkloop=1\nH\n";
        for (Port_args, Port_expected) in [
            (
                &["kloop=1$", "-A", "1"][..],
                &b"kloop=1\nA\n--\nkloop=1\nH\n"[..],
            ),
            (&["kloop=2$", "-B", "2"], b"A\nB\nkloop=2\n"),
            (
                &["-v", "^\\s*$"],
                b"kloop=1\nA\nB\nkloop=2\nC\nD\nkloop=1\nH\n",
            ),
            (&["x"], b""),
        ] {
            let Port_g = Port_grep(&Port_sh, &Port_words(Port_args), Some(Port_input));
            assert_eq!(Port_g.Port_data, Port_expected);
            assert_eq!(Port_g.Port_status, i32::from(Port_expected.is_empty()));
        }
    }

    #[test]
    fn Port_cut_and_expr() {
        let Port_sh = Port_Sh::Port_new();
        let Port_input = b"noTab\n\tA\tB\n";
        for (Port_args, Port_expected) in [
            (&["-f", "2"][..], &b"noTab\nA\n"[..]),
            (&["-f1-2,3"], b"noTab\n\tA\tB\n"),
            (&["-d", "T", "-f", "1"], b"no\n\tA\tB\n"),
            (&["-c", "2-"], b"oTab\nA\tB\n"),
        ] {
            let Port_c = Port_cut(&Port_sh, &Port_words(Port_args), Some(Port_input));
            assert_eq!(Port_c.Port_data, Port_expected);
        }
        for (Port_args, Port_status, Port_expected) in [
            (&["(", "7", "-", "3", ")", "*", "2"][..], 0, &b"8\n"[..]),
            (&["7", "%", "7"], 1, b"0\n"),
            (&["a", "+", "1"], 2, b""),
        ] {
            Port_diagnostic(|Port_sh| {
                let Port_e = Port_expr(Port_sh, &Port_words(Port_args));
                assert_eq!(Port_e.Port_data, Port_expected);
                assert_eq!(Port_e.Port_status, Port_status);
                0
            });
        }
        let Port_s = Port_seq(&Port_sh, &Port_words(&["-1", "1"]));
        assert_eq!(Port_s.Port_data, b"-1\n0\n1\n");
    }

    #[test]
    fn Port_glob_of_missing_and_present_names() {
        let Port_folder = Port_Folder::Port_new("Port_glob");
        for Port_name in ["d/b.c", "d/a.c", "d/.h.c", "d/x"] {
            fs::write(Port_path(&Port_folder.Port_file(Port_name)), b"").unwrap();
        }
        let Port_glob_names = |Port_pattern: &str| -> Vec<Port_Bytes> {
            Port_glob(&Port_folder.Port_file(Port_pattern))
        };
        let Port_files = |Port_names: &[&str]| -> Vec<Port_Bytes> {
            Port_names
                .iter()
                .map(|Port_n| Port_folder.Port_file(Port_n))
                .collect()
        };
        assert_eq!(Port_glob_names("d/*.c"), Port_files(&["d/a.c", "d/b.c"]));
        assert_eq!(Port_glob_names("*/x"), Port_files(&["d/x"]));
        // An unmatched pattern stays as it is.
        assert_eq!(Port_glob_names("*/y"), Port_files(&["*/y"]));
        assert_eq!(Port_glob_names("d/[ab].h"), Port_files(&["d/[ab].h"]));
        // A pattern with a slash at its end matches folders.
        assert_eq!(Port_glob_names("*/"), Port_files(&["d/"]));
        assert_eq!(Port_glob_names("d/*/"), Port_files(&["d/*/"]));
    }

    /// The port of the command that the words name.
    fn Port_emulated(Port_sh: &mut Port_Sh, Port_argv: &[Port_Bytes], Port_in: &[u8]) -> Port_Out {
        let (Port_name, Port_a) = Port_argv.split_first().unwrap();
        let Port_edit = |Port_d: &[u8]| Port_sed_replace_all(Port_d, b"X", b"yy");
        let Port_status = match &Port_name[..] {
            b"grep" => return Port_grep(Port_sh, Port_a, Some(Port_in)),
            b"cut" => return Port_cut(Port_sh, Port_a, Some(Port_in)),
            b"paste" => return Port_paste(Port_sh, Port_a),
            b"head" => return Port_head(Port_sh, Port_a, Some(Port_in)),
            b"tail" => return Port_tail(Port_sh, Port_a, Some(Port_in)),
            b"wc" => return Port_wc(Port_sh, Port_a, Some(Port_in)),
            b"sort" => return Port_sort_n(Port_sh, &Port_a[1]),
            b"cat" => return Port_cat_files(Port_sh, Port_a),
            b"more" => return Port_more(Port_sh, &Port_a[0], Some(Port_in)),
            b"expr" => return Port_expr(Port_sh, Port_a),
            b"seq" => return Port_seq(Port_sh, Port_a),
            b"echo" => return Port_Out::Port_ok(Port_echo(Port_a)),
            b"awk" => return Port_awk_input(Port_sh, &Port_a[1..]),
            b"sed" if Port_a[0] != b"-i" => {
                return match Port_read_operand(Port_sh, "sed", &Port_a[1], None) {
                    Ok(Port_text) => Port_Out::Port_ok(Port_edit(&Port_text)),
                    Err(Port_status) => Port_Out::Port_fail(Port_status),
                }
            }
            b"sed" => Port_sed_in_place(Port_sh, &Port_a[2..], &Port_edit),
            b"[" => Port_sh.Port_test(1, &Port_a[..Port_a.len() - 1]),
            b"cd" => Port_sh.Port_cd(1, Port_a),
            b"touch" => Port_touch(Port_sh, Port_a),
            b"rm" => match Port_a {
                [Port_o, Port_files @ ..] if Port_o == b"-r" => Port_rm(Port_sh, "-r", Port_files),
                [Port_o, Port_files @ ..] if Port_o == b"-f" => Port_rm(Port_sh, "-f", Port_files),
                _ => Port_rm(Port_sh, "", Port_a),
            },
            b"cp" => Port_cp(Port_sh, Port_a),
            b"mkdir" => Port_mkdir(Port_sh, Port_a),
            _ => Port_sh.Port_run(1, Port_argv, Stdio::null()),
        };
        Port_Out::Port_fail(Port_status)
    }

    /// Names, modes and contents below a folder.
    fn Port_tree(Port_dir: &Path) -> Vec<(std::path::PathBuf, u32, Port_Bytes)> {
        let mut Port_rows = Vec::new();
        for Port_entry in fs::read_dir(Port_dir).unwrap() {
            let Port_p = Port_entry.unwrap().path();
            let Port_mode = fs::symlink_metadata(&Port_p).unwrap().mode();
            let Port_name = Path::new(Port_p.file_name().unwrap());
            if Port_p.is_dir() {
                let Port_below = Port_tree(&Port_p).into_iter();
                Port_rows.extend(Port_below.map(|(Port_n, Port_m, Port_text)| {
                    (Port_name.join(Port_n), Port_m, Port_text)
                }));
            }
            Port_rows.push((
                Port_name.to_path_buf(),
                Port_mode,
                fs::read(&Port_p).unwrap_or_default(),
            ));
        }
        Port_rows.sort();
        Port_rows
    }

    /// Argument lists of head and tail for the table below.
    const PORT_COUNTS: &str =
        "-n 1 f  -n 0 f  -n 0 d  -n 0 n  -n 2 f  -n 99 f  -n1 g  -n EMPTY f  -n x f  \
         -n 1x f  -n  -n 1 n  -n 1 d  -n 2  -n 1 x'y  -n 2 empty  -n _1 f  -n _-1 f  -n _x f  \
         -n _ f  -n _K f  -n K f  -n 1K f  -n 1b f  -n 1B f  -n 1c f  -n 1g f  -n 1m f  -n 1kB f  \
         -n 1KiB f  -n 1Ki f  -n 1KD f  -n 1bb f  -n 0Q f  -n 15E f  -n 16E f  -n 1Z n  \
         -n 18446744073709551615 f  -n 18446744073709551616 f  -n 99999999999999999999x f";

    /// Commands: a tool and its argument lists, which two spaces separate.
    /// In an argument `_` is a space, and EMPTY is the empty argument.
    const PORT_COMMANDS: &[(&str, &str)] = &[
        ("sed s/X/yy/g", "f  n  d  empty  dangling  a_b"),
        (
            "grep",
            "X f  X -A 1 f  X -B 1 f  X -A1 -B1 f  X f g n  X -A 1 f d/x  1 -B 1 f g  \
             1$ -A 1 g  ^X f  -v ^\\s*$ f  \\S f  X d  . f  a.X f  X*1 f  zz f  \
             X -A 0 f g f  -B 0 -v X f  \
             X -A x f  X -A EMPTY f  X -A -1 f  X -A 99999999999999999999 f  X -A",
        ),
        ("grep", ""),
        ("grep", "-k X f  X  X -  X - f  X n -"),
        (
            "cut",
            "-f 2 f  -f2 f  -f 1-2,3 f  -f 2- f  -f -2 f  -f 2,1 f  -d : -f 2 f  \
             -d _ -f 1 f  -d_ -f2- f  -c 1-3 f  -c2- f n d  -f 1 empty  -f 1  \
             -d _ -f 2  -f 2 a:b",
        ),
        (
            "paste",
            "f g  -d _ f g  f d g  d f  f n g  n f  f empty  g a_b  d n  d n f  d d",
        ),
        ("head", PORT_COUNTS),
        ("tail", PORT_COUNTS),
        (
            "wc",
            "f  f g  n  f n  d  f d  empty  f g d n  a_b f  /dev/null  f /dev/null  f EMPTY",
        ),
        ("wc", ""),
        ("sort -n", "numbers  n  d  empty  a:b"),
        ("awk {print}", "f  f g  g n f  n  empty  a_b"),
        ("more", "f  n  d  empty  a_b  dangling"),
        ("expr", "1 + 2  ( 7 - 3 ) * 2  7 % 7  a + 1  1 / 0  1 % 0"),
        ("expr", ""),
        (
            "expr",
            "1 +  ( 1  ( 1 2  )  1 2  5  0  abc  -5 + 3  + 5  +  \
             EMPTY + 1  -0  007 + 1  -7 / 2  -7 % 2  3 *  \
             EMPTY  00  - 1  1 + 1 1  2 * 3 + 4 * 5  2 - 3 - 4  1 x'y  1 a\\b  1 é",
        ),
        (
            "seq",
            "3  1 3  3 1  0 0  -1 1  x  EMPTY  1 x  1 EMPTY  01 3  +2  x'y  a\\b  é",
        ),
        ("seq", ""),
        ("echo", ""),
        (
            "echo",
            "a b  -n a  -e a\\tb\\n  -ne a\\n  -e \\x41\\0101\\cZ b  -E a\\tb  -x a  \
             -e a\\\\b  -e \\q\\  -  -- a  -nx a  -n -e a\\tb",
        ),
        (
            "[",
            "a = a ]  a = b ]  ]  a ]  EMPTY ]  a b ]  a b c ]  a = b -o b = b ]  \
             a = b -a b = b ]  a b c d ]  = ON ]  = ON -o = on ]  -f f ]  -d f ]  \
             -e dangling ]  -L dangling ]  -s empty ]  1 -eq 1 ]  x -eq 1 ]  \
             1 -lt x ]  ! a ]  ! -f n ]  ( a ) ]  ( a = a ) ]  a -a EMPTY ]  \
             a -o EMPTY ]  -n ]  a -b c ]  ( a ]  ( a = b ]  -1 ]  -1 f ]  \
             -1 -o a = b ]  ( -1 f ) ]  -1 f -a a ]  -1 -z -o -f ]  \
             a = b -o -f ]  a = a -a -z ]",
        ),
        ("no-such-command", ""),
        ("./n", ""),
        ("./n", "x"),
        ("./d", ""),
        ("./f", ""),
        ("./script", ""),
        ("./dangling", ""),
        ("cd", "n  f  f g  a_b  x'y  é"),
        (
            "cat",
            "a_b  a:b  a=b  a[b  a]b  #x  x#  ~  x~  {  {}  x{y  a\\b  a^b  a!b  a\"b  \
             a,b+c@%  '  x'y  x'y\"  a$b  a`b  a;b  a(b)  a&b  a|b  a<b>c  a?  é",
        ),
        (
            "rm",
            "a_b  a:b  a=b  a[b  a]b  #x  x#  ~  x~  {  {}  x{y  a\\b  a^b  a!b  a\"b  \
             a,b+c@%  '  x'y  x'y\"  a$b  a`b  a;b  a(b)  a&b  a|b  a<b>c  a?  é",
        ),
        ("cat", "f g  f n g  d f  dangling"),
        ("touch", "new  f  d  n/x  g/x"),
        ("touch", ""),
        ("touch", "dangling  a_b x'y  /proc/version /proc"),
        (
            "cp",
            "f copy  g copy  f d  n copy  d copy  f f  f ./f  f link  f g n  f g copy  \
             f n/x  f n/  f g/x  f g/  f dangling  d f  n n/x  f",
        ),
        ("cp", ""),
        (
            "cp",
            "f g d  f d/  g n d  empty copy  x_y copy  link copied",
        ),
        ("mkdir", "m1  m1  m2 m3 m1  n/x"),
        ("mkdir", ""),
        ("mkdir", "b_c  f/x  d/script  n/x'y  n/a\\b  n/é"),
        ("cp", "script d  script g d"),
        ("sed -i s/X/yy/g", "f  n d d/x  link  empty"),
        ("rm", "copy  n  d  -f n  -f d  -f copied n  f/x  -f f/x"),
        ("rm", ""),
        (
            "rm",
            "-f  n m1 new  -r .  -r d/..  -r n/.  -r ./  -r d m1  -r n  -r f  link  \
             dangling  -r sealed",
        ),
    ];

    /// Each command line runs in two equal folders, here by the port and
    /// there by the installed bash and tools: the exit status, the standard
    /// output and error and the folder must agree. Only the tools of the
    /// reference platform (see the head of this file) have these messages.
    #[test]
    #[ignore = "compares with the installed tools, which must be those of the reference platform"]
    fn Port_commands_match_the_installed_tools() {
        let Port_folder = Port_Folder::Port_new("Port_installed");
        let [Port_here, Port_there] = ["port", "tools"].map(|Port_side| {
            let Port_dir = Port_folder.0.join(Port_side);
            for Port_name in ["d/e", "sealed/e/e"] {
                fs::create_dir_all(Port_dir.join(Port_name)).unwrap();
            }
            for (Port_name, Port_text) in [
                ("f", "a X\tb\tc:d\n\nX1\tX2:y\n X\n \t\nlast"),
                ("g", "1\n2\n3\n"),
                ("empty", ""),
                ("d/x", "X"),
                (
                    "numbers",
                    "10\n-2\n\n 3\nabc\n-1.5\n-0\n.5\n1e3\n+4\n0\n00\n-.5\n3.0",
                ),
                ("script", "#!/no/such/interpreter\n"),
            ] {
                fs::write(Port_dir.join(Port_name), Port_text).unwrap();
            }
            for (Port_name, Port_mode) in [("script", 0o755), ("sealed/e", 0o555)] {
                let Port_mode = fs::Permissions::from_mode(Port_mode);
                fs::set_permissions(Port_dir.join(Port_name), Port_mode).unwrap();
            }
            std::os::unix::fs::symlink("gone", Port_dir.join("dangling")).unwrap();
            std::os::unix::fs::symlink("g", Port_dir.join("link")).unwrap();
            Port_dir
        });
        std::env::set_current_dir(&Port_here).unwrap();
        let mut Port_sh = Port_Sh {
            Port_argv0: b"s.sh".to_vec(),
            ..Port_Sh::Port_new()
        };
        let Port_in = b"X 1\nb\nX 2";
        let mut Port_different = Vec::new();
        let Port_lines = PORT_COMMANDS.iter().flat_map(|(Port_tool, Port_lists)| {
            Port_lists
                .split("  ")
                .map(move |Port_list| format!("{Port_tool} {Port_list}"))
        });
        for Port_line in Port_lines {
            let Port_argv: Vec<Port_Bytes> = Port_line
                .trim_end()
                .split(' ')
                .map(|Port_w| Port_w.replace('_', " ").replace("EMPTY", "").into_bytes())
                .collect();
            let mut Port_child = Command::new("bash")
                .args(["-c", "\"$@\"", "s.sh"])
                .args(Port_argv.iter().map(|Port_w| OsStr::from_bytes(Port_w)))
                .current_dir(&Port_there)
                .env("LC_ALL", "C")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let _ = Port_child.stdin.take().unwrap().write_all(Port_in);
            let Port_real = Port_child.wait_with_output().unwrap();
            let mut Port_out = Port_Out::Port_fail(-1);
            let [_, Port_err] =
                Port_capture(|| Port_out = Port_emulated(&mut Port_sh, &Port_argv, Port_in));
            let [Port_ported, Port_installed] = [
                (Some(Port_out.Port_status), Port_out.Port_data, Port_err),
                (Port_real.status.code(), Port_real.stdout, Port_real.stderr),
            ]
            .map(|(Port_status, Port_text, Port_err)| {
                let [Port_text, Port_err] = [Port_text, Port_err]
                    .map(|Port_t| String::from_utf8_lossy(&Port_t).into_owned());
                (Port_status, Port_text, Port_err)
            });
            if Port_ported != Port_installed || Port_tree(&Port_here) != Port_tree(&Port_there) {
                Port_different.push(format!(
                    "{Port_line}\n  port  {Port_ported:?}\n  tools {Port_installed:?}"
                ));
            }
        }
        for Port_dir in [&Port_here, &Port_there] {
            let Port_mode = fs::Permissions::from_mode(0o755);
            fs::set_permissions(Port_dir.join("sealed/e"), Port_mode).unwrap();
        }
        assert!(Port_different.is_empty(), "{}", Port_different.join("\n"));
    }
}
