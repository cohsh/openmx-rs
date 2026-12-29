//! Typed external CPython 3.12 release ABI, not OpenMX computation.
//! Layouts and macro expansions are checked against the installed Python.h.
use core::ffi::{c_char, c_int, c_void};

#[repr(C)]
pub struct PyObject {
    pub ob_refcnt: isize,
    pub ob_type: *mut c_void,
}

pub type PyCFunction = unsafe extern "C" fn(*mut PyObject, *mut PyObject) -> *mut PyObject;
pub type Port_init = unsafe extern "C" fn() -> *mut PyObject;
pub type visitproc = unsafe extern "C" fn(*mut PyObject, *mut c_void) -> c_int;

#[repr(C)]
pub struct PyMethodDef {
    pub ml_name: *const c_char,
    pub ml_meth: Option<PyCFunction>,
    pub ml_flags: c_int,
    pub ml_doc: *const c_char,
}

#[repr(C)]
pub struct PyModuleDef_Base {
    pub ob_base: PyObject,
    pub m_init: Option<Port_init>,
    pub m_index: isize,
    pub m_copy: *mut PyObject,
}

#[repr(C)]
pub struct PyModuleDef {
    pub m_base: PyModuleDef_Base,
    pub m_name: *const c_char,
    pub m_doc: *const c_char,
    pub m_size: isize,
    pub m_methods: *mut PyMethodDef,
    pub m_slots: *mut c_void,
    pub m_traverse:
        Option<unsafe extern "C" fn(*mut PyObject, Option<visitproc>, *mut c_void) -> c_int>,
    pub m_clear: Option<unsafe extern "C" fn(*mut PyObject) -> c_int>,
    pub m_free: Option<unsafe extern "C" fn(*mut c_void)>,
}

pub const METH_VARARGS: c_int = 0x0001;
pub const PYTHON_API_VERSION: c_int = 1013;
pub const PyModuleDef_HEAD_INIT: PyModuleDef_Base = PyModuleDef_Base {
    ob_base: PyObject {
        ob_refcnt: 1,
        ob_type: core::ptr::null_mut(),
    },
    m_init: None,
    m_index: 0,
    m_copy: core::ptr::null_mut(),
};

impl PyMethodDef {
    pub const PORT_END: Self = Self {
        ml_name: core::ptr::null(),
        ml_meth: None,
        ml_flags: 0,
        ml_doc: core::ptr::null(),
    };
}

impl PyModuleDef {
    pub const fn Port_new(
        Port_name: &'static core::ffi::CStr,
        Port_methods: *mut PyMethodDef,
    ) -> Self {
        Self {
            m_base: PyModuleDef_HEAD_INIT,
            m_name: Port_name.as_ptr(),
            m_doc: core::ptr::null(),
            m_size: -1,
            m_methods: Port_methods,
            m_slots: core::ptr::null_mut(),
            m_traverse: None,
            m_clear: None,
            m_free: None,
        }
    }
}

#[cfg(not(PY_SSIZE_T_CLEAN))]
compile_error!("pyopenmx_api requires the original PY_SSIZE_T_CLEAN selection");

extern "C" {
    // #define PY_SSIZE_T_CLEAN selects this actual exported CPython function.
    #[cfg(PY_SSIZE_T_CLEAN)]
    #[link_name = "_PyArg_ParseTuple_SizeT"]
    pub fn PyArg_ParseTuple(Port_args: *mut PyObject, Port_format: *const c_char, ...) -> c_int;
    pub fn PyLong_FromLong(Port_value: core::ffi::c_long) -> *mut PyObject;
    fn PyModule_Create2(Port_module: *mut PyModuleDef, Port_api_version: c_int) -> *mut PyObject;
}

pub unsafe fn PyModule_Create(Port_module: *mut PyModuleDef) -> *mut PyObject {
    PyModule_Create2(Port_module, PYTHON_API_VERSION)
}

/// Both an extension callback and the embedding caller hold the GIL.
/// Owned references must be dropped or returned before leaving that scope.
#[cfg(any(feature = "embed", feature = "loader"))]
mod Port_runtime {
    use super::{PyLong_FromLong, PyObject};
    use core::ffi::{c_char, c_int, c_long, CStr};
    use core::ptr::null_mut;

    pub const Py_EQ: c_int = 2;
    pub const Py_GT: c_int = 4;

