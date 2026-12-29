// Original source: source/pyopenmx_api.c.
#![allow(clippy::missing_safety_doc, clippy::needless_late_init)] // Original declaration order.
use crate::Port_Python::{
    PyArg_ParseTuple, PyLong_FromLong, PyMethodDef, PyModuleDef, PyModule_Create, PyObject,
    METH_VARARGS,
};
use core::ffi::{c_char, c_int, c_long, c_longlong};
use openmx_source::src::openmx_api::{openmx_api_f, MPI_Fint};

// `self` cannot be a Rust free-function argument, including as r#self.
// An extern-C by-value raw-pointer receiver retains both the original spelling
// and PyCFunction's exact two-pointer calling convention.
trait Port_PyRun: Sized {
    unsafe extern "C" fn py_run(self, args: *mut PyObject) -> *mut PyObject;
}

impl Port_PyRun for *mut PyObject {
    #[allow(unused_variables)] // The original CPython `self` argument is unused.
    unsafe extern "C" fn py_run(self, args: *mut PyObject) -> *mut PyObject {
        let mut fcomm_ll: c_longlong = 0;
        let mut input_file: *const c_char = core::ptr::null();
        let mut nth: c_int = 0;
        let ierr: c_int;

        if PyArg_ParseTuple(
            args,
            c"Lsi".as_ptr(),
            &mut fcomm_ll,
            &mut input_file,
            &mut nth,
        ) == 0
        {
            return core::ptr::null_mut();
        }

        ierr = openmx_api_f(fcomm_ll as MPI_Fint, input_file, nth);

        PyLong_FromLong(ierr as c_long)
    }
}

static mut PyOpenMXMethods: [PyMethodDef; 2] = [
    PyMethodDef {
        ml_name: c"run".as_ptr(),
        ml_meth: Some(<*mut PyObject as Port_PyRun>::py_run),
        ml_flags: METH_VARARGS,
        ml_doc: c"Run OpenMX via openmx_api_f(fcomm, input_file, nth).".as_ptr(),
    },
    PyMethodDef::PORT_END,
];

static mut pyopenmx_apimodule: PyModuleDef = PyModuleDef::Port_new(
    c"pyopenmx_api",
    core::ptr::addr_of_mut!(PyOpenMXMethods).cast(),
);

#[no_mangle]
pub unsafe extern "C" fn PyInit_pyopenmx_api() -> *mut PyObject {
    PyModule_Create(core::ptr::addr_of_mut!(pyopenmx_apimodule))
}
