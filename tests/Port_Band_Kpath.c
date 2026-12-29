/* Observe the real DFT -> Band_DFT_kpath[_LNO] entry. No numerical routine
 * or input state is replaced. Prefix SCF uses one worker; the selected entry
 * selects the requested team and stops only after the real routine returns. */
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <mpi.h>
#include <omp.h>

typedef struct { double r, i; } Port_complex;
extern MPI_Comm mpi_comm_level1;
extern int atomnum, *WhatSpecies, *Spe_Total_CNO, *LNO_Num;
extern int SO_switch, Cnt_switch, LNO_flag, scf_convergence_flag;
extern double Uele, ChemP, NormRD[];

static FILE *Port_stream;
static int Port_active, Port_rank, Port_ranks, Port_workers, Port_teams, Port_eigens;
static uint64_t Port_values;
static _Thread_local int Port_inside_team;

static void Port_require(int Port_ok, const char *Port_message) {
  if (!Port_ok) {
    fprintf(stderr, "Port_Band_Kpath: %s rank=%d team=%d eigen=%d\n",
            Port_message, Port_rank, Port_teams, Port_eigens);
    MPI_Abort(MPI_COMM_WORLD, 94);
    abort();
  }
}

static void Port_vector(const char *Port_name, const double *Port_array, int Port_count) {
  fprintf(Port_stream, "D %s %d", Port_name, Port_count);
  for (int Port_i=0; Port_i<Port_count; Port_i++) {
    uint64_t Port_bits;
    memcpy(&Port_bits, Port_array+Port_i, sizeof(Port_bits));
    fprintf(Port_stream, " %016" PRIx64, Port_bits);
  }
  fputc('\n', Port_stream);
  Port_values+=(uint64_t)Port_count;
}

static void Port_matrix(const char *Port_name, Port_complex **Port_matrix, int Port_n) {
  for (int Port_i=1; Port_i<=Port_n; Port_i++) {
    fprintf(Port_stream, "D %s %d", Port_name, 2*Port_n);
    for (int Port_j=1; Port_j<=Port_n; Port_j++) {
      uint64_t Port_r, Port_i_bits;
      memcpy(&Port_r, &Port_matrix[Port_i][Port_j].r, sizeof(Port_r));
      memcpy(&Port_i_bits, &Port_matrix[Port_i][Port_j].i, sizeof(Port_i_bits));
      fprintf(Port_stream, " %016" PRIx64 " %016" PRIx64, Port_r, Port_i_bits);
    }
    fputc('\n', Port_stream);
    Port_values+=(uint64_t)(2*Port_n);
  }
}

void __real_EigenBand_lapack(Port_complex **, double *, int, int, int);
void __wrap_EigenBand_lapack(Port_complex **Port_a, double *Port_w,
                           int Port_n, int Port_max, int Port_vectors) {
  if (!Port_active) {
    __real_EigenBand_lapack(Port_a, Port_w, Port_n, Port_max, Port_vectors);
    return;
  }
  Port_require(!Port_inside_team && Port_n>0 && Port_max==Port_n,
               "original full matrix eigensolver boundary");
  fprintf(Port_stream, "EIGEN %d %d %d %d\n", Port_eigens++, Port_n, Port_max, Port_vectors);
  Port_matrix("matrix_before", Port_a, Port_n);
  __real_EigenBand_lapack(Port_a, Port_w, Port_n, Port_max, Port_vectors);
  Port_vector("eigenvalues", Port_w+1, Port_n);
  if (Port_vectors) Port_matrix("vectors_after", Port_a, Port_n);
}

struct Port_team {
  void (*Port_function)(void *);
  void *Port_data;
  int Port_seen[4], Port_level[4], Port_active_level[4];
};

static void Port_callback(void *Port_raw) {
  struct Port_team *Port_context=Port_raw;
  int Port_worker=omp_get_thread_num();
  Port_require(!Port_inside_team && omp_get_num_threads()==Port_workers
               && Port_worker>=0 && Port_worker<Port_workers,
               "actual requested default OpenMP team");
  Port_inside_team=1;
  Port_context->Port_seen[Port_worker]++;
  Port_context->Port_level[Port_worker]=omp_get_level();
  Port_context->Port_active_level[Port_worker]=omp_get_active_level();
  Port_context->Port_function(Port_context->Port_data);
  Port_inside_team=0;
}

void __real_GOMP_parallel(void (*)(void *), void *, unsigned, unsigned);
void __wrap_GOMP_parallel(void (*Port_function)(void *), void *Port_data,
                          unsigned Port_threads, unsigned Port_flags) {
  if (!Port_active) {
    __real_GOMP_parallel(Port_function, Port_data, Port_threads, Port_flags);
    return;
  }
  struct Port_team Port_context={.Port_function=Port_function, .Port_data=Port_data};
  Port_require(!Port_inside_team && Port_threads==0 && Port_flags==0,
               "original default parallel-for team");
  __real_GOMP_parallel(Port_callback, &Port_context, Port_threads, Port_flags);
  fprintf(Port_stream, "TEAM %d %u %u\n", Port_teams, Port_threads, Port_flags);
  for (int Port_worker=0; Port_worker<Port_workers; Port_worker++) {
    Port_require(Port_context.Port_seen[Port_worker]==1, "each worker entered once and joined");
    fprintf(Port_stream, "WORKER %d %d %d %d\n", Port_teams, Port_worker,
            Port_context.Port_level[Port_worker], Port_context.Port_active_level[Port_worker]);
  }
  Port_teams++;
}

void __real_Band_DFT_kpath(int, int *, double ***, char ***, int,
                          double *****, double *****, double ****);
