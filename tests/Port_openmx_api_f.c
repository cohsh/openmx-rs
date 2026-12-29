/* External-caller fixture for the original MPI_Fint ABI. */
#include "mpi.h"
#include "openmx_api.h"
#include <string.h>

#ifdef PORT_API_F08
extern void Port_f08_call(int, const char *, int, size_t, int *);
#endif

int Port_api_example_main(int argc, char **argv) {
  int ierr;
  MPI_Fint fcomm;
  MPI_Init(&argc, &argv);
  fcomm = MPI_Comm_c2f(MPI_COMM_WORLD);
#ifdef PORT_API_C
  ierr = openmx_api(MPI_COMM_WORLD, "./Methane.dat", 1);
#elif defined(PORT_API_F08)
  const char input_file[] = "./Methane.dat     ";
  const int nt = 1;
  Port_f08_call(fcomm, input_file, nt, strlen(input_file), &ierr);
#else
  ierr = openmx_api_f(fcomm, "./Methane.dat", 1);
#endif
  MPI_Barrier(MPI_COMM_WORLD);
  MPI_Finalize();
  return ierr;
}