    extern "C" {
        fn Py_DecRef(Port_obj: *mut PyObject);
        #[cfg(feature = "loader")]
        fn PyErr_Occurred() -> *mut PyObject;
        fn PyErr_SetObject(Port_type: *mut PyObject, Port_value: *mut PyObject);
        fn PyList_New(Port_size: isize) -> *mut PyObject;
        fn PyList_Append(Port_list: *mut PyObject, Port_item: *mut PyObject) -> c_int;
        fn PyUnicode_FromString(Port_text: *const c_char) -> *mut PyObject;
        fn PyImport_ImportModule(Port_name: *const c_char) -> *mut PyObject;
        fn PyImport_ImportModuleLevel(
            Port_name: *const c_char,
            Port_globals: *mut PyObject,
            Port_locals: *mut PyObject,
            Port_fromlist: *mut PyObject,
            Port_level: c_int,
        ) -> *mut PyObject;
        // An infallible increment on a non-null borrowed pointer. Used also
        // when passing a reference to a stealing API such as PyTuple_SetItem.
        fn Py_NewRef(Port_obj: *mut PyObject) -> *mut PyObject;
        fn PyTuple_New(Port_size: isize) -> *mut PyObject;
        fn PyTuple_SetItem(
            Port_tuple: *mut PyObject,
            Port_index: isize,
            Port_item: *mut PyObject,
        ) -> c_int;
        fn PyModule_AddObjectRef(
            Port_module: *mut PyObject,
            Port_name: *const c_char,
            Port_value: *mut PyObject,
        ) -> c_int;
        fn PyObject_GetAttrString(
            Port_obj: *mut PyObject,
            Port_name: *const c_char,
        ) -> *mut PyObject;
        fn PyObject_Vectorcall(
            Port_callable: *mut PyObject,
            Port_args: *const *mut PyObject,
            Port_nargsf: usize,
            Port_kwnames: *mut PyObject,
        ) -> *mut PyObject;
        fn PyObject_RichCompareBool(
            Port_a: *mut PyObject,
            Port_b: *mut PyObject,
            Port_op: c_int,
        ) -> c_int;
    }

    /// The exception itself stays in the current Python thread state.
    pub struct Port_exception;
    pub type Port_result<T> = Result<T, Port_exception>;
    pub struct Port_object(pub(super) *mut PyObject);

    impl Drop for Port_object {
        fn drop(&mut self) {
            unsafe { Py_DecRef(self.0) }
        }
    }

    pub(super) fn Port_owned(Port_new: *mut PyObject) -> Port_result<Port_object> {
        if Port_new.is_null() {
            Err(Port_exception)
        } else {
            Ok(Port_object(Port_new))
        }
    }

    pub(super) fn Port_check(Port_status: c_int) -> Port_result<()> {
        if Port_status < 0 {
            Err(Port_exception)
        } else {
            Ok(())
        }
    }

    pub(super) fn Port_boolean(Port_value: c_int) -> Port_result<bool> {
        Port_check(Port_value)?;
        Ok(Port_value != 0)
    }

    pub(super) unsafe fn Port_raise_object<T>(
        Port_type: *mut PyObject,
        Port_value: &Port_object,
    ) -> Port_result<T> {
        PyErr_SetObject(Port_type, Port_value.0);
        Err(Port_exception)
    }

    // Iteration and traceback lookup can return NULL without an exception.
    #[cfg(feature = "loader")]
    fn Port_optional(Port_new: *mut PyObject) -> Port_result<Option<Port_object>> {
        if Port_new.is_null() && unsafe { PyErr_Occurred().is_null() } {
            Ok(None)
        } else {
            Port_owned(Port_new).map(Some)
        }
    }

    // CPython borrows the receiver and arguments and returns a new reference.
    macro_rules! Port_object_operator {
        ($Port_method:ident($($Port_arg:ident),*) => $Port_function:ident,
         $Port_adopt:ident => $Port_output:ty $(, $Port_safety:ident)?) => {
            extern "C" {
                fn $Port_function(Port_obj: *mut PyObject $(, $Port_arg: *mut PyObject)*) -> *mut PyObject;
            }

            impl Port_object {
                pub $($Port_safety)? fn $Port_method(&self $(, $Port_arg: &Self)*) -> $Port_output {
                    unsafe { $Port_adopt($Port_function(self.0 $(, $Port_arg.0)*)) }
                }
            }
        };
    }

    // Pass the whole argument list to each binding in its group. Operations
    // requiring a specific receiver (e.g. an iterator) stay unsafe.
    macro_rules! Port_object_operators {
        ($Port_args:tt, $Port_adopt:ident => $Port_output:ty;
         $($([$Port_safety:ident])? $Port_method:ident => $Port_function:ident,)+) => {
            $(
                Port_object_operator!(
                    $Port_method $Port_args => $Port_function,
                    $Port_adopt => $Port_output $(, $Port_safety)?
                );
            )+
        };
    }

    Port_object_operators! {
        (Port_rhs), Port_owned => Port_result<Port_object>;
        Port_multiply => PyNumber_Multiply,
        Port_floor_divide => PyNumber_FloorDivide,
    }

