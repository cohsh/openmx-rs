/* Test entry of jx, linked with -Wl,--wrap=main against either program.
 *
 *   functions      the observer of Port_jx_helpers.c, for the functions that the program never calls
 *   dsyevx, zheev  a solver call that LAPACK refuses, after which the function ends the process
 *   anything else  the main function of the program under observation
 *
 * The program reads its first two arguments only. A third one, RANK/SIZE, sets the rank and the number of ranks that
 * the program is told. One process then does the share of that rank, and every reduction returns this share.
 *
 * The observation prints each value that the program reduces over its ranks, the memory estimate at each barrier, the
 * configuration and the localized natural orbitals. The clock is fixed, so the printed times are compared too. */
#include <string.h>
#include "Port_jx_helpers.c"

int __real_main(int, char **);

extern int SpinP_switch, flag_periodic_sum, flag_LNO, num_poles, num_Kgrid[3], num_ij_total, num_ij_bunch;
extern int **id_atom, **id_cell, *LNO_Num;
extern double LNO_Occ_Cutoff, total_mem, ***LNO_pops, ***LNO_coes;
extern dcomplex ****LNO_mat;

static int Port_rank, Port_size = 1;

/* Reading n lies 1000 n + n*n/1000 seconds after the first one. Every pair of readings has a difference of its own,
 * and none is shorter than 1000 seconds. */
int __real_gettimeofday(struct timeval *Port_tv, void *Port_tz)
{
  static long Port_reading;
  long Port_microseconds = 1000000000L*Port_reading + 1000L*Port_reading*Port_reading;
  Port_reading++;
  *Port_tv = (struct timeval){1700000000 + Port_microseconds / 1000000, Port_microseconds % 1000000};
  return 0;
}

/* The hidden definition serves the objects of the program. The shared libraries keep the clock of the system. */
int Port_gettimeofday(struct timeval *, void *) __asm__("gettimeofday") __attribute__((visibility("hidden")));
int Port_gettimeofday(struct timeval *Port_tv, void *Port_tz)
{
  return __wrap_gettimeofday(Port_tv, Port_tz);
}

/* LAPACK reports a refused argument here and then returns to its caller. */
void xerbla_(const char *Port_name, const int *Port_argument, size_t Port_length)
{
  printf("XERBLA %.*s %d\n", (int)Port_length, Port_name, *Port_argument);
}

static void Port_print_configuration(void)
{
  printf("I configuration %d %d %d %d %d %d %d %d\n", flag_periodic_sum, flag_LNO, num_poles, num_Kgrid[0],
         num_Kgrid[1], num_Kgrid[2], num_ij_total, num_ij_bunch);
  Port_double("LNO_Occ_Cutoff", 0, 0, LNO_Occ_Cutoff);
  for (int Port_i=0; Port_i<num_ij_total; Port_i++)
    printf("I pair %d %d %d %d %d\n", id_atom[Port_i][0], id_atom[Port_i][1],
           id_cell[Port_i][0], id_cell[Port_i][1], id_cell[Port_i][2]);
}

static void Port_print_orbitals(void)
{
  for (int Port_spin=0; Port_spin<=SpinP_switch; Port_spin++) for (int Port_atom=1; Port_atom<=atomnum; Port_atom++) {
    int Port_n = Total_NumOrbs[Port_atom];
    printf("CASE orbitals %d %d %d\n", Port_spin, Port_atom, LNO_Num[Port_atom]);
    Port_print_vector("LNO_pops", LNO_pops[Port_spin][Port_atom], Port_n);
    Port_print_vector("LNO_coes", LNO_coes[Port_spin][Port_atom], Port_n*Port_n);
    Port_print_square("LNO_mat", LNO_mat[Port_spin][Port_atom], Port_n+1);
  }
}

/* The functions below take the place of the MPI library, which provides the same calls as PMPI. */
int MPI_Comm_rank(MPI_Comm Port_comm, int *Port_result)
{
  *Port_result = Port_rank;
  return MPI_SUCCESS;
}

int MPI_Comm_size(MPI_Comm Port_comm, int *Port_result)
{
  *Port_result = Port_size;
  return MPI_SUCCESS;
}

int MPI_Barrier(MPI_Comm Port_comm)
{
  static int Port_call, Port_configured, Port_localized;
  Port_double("total_mem", Port_call++, 0, total_mem);
  if (id_atom != NULL && !Port_configured++) Port_print_configuration();
  if (LNO_Num != NULL && !Port_localized++) Port_print_orbitals();
  return PMPI_Barrier(Port_comm);
}

int MPI_Allreduce(const void *Port_send, void *Port_receive, int Port_count, MPI_Datatype Port_type, MPI_Op Port_op,
                  MPI_Comm Port_comm)
{
  static int Port_call;
  for (int Port_i=0; Port_i<Port_count; Port_i++)
    Port_double("reduced", Port_call, Port_i, ((const double *)Port_send)[Port_i]);
  Port_call++;
  return PMPI_Allreduce(Port_send, Port_receive, Port_count, Port_type, Port_op, Port_comm);
}

/* A real abort names the process and its host. This one returns after code 0, so the program ends by itself. */
int MPI_Abort(MPI_Comm Port_comm, int Port_code)
{
  printf("MPI_Abort %d\n", Port_code);
  if (Port_code == 0) return MPI_SUCCESS;
  MPI_Finalize();
  exit(Port_code);
}

int __wrap_main(int argc, char **argv)
{
  if (argc == 2 && strcmp(argv[1], "functions") == 0) return Port_jx_helpers();
  if (argc == 2 && strcmp(argv[1], "dsyevx") == 0) { Eigen_lapack(NULL, NULL, -1); return 96; }
  if (argc == 2 && strcmp(argv[1], "zheev") == 0) { EigenBand_lapack(NULL, NULL, -1); return 96; }
  if (argc > 3 && sscanf(argv[3], "%d/%d", &Port_rank, &Port_size) != 2) return 97;
  return __real_main(argc, argv);
}
