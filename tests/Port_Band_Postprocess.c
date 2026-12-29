/* Test-only observation of the original DFT -> DOS -> MO call history.
 * The real SCF and caller continuation use one worker. Each target is called
 * successively with 1, 2 and 4 workers, with identical history in C/C_sync/R.
 * No physical input, numerical routine, output name or prior EV file is changed. */
#include <dirent.h>
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <mpi.h>
#include <omp.h>

typedef struct { double r, i; } Port_complex;
extern MPI_Comm mpi_comm_level1;
extern int atomnum, *WhatSpecies, *Spe_Total_CNO;
extern int SO_switch, Cnt_switch, scf_convergence_flag, Solver;
extern int Dos_fileout, DosGauss_fileout, Dos_Kgrid[], DosGauss_Num_Mesh;
extern int cal_partial_charge, COHP_calc_flag, fermisurfer_output;
extern int MO_fileout, MO_Nkpoint, num_HOMOs, num_LUMOs;
extern int **Bulk_HOMO, *Bulk_Num_HOMOs, *Bulk_Num_LUMOs;
extern Port_complex *****HOMOs_Coef, *****LUMOs_Coef;
extern double Uele, ChemP, NormRD[], Dos_Erange[], DosGauss_Width;
extern char filepath[], filename[];

static FILE *Port_stream;
static int Port_active, Port_rank, Port_ranks, Port_workers, Port_eigen_depth;
static int Port_teams, Port_target_teams, Port_eigen_teams, Port_eigens;
static int Port_dos_done, Port_mo_done;
static uint64_t Port_values;
static const char *Port_unit;
static const int Port_worker_sequence[]={1, 2, 4};

static void Port_require(int Port_ok, const char *Port_message) {
  if (!Port_ok) {
    fprintf(stderr, "Port_Band_Postprocess: %s unit=%s rank=%d worker=%d team=%d eigen=%d\n",
            Port_message, Port_unit ? Port_unit : "prefix", Port_rank,
            Port_workers, Port_teams, Port_eigens);
    fflush(stderr);
    MPI_Abort(MPI_COMM_WORLD, 94);
    abort();
  }
}

static void Port_bits(double Port_value) {
  uint64_t Port_word;
  memcpy(&Port_word, &Port_value, sizeof(Port_word));
  fprintf(Port_stream, " %016" PRIx64, Port_word);
  Port_values++;
}

static void Port_vector(const char *Port_name, const double *Port_array, int Port_count) {
  fprintf(Port_stream, "D %s %d", Port_name, Port_count);
  for (int Port_i=0; Port_i<Port_count; Port_i++) Port_bits(Port_array[Port_i]);
  fputc('\n', Port_stream);
}

static void Port_matrix(const char *Port_name, Port_complex **Port_array,
                        int Port_rows, int Port_columns) {
  for (int Port_i=1; Port_i<=Port_rows; Port_i++) {
    fprintf(Port_stream, "D %s %d", Port_name, 2*Port_columns);
    for (int Port_j=1; Port_j<=Port_columns; Port_j++) {
      Port_bits(Port_array[Port_i][Port_j].r);
      Port_bits(Port_array[Port_i][Port_j].i);
    }
    fputc('\n', Port_stream);
  }
}

void __real_EigenBand_lapack(Port_complex **, double *, int, int, int);
void __wrap_EigenBand_lapack(Port_complex **Port_a, double *Port_w,
                           int Port_n, int Port_max, int Port_vectors) {
  /* Eigen_PHH may itself call this entry. Its outer observation owns that
   * matrix and spectrum, so do not duplicate or extend the defined extent. */
  if (!Port_active || Port_eigen_depth) {
    __real_EigenBand_lapack(Port_a, Port_w, Port_n, Port_max, Port_vectors);
    return;
  }
  Port_require(Port_n>0 && Port_max>0 && Port_max<=Port_n, "defined EigenBand extents");
  fprintf(Port_stream, "EIGEN %d BAND %d %d %d\n", Port_eigens++, Port_n, Port_max, Port_vectors);
  Port_matrix("matrix_before", Port_a, Port_n, Port_n);
  Port_eigen_depth++;
  __real_EigenBand_lapack(Port_a, Port_w, Port_n, Port_max, Port_vectors);
  Port_eigen_depth--;
  Port_vector("eigenvalues", Port_w+1, Port_max);
  if (Port_vectors) Port_matrix("vectors_after", Port_a, Port_n, Port_max);
}