    #[cfg(feature = "loader")]
    Port_object_operators! {
        (Port_rhs), Port_owned => Port_result<Port_object>;
        Port_add => PyNumber_Add,
        Port_subtract => PyNumber_Subtract,
        Port_matmul => PyNumber_MatrixMultiply,
        Port_remainder => PyNumber_Remainder,
        Port_true_divide => PyNumber_TrueDivide,
        Port_iadd => PyNumber_InPlaceAdd,
        Port_imultiply => PyNumber_InPlaceMultiply,
        Port_isubtract => PyNumber_InPlaceSubtract,
        Port_item => PyObject_GetItem,
    }

    #[cfg(feature = "loader")]
    Port_object_operators! {
        (), Port_owned => Port_result<Port_object>;
        Port_negative => PyNumber_Negative,
        Port_get_iter => PyObject_GetIter,
        [unsafe] Port_dict_copy => PyDict_Copy,
        [unsafe] Port_instance_method => PyInstanceMethod_New,
    }

    #[cfg(feature = "loader")]
    Port_object_operators! {
        (), Port_optional => Port_result<Option<Port_object>>;
        [unsafe] Port_next => PyIter_Next,
        [unsafe] Port_traceback => PyException_GetTraceback,
    }

    impl Port_object {
        pub fn Port_attr(&self, Port_name: &CStr) -> Port_result<Self> {
            unsafe { Port_owned(PyObject_GetAttrString(self.0, Port_name.as_ptr())) }
        }

        pub fn Port_call<const PORT_N: usize>(
            &self,
            Port_args: [&Self; PORT_N],
        ) -> Port_result<Self> {
            self.Port_vectorcall(Port_args, PORT_N, null_mut())
        }

        pub(super) fn Port_vectorcall<const PORT_N: usize>(
            &self,
            Port_args: [&Self; PORT_N],
            Port_nargs: usize,
            Port_kwnames: *mut PyObject,
        ) -> Port_result<Self> {
            let Port_args = Port_args.map(|Port_arg| Port_arg.0);
            unsafe {
                Port_owned(PyObject_Vectorcall(
                    self.0,
                    Port_args.as_ptr(),
                    Port_nargs,
                    Port_kwnames,
                ))
            }
        }

        pub fn Port_compare(&self, Port_op: c_int, Port_rhs: &Self) -> Port_result<bool> {
            unsafe { Port_boolean(PyObject_RichCompareBool(self.0, Port_rhs.0, Port_op)) }
        }

        pub fn Port_append(&self, Port_value: &Self) -> Port_result<()> {
            unsafe { Port_check(PyList_Append(self.0, Port_value.0)) }
        }

        /// Module-level bindings, including communicators, live through Python's exit handlers.
        pub fn Port_bind(&self, Port_name: &CStr, Port_value: Self) -> Port_result<Self> {
            unsafe {
                Port_check(PyModule_AddObjectRef(
                    self.0,
                    Port_name.as_ptr(),
                    Port_value.0,
                ))?
            };
            Ok(Port_value)
        }
    }

    pub unsafe fn Port_import(Port_name: &CStr) -> Port_result<Port_object> {
        Port_owned(PyImport_ImportModule(Port_name.as_ptr()))
    }

    pub unsafe fn Port_from(Port_module: &CStr, Port_name: &CStr) -> Port_result<Port_object> {
        let Port_fromlist = Port_tuple(&[&Port_str(Port_name)?])?;
        Port_owned(PyImport_ImportModuleLevel(
            Port_module.as_ptr(),
            null_mut(),
            null_mut(),
            Port_fromlist.0,
            0,
        ))?
        .Port_attr(Port_name)
    }

    pub unsafe fn Port_str(Port_text: &CStr) -> Port_result<Port_object> {
        Port_owned(PyUnicode_FromString(Port_text.as_ptr()))
    }

    pub unsafe fn Port_int(Port_value: c_long) -> Port_result<Port_object> {
        Port_owned(PyLong_FromLong(Port_value))
    }

    pub unsafe fn Port_list() -> Port_result<Port_object> {
        Port_owned(PyList_New(0))
    }

    pub unsafe fn Port_tuple(Port_items: &[&Port_object]) -> Port_result<Port_object> {
        let Port_tuple = Port_owned(PyTuple_New(Port_items.len() as isize))?;
        for (Port_index, Port_item) in Port_items.iter().enumerate() {
            // SetItem steals this extra reference, including on failure.
            Port_check(PyTuple_SetItem(
                Port_tuple.0,
                Port_index as isize,
                Py_NewRef(Port_item.0),
            ))?;
        }
        Ok(Port_tuple)
    }

    #[cfg(feature = "loader")]
    pub(super) unsafe fn Port_borrowed(Port_value: *mut PyObject) -> Port_object {
        Port_object(Py_NewRef(Port_value))
    }

    #[cfg(feature = "loader")]
    impl Clone for Port_object {
        fn clone(&self) -> Self {
            unsafe { Port_borrowed(self.0) }
        }
    }
}

