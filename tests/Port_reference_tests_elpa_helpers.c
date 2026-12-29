/* Shared finite-input driver for the original/Rust get_elpa_row_col_comms
 * (source/get_elpa_row_col_comms.f90) and the real double instantiation of
 * source/elpa-2018.05.001/simple_template_real.F90. Link it to the original
 * Fortran objects with PORT_REFERENCE_TESTS_ELPA_HELPERS_MAIN defined, or to
 * the Rust example that exports the same external Fortran entries. */
#include <math.h>
#include <mpi.h>
#include <stdio.h>
#include <stdlib.h>

void get_elpa_row_col_comms_(int *mpi_comm_global, int *my_prow, int *my_pcol,
                             int *mpi_comm_rows, int *mpi_comm_cols);
void double_hh_trafo_real_generic_simple_double_(double *q, double *hh, int *nb, int *nq,
                                                 int *ldq, int *ldh);

static unsigned long long Port_state = 88172645463325252ULL;

static double Port_value(void)
{
  /* xorshift64: finite values of mixed sign and magnitude, exact in binary64. */
  Port_state ^= Port_state << 13;
  Port_state ^= Port_state >> 7;
  Port_state ^= Port_state << 17;
  double mantissa = (double)(Port_state >> 11) / 9007199254740992.0 - 0.5;
  int exponent = (int)(Port_state % 9) - 4;
  return ldexp(mantissa, exponent);
}

static void Port_members(MPI_Comm comm, int rank, const char *label)
{
  int size, position;
  MPI_Comm_size(comm, &size);
  MPI_Comm_rank(comm, &position);
  int *members = malloc(sizeof(int) * (size_t)size);
  MPI_Allgather(&rank, 1, MPI_INT, members, 1, MPI_INT, comm);
  printf(" %s=%d/%d[", label, position, size);
  for (int i = 0; i < size; i++) printf(i ? ",%d" : "%d", members[i]);
  printf("]");
  free(members);
}

static void Port_comms(int rank, int size)
{
  /* Every np_rows x np_cols grid of the world, row-major and column-major. */
  for (int np_rows = 1; np_rows <= size; np_rows++) {
    if (size % np_rows) continue;
    int np_cols = size / np_rows;
    for (int order = 0; order < 2; order++) {
      int my_prow = order == 0 ? rank / np_cols : rank % np_rows;
      int my_pcol = order == 0 ? rank % np_cols : rank / np_rows;
      int world = MPI_Comm_c2f(MPI_COMM_WORLD), rows = -7, cols = -7;
      get_elpa_row_col_comms_(&world, &my_prow, &my_pcol, &rows, &cols);
      printf("comms rank=%d grid=%dx%d order=%d prow=%d pcol=%d handles=%d,%d", rank, np_rows,
             np_cols, order, my_prow, my_pcol, rows, cols);
      MPI_Comm crow = MPI_Comm_f2c(rows), ccol = MPI_Comm_f2c(cols);
      Port_members(crow, rank, "rows");
      Port_members(ccol, rank, "cols");
      printf("\n");
      MPI_Comm_free(&crow);
      MPI_Comm_free(&ccol);
    }
  }
}

static void Port_kernel(int nb, int nq, int ldq, int ldh)
{
  int columns = nb + 1;
  double *q = malloc(sizeof(double) * (size_t)ldq * (size_t)columns);
  double *hh = malloc(sizeof(double) * (size_t)ldh * 2);
  for (int i = 0; i < ldq * columns; i++) q[i] = Port_value();
  for (int i = 0; i < ldh * 2; i++) hh[i] = Port_value();
  double *before = malloc(sizeof(double) * (size_t)ldh * 2);
  for (int i = 0; i < ldh * 2; i++) before[i] = hh[i];
  double_hh_trafo_real_generic_simple_double_(q, hh, &nb, &nq, &ldq, &ldh);
  printf("kernel nb=%d nq=%d ldq=%d ldh=%d\n", nb, nq, ldq, ldh);
  for (int j = 0; j < columns; j++)
    for (int i = 0; i < ldq; i++) printf("q %d %d %a\n", i + 1, j + 1, q[i + j * ldq]);
  for (int i = 0; i < ldh * 2; i++)
    if (hh[i] != before[i]) printf("hh changed %d\n", i);
  free(before);
  free(hh);
  free(q);
}

int Port_reference_tests_elpa_helpers(int argc, char **argv)
{
  int rank, size;
  MPI_Init(&argc, &argv);
  MPI_Comm_rank(MPI_COMM_WORLD, &rank);
  MPI_Comm_size(MPI_COMM_WORLD, &size);
  Port_comms(rank, size);
  if (rank == 0) {
    static const int cases[][4] = {
      {1, 3, 3, 2}, {2, 1, 1, 2}, {2, 3, 4, 2}, {3, 4, 4, 3}, {4, 0, 1, 4},
      {5, 7, 8, 6}, {8, 12, 12, 8}, {13, 5, 7, 16}, {32, 33, 40, 32}, {64, 17, 20, 70},
    };
    for (size_t i = 0; i < sizeof cases / sizeof cases[0]; i++)
      Port_kernel(cases[i][0], cases[i][1], cases[i][2], cases[i][3]);
  }
  fflush(stdout);
  MPI_Finalize();
  return 0;
}

#ifdef PORT_REFERENCE_TESTS_ELPA_HELPERS_MAIN
int main(int argc, char **argv)
{
  return Port_reference_tests_elpa_helpers(argc, argv);
}
#endif
