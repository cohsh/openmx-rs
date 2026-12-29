//! Rust-only CPython 2.7 runtime pieces of the ports of `source/filA1.py` and
//! `source/filA3.py`.
//!
//! Both originals are Python 2 programs (print statements, `string.split`,
//! `string.atoi`). This file keeps the observable behaviour of CPython 2.7
//! that they rely on: the `print` statement with its softspace rule
//! (`PRINT_ITEM`/`PRINT_NEWLINE` of `ceval.c`), `str()`/`repr()` of the str,
//! int/long and list values they print (`PyString_Repr` with smart quotes,
//! `repr(long)` with its `L` suffix), `int()` of a token (`PyInt_FromString`
//! base 10 with the promotion to `long`), list access and
//! `file.readline()`; `str.split()` is [`crate::Port_shell::Port_split`] on
//! the six C-locale whitespace bytes. A bare `except:` of the
//! originals is modelled by [`Port_Exc`], which every fallible operation
//! returns; the originals print no exception text, so only its kind is kept.
#![allow(non_snake_case, non_camel_case_types)]

use crate::Port_shell::{
    Port_Bytes, Port_cat, Port_done, Port_eprint, Port_isspace, Port_outside, Port_stdio,
};
use std::io::{self, BufRead, Write};
use std::os::fd::AsFd;

/// CPython 2.7 checks stdin before the script's try block. A failure closing
/// stdout during interpreter shutdown leaves the script's exit status intact.
pub(crate) fn Port_python_main(Port_f: fn(&mut dyn BufRead, &mut dyn Write) -> i32) -> i32 {
    if io::stdin()
        .as_fd()
        .try_clone_to_owned()
        .and_then(|Port_fd| std::fs::File::from(Port_fd).metadata())
        .is_ok_and(|Port_m| Port_m.is_dir())
    {
        Port_eprint(b"Python error: <stdin> is a directory, cannot continue\n");
        return 1;
    }
    Port_stdio(Port_f, |_, Port_status| {
        Port_eprint(
            b"close failed in file object destructor:\nsys.excepthook is missing\nlost sys.stderr\n",
        );
        Port_status
    })
}

/// An exception caught by an original bare `except:`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Port_Exc {
    Port_IndexError,
    Port_ValueError,
    Port_NameError,
    Port_UnboundLocalError,
}

/// Python 2 `int` (a C `long`, 64-bit on Linux x86-64) or `long`.
///
/// Values outside `i64` are longs, as is any result computed from a long.
/// Longs beyond the `i128` range only arise from line-marker numbers with more
/// than 38 digits, which `/lib/cpp` never writes; the port stops there as
/// outside its domain instead of returning a wrong value.
#[derive(Debug, Clone, Copy)]
pub struct Port_Int {
    pub Port_v: i128,
    pub Port_long: bool,
}

impl PartialEq for Port_Int {
    /// Python compares an int and a long by value.
    fn eq(&self, Port_other: &Port_Int) -> bool {
        self.Port_v == Port_other.Port_v
    }
}

fn Port_overflow() -> ! {
    Port_outside(b"an integer beyond 128 bits")
}

impl Port_Int {
    pub const fn Port_small(Port_v: i64) -> Port_Int {
        Port_Int {
            Port_v: Port_v as i128,
            Port_long: false,
        }
    }

    fn Port_make(Port_v: i128, Port_long: bool) -> Port_Int {
        let Port_fits = Port_v >= i64::MIN as i128 && Port_v <= i64::MAX as i128;
        Port_Int {
            Port_v,
            Port_long: Port_long || !Port_fits,
        }
    }

    /// `self + Port_k` with the int-to-long promotion of Python 2.
    pub fn Port_add(self, Port_k: i64) -> Port_Int {
        match self.Port_v.checked_add(Port_k as i128) {
            Some(Port_v) => Port_Int::Port_make(Port_v, self.Port_long),
            None => Port_overflow(),
        }
    }

    /// `str(x)`: decimal digits.
    pub fn Port_str(&self) -> Port_Bytes {
        self.Port_v.to_string().into_bytes()
    }

    /// `repr(x)`: decimal digits, with `L` for a long.
    pub fn Port_repr(&self) -> Port_Bytes {
        let mut Port_out = self.Port_str();
        if self.Port_long {
            Port_out.push(b'L');
        }
        Port_out
    }
}