#[cfg(feature = "loader")]
pub(crate) mod Port_loader {
    pub(crate) use super::Port_runtime::*;
    use super::{PyCFunction, PyMethodDef, PyModuleDef, PyModule_Create, PyObject, METH_VARARGS};
    use core::ffi::{c_char, c_int, c_long, CStr};
    use core::ptr::null_mut;

    pub const Py_LT: c_int = 0;
    pub const Py_LE: c_int = 1;
    pub const Py_NE: c_int = 3;
    const METH_KEYWORDS: c_int = 0x0002;
    type Port_keywords =
        unsafe extern "C" fn(*mut PyObject, *mut PyObject, *mut PyObject) -> *mut PyObject;

    extern "C" {
        #[link_name = "_PyArg_ParseTupleAndKeywords_SizeT"]
        fn PyArg_ParseTupleAndKeywords(
            Port_args: *mut PyObject,
            Port_kwargs: *mut PyObject,
            Port_format: *const c_char,
            Port_names: *mut *mut c_char,
            ...
        ) -> c_int;
        static mut _Py_NoneStruct: PyObject;
        fn PyFloat_FromDouble(Port_value: f64) -> *mut PyObject;
        fn PyNumber_Power(
            Port_base: *mut PyObject,
            Port_exponent: *mut PyObject,
            Port_modulus: *mut PyObject,
        ) -> *mut PyObject;
        fn PySlice_New(
            Port_start: *mut PyObject,
            Port_stop: *mut PyObject,
            Port_step: *mut PyObject,
        ) -> *mut PyObject;
        fn PyObject_Size(Port_obj: *mut PyObject) -> isize;
        fn PySequence_Contains(Port_obj: *mut PyObject, Port_item: *mut PyObject) -> c_int;
        fn PyObject_SetItem(
            Port_obj: *mut PyObject,
            Port_key: *mut PyObject,
            Port_value: *mut PyObject,
        ) -> c_int;
    }

    impl PyMethodDef {
        pub const fn Port_keywords(Port_name: *const c_char, Port_entry: Port_keywords) -> Self {
            Self {
                ml_name: Port_name,
                // As in Python.h's _PyCFunction_CAST, ml_flags selects the
                // three-argument signature when CPython calls this pointer.
                ml_meth: Some(unsafe {
                    core::mem::transmute::<Port_keywords, PyCFunction>(Port_entry)
                }),
                ml_flags: METH_VARARGS | METH_KEYWORDS,
                ml_doc: core::ptr::null(),
            }
        }
    }

    // Module tables own their definitions. Class descriptors retain a pointer
    // to a static definition. Both call the same three-argument CPython ABI.
    // The standalone ABI example includes this file without either table.
    #[allow(unused_macros)]
    macro_rules! Port_trampoline {
        ($Port_entry:ident, $Port_call:ident, $($Port_arg:expr,)+) => {
            unsafe extern "C" fn $Port_entry(
                Port_module: *mut $crate::Port_Python::PyObject,
                Port_args: *mut $crate::Port_Python::PyObject,
                Port_kwargs: *mut $crate::Port_Python::PyObject,
            ) -> *mut $crate::Port_Python::PyObject {
                $Port_call(Port_module, Port_args, Port_kwargs, $($Port_arg,)+)
            }
        };
    }

    #[allow(unused_macros)]
    macro_rules! Port_unary_format {
        ($Port_function:ident) => {
            concat!("O:", stringify!($Port_function), "\0")
                .as_ptr()
                .cast()
        };
    }

    #[allow(unused_imports)]
    pub(crate) use {Port_trampoline, Port_unary_format};

    pub unsafe fn Port_module(Port_def: *mut PyModuleDef) -> Port_result<Port_object> {
        Port_owned(PyModule_Create(Port_def))
    }

    /// Return one new reference to CPython, or propagate its pending exception.
    pub fn Port_return(Port_result: Port_result<Port_object>) -> *mut PyObject {
        match Port_result {
            Ok(Port_value) => core::mem::ManuallyDrop::new(Port_value).0,
            Err(Port_exception) => null_mut(),
        }
    }

    pub unsafe fn Port_unary(
        Port_module: *mut PyObject,
        Port_args: *mut PyObject,
        Port_kwargs: *mut PyObject,
        Port_format: *const c_char,
        Port_keyword: &CStr,
        Port_body: unsafe fn(&Port_object, &Port_object) -> Port_result<Port_object>,
    ) -> *mut PyObject {
        Port_arguments(
            Port_module,
            Port_args,
            Port_kwargs,
            Port_format,
            [Port_keyword],
            |[Port_arg], Port_globals| Port_body(Port_arg, Port_globals),
        )
    }

    pub unsafe fn Port_none() -> Port_object {
        Port_borrowed(core::ptr::addr_of_mut!(_Py_NoneStruct))
    }

