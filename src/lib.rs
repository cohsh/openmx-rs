//! Root crate of the OpenMX Rust port. The original-name port lives in
//! `runtime/source` and is re-exported here as `source`.
//!
//! The port is incomplete. SOURCES.tsv maps the translated files to the upstream distribution.

#![deny(unsafe_op_in_unsafe_fn)]

/// Original-source raw ABI. See its unsafe global/alias/MPI/GOMP contract.
#[cfg(feature = "source-program")]
pub use openmx_source as source;