void __real_Band_DFT_kpath_LNO(int, int *, double ***, char ***, int,
                              double *****, double *****, double ****);

static void Port_call(int Port_lno, int Port_nkpath, int *Port_n_perk,
                      double ***Port_kpath, char ***Port_kname, int Port_spin,
                      double *****Port_nh, double *****Port_imnl, double ****Port_olp) {
  const char *Port_unit=getenv("OPENMX_BAND_KPATH_UNIT");
  const char *Port_name=Port_lno ? "Band_DFT_kpath_LNO" : "Band_DFT_kpath";
  void (*Port_real)(int, int *, double ***, char ***, int, double *****, double *****, double ****)
    =Port_lno ? __real_Band_DFT_kpath_LNO : __real_Band_DFT_kpath;
  if (!Port_unit || strcmp(Port_unit, Port_name)) {
    Port_real(Port_nkpath, Port_n_perk, Port_kpath, Port_kname, Port_spin,
              Port_nh, Port_imnl, Port_olp);
    return;
  }
  MPI_Comm_rank(mpi_comm_level1, &Port_rank);
  MPI_Comm_size(mpi_comm_level1, &Port_ranks);
  const char *Port_path=getenv("OPENMX_BAND_KPATH_SNAPSHOT");
  const char *Port_requested=getenv("OPENMX_BAND_KPATH_WORKERS");
  Port_workers=Port_requested ? atoi(Port_requested) : 0;
  Port_require(Port_path && (Port_workers==1 || Port_workers==2 || Port_workers==4)
               && Port_nkpath>0 && atomnum>0, "finite original-entry profile");
  Port_require(omp_get_max_threads()==1, "preceding real SCF used one worker");
  Port_require(!Port_lno || LNO_flag==1, "original LNO DFT dispatch");
  char Port_file[4096];
  int Port_length=snprintf(Port_file, sizeof(Port_file), "%s.rank%d", Port_path, Port_rank);
  Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_file), "snapshot path");
  Port_stream=fopen(Port_file, "w");
  Port_require(Port_stream!=NULL, "snapshot open");
  int Port_n=0, Port_points=0, Port_provided;
  for (int Port_atom=1; Port_atom<=atomnum; Port_atom++)
    Port_n+=Port_lno && Port_spin!=3 ? LNO_Num[Port_atom] : Spe_Total_CNO[WhatSpecies[Port_atom]];
  for (int Port_k=1; Port_k<=Port_nkpath; Port_k++) {
    Port_require(Port_n_perk[Port_k]>=2, "defined original kpath interpolation denominator");
    Port_points+=Port_n_perk[Port_k];
  }
  MPI_Query_thread(&Port_provided);
  Port_require(Port_provided>=MPI_THREAD_MULTIPLE, "same MULTIPLE MPI profile");
  fprintf(Port_stream, "PROFILE %d %d %d %d %d %d %d %d %d %d %d %d\n",
          Port_ranks, Port_rank, Port_workers, Port_lno, Port_spin, SO_switch,
          Port_nkpath, Port_n, Port_points, scf_convergence_flag, Cnt_switch, Port_provided);
  Port_vector("Uele", &Uele, 1);
  Port_vector("ChemP", &ChemP, 1);
  Port_vector("NormRD0", NormRD, 1);
  for (int Port_k=1; Port_k<=Port_nkpath; Port_k++) {
    fprintf(Port_stream, "KPATH %d %d %s %s\n", Port_k, Port_n_perk[Port_k],
            Port_kname[Port_k][1], Port_kname[Port_k][2]);
    Port_vector("kpath_begin", Port_kpath[Port_k][1]+1, 3);
    Port_vector("kpath_end", Port_kpath[Port_k][2]+1, 3);
  }
  /* The original public LNO spin-3 branch prints and exits. It never reaches
   * the numeric body; flushing preserves evidence without replacing that exit. */
  Port_require(fflush(Port_stream)==0, "entry snapshot flush");
  if (Port_rank==0) { puts("PORT_BAND_KPATH_ENTER"); fflush(stdout); }
  omp_set_dynamic(0);
  omp_set_num_threads(Port_workers);
  Port_active=1;
  Port_real(Port_nkpath, Port_n_perk, Port_kpath, Port_kname, Port_spin,
            Port_nh, Port_imnl, Port_olp);
  Port_active=0;
  fprintf(Port_stream, "RETURNED %s\n", Port_name);
  fprintf(Port_stream, "END %" PRIu64 " %d %d\n", Port_values, Port_teams, Port_eigens);
  Port_require(fclose(Port_stream)==0, "snapshot close");
  if (Port_rank==0) puts("PORT_BAND_KPATH_RETURNED: finite prefix");
  MPI_Finalize();
  exit(0);
}

void __wrap_Band_DFT_kpath(int Port_nkpath, int *Port_n_perk,
                          double ***Port_kpath, char ***Port_kname, int Port_spin,
                          double *****Port_nh, double *****Port_imnl, double ****Port_olp) {
  Port_call(0, Port_nkpath, Port_n_perk, Port_kpath, Port_kname, Port_spin,
            Port_nh, Port_imnl, Port_olp);
}

void __wrap_Band_DFT_kpath_LNO(int Port_nkpath, int *Port_n_perk,
                              double ***Port_kpath, char ***Port_kname, int Port_spin,
                              double *****Port_nh, double *****Port_imnl, double ****Port_olp) {
  Port_call(1, Port_nkpath, Port_n_perk, Port_kpath, Port_kname, Port_spin,
            Port_nh, Port_imnl, Port_olp);
}