    pub unsafe fn Port_bool(Port_value: bool) -> Port_result<Port_object> {
        Port_from(c"builtins", if Port_value { c"True" } else { c"False" })
    }

    pub(crate) unsafe fn Port_message<const PORT_N: usize>(
        Port_text: &CStr,
        Port_args: [&Port_object; PORT_N],
    ) -> Port_result<Port_object> {
        Port_str(Port_text)?
            .Port_attr(c"format")?
            .Port_call(Port_args)
    }

    // LOAD_GLOBAL checks the module before builtins. In particular, the IO
    // module may have no LoaderError even though the DFT module defines it.
    pub(crate) unsafe fn Port_builtin(
        Port_globals: &Port_object,
        Port_builtins: &Port_object,
        Port_name: &CStr,
    ) -> Port_result<Port_object> {
        let Port_key = Port_str(Port_name)?;
        for Port_module in [Port_globals, Port_builtins] {
            let Port_namespace = Port_module.Port_attr(c"__dict__")?;
            if Port_namespace.Port_has(&Port_key)? {
                return Port_namespace.Port_item(&Port_key);
            }
        }
        let NameError = Port_builtins.Port_attr(c"NameError")?;
        let Port_error = NameError.Port_call_kw(
            [
                &Port_message(c"name '{}' is not defined", [&Port_key])?,
                &Port_key,
            ],
            [&Port_str(c"name")?],
        )?;
        NameError.Port_raise_value(&Port_error)
    }

    // A conditional assignment in Python fails only when the local is read.
    pub unsafe fn Port_local<T>(Port_value: Option<T>, Port_name: &CStr) -> Port_result<T> {
        if let Some(Port_value) = Port_value {
            return Ok(Port_value);
        }
        let Port_error = Port_message(
            c"cannot access local variable '{}' where it is not associated with a value",
            [&Port_str(Port_name)?],
        )?;
        Port_from(c"builtins", c"UnboundLocalError")?.Port_raise_value(&Port_error)
    }

    pub unsafe fn Port_float(Port_value: f64) -> Port_result<Port_object> {
        Port_owned(PyFloat_FromDouble(Port_value))
    }

    pub unsafe fn Port_slice(
        Port_start: Option<&Port_object>,
        Port_stop: Option<&Port_object>,
    ) -> Port_result<Port_object> {
        Port_slice_step(Port_start, Port_stop, None)
    }

    pub unsafe fn Port_slice_step(
        Port_start: Option<&Port_object>,
        Port_stop: Option<&Port_object>,
        Port_step: Option<&Port_object>,
    ) -> Port_result<Port_object> {
        Port_owned(PySlice_New(
            Port_start.map_or(null_mut(), |Port_value| Port_value.0),
            Port_stop.map_or(null_mut(), |Port_value| Port_value.0),
            Port_step.map_or(null_mut(), |Port_value| Port_value.0),
        ))
    }

    pub struct Port_iter(Port_object);

    impl Iterator for Port_iter {
        type Item = Port_result<Port_object>;

        fn next(&mut self) -> Option<Self::Item> {
            // Port_iter can only be constructed from PyObject_GetIter.
            unsafe { self.0.Port_next().transpose() }
        }
    }

    impl Port_object {
        pub fn Port_power(&self, Port_exponent: &Self) -> Port_result<Self> {
            unsafe { Port_owned(PyNumber_Power(self.0, Port_exponent.0, Port_none().0)) }
        }

        pub fn Port_call_kw<const PORT_N: usize, const PORT_K: usize>(
            &self,
            Port_args: [&Self; PORT_N],
            Port_names: [&Self; PORT_K],
        ) -> Port_result<Self> {
            const { assert!(PORT_K <= PORT_N) };
            let Port_names = unsafe { Port_tuple(&Port_names)? };
            self.Port_vectorcall(Port_args, PORT_N - PORT_K, Port_names.0)
        }

        pub fn Port_len(&self) -> Port_result<isize> {
            let Port_size = unsafe { PyObject_Size(self.0) };
            if Port_size < 0 {
                Err(Port_exception)
            } else {
                Ok(Port_size)
            }
        }

        pub fn Port_index(&self, Port_index: c_long) -> Port_result<Self> {
            unsafe { self.Port_item(&Port_int(Port_index)?) }
        }

        pub fn Port_key(&self, Port_name: &CStr) -> Port_result<Self> {
            unsafe { self.Port_item(&Port_str(Port_name)?) }
        }

        pub fn Port_set_key(&self, Port_name: &CStr, Port_value: &Self) -> Port_result<()> {
            unsafe { self.Port_set(&Port_str(Port_name)?, Port_value) }
        }

        pub fn Port_set(&self, Port_key: &Self, Port_value: &Self) -> Port_result<()> {
            unsafe { Port_check(PyObject_SetItem(self.0, Port_key.0, Port_value.0)) }
        }