void __real_Eigen_PHH(MPI_Comm, Port_complex **, double *, int, int, int);
void __wrap_Eigen_PHH(MPI_Comm Port_comm, Port_complex **Port_a, double *Port_w,
                      int Port_n, int Port_max, int Port_bcast) {
  if (!Port_active) {
    __real_Eigen_PHH(Port_comm, Port_a, Port_w, Port_n, Port_max, Port_bcast);
    return;
  }
  Port_require(!Port_eigen_depth && Port_n>0 && Port_max>0 && Port_max<=Port_n,
               "defined Eigen_PHH extents");
  fprintf(Port_stream, "EIGEN %d PHH %d %d %d\n", Port_eigens++, Port_n, Port_max, Port_bcast);
  Port_matrix("matrix_before", Port_a, Port_n, Port_n);
  Port_eigen_depth++;
  __real_Eigen_PHH(Port_comm, Port_a, Port_w, Port_n, Port_max, Port_bcast);
  Port_eigen_depth--;
  Port_vector("eigenvalues", Port_w+1, Port_max);
  /* bcast=0 returns distributed columns. Neither their non-owned entries nor
   * allocation padding are observed; the final MO coefficients cover them. */
  if (Port_bcast) Port_matrix("vectors_after", Port_a, Port_n, Port_max);
}

struct Port_team {
  void (*Port_function)(void *);
  void *Port_data;
  int Port_seen[4], Port_size[4], Port_level[4], Port_active_level[4];
};

static void Port_callback(void *Port_raw) {
  struct Port_team *Port_context=Port_raw;
  int Port_worker=omp_get_thread_num();
  Port_require(Port_worker>=0 && Port_worker<4, "observed worker range");
  Port_context->Port_seen[Port_worker]++;
  Port_context->Port_size[Port_worker]=omp_get_num_threads();
  Port_context->Port_level[Port_worker]=omp_get_level();
  Port_context->Port_active_level[Port_worker]=omp_get_active_level();
  Port_context->Port_function(Port_context->Port_data);
}

void __real_GOMP_parallel(void (*)(void *), void *, unsigned, unsigned);
void __wrap_GOMP_parallel(void (*Port_function)(void *), void *Port_data,
                          unsigned Port_threads, unsigned Port_flags) {
  if (!Port_active) {
    __real_GOMP_parallel(Port_function, Port_data, Port_threads, Port_flags);
    return;
  }
  struct Port_team Port_context={.Port_function=Port_function, .Port_data=Port_data};
  int Port_callee=Port_eigen_depth!=0;
  if (!Port_callee)
    Port_require(Port_threads==0 && Port_flags==0 && omp_get_level()==0,
                 "original target default team");
  __real_GOMP_parallel(Port_callback, &Port_context, Port_threads, Port_flags);
  int Port_size=Port_context.Port_size[0];
  Port_require(Port_size>=1 && Port_size<=4, "observed team size");
  if (!Port_callee) Port_require(Port_size==Port_workers, "requested target team entered");
  fprintf(Port_stream, "TEAM %d %s %u %u %d\n", Port_teams,
          Port_callee ? "EIGEN" : "TARGET", Port_threads, Port_flags, Port_size);
  for (int Port_worker=0; Port_worker<Port_size; Port_worker++) {
    Port_require(Port_context.Port_seen[Port_worker]==1
                 && Port_context.Port_size[Port_worker]==Port_size, "worker entered once and joined");
    fprintf(Port_stream, "WORKER %d %d %d %d\n", Port_teams, Port_worker,
            Port_context.Port_level[Port_worker], Port_context.Port_active_level[Port_worker]);
  }
  Port_teams++;
  if (Port_callee) Port_eigen_teams++;
  else Port_target_teams++;
}

