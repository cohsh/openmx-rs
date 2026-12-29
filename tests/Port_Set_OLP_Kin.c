/* First real Set_OLP_Kin call. Fix only its clock readings and the worker
 * inputs to rnd, leaving the original timing additions and rnd in place. */
#include <assert.h>
#include <math.h>
#include <mpi.h>
#include <omp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "Port_local_orbitals.h"

extern int atomnum, Matomnum, *M2G, *G2ID, *FNAN, **natn, *WhatSpecies, *Spe_Total_NO;
extern double *****OLP, *****H0, *****OLP_L, *time_per_atom;
extern MPI_Comm mpi_comm_level1, MPI_COMM_WORLD1;
extern int NUMPROCS_MPI_COMM_WORLD, MYID_MPI_COMM_WORLD;

/* Route the shared %a row writer to the rank file, leaving program stdout alone. */
static FILE *Port_stream;
#define printf(...) fprintf(Port_stream, __VA_ARGS__)
#include "Port_observer.h"
#undef printf

static int Port_active, Port_workers, Port_outer;
static unsigned long long Port_random[4], Port_critical[4], Port_ticks[4], Port_values, OneD_Nloop;
static const double Port_elapsed = .625;

static int Port_worker(void)
{
  assert(omp_get_level()==1 && omp_get_num_threads()==Port_workers);
  return omp_get_thread_num();
}

static double Port_initial(int Gc_AN)
{
  return 10.0 + Gc_AN;
}

static unsigned long long Port_begin(int OMPID)
{
  return OMPID*OneD_Nloop/Port_workers;
}

/* The difference between successive boundaries is (Nloop+2)/8. */
static double Port_pair_clock(unsigned long long Nloop)
{
  return 1.0 + 0.0625*Nloop*(Nloop+3);
}

#ifdef PORT_RUST
#define Port_real_dtime __real_port_dtime
#define Port_wrap_dtime __wrap_port_dtime
#else
#define Port_real_dtime __real_dtime
#define Port_wrap_dtime __wrap_dtime
#endif
void Port_real_dtime(double *);
void Port_wrap_dtime(double *Port_t)
{
  if (!Port_active) {
    Port_real_dtime(Port_t);
  } else if (omp_get_level()==0) {
    assert(Port_outer<2);
    *Port_t = 1.0 + Port_elapsed*Port_outer++;
  } else {
    assert(Port_outer==1);
    int Port_id = Port_worker();
    *Port_t = Port_pair_clock(Port_begin(Port_id) + ++Port_ticks[Port_id]/2);
  }
}

int __real_rand(void);
int __wrap_rand(void)
{
  if (!Port_active) return __real_rand();
  int Port_id = Port_worker();
  /* Odd multiplication permutes 31-bit inputs, giving each worker 2^29 distinct values. */
  unsigned long long Port_index = 4*Port_random[Port_id]++ + Port_id;
  return (int)((2654435761ULL*Port_index) & RAND_MAX);
}

void __real_GOMP_critical_start(void);
void __wrap_GOMP_critical_start(void)
{
  if (Port_active) Port_critical[Port_worker()]++;
  __real_GOMP_critical_start();
}

static void Port_rows(const char *Port_name, double *****Port_block, int Port_components,
                      int Mc_AN, int h_AN, int Port_n, int Port_m)
{
  char Port_label[64];
  for (int Port_k=0; Port_k<Port_components; Port_k++)
    for (int Port_i=0; Port_i<Port_n; Port_i++) {
      snprintf(Port_label, sizeof(Port_label), "%s %d %d", Port_name, Port_k, Port_i);
      Port_d(Port_label, Port_block[Port_k][Mc_AN][h_AN][Port_i], Port_m);
      Port_values += Port_m;
    }
}