        pub fn Port_iter(&self) -> Port_result<Port_iter> {
            self.Port_get_iter().map(Port_iter)
        }
    }

    pub unsafe fn Port_arguments<const PORT_N: usize>(
        Port_module: *mut PyObject,
        Port_args: *mut PyObject,
        Port_kwargs: *mut PyObject,
        Port_format: *const c_char,
        Port_keywords: [&CStr; PORT_N],
        Port_body: impl FnOnce([&Port_object; PORT_N], &Port_object) -> Port_result<Port_object>,
    ) -> *mut PyObject {
        let Port_values = Port_parse(Port_args, Port_kwargs, Port_format, Port_keywords, &[]);
        Port_return(
            Port_values.and_then(|Port_values| {
                Port_body(Port_values.each_ref(), &Port_borrowed(Port_module))
            }),
        )
    }

    // The format contains PORT_N 'O' conversions. Initialize the optional
    // trailing slots before CPython fills the supplied arguments.
    unsafe fn Port_parse<const PORT_N: usize>(
        Port_args: *mut PyObject,
        Port_kwargs: *mut PyObject,
        Port_format: *const c_char,
        Port_keywords: [&CStr; PORT_N],
        Port_defaults: &[&Port_object],
    ) -> Port_result<[Port_object; PORT_N]> {
        const PORT_SLOTS: usize = 12;
        const { assert!(PORT_N > 0 && PORT_N <= PORT_SLOTS) };
        let mut Port_names = [null_mut(); PORT_SLOTS + 1];
        for (Port_name, Port_keyword) in Port_names.iter_mut().zip(Port_keywords) {
            *Port_name = Port_keyword.as_ptr().cast_mut();
        }
        let mut Port_values = [null_mut::<PyObject>(); PORT_SLOTS];
        for (Port_slot, Port_default) in Port_values[..PORT_N]
            .iter_mut()
            .rev()
            .zip(Port_defaults.iter().rev())
        {
            *Port_slot = Port_default.0;
        }
        // CPython consumes one pointer per conversion in the format string.
        let [Port_a, Port_b, Port_c, Port_d, Port_e, Port_f, Port_g, Port_h, Port_i, Port_j, Port_k, Port_l] =
            &mut Port_values;
        if PyArg_ParseTupleAndKeywords(
            Port_args,
            Port_kwargs,
            Port_format,
            Port_names.as_mut_ptr(),
            Port_a,
            Port_b,
            Port_c,
            Port_d,
            Port_e,
            Port_f,
            Port_g,
            Port_h,
            Port_i,
            Port_j,
            Port_k,
            Port_l,
        ) == 0
        {
            return Err(Port_exception);
        }
        Ok(core::array::from_fn(|Port_i| {
            Port_borrowed(Port_values[Port_i])
        }))
    }

    pub unsafe fn Port_dict() -> Port_result<Port_object> {
        Port_owned(PyDict_New())
    }

    /// For methods with defaults and optional *args, **kwargs. CPython owns
    /// the callback arguments. Only mutate a private copy of the keywords.
    pub unsafe fn Port_method_call(
        Port_module: *mut PyObject,
        Port_args: *mut PyObject,
        Port_kwargs: *mut PyObject,
        Port_body: impl FnOnce(&Port_object, &Port_object, &Port_object) -> Port_result<Port_object>,
    ) -> *mut PyObject {
        let Port_options = if Port_kwargs.is_null() {
            Port_dict()
        } else {
            Port_borrowed(Port_kwargs).Port_dict_copy()
        };
        Port_return(Port_options.and_then(|Port_options| {
            Port_body(
                &Port_borrowed(Port_module),
                &Port_borrowed(Port_args),
                &Port_options,
            )
        }))
    }

    extern "C" {
        fn PyDict_New() -> *mut PyObject;
        fn PyCFunction_NewEx(
            Port_def: *mut PyMethodDef,
            Port_self: *mut PyObject,
            Port_module: *mut PyObject,
        ) -> *mut PyObject;
        fn PyObject_SetAttrString(
            Port_obj: *mut PyObject,
            Port_name: *const c_char,
            Port_value: *mut PyObject,
        ) -> c_int;
        fn PyObject_IsTrue(Port_obj: *mut PyObject) -> c_int;
        fn PyObject_RichCompare(
            Port_a: *mut PyObject,
            Port_b: *mut PyObject,
            Port_op: c_int,
        ) -> *mut PyObject;
        fn PyObject_Call(
            Port_callable: *mut PyObject,
            Port_args: *mut PyObject,
            Port_kwargs: *mut PyObject,
        ) -> *mut PyObject;
        fn PyErr_ExceptionMatches(Port_type: *mut PyObject) -> c_int;
        fn PyErr_GetRaisedException() -> *mut PyObject;
        fn PyErr_SetRaisedException(Port_value: *mut PyObject);
        fn PyErr_GetHandledException() -> *mut PyObject;
        fn PyErr_SetHandledException(Port_value: *mut PyObject);
    }

