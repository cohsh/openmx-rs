#![allow(non_snake_case)]
#[path = "../Port_link.rs"]
mod Port_link;
use Port_link::Port_library::*;

fn main() {
    // Original pyopenmx_api.c selects the size-clean CPython declarations.
    // The ordinary extension receives its Python symbols from the host.
    Port_link::Port_link(&Port_link::Port_profile {
        Port_feature_libraries: &[("embed", &[Port_Python312])],
        Port_cfg: &["PY_SSIZE_T_CLEAN"],
        ..Port_link::PORT_PROFILE_NONE
    });
}
