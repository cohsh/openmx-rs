#![allow(
    dead_code,
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals
)]
#[path = "../Port_Python.rs"]
mod Port_Python;
use core::mem::{align_of, offset_of, size_of};
use Port_Python::*;
fn main() {
    println!(
        "PyObject {} {} {} {}",
        size_of::<PyObject>(),
        align_of::<PyObject>(),
        offset_of!(PyObject, ob_refcnt),
        offset_of!(PyObject, ob_type)
    );
    println!(
        "PyMethodDef {} {} {} {} {} {}",
        size_of::<PyMethodDef>(),
        align_of::<PyMethodDef>(),
        offset_of!(PyMethodDef, ml_name),
        offset_of!(PyMethodDef, ml_meth),
        offset_of!(PyMethodDef, ml_flags),
        offset_of!(PyMethodDef, ml_doc)
    );
    println!(
        "PyModuleDef_Base {} {} {} {} {} {}",
        size_of::<PyModuleDef_Base>(),
        align_of::<PyModuleDef_Base>(),
        offset_of!(PyModuleDef_Base, ob_base),
        offset_of!(PyModuleDef_Base, m_init),
        offset_of!(PyModuleDef_Base, m_index),
        offset_of!(PyModuleDef_Base, m_copy)
    );
    println!(
        "PyModuleDef {} {} {} {} {} {} {} {} {} {} {}",
        size_of::<PyModuleDef>(),
        align_of::<PyModuleDef>(),
        offset_of!(PyModuleDef, m_base),
        offset_of!(PyModuleDef, m_name),
        offset_of!(PyModuleDef, m_doc),
        offset_of!(PyModuleDef, m_size),
        offset_of!(PyModuleDef, m_methods),
        offset_of!(PyModuleDef, m_slots),
        offset_of!(PyModuleDef, m_traverse),
        offset_of!(PyModuleDef, m_clear),
        offset_of!(PyModuleDef, m_free)
    );
    println!(
        "MACROS {} {} {}",
        METH_VARARGS, PYTHON_API_VERSION, PyModuleDef_HEAD_INIT.ob_base.ob_refcnt
    );
}