    impl Port_object {
        pub(crate) unsafe fn Port_global(&self, Port_name: &CStr) -> Port_result<Self> {
            Port_builtin(self, &Port_import(c"builtins")?, Port_name)
        }

        pub unsafe fn Port_parameters<const PORT_N: usize>(
            &self,
            Port_kwargs: &Self,
            Port_format: &CStr,
            Port_keywords: [&CStr; PORT_N],
            Port_defaults: &[&Self],
        ) -> Port_result<[Self; PORT_N]> {
            Port_parse(
                self.0,
                Port_kwargs.0,
                Port_format.as_ptr(),
                Port_keywords,
                Port_defaults,
            )
        }

        /// Split off variadic arguments without changing their order. Leave
        /// duplicates in the named arguments for the common parser to reject.
        pub unsafe fn Port_variadic<const PORT_N: usize>(
            &self,
            Port_kwargs: &Self,
            Port_format: &CStr,
            Port_keywords: [&CStr; PORT_N],
            Port_defaults: &[&Self],
        ) -> Port_result<([Self; PORT_N], Self)> {
            let Port_limit = Port_int(PORT_N as c_long)?;
            let Port_head = self.Port_item(&Port_slice(None, Some(&Port_limit))?)?;
            let Port_tail = self.Port_item(&Port_slice(Some(&Port_limit), None)?)?;
            let Port_named = Port_dict()?;
            if Port_kwargs.Port_len()? != 0 {
                let Port_pop = Port_kwargs.Port_attr(c"pop")?;
                for Port_name in Port_keywords {
                    let Port_key = Port_str(Port_name)?;
                    // The freshly allocated dictionary cannot be a caller's value.
                    let Port_value = Port_pop.Port_call([&Port_key, &Port_named])?;
                    if Port_value.0 != Port_named.0 {
                        Port_named.Port_set(&Port_key, &Port_value)?;
                    }
                }
            }
            let Port_values = Port_head.Port_parameters(
                &Port_named,
                Port_format,
                Port_keywords,
                Port_defaults,
            )?;
            Ok((Port_values, Port_tail))
        }

        // The definition must be static. The callable retains its module.
        pub unsafe fn Port_function(&self, Port_def: *mut PyMethodDef) -> Port_result<Self> {
            let Port_name = self.Port_attr(c"__name__")?;
            Port_owned(PyCFunction_NewEx(Port_def, self.0, Port_name.0))
        }

        // A descriptor also supplies the Python instance as argument zero.
        pub unsafe fn Port_method(&self, Port_def: *mut PyMethodDef) -> Port_result<Self> {
            self.Port_function(Port_def)?.Port_instance_method()
        }

        pub fn Port_set_attr(&self, Port_name: &CStr, Port_value: &Self) -> Port_result<()> {
            unsafe {
                Port_check(PyObject_SetAttrString(
                    self.0,
                    Port_name.as_ptr(),
                    Port_value.0,
                ))
            }
        }

        pub fn Port_is_none(&self) -> bool {
            unsafe { self.0 == Port_none().0 }
        }

        pub fn Port_truth(&self) -> Port_result<bool> {
            unsafe { Port_boolean(PyObject_IsTrue(self.0)) }
        }

        pub fn Port_contains(&self, Port_text: &CStr) -> Port_result<bool> {
            unsafe { self.Port_has(&Port_str(Port_text)?) }
        }

        pub fn Port_has(&self, Port_item: &Self) -> Port_result<bool> {
            unsafe { Port_boolean(PySequence_Contains(self.0, Port_item.0)) }
        }

        pub fn Port_raise<T>(&self, Port_message: &CStr) -> Port_result<T> {
            self.Port_raise_value(&unsafe { Port_str(Port_message)? })
        }

        pub fn Port_raise_value<T>(&self, Port_message: &Self) -> Port_result<T> {
            unsafe { Port_raise_object(self.0, Port_message) }
        }

        // Preserve the result object, including NumPy boolean arrays.
        pub fn Port_rich_compare(&self, Port_op: c_int, Port_rhs: &Self) -> Port_result<Self> {
            unsafe { Port_owned(PyObject_RichCompare(self.0, Port_rhs.0, Port_op)) }
        }

        // CPython requires a tuple and a dictionary here.
        pub unsafe fn Port_apply(&self, Port_args: &Self, Port_kwargs: &Self) -> Port_result<Self> {
            Port_owned(PyObject_Call(self.0, Port_args.0, Port_kwargs.0))
        }
    }

