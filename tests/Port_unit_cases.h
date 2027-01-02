/* Shared by the files of the function-level driver. Port_unit_harness.c holds
 * main, the link-time wrappers and the first cases. Each other Port_unit_*.c
 * adds a group of cases for one kind of units. */
#ifndef PORT_UNIT_CASES_H
#define PORT_UNIT_CASES_H

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include "openmx_common.h"
#include "tran_prototypes.h"
#include "lapack_prototypes.h"
#include "Port_observer.h"

/* A group runs the case of this name and returns 1, or returns 0 for a name
 * that it does not have. argc and argv are those of the process: the arguments
 * of a case start at argv[3]. */
typedef int Port_case_group(const char *Port_name, int argc, char **argv);
Port_case_group Port_numeric_case, Port_kpoints_case, Port_eigen_case, Port_tran_case;

/* Called on each rank in the chosen communicator order. */
typedef void Port_ordered_case(int me, int size);
Port_ordered_case Port_transport_order, Port_voronoi;

/* The cases of routines that end the process arm Port_ends before the last
 * call. The call that ends the process is then printed with its status, and
 * the process ends with status 0 in its place, after MPI_Finalize where the
 * routine leaves that out. It is armed too while LAPACK or BLAS refuses an
 * argument (xerbla_ of Port_unit_harness.c). */
extern int Port_ends;

/* A routine that prints its times or reads memory that it never sets needs both
 * programs alike. Port_ticks>0 replaces the clock by a counter in steps of
 * 1/1024 s. Port_clean_memory fills every block of malloc with zeros. */
extern int Port_ticks, Port_clean_memory;

