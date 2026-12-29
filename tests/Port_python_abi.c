#define PY_SSIZE_T_CLEAN
#include <Python.h>
#include <stddef.h>
#include <stdio.h>

int main(void) {
  PyModuleDef_Base Port_head = PyModuleDef_HEAD_INIT;
  printf("PyObject %zu %zu %zu %zu\n", sizeof(PyObject), _Alignof(PyObject),
         offsetof(PyObject, ob_refcnt), offsetof(PyObject, ob_type));
  printf("PyMethodDef %zu %zu %zu %zu %zu %zu\n", sizeof(PyMethodDef),
         _Alignof(PyMethodDef), offsetof(PyMethodDef, ml_name),
         offsetof(PyMethodDef, ml_meth), offsetof(PyMethodDef, ml_flags),
         offsetof(PyMethodDef, ml_doc));
  printf("PyModuleDef_Base %zu %zu %zu %zu %zu %zu\n", sizeof(PyModuleDef_Base),
         _Alignof(PyModuleDef_Base), offsetof(PyModuleDef_Base, ob_base),
         offsetof(PyModuleDef_Base, m_init), offsetof(PyModuleDef_Base, m_index),
         offsetof(PyModuleDef_Base, m_copy));
  printf("PyModuleDef %zu %zu %zu %zu %zu %zu %zu %zu %zu %zu %zu\n",
         sizeof(PyModuleDef), _Alignof(PyModuleDef), offsetof(PyModuleDef, m_base),
         offsetof(PyModuleDef, m_name), offsetof(PyModuleDef, m_doc),
         offsetof(PyModuleDef, m_size), offsetof(PyModuleDef, m_methods),
         offsetof(PyModuleDef, m_slots), offsetof(PyModuleDef, m_traverse),
         offsetof(PyModuleDef, m_clear), offsetof(PyModuleDef, m_free));
  printf("MACROS %d %d %zd\n", METH_VARARGS, PYTHON_API_VERSION,
         Port_head.ob_base.ob_refcnt);
  return 0;
}