static void Port_copy_outputs(void) {
  MPI_Barrier(mpi_comm_level1);
  if (Port_rank==0) {
    const char *Port_base=getenv("OPENMX_BAND_POSTPROCESS_OUTPUTS");
    char Port_directory[4096];
    int Port_length=snprintf(Port_directory, sizeof(Port_directory), "%s/%s-w%d",
                             Port_base, Port_unit, Port_workers);
    Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_directory), "snapshot directory path");
    Port_require(mkdir(Port_directory, 0700)==0, "new output snapshot directory");
    DIR *Port_source=opendir(filepath);
    Port_require(Port_source!=NULL, "original output directory");
    struct dirent *Port_entry;
    size_t Port_prefix=strlen(filename);
    while ((Port_entry=readdir(Port_source))!=NULL) {
      if (strncmp(Port_entry->d_name, filename, Port_prefix)) continue;
      const char *Port_suffix=Port_entry->d_name+Port_prefix;
      if (strcmp(Port_suffix, ".EV") && strcmp(Port_suffix, ".coes")
          && strncmp(Port_suffix, ".Dos", 4) && strncmp(Port_suffix, ".cohp", 5)
          && strncmp(Port_suffix, ".FermiSurf", 10)) continue;
      char Port_from[4096], Port_to[4096];
      Port_length=snprintf(Port_from, sizeof(Port_from), "%s%s", filepath, Port_entry->d_name);
      Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_from), "original output path");
      Port_length=snprintf(Port_to, sizeof(Port_to), "%s/%s", Port_directory, Port_entry->d_name);
      Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_to), "copied output path");
      struct stat Port_stat;
      Port_require(stat(Port_from, &Port_stat)==0 && S_ISREG(Port_stat.st_mode), "regular original output");
      FILE *Port_input=fopen(Port_from, "rb"), *Port_output=fopen(Port_to, "wb");
      Port_require(Port_input && Port_output, "output snapshot streams");
      unsigned char Port_buffer[65536];
      size_t Port_count;
      while ((Port_count=fread(Port_buffer, 1, sizeof(Port_buffer), Port_input))!=0)
        Port_require(fwrite(Port_buffer, 1, Port_count, Port_output)==Port_count, "output snapshot write");
      Port_require(!ferror(Port_input), "output snapshot read");
      Port_require(fclose(Port_input)==0 && fclose(Port_output)==0, "output snapshot close");
    }
    Port_require(closedir(Port_source)==0, "output directory close");
  }
  MPI_Barrier(mpi_comm_level1);
}

