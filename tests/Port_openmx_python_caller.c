/* External CPython caller; no OpenMX numerical implementation. */
#define PY_SSIZE_T_CLEAN
#include <Python.h>
#include <mpi.h>
#include <stdio.h>

extern PyObject *PyInit_pyopenmx_api(void);

int Port_api_example_main(int Port_argc, char **Port_argv) {
  MPI_Comm Port_comm;
  int Port_result = 0;
  const int Port_script = Port_argc > 1;
  int Port_initialized, Port_finalized, Port_comparison;
  PyObject *Port_module, *Port_run, *Port_value;
  /* With the original example script, mpi4py owns both MPI initialization and finalization. */
  if (!Port_script && (MPI_Init(&Port_argc, &Port_argv) ||
                       MPI_Comm_dup(MPI_COMM_WORLD, &Port_comm))) return 80;
  if (PyImport_AppendInittab("pyopenmx_api", PyInit_pyopenmx_api)) return 81;
  if (Port_script) return Py_BytesMain(Port_argc, Port_argv);
  Py_Initialize();
  Port_result = PyRun_SimpleString(
      "import pyopenmx_api\n"
      "assert pyopenmx_api.__name__ == 'pyopenmx_api'\n"
      "assert pyopenmx_api.run.__doc__ == 'Run OpenMX via openmx_api_f(fcomm, input_file, nth).'\n"
      "Port_cases = [(), (0,), (0, 'x', 1, 2), (2**63, 'x', 1),\n"
      " (-2**63-1, 'x', 1), (0, 'x', 2**31), (0, 'x', -2**31-1),\n"
      " (0, b'x', 1), (0, 'x\\0y', 1), (None, 'x', 1),\n"
      " (0, None, 1), (0, 'x', None)]\n"
      "for Port_case in Port_cases:\n"
      " try:\n"
      "  pyopenmx_api.run(*Port_case)\n"
      " except (TypeError, OverflowError, ValueError) as Port_error:\n"
      "  print('PY-ERROR', type(Port_error).__name__, str(Port_error), flush=True)\n"
      " else:\n"
      "  raise AssertionError('invalid arguments accepted')\n");
  if (Port_result) return 82;
  Port_module = PyImport_ImportModule("pyopenmx_api");
  Port_run = Port_module ? PyObject_GetAttrString(Port_module, "run") : NULL;
  Port_value = Port_run ? PyObject_CallFunction(Port_run, "Lsi",
      (long long)MPI_Comm_c2f(Port_comm), "./Methane.dat", 1) : NULL;
  if (!Port_value) {
    PyErr_Print();
    return 83;
  }
  Port_result = (int)PyLong_AsLong(Port_value);
  if (PyErr_Occurred()) return 84;
  Py_DECREF(Port_value);
  Py_DECREF(Port_run);
  Py_DECREF(Port_module);
  MPI_Initialized(&Port_initialized);
  MPI_Finalized(&Port_finalized);
  MPI_Comm_compare(Port_comm, Port_comm, &Port_comparison);
  printf("PY-RETURN %d %d %d %d\n", Port_result, Port_initialized,
         Port_finalized, Port_comparison);
  if (Port_result || !Port_initialized || Port_finalized ||
      Port_comparison != MPI_IDENT) return 85;
  if (Py_FinalizeEx()) return 86;
  MPI_Comm_free(&Port_comm);
  MPI_Finalize();
  return 0;
}