    /// Both except and exceptional __exit__ calls run with sys.exception()
    /// set. Restore the enclosing handler even if the handler itself raises.
    /// None means re-raise the same normalized instance with its traceback.
    unsafe fn Port_handle<T>(
        Port_handler: impl FnOnce(&Port_object) -> Port_result<Option<T>>,
    ) -> Port_result<T> {
        let Port_value = Port_owned(PyErr_GetRaisedException())?;
        let Port_previous = Port_owned(PyErr_GetHandledException()).ok();
        PyErr_SetHandledException(Port_value.0);
        let Port_handled = Port_handler(&Port_value);
        PyErr_SetHandledException(
            Port_previous
                .as_ref()
                .map_or(null_mut(), |Port_exc| Port_exc.0),
        );
        if let Some(Port_result) = Port_handled? {
            return Ok(Port_result);
        }
        // `PyErr_SetRaisedException` takes ownership of the reference to the original instance.
        PyErr_SetRaisedException(Port_return(Ok(Port_value)));
        Err(Port_exception)
    }

    pub unsafe fn Port_except<T>(
        Port_body: impl FnOnce() -> Port_result<T>,
        Port_type: &Port_object,
        Port_handler: impl FnOnce(&Port_object) -> Port_result<T>,
    ) -> Port_result<T> {
        let Port_result = Port_body();
        if Port_result.is_err() && PyErr_ExceptionMatches(Port_type.0) != 0 {
            Port_handle(|Port_value| Port_handler(Port_value).map(Some))
        } else {
            Port_result
        }
    }

    /// Pass drop for a bare with, or identity to keep the as-binding alive
    /// through __exit__. A failed __enter__ never invokes __exit__.
    pub unsafe fn Port_with<T>(
        Port_context: &Port_object,
        Port_bind: impl FnOnce(Port_object) -> T,
        Port_body: impl FnOnce(&T) -> Port_result<()>,
    ) -> Port_result<()> {
        let Port_exit = Port_context.Port_attr(c"__exit__")?;
        let Port_binding = Port_bind(Port_context.Port_attr(c"__enter__")?.Port_call([])?);
        let Port_result = Port_body(&Port_binding);
        if Port_result.is_ok() {
            let Port_none = Port_none();
            Port_exit.Port_call([&Port_none; 3])?;
            return Ok(());
        }
        Port_handle(|Port_value| {
            let Port_type = Port_borrowed((*Port_value.0).ob_type.cast());
            let Port_trace = Port_value.Port_traceback()?.unwrap_or_else(|| Port_none());
            let Port_reply = Port_exit.Port_call([&Port_type, Port_value, &Port_trace])?;
            Ok(Port_reply.Port_truth()?.then_some(()))
        })
    }
}

#[cfg(feature = "embed")]
pub(crate) mod Port_embed {
    pub(crate) use super::Port_runtime::*;
    use super::{Port_init, PyObject};
    use core::ffi::{c_char, c_int, c_long, CStr};

    extern "C" {
        fn PyImport_AppendInittab(Port_name: *const c_char, Port_initfunc: Port_init) -> c_int;
        fn Py_Initialize();
        fn Py_FinalizeEx() -> c_int;
        fn PyErr_Print();
        static mut PyExc_SystemExit: *mut PyObject;
        fn PySys_SetObject(Port_name: *const c_char, Port_value: *mut PyObject) -> c_int;
        fn PyUnicode_DecodeFSDefault(Port_text: *const c_char) -> *mut PyObject;
    }

    pub unsafe fn Port_system_exit(Port_code: c_long) -> Port_result<()> {
        Port_raise_object(PyExc_SystemExit, &Port_int(Port_code)?)
    }

    unsafe fn Port_set_argv(Port_argc: c_int, Port_argv: *mut *mut c_char) -> Port_result<()> {
        let Port_list = Port_list()?;
        for Port_i in 0..Port_argc {
            let Port_arg = Port_owned(PyUnicode_DecodeFSDefault(*Port_argv.add(Port_i as usize)))?;
            Port_list.Port_append(&Port_arg)?;
        }
        Port_check(PySys_SetObject(c"argv".as_ptr(), Port_list.0))
    }

    pub unsafe fn Port_interpreter(
        Port_argc: c_int,
        Port_argv: *mut *mut c_char,
        Port_name: &'static CStr,
        Port_initfunc: Port_init,
        Port_body: unsafe fn() -> Port_result<()>,
    ) -> c_int {
        if PyImport_AppendInittab(Port_name.as_ptr(), Port_initfunc) != 0 {
            eprintln!("cannot register Python module {Port_name:?}");
            return 1;
        }
        Py_Initialize();
        let Port_failed = Port_set_argv(Port_argc, Port_argv)
            .and_then(|()| Port_body())
            .is_err();
        if Port_failed {
            // CPython handles SystemExit itself (including finalization). For
            // other exceptions it invokes sys.excepthook and returns here.
            PyErr_Print();
        }
        if Py_FinalizeEx() < 0 {
            return 120;
        }
        c_int::from(Port_failed)
    }
}