/// `int(token)` (also `string.atoi(token)`, which is `int(token, 10)`).
///
/// CPython 2.7 `PyInt_FromString` with base 10 accepts optional whitespace, an
/// optional sign and ASCII digits (leading zeros included), and promotes an
/// out-of-range value to a long through `PyLong_FromString`; anything else,
/// including an embedded NUL byte, raises `ValueError`. The tokens passed here
/// come from `str.split()` and contain no whitespace.
pub fn Port_int(Port_s: &[u8]) -> Result<Port_Int, Port_Exc> {
    let (Port_negative, Port_digits) = match Port_s.first() {
        Some(b'+') => (false, &Port_s[1..]),
        Some(b'-') => (true, &Port_s[1..]),
        _ => (false, Port_s),
    };
    if Port_digits.is_empty() || !Port_digits.iter().all(u8::is_ascii_digit) {
        return Err(Port_Exc::Port_ValueError);
    }
    let mut Port_v: i128 = 0;
    for &Port_d in Port_digits {
        Port_v = match Port_v
            .checked_mul(10)
            .and_then(|Port_x| Port_x.checked_add((Port_d - b'0') as i128))
        {
            Some(Port_x) => Port_x,
            None => Port_overflow(),
        };
    }
    if Port_negative {
        Port_v = -Port_v;
    }
    Ok(Port_Int::Port_make(Port_v, false))
}

/// The thirteen `re.sub` calls of the originals' main loops: every
/// `{ } ( ) = + * [ ] , ; > <` becomes ` c ` (each pattern is one literal
/// character and each replacement inserts only spaces, so the order of the
/// calls does not matter).
pub fn Port_pad(Port_s: &[u8]) -> Port_Bytes {
    let mut Port_out = Vec::with_capacity(Port_s.len() * 2);
    for &Port_c in Port_s {
        if b"{}()=+*[],;><".contains(&Port_c) {
            Port_out.extend_from_slice(&[b' ', Port_c, b' ']);
        } else {
            Port_out.push(Port_c);
        }
    }
    Port_out
}

/// `list[i]`: `IndexError` beyond the end of the list.
pub fn Port_at<T>(Port_list: &[T], Port_i: usize) -> Result<&T, Port_Exc> {
    Port_list.get(Port_i).ok_or(Port_Exc::Port_IndexError)
}

/// `list.index(value)`: the first equal element, `ValueError` if there is none.
pub fn Port_index<T: PartialEq>(Port_list: &[T], Port_value: &T) -> Result<usize, Port_Exc> {
    Port_list
        .iter()
        .position(|Port_e| Port_e == Port_value)
        .ok_or(Port_Exc::Port_ValueError)
}

/// `list.remove(value)`: removes the first equal element, `ValueError` if
/// there is none.
pub fn Port_remove<T: PartialEq>(Port_list: &mut Vec<T>, Port_value: &T) -> Result<(), Port_Exc> {
    let Port_k = Port_index(Port_list, Port_value)?;
    Port_list.remove(Port_k);
    Ok(())
}

/// `string.join(words, sep)`.
pub fn Port_join(Port_words: &[Port_Bytes], Port_sep: &[u8]) -> Port_Bytes {
    Port_words.join(Port_sep)
}

/// `sys.stdin.readline()`: one line including its `\n`, or empty at end of file.
pub fn Port_readline(Port_in: &mut dyn BufRead) -> Port_Bytes {
    let mut Port_line = Vec::new();
    Port_done(b"standard input", Port_in.read_until(b'\n', &mut Port_line));
    Port_line
}

/// `repr()` of a small int.
pub fn Port_repr_int(Port_v: i64) -> Port_Bytes {
    Port_Int::Port_small(Port_v).Port_repr()
}

/// `repr()` of a Python 2 str (`PyString_Repr` with smart quotes).
pub fn Port_repr_str(Port_s: &[u8]) -> Port_Bytes {
    let Port_quote = if Port_s.contains(&b'\'') && !Port_s.contains(&b'"') {
        b'"'
    } else {
        b'\''
    };
    let mut Port_out = vec![Port_quote];
    for &Port_c in Port_s {
        if Port_c == Port_quote || Port_c == b'\\' {
            Port_out.push(b'\\');
            Port_out.push(Port_c);
        } else if Port_c == b'\t' {
            Port_out.extend_from_slice(b"\\t");
        } else if Port_c == b'\n' {
            Port_out.extend_from_slice(b"\\n");
        } else if Port_c == b'\r' {
            Port_out.extend_from_slice(b"\\r");
        } else if !(b' '..0x7f).contains(&Port_c) {
            Port_out.extend_from_slice(format!("\\x{Port_c:02x}").as_bytes());
        } else {
            Port_out.push(Port_c);
        }
    }
    Port_out.push(Port_quote);
    Port_out
}

/// `repr()` of a list from the `repr()` texts of its elements.
pub fn Port_repr_list(Port_items: impl IntoIterator<Item = Port_Bytes>) -> Port_Bytes {
    let Port_items: Vec<Port_Bytes> = Port_items.into_iter().collect();
    Port_cat(&[b"[", &Port_join(&Port_items, b", "), b"]"])
}

/// `repr()` of a list of str.
pub fn Port_repr_strs(Port_list: &[Port_Bytes]) -> Port_Bytes {
    Port_repr_list(Port_list.iter().map(|Port_s| Port_repr_str(Port_s)))
}