static void Port_begin(const char *Port_name, int Port_spin, int Port_requested) {
  Port_unit=Port_name;
  MPI_Comm_rank(mpi_comm_level1, &Port_rank);
  MPI_Comm_size(mpi_comm_level1, &Port_ranks);
  Port_workers=Port_requested;
  Port_teams=Port_target_teams=Port_eigen_teams=Port_eigens=0;
  Port_values=0;
  Port_require(!Port_active && !Port_eigen_depth && atomnum>0 && Solver==3
               && (Port_spin==0 || Port_spin==3) && !cal_partial_charge && !COHP_calc_flag,
               "finite original band postprocess profile");
  Port_require(Dos_fileout+DosGauss_fileout==1 && MO_fileout && MO_Nkpoint>0,
               "both original DFT dispatches enabled");
  const char *Port_path=getenv("OPENMX_BAND_POSTPROCESS_SNAPSHOT");
  Port_require(Port_path && getenv("OPENMX_BAND_POSTPROCESS_OUTPUTS"), "snapshot destinations");
  char Port_file[4096];
  int Port_length=snprintf(Port_file, sizeof(Port_file), "%s.%s-w%d.rank%d",
                           Port_path, Port_name, Port_workers, Port_rank);
  Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_file), "state snapshot path");
  Port_stream=fopen(Port_file, "w");
  Port_require(Port_stream!=NULL, "state snapshot open");
  int Port_n=0, Port_provided;
  for (int Port_atom=1; Port_atom<=atomnum; Port_atom++) Port_n+=Spe_Total_CNO[WhatSpecies[Port_atom]];
  MPI_Query_thread(&Port_provided);
  Port_require(Port_provided>=MPI_THREAD_MULTIPLE, "same MULTIPLE MPI profile");
  fprintf(Port_stream, "PROFILE %s %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d\n",
          Port_name, Port_ranks, Port_rank, Port_workers, Port_spin, SO_switch, Port_n,
          atomnum, scf_convergence_flag, Cnt_switch, Port_provided, Dos_fileout,
          DosGauss_fileout, cal_partial_charge, COHP_calc_flag, fermisurfer_output, DosGauss_Num_Mesh);
  fprintf(Port_stream, "GRID %d %d %d\n", Dos_Kgrid[0], Dos_Kgrid[1], Dos_Kgrid[2]);
  fprintf(Port_stream, "MO_SETTINGS %d %d %d\n", MO_Nkpoint, num_HOMOs, num_LUMOs);
  Port_vector("Uele", &Uele, 1);
  Port_vector("ChemP", &ChemP, 1);
  Port_vector("NormRD0", NormRD, 1);
  Port_vector("Dos_Erange", Dos_Erange, 2);
  Port_vector("DosGauss_Width", &DosGauss_Width, 1);
  for (int Port_atom=1; Port_atom<=atomnum; Port_atom++)
    fprintf(Port_stream, "BASIS %d %d %d\n", Port_atom, WhatSpecies[Port_atom], Spe_Total_CNO[WhatSpecies[Port_atom]]);
  Port_require(fflush(Port_stream)==0, "entry snapshot flush");
  if (Port_rank==0) { printf("PORT_POSTPROCESS_ENTER %s %d\n", Port_name, Port_workers); fflush(stdout); }
  omp_set_dynamic(0);
  omp_set_num_threads(Port_workers);
  Port_active=1;
}

static void Port_end(void) {
  Port_active=0;
  Port_require(!Port_eigen_depth, "all eigensolver calls returned");
  Port_vector("Uele_after", &Uele, 1);
  Port_vector("ChemP_after", &ChemP, 1);
  Port_vector("NormRD0_after", NormRD, 1);
  fprintf(Port_stream, "RETURNED %s\n", Port_unit);
  fprintf(Port_stream, "END %" PRIu64 " %d %d %d %d\n", Port_values,
          Port_teams, Port_target_teams, Port_eigen_teams, Port_eigens);
  Port_require(fclose(Port_stream)==0, "state snapshot close");
  Port_copy_outputs();
  if (Port_rank==0) { printf("PORT_POSTPROCESS_RETURNED %s %d\n", Port_unit, Port_workers); fflush(stdout); }
}

static void Port_mo_coefficients(int Port_points, int Port_spin) {
  int Port_channels=Port_spin==3 ? 2 : Port_spin+1;
  for (int Port_k=0; Port_k<Port_points; Port_k++) {
    int Port_homos=Bulk_Num_HOMOs[Port_k], Port_lumos=Bulk_Num_LUMOs[Port_k];
    Port_require(Port_homos>=0 && Port_homos<=num_HOMOs && Port_lumos>=0 && Port_lumos<=num_LUMOs,
                 "written MO coefficient extents");
    fprintf(Port_stream, "MO_COUNTS %d %d %d %d\n", Port_k, Port_channels, Port_homos, Port_lumos);
    for (int Port_s=0; Port_s<(Port_spin==3 ? 1 : Port_channels); Port_s++)
      fprintf(Port_stream, "BULK_HOMO %d %d %d\n", Port_k, Port_s, Bulk_HOMO[Port_k][Port_s]);
    for (int Port_kind=0; Port_kind<2; Port_kind++) {
      Port_complex *****Port_coef=Port_kind ? LUMOs_Coef : HOMOs_Coef;
      int Port_count=Port_kind ? Port_lumos : Port_homos;
      for (int Port_s=0; Port_s<Port_channels; Port_s++) {
        for (int Port_j=0; Port_j<Port_count; Port_j++) {
          fprintf(Port_stream, "COEF %s %d %d %d\n", Port_kind ? "L" : "H", Port_k, Port_s, Port_j);
          /* Only .r of the original [0][0] eigenvalue slot is written. */
          Port_vector("mo_eigenvalue", &Port_coef[Port_k][Port_s][Port_j][0][0].r, 1);
          for (int Port_atom=1; Port_atom<=atomnum; Port_atom++) {
            int Port_count=Spe_Total_CNO[WhatSpecies[Port_atom]];
            fprintf(Port_stream, "D mo_coefficients %d", 2*Port_count);
            for (int Port_i=0; Port_i<Port_count; Port_i++) {
              Port_bits(Port_coef[Port_k][Port_s][Port_j][Port_atom][Port_i].r);
              Port_bits(Port_coef[Port_k][Port_s][Port_j][Port_atom][Port_i].i);
            }
            fputc('\n', Port_stream);
          }
        }
      }
    }
  }
}