/* A result known without either implementation. */
#define PORT_REQUIRE(Port_condition) \
  ((Port_condition) ? (void)0 : Port_unexpected(#Port_condition, __LINE__))

static void Port_unexpected(const char *Port_condition, int Port_line)
{
  fprintf(stderr, "Port: line %d expects %s\n", Port_line, Port_condition);
  MPI_Abort(MPI_COMM_WORLD, 9);
}

static void Port_z(const char *Port_label, const dcomplex *Port_v, int Port_n)
{
  int Port_k;
  printf("%s[%d]", Port_label, Port_n);
  for (Port_k=0; Port_k<Port_n; Port_k++) printf(" (%a,%a)", Port_v[Port_k].r, Port_v[Port_k].i);
  printf("\n");
}

/* Port_m rows of Port_n elements behind an array of pointers, as the originals
 * take a matrix. */
#define PORT_ROWS(Port_a, Port_m, Port_n) do { \
    int Port_row; \
    (Port_a) = malloc(sizeof(*(Port_a))*(Port_m)); \
    for (Port_row=0; Port_row<(Port_m); Port_row++) \
      (Port_a)[Port_row] = malloc(sizeof(**(Port_a))*(Port_n)); \
  } while (0)

/* An output array before a call. The values are none of the results, so that
 * the elements that a routine leaves untouched show. */
static void Port_fill(double *Port_v, int Port_n)
{
  while (--Port_n >= 0) Port_v[Port_n] = -1000.0 - 0.125*Port_n;
}

/* A logarithmic mesh, and a decaying oscillation on its points. */
static void Port_mesh(double *Port_r, int Port_n, double Port_first, double Port_step)
{
  while (--Port_n >= 0) Port_r[Port_n] = exp(Port_first + Port_step*Port_n);
}

static void Port_radial(double *Port_f, int Port_n, int Port_seed, double Port_decay)
{
  while (--Port_n >= 0) Port_f[Port_n] = Port_value(Port_seed + Port_n)*exp(-Port_decay*Port_n);
}

/* ---- the routines that invert a matrix ---- */

/* Matrix kinds: 0 diagonally dominant, 1 zero first pivot, 2 zero pivot in
 * the second step (singular), 3 anti-diagonal permutation (zero pivots; the
 * routines that do not pivot divide by them), 4 as 2 with 2^-40 for the pivot
 * of the second step (nearly singular). Port_part is 0 for the real and 1 for
 * the imaginary part. */
static double Port_matrix_entry(int Port_kind, int Port_n, int Port_i, int Port_j, int Port_part)
{
  double Port_v = Port_value(31*Port_i + 7*Port_j + 3*Port_part + 5*Port_n);
  if (Port_kind==3) return (Port_i+Port_j==Port_n && Port_part==0) ? 1.0 + 0.25*Port_i : 0.0;
  if (Port_kind==2 || Port_kind==4) {
    if (Port_part==1) return 0.0;
    if (Port_i<=1 && Port_j<=1) return Port_kind==4 && Port_i+Port_j==2 ? 1.0 + 0x1p-40 : 1.0;
  }
  if (Port_kind==1 && Port_i==0 && Port_j==0) return 0.0;
  if (Port_i==Port_j && Port_part==0) Port_v += 2.0*(Port_n+1);
  if (Port_i==Port_j && Port_part==1 && Port_i%2==1) Port_v += 3.0*(Port_n+1);
  return Port_v;
}

typedef struct { int n, size, kind; } Port_inverse_run;
/* Regular matrices, and (the "-singular" cases) zero pivots whose NaN and
 * infinity results are kept apart: IEEE 754 leaves the sign of a NaN result
 * of an arithmetic operation unspecified. */
static const Port_inverse_run Port_inverse_regular[] = {
  {-1, 3, 0}, {0, 1, 0}, {1, 2, 0}, {2, 3, 0}, {3, 4, 0}, {4, 5, 0}, {5, 6, 0}, {8, 9, 0}, {1, 4, 0}, {2, 5, 0}
};
static const Port_inverse_run Port_inverse_singular[] = {
  {0, 1, 1}, {1, 2, 1}, {2, 3, 2}, {3, 4, 3}, {4, 5, 3}
};
static const Port_inverse_run Port_inverse_near[] = {{1, 2, 4}, {3, 5, 4}};

/* A routine that inverts the real matrix a into ia, or the complex matrix
 * a + i ia into b + i ib. n is the last index. It takes the size of its work
 * arrays from *Port_room, which gets the size of the run less Port_less, or
 * from n if Port_room is NULL. */
typedef void Port_inverse_real(int n, double **a, double **ia);
typedef void Port_inverse_complex(int n, double **a, double **ia, double **b, double **ib);

static void Port_case_inverse(const char *Port_name, Port_inverse_real *Port_real, Port_inverse_complex *Port_complex,
                              int *Port_room, int Port_less, const Port_inverse_run *Port_inverse_runs, int Port_runs)
{
  static const char *const Port_labels[] = {" a", " ia", " b", " ib"};
  int Port_r, Port_k, Port_i, Port_j, n, size, Port_kind, Port_given = Port_complex ? 2 : 1;
  double **Port_matrices[4];
  for (Port_r=0; Port_r<Port_runs; Port_r++) {
    n = Port_inverse_runs[Port_r].n;
    size = Port_inverse_runs[Port_r].size;
    Port_kind = Port_inverse_runs[Port_r].kind;
    if (Port_room) *Port_room = size - Port_less;
    for (Port_k=0; Port_k<2*Port_given; Port_k++) {
      PORT_ROWS(Port_matrices[Port_k], size, size);
      for (Port_i=0; Port_i<size; Port_i++)
        for (Port_j=0; Port_j<size; Port_j++)
          Port_matrices[Port_k][Port_i][Port_j] = Port_k<Port_given ? Port_matrix_entry(Port_kind, n, Port_i, Port_j, Port_k)
                                                                    : -1000.0 - Port_i - 0.125*Port_j;   /* unwritten cells stay */
    }
    if (Port_complex) Port_complex(n, Port_matrices[0], Port_matrices[1], Port_matrices[2], Port_matrices[3]);
    else Port_real(n, Port_matrices[0], Port_matrices[1]);
    printf("%s n=%d size=%d kind=%d\n", Port_name, n, size, Port_kind);
    for (Port_k=0; Port_k<2*Port_given; Port_k++) {
      for (Port_i=0; Port_i<size; Port_i++) {
        Port_d(Port_labels[Port_k], Port_matrices[Port_k][Port_i], size);
        free(Port_matrices[Port_k][Port_i]);
      }
      free(Port_matrices[Port_k]);
    }
  }
}

/* Start at 1 for solvers that require at least one row. */
static void Port_real_inverses(const char *Port_name, Port_inverse_real *Port_real, int *Port_room,
                               int Port_less, int Port_first)
{
  Port_case_inverse(Port_name, Port_real, NULL, Port_room, Port_less, Port_inverse_regular + Port_first,
                    PORT_RUNS(Port_inverse_regular) - Port_first);
  Port_case_inverse(Port_name, Port_real, NULL, Port_room, Port_less, Port_inverse_near, PORT_RUNS(Port_inverse_near));
}

#endif