/// `repr()` of a list of small ints.
pub fn Port_repr_ints(Port_list: &[i64]) -> Port_Bytes {
    Port_repr_list(Port_list.iter().map(|&Port_v| Port_repr_int(Port_v)))
}

/// The `print` statement on `sys.stdout` with its softspace flag.
///
/// `print a, b` is `PRINT_ITEM a; PRINT_ITEM b; PRINT_NEWLINE`: an item is
/// preceded by a space when softspace is set; after a str item softspace is
/// set unless the str is non-empty and ends in a whitespace byte other than
/// the space; after any other item it is set; the newline clears it. An
/// exception raised while the items of one statement are evaluated leaves the
/// flag as it is, so the next statement starts with a space.
pub struct Port_print<'a> {
    pub Port_w: &'a mut dyn Write,
    pub Port_softspace: bool,
}

impl Port_print<'_> {
    fn Port_write(&mut self, Port_bytes: &[u8]) {
        // `Port_shell::Port_stdio` reports write errors on flush.
        let _ = self.Port_w.write_all(Port_bytes);
    }

    /// `PRINT_ITEM` of a text that leaves the flag at `Port_softspace`.
    fn Port_item(&mut self, Port_text: &[u8], Port_softspace: bool) -> &mut Self {
        if self.Port_softspace {
            self.Port_write(b" ");
        }
        self.Port_write(Port_text);
        self.Port_softspace = Port_softspace;
        self
    }

    /// `PRINT_ITEM` of a str.
    pub fn Port_s(&mut self, Port_s: &[u8]) -> &mut Self {
        let Port_softspace = match Port_s.last() {
            None => true,
            Some(&Port_c) => !Port_isspace(Port_c) || Port_c == b' ',
        };
        self.Port_item(Port_s, Port_softspace)
    }

    /// `PRINT_ITEM` of a non-str value given as its `str()` text.
    pub fn Port_o(&mut self, Port_text: &[u8]) -> &mut Self {
        self.Port_item(Port_text, true)
    }

    /// `PRINT_ITEM` of an int or long (`str()` has no `L`).
    pub fn Port_i(&mut self, Port_v: Port_Int) -> &mut Self {
        self.Port_o(&Port_v.Port_str())
    }

    /// `PRINT_ITEM` of a small int.
    pub fn Port_n(&mut self, Port_v: i64) -> &mut Self {
        self.Port_i(Port_Int::Port_small(Port_v))
    }

    /// `PRINT_NEWLINE`.
    pub fn Port_nl(&mut self) {
        self.Port_write(b"\n");
        self.Port_softspace = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn Port_repr_quotes_and_escapes() {
        assert_eq!(Port_repr_str(b"'a'"), b"\"'a'\"");
        assert_eq!(Port_repr_str(b"'\"'"), b"'\\'\"\\''");
        assert_eq!(Port_repr_str(b"a\\b\x01\xff\t"), b"'a\\\\b\\x01\\xff\\t'");
        assert_eq!(Port_repr_strs(&[]), b"[]");
        assert_eq!(Port_repr_strs(&[b"a".to_vec(), vec![]]), b"['a', '']");
        assert_eq!(Port_repr_ints(&[-1, 0]), b"[-1, 0]");
    }

    #[test]
    fn Port_int_rules() {
        assert_eq!(Port_int(b"007").unwrap().Port_repr(), b"7");
        assert_eq!(Port_int(b"-0").unwrap().Port_repr(), b"0");
        assert_eq!(
            Port_int(b"9223372036854775808").unwrap().Port_repr(),
            b"9223372036854775808L"
        );
        assert_eq!(
            Port_int(b"-9223372036854775808").unwrap().Port_repr(),
            b"-9223372036854775808"
        );
        assert_eq!(Port_int(b"+"), Err(Port_Exc::Port_ValueError));
        assert_eq!(Port_int(b"12\x00"), Err(Port_Exc::Port_ValueError));
        assert_eq!(Port_int(b"1L"), Err(Port_Exc::Port_ValueError));
        let Port_max = Port_int(b"9223372036854775807").unwrap();
        assert!(!Port_max.Port_long);
        assert!(Port_max.Port_add(1).Port_long);
        assert!(Port_max.Port_add(1).Port_add(-1).Port_long);
    }

    #[test]
    fn Port_softspace_rule() {
        let mut Port_buffer = Vec::new();
        {
            let mut Port_p = Port_print {
                Port_w: &mut Port_buffer,
                Port_softspace: false,
            };
            Port_p
                .Port_s(b"a ")
                .Port_s(b"")
                .Port_s(b"x\n")
                .Port_n(3)
                .Port_nl();
            Port_p.Port_s(b"y");
            Port_p.Port_s(b"z");
        }
        assert_eq!(Port_buffer, b"a   x\n3\ny z");
    }
}
