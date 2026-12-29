/* Independent borrowed communicators in a two-rank world. Both callers use
 * the unchanged Methane input, with separate directories for their outputs. */
#include <stdio.h>
#include <unistd.h>
#include "mpi.h"
#include "openmx_api.h"

int Port_api_example_main(int argc, char **argv) {
  int world_rank, world_size, ierr;
  char Port_directory[64];
  MPI_Comm subcomm;
  MPI_Init(&argc, &argv);
  MPI_Comm_rank(MPI_COMM_WORLD, &world_rank);
  MPI_Comm_size(MPI_COMM_WORLD, &world_size);
  if (world_size != 2) { MPI_Finalize(); return 93; }
  MPI_Comm_split(MPI_COMM_WORLD, world_rank, world_rank, &subcomm);
  if (snprintf(Port_directory, sizeof Port_directory, "rank%d", world_rank) < 0 ||
      chdir(Port_directory)) { MPI_Abort(MPI_COMM_WORLD, 93); return 93; }
  ierr = openmx_api(subcomm, "./Methane.dat", 1);
  MPI_Barrier(MPI_COMM_WORLD);
  MPI_Comm_free(&subcomm);
  MPI_Finalize();
  return ierr;
}
