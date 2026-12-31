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
int Port_numeric_case(const char *Port_name, int argc, char **argv);
int Port_kpoints_case(const char *Port_name, int argc, char **argv);
int Port_eigen_case(const char *Port_name, int argc, char **argv);
int Port_tran_case(const char *Port_name, int argc, char **argv);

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

#endif
