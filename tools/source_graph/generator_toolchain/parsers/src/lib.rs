//! What the two parsers share: how they read a Rust file, and how they write a place in it.
use proc_macro2::Span;
use serde::Serialize;

pub fn tree(path: &str) -> syn::File {
    syn::parse_file(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Lines and columns count from 1; the end column is the one behind the last character.
#[derive(Default, Serialize)]
pub struct Position {
    line: usize,
    column: usize,
    end_line: usize,
    end_column: usize,
}

impl From<Span> for Position {
    fn from(span: Span) -> Self {
        let (begin, end) = (span.start(), span.end());
        Self {
            line: begin.line,
            column: begin.column + 1,
            end_line: end.line,
            end_column: end.column + 1,
        }
    }
}
