/* The same test-only boundary object observes original C and Rust APIs.
 * It routes the existing numerical observers to separate world-rank files
 * and checks the caller's MPI ownership before and after the actual call. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "openmx_common.h"
#include "mpi.h"
#include <omp.h>

int __real_openmx_api(MPI_Comm, const char *, int);
int __real_openmx_api_f(MPI_Fint, const char *, int);
struct Port_MPI_Comm { int MPI_VAL; };
int __real___openmx_api_f08_MOD_openmx_run(const struct Port_MPI_Comm *,
                                         const char *, const int *, size_t);
static int Port_depth;

static FILE *Port_before(MPI_Comm mpi_commWD, const char *omp_input_file,
                         int OMP_threadN, const char *Port_kind) {
  int Port_initialized, Port_finalized, Port_is_main;
  int Port_world_rank, Port_world_size, Port_rank, Port_size;
  char Port_path[4096];
  const char *Port_directory = getenv("OPENMX_API_SNAPSHOT_DIRECTORY");
  MPI_Initialized(&Port_initialized);
  MPI_Finalized(&Port_finalized);
  MPI_Is_thread_main(&Port_is_main);
  if (!Port_directory || !Port_initialized || Port_finalized || !Port_is_main)
    exit(96);
  MPI_Comm_rank(MPI_COMM_WORLD, &Port_world_rank);
  MPI_Comm_size(MPI_COMM_WORLD, &Port_world_size);
  MPI_Comm_rank(mpi_commWD, &Port_rank);
  MPI_Comm_size(mpi_commWD, &Port_size);
  if (snprintf(Port_path, sizeof Port_path, "%s/input-world%d", Port_directory,
               Port_world_rank) >= (int)sizeof Port_path ||
      setenv("OPENMX_INPUT_SNAPSHOT", Port_path, 1)) exit(96);
  if (snprintf(Port_path, sizeof Port_path, "%s/scf-world%d", Port_directory,
               Port_world_rank) >= (int)sizeof Port_path ||
      setenv("OPENMX_SCF_SNAPSHOT", Port_path, 1)) exit(96);
  if (snprintf(Port_path, sizeof Port_path, "%s/boundary-world%d", Port_directory,
               Port_world_rank) >= (int)sizeof Port_path) exit(96);
  FILE *Port_stream = fopen(Port_path, "w");
  if (!Port_stream) exit(96);
  fprintf(Port_stream, "BEGIN %s %d %d %d %d %d %s\n", Port_kind,
          Port_world_rank, Port_world_size, Port_rank, Port_size,
          OMP_threadN, omp_input_file);
  return Port_stream;
}

static void Port_after(FILE *Port_stream, MPI_Comm mpi_commWD, int OMP_threadN,
                       int ierr) {
  int Port_initialized, Port_finalized, Port_is_main;
  int Port_rank, Port_size, Port_compare1, Port_compare2;
  MPI_Initialized(&Port_initialized);
  MPI_Finalized(&Port_finalized);
  if (!Port_initialized || Port_finalized) exit(97);
  MPI_Is_thread_main(&Port_is_main);
  MPI_Comm_rank(mpi_commWD, &Port_rank);
  MPI_Comm_size(mpi_commWD, &Port_size);
  MPI_Comm_compare(mpi_commWD, MPI_COMM_WORLD1, &Port_compare1);
  MPI_Comm_compare(mpi_commWD, mpi_comm_level1, &Port_compare2);
  if (!Port_is_main || Port_compare1 != MPI_IDENT || Port_compare2 != MPI_IDENT ||
      NUMPROCS_MPI_COMM_WORLD != Port_size || MYID_MPI_COMM_WORLD != Port_rank ||
      Num_Procs != Port_size || openmp_threads_num != OMP_threadN ||
      omp_get_max_threads() != OMP_threadN || ierr != 0) exit(97);
  fprintf(Port_stream, "END %d %d %d %d %d %d\n", Port_initialized,
          Port_finalized, Port_is_main, Port_rank, Port_size, ierr);
  if (fclose(Port_stream)) exit(97);
}

int __wrap_openmx_api(MPI_Comm mpi_commWD, const char *omp_input_file,
                      int OMP_threadN) {
  FILE *Port_stream = NULL;
  if (Port_depth++ == 0)
    Port_stream = Port_before(mpi_commWD, omp_input_file, OMP_threadN, "C");
  int ierr = __real_openmx_api(mpi_commWD, omp_input_file, OMP_threadN);
  if (--Port_depth == 0) Port_after(Port_stream, mpi_commWD, OMP_threadN, ierr);
  return ierr;
}

int __wrap_openmx_api_f(MPI_Fint fcomm, const char *omp_input_file,
                        int OMP_threadN) {
  MPI_Comm ccomm = MPI_Comm_f2c(fcomm);
  FILE *Port_stream = NULL;
  if (Port_depth++ == 0)
    Port_stream = Port_before(ccomm, omp_input_file, OMP_threadN, "F");
  int ierr = __real_openmx_api_f(fcomm, omp_input_file, OMP_threadN);
  if (--Port_depth == 0) Port_after(Port_stream, ccomm, OMP_threadN, ierr);
  return ierr;
}

int __wrap___openmx_api_f08_MOD_openmx_run(const struct Port_MPI_Comm *comm,
                                          const char *input_file, const int *nt,
                                          size_t Port_length) {
  MPI_Comm ccomm = MPI_Comm_f2c(comm->MPI_VAL);
  FILE *Port_stream = NULL;
  if (Port_depth++ == 0) {
    char *Port_filename = malloc(Port_length+1);
    if (!Port_filename) exit(96);
    memcpy(Port_filename, input_file, Port_length);
    Port_filename[Port_length] = 0;
    Port_stream = Port_before(ccomm, Port_filename, *nt, "F08");
    free(Port_filename);
  }
  int ierr = __real___openmx_api_f08_MOD_openmx_run(comm, input_file, nt, Port_length);
  if (--Port_depth == 0) Port_after(Port_stream, ccomm, *nt, ierr);
  return ierr;
}