double __real_Band_DFT_Dosout(int, int, int, int, double *****, double *****, double ****);
double __wrap_Band_DFT_Dosout(int Port_i, int Port_j, int Port_k, int Port_spin,
                             double *****Port_nh, double *****Port_imnl, double ****Port_olp) {
  if (!getenv("OPENMX_BAND_POSTPROCESS_SNAPSHOT"))
    return __real_Band_DFT_Dosout(Port_i, Port_j, Port_k, Port_spin, Port_nh, Port_imnl, Port_olp);
  Port_require(!Port_dos_done && !Port_mo_done && omp_get_max_threads()==1,
               "first original DOS dispatch after one-worker SCF");
  double Port_time=0.0;
  for (size_t Port_step=0; Port_step<sizeof(Port_worker_sequence)/sizeof(*Port_worker_sequence); Port_step++) {
    Port_begin("DOS", Port_spin, Port_worker_sequence[Port_step]);
    fprintf(Port_stream, "ENTRY_DOS %d %d %d\n", Port_i, Port_j, Port_k);
    Port_time=__real_Band_DFT_Dosout(Port_i, Port_j, Port_k, Port_spin, Port_nh, Port_imnl, Port_olp);
    Port_end();
  }
  omp_set_num_threads(1);
  Port_dos_done=1;
  return Port_time;
}

void __real_Band_DFT_MO(int, double **, int, double *****, double *****, double ****);
void __wrap_Band_DFT_MO(int Port_points, double **Port_kpoints, int Port_spin,
                       double *****Port_nh, double *****Port_imnl, double ****Port_olp) {
  if (!getenv("OPENMX_BAND_POSTPROCESS_SNAPSHOT")) {
    __real_Band_DFT_MO(Port_points, Port_kpoints, Port_spin, Port_nh, Port_imnl, Port_olp);
    return;
  }
  Port_require(Port_dos_done && !Port_mo_done && omp_get_max_threads()==1,
               "original caller continued to MO with one worker");
  for (size_t Port_step=0; Port_step<sizeof(Port_worker_sequence)/sizeof(*Port_worker_sequence); Port_step++) {
    Port_begin("MO", Port_spin, Port_worker_sequence[Port_step]);
    fprintf(Port_stream, "ENTRY_MO %d\n", Port_points);
    for (int Port_k=0; Port_k<Port_points; Port_k++) Port_vector("kpoint", Port_kpoints[Port_k]+1, 3);
    __real_Band_DFT_MO(Port_points, Port_kpoints, Port_spin, Port_nh, Port_imnl, Port_olp);
    Port_mo_coefficients(Port_points, Port_spin);
    Port_end();
  }
  omp_set_num_threads(1);
  Port_mo_done=1;
  if (Port_rank==0) { puts("PORT_POSTPROCESS_HISTORY_RETURNED: finite prefix"); fflush(stdout); }
  MPI_Finalize();
  exit(0);
}
