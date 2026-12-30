/* Shared by C observers of this folder, which include it after openmx_common.h.
 * A value is printed exactly, by the same code whichever implementation is
 * linked. */
#include <stdio.h>
#include <math.h>

#define PORT_RUNS(Port_list) ((int)(sizeof(Port_list)/sizeof(Port_list[0])))

static int Port_rank, Port_nproc;

/* MPI, and the globals that openmx.c sets from it. */
static void Port_start(int *argc, char ***argv)
{
  mpi_comm_level1 = MPI_COMM_WORLD;
  MPI_COMM_WORLD1 = MPI_COMM_WORLD;
  MPI_Init(argc, argv);
  MPI_Comm_rank(MPI_COMM_WORLD, &Port_rank);
  MPI_Comm_size(MPI_COMM_WORLD, &Port_nproc);
  NUMPROCS_MPI_COMM_WORLD = Port_nproc; MYID_MPI_COMM_WORLD = Port_rank;
}

static void Port_d(const char *Port_label, const double *Port_v, int Port_n)
{
  int Port_i;
  printf("%s[%d]", Port_label, Port_n);
  for (Port_i=0; Port_i<Port_n; Port_i++) printf(" %a", Port_v[Port_i]);
  printf("\n");
}

static void Port_i(const char *Port_label, const int *Port_v, int Port_n)
{
  int Port_k;
  unsigned long long Port_h = 1469598103934665603ULL;
  printf("%s[%d]", Port_label, Port_n);
  if (Port_n > 20000) {
    /* Long index lists: FNV-1a of every value (same in both links). */
    for (Port_k=0; Port_k<Port_n; Port_k++) { Port_h ^= (unsigned int)Port_v[Port_k]; Port_h *= 1099511628211ULL; }
    printf(" fnv1a %llx\n", Port_h);
    return;
  }
  for (Port_k=0; Port_k<Port_n; Port_k++) printf(" %d", Port_v[Port_k]);
  printf("\n");
}

/* Deterministic test values (same libm in both links). */
static double Port_value(int Port_seed)
{
  return sin(0.37*Port_seed + 0.11)*exp(-0.003*(Port_seed%97));
}