double __real_Set_OLP_Kin(double *****, double *****);
double __wrap_Set_OLP_Kin(double *****Port_OLP, double *****Port_H0)
{
  const char *Port_path = getenv("OPENMX_OLP_SNAPSHOT");
  char Port_file[4096];
  int Port_finite = 0, Port_nondecreasing = 0;
  unsigned long long Port_calls = 0, Port_locks = 0, Port_pairs = 0, Port_elements = 0;
  /* The full program already started MPI. Only Port_d is needed from the header. */
  (void)Port_start; (void)Port_i; (void)Port_value;
  MPI_Comm_rank(MPI_COMM_WORLD, &Port_rank);
  MPI_Comm_size(MPI_COMM_WORLD, &Port_nproc);
  Port_workers = omp_get_max_threads();
  assert(Port_workers==1 || Port_workers==2 || Port_workers==4);
  assert(Port_path && *Port_path && Port_OLP==OLP && Port_H0==H0 && atomnum>0);
  int Port_length = snprintf(Port_file, sizeof(Port_file), "%s.rank%d", Port_path, Port_rank);
  assert(Port_length>0 && (size_t)Port_length<sizeof(Port_file));
  /* ProgramComparison links the same observer object into C and C_sync. */
  int Port_plain = 0;
#ifndef PORT_RUST
  const char *Port_slash = strrchr(Port_path, '/');
  Port_plain = !strcmp(Port_slash ? Port_slash+1 : Port_path, "C.state");
#endif
  for (int Gc_AN=1; Gc_AN<=atomnum; Gc_AN++) {
    time_per_atom[Gc_AN] = Port_initial(Gc_AN);
    if (G2ID[Gc_AN]==Port_rank) OneD_Nloop += FNAN[Gc_AN]+1;
  }
  /* All sums of eighths must remain exact in binary64 in any lock order. */
  assert(Port_initial(atomnum) + Port_pair_clock(OneD_Nloop) < 0x1p50);
  Port_active = 1;
  double Port_result = __real_Set_OLP_Kin(Port_OLP, Port_H0);
  Port_active = 0;
  assert(Port_outer==2 && Port_result==Port_elapsed);

  Port_stream = fopen(Port_file, "w");
  assert(Port_stream);
  fprintf(Port_stream, "PROFILE %d %d %d %d %d\n", Port_nproc, Port_rank, Port_workers, atomnum, Matomnum);
  for (int Port_id=0; Port_id<Port_workers; Port_id++) {
    assert(Port_ticks[Port_id]==2*(Port_begin(Port_id+1)-Port_begin(Port_id)));
    fprintf(Port_stream, "WORKER %d %llu %llu\n", Port_id, Port_random[Port_id], Port_critical[Port_id]);
    Port_calls += Port_random[Port_id];
    Port_locks += Port_critical[Port_id];
  }
  for (int Gc_AN=1; Gc_AN<=atomnum; Gc_AN++) {
    double Port_old = Port_initial(Gc_AN), Port_new = time_per_atom[Gc_AN];
    if (G2ID[Gc_AN]!=Port_rank) assert(Port_new==Port_old);
    if (isfinite(Port_old) && isfinite(Port_new)) {
      Port_finite++;
      Port_nondecreasing += Port_new>=Port_old;
    }
  }
  fprintf(Port_stream, "CLOCK %d %d\n", Port_finite, Port_nondecreasing);
  PORT_FOR_LOCAL_ORBITALS(Mc_AN, Gc_AN, Port_n, Spe_Total_NO) {
    unsigned long long Port_first = Port_pairs;
    for (int h_AN=0; h_AN<=FNAN[Gc_AN]; h_AN++) {
      int Gh_AN = natn[Gc_AN][h_AN], Port_m = Spe_Total_NO[WhatSpecies[Gh_AN]];
      fprintf(Port_stream, "PAIR %d %d %d %d %d %d\n", Mc_AN, Gc_AN, h_AN, Gh_AN, Port_n, Port_m);
      Port_rows("OLP", OLP, 4, Mc_AN, h_AN, Port_n, Port_m);
      Port_rows("H0", H0, 4, Mc_AN, h_AN, Port_n, Port_m);
      Port_rows("OLP_L", OLP_L, 3, Mc_AN, h_AN, Port_n, Port_m);
      Port_pairs++;
      Port_elements += (unsigned long long)Port_n*Port_m;
    }
    if (!Port_plain || Port_workers==1) {
      double Port_sum = Port_pair_clock(Port_pairs) - Port_pair_clock(Port_first);
      assert(time_per_atom[Gc_AN]==Port_initial(Gc_AN) + Port_sum);
    }
  }
  assert(Port_pairs==OneD_Nloop);
  assert(Port_calls==Port_elements);
  assert(Port_locks==(Port_plain ? 0 : Port_pairs));
  fprintf(Port_stream, "END %llu %llu\n", Port_pairs, Port_values);
  if (ferror(Port_stream) || fclose(Port_stream)) abort();
  if (Port_rank==0) puts("PORT_SET_OLP_RETURNED");
  MPI_Finalize();
  exit(0);
}
