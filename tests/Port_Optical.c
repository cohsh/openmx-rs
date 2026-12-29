/* Test-only observation of real DFT -> CDDF public-entry histories.
 * Each target reuses its original caller arguments at workers 1, 2, 4.
 * The legacy Cluster API receives only missing storage, never synthetic values.
 * Original SCF, numerical statements, filenames and sequential state are kept. */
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
#include "Port_complex_eigen.h"
extern MPI_Comm mpi_comm_level1;
extern int atomnum, *WhatSpecies, *Spe_Total_CNO, SpinP_switch, SO_switch, Solver;
extern int Cnt_switch, scf_convergence_flag, CDDF_on, CDDF_approach;
extern int CDDF_Kspace_grid1, CDDF_Kspace_grid2, CDDF_Kspace_grid3;
extern int CDDF_freq_grid_number, CDDF_freq_grid_total_number, CDDF_max_unoccupied_state;
extern int total_spins, na_rows, na_cols, Size_Total_Matrix;
extern int LNAO_calc_flag, LNBO_calc_flag, CWF_Calc;
extern double Uele, ChemP, NormRD[], *Spe_Core_Charge, system_charge;
extern double CDDF_min_eV, CDDF_max_eV, CDDF_FWHM, CDDF_Shift_ChemP;
extern double **S, *EV_S, *IEV_S;
extern Port_complex ****cd_tensor, ****df_tensor;
extern char filepath[], filename[];

static FILE *Port_stream;
static int Port_active, Port_rank, Port_ranks, Port_workers, Port_n;
static int Port_eigen_depth, Port_teams, Port_target_teams, Port_eigen_teams;
static int Port_eigens, Port_coeffs, Port_responses, Port_done, Port_olp_freed;
static int Port_capacity_S, Port_capacity_C;
static uint64_t Port_values;
static const char *Port_unit;
static const int Port_sequence[]={1,2,4};
static const char *Port_suffixes[]={".cd_re", ".cd_im", ".df_re", ".df_im",
  ".refractive_index", ".extinction", ".absorption", ".reflection", ".transmission"};

static void Port_require(int Port_ok, const char *Port_message) {
  if (!Port_ok) {
    fprintf(stderr,"Port_Optical: %s unit=%s rank=%d worker=%d\n",Port_message,
            Port_unit ? Port_unit : "prefix",Port_rank,Port_workers);
    fflush(stderr); MPI_Abort(MPI_COMM_WORLD,94); abort();
  }
}
static void Port_bits(double Port_value) {
  uint64_t Port_word;
  memcpy(&Port_word,&Port_value,sizeof(Port_word));
  fprintf(Port_stream," %016" PRIx64,Port_word); Port_values++;
}
static void Port_vector(const char *Port_name,const double *Port_array,int Port_count) {
  fprintf(Port_stream,"D %s %d",Port_name,Port_count);
  for(int Port_i=0;Port_i<Port_count;Port_i++) Port_bits(Port_array[Port_i]);
  fputc('\n',Port_stream);
}
static void Port_matrix(const char *Port_name,Port_complex **Port_array,int Port_rows,int Port_columns) {
  for(int Port_i=1;Port_i<=Port_rows;Port_i++) {
    fprintf(Port_stream,"D %s %d",Port_name,2*Port_columns);
    for(int Port_j=1;Port_j<=Port_columns;Port_j++) {
      Port_bits(Port_array[Port_i][Port_j].r); Port_bits(Port_array[Port_i][Port_j].i);
    }
    fputc('\n',Port_stream);
  }
}
static void Port_real_matrix(const char *Port_name,double **Port_array,int Port_rows,int Port_columns) {
  for(int Port_i=1;Port_i<=Port_rows;Port_i++) Port_vector(Port_name,Port_array[Port_i]+1,Port_columns);
}
static void Port_eigen(const char *Port_kind,int Port_dimension,int Port_max,int Port_vectors,
                       int Port_rows,int Port_columns) {
  Port_require(Port_dimension>0 && Port_max>0 && Port_max<=Port_dimension,"defined eigensolver extent");
  fprintf(Port_stream,"EIGEN %d %s %d %d %d %d %d\n",Port_eigens++,Port_kind,
          Port_dimension,Port_max,Port_vectors,Port_rows,Port_columns);
}

static void Port_optical_result(const Port_complex_call *call) {
  Port_eigen_depth--;
  Port_vector("eigenvalues",call->values+1,call->maximum);
  if(call->comm ? call->flag : call->flag==1)
    Port_matrix("vectors_after",call->matrix,call->dimension,call->maximum);
}
static Port_complex_result Port_observe_complex(const Port_complex_call *call) {
  if(!Port_active || Port_eigen_depth) return NULL;
  int Port_d = call->dimension;
  Port_eigen(call->comm ? "PHH" : "BAND",Port_d,call->maximum,call->flag,Port_d,Port_d);
  Port_matrix("matrix_before",call->matrix,Port_d,Port_d);
  Port_eigen_depth++;
  return Port_optical_result;
}
void __real_Eigen_lapack(double **,double *,int,int);
void __wrap_Eigen_lapack(double **Port_a,double *Port_w,int Port_d,int Port_max) {
  if(!Port_active || Port_eigen_depth) { __real_Eigen_lapack(Port_a,Port_w,Port_d,Port_max); return; }
  Port_eigen("REAL",Port_d,Port_max,1,Port_d,Port_d);
  Port_real_matrix("matrix_before",Port_a,Port_d,Port_d); Port_eigen_depth++;
  __real_Eigen_lapack(Port_a,Port_w,Port_d,Port_max); Port_eigen_depth--;
  Port_vector("eigenvalues",Port_w+1,Port_max);
  Port_real_matrix("vectors_after",Port_a,Port_d,Port_max);
}
void __real_Eigen_PReHH(MPI_Comm,double **,double *,int,int,int);
void __wrap_Eigen_PReHH(MPI_Comm Port_comm,double **Port_a,double *Port_w,int Port_d,int Port_max,int Port_bcast) {
  if(!Port_active || Port_eigen_depth) { __real_Eigen_PReHH(Port_comm,Port_a,Port_w,Port_d,Port_max,Port_bcast); return; }
  Port_eigen("PREHH",Port_d,Port_max,Port_bcast,Port_d,Port_d);
  Port_real_matrix("matrix_before",Port_a,Port_d,Port_d); Port_eigen_depth++;
  __real_Eigen_PReHH(Port_comm,Port_a,Port_w,Port_d,Port_max,Port_bcast); Port_eigen_depth--;
  Port_vector("eigenvalues",Port_w+1,Port_max);
  if(Port_bcast) Port_real_matrix("vectors_after",Port_a,Port_d,Port_max);
}
void __real_solve_evp_real_(int *,int *,double *,int *,double *,double *,int *,int *,int *,int *);
void __wrap_solve_evp_real_(int *Port_d,int *Port_max,double *Port_a,int *Port_lda,double *Port_w,
                           double *Port_z,int *Port_ldz,int *Port_block,int *Port_rows,int *Port_columns) {
  if(!Port_active || Port_eigen_depth) {
    __real_solve_evp_real_(Port_d,Port_max,Port_a,Port_lda,Port_w,Port_z,Port_ldz,Port_block,Port_rows,Port_columns); return;
  }
  Port_require(*Port_lda==na_rows && *Port_ldz==na_rows && *Port_max==*Port_d,"original full ScaLAPACK eigenspace");
  Port_eigen("ELPA",*Port_d,*Port_max,1,na_rows,na_cols);
  Port_vector("matrix_before",Port_a,na_rows*na_cols); Port_eigen_depth++;
  __real_solve_evp_real_(Port_d,Port_max,Port_a,Port_lda,Port_w,Port_z,Port_ldz,Port_block,Port_rows,Port_columns);
  Port_eigen_depth--; Port_vector("eigenvalues",Port_w,*Port_max);
  Port_vector("vectors_after",Port_z,na_rows*na_cols);
}

struct Port_team { void (*Port_function)(void *); void *Port_data; int Port_seen[4],Port_size[4],Port_level[4],Port_active_level[4]; };
static void Port_callback(void *Port_raw) {
  struct Port_team *Port_context=Port_raw;
  int Port_worker=omp_get_thread_num();
  Port_require(Port_worker>=0 && Port_worker<4,"actual worker range");
  Port_context->Port_seen[Port_worker]++;
  Port_context->Port_size[Port_worker]=omp_get_num_threads();
  Port_context->Port_level[Port_worker]=omp_get_level();
  Port_context->Port_active_level[Port_worker]=omp_get_active_level();
  Port_context->Port_function(Port_context->Port_data);
}
void __real_GOMP_parallel(void (*)(void *),void *,unsigned,unsigned);
void __wrap_GOMP_parallel(void (*Port_function)(void *),void *Port_data,unsigned Port_threads,unsigned Port_flags) {
  if(!Port_active) { __real_GOMP_parallel(Port_function,Port_data,Port_threads,Port_flags); return; }
  struct Port_team Port_context={.Port_function=Port_function,.Port_data=Port_data};
  int Port_callee=Port_eigen_depth!=0;
  if(!Port_callee) Port_require(!Port_threads && !Port_flags && !omp_get_level(),"original target default team");
  __real_GOMP_parallel(Port_callback,&Port_context,Port_threads,Port_flags);
  int Port_size=Port_context.Port_size[0];
  Port_require(Port_size>=1 && Port_size<=4,"actual team size");
  if(!Port_callee) Port_require(Port_size==Port_workers,"requested target team entered");
  fprintf(Port_stream,"TEAM %d %s %u %u %d\n",Port_teams,Port_callee ? "EIGEN":"TARGET",Port_threads,Port_flags,Port_size);
  for(int Port_worker=0;Port_worker<Port_size;Port_worker++) {
    Port_require(Port_context.Port_seen[Port_worker]==1 && Port_context.Port_size[Port_worker]==Port_size,"each worker entered once and joined");
    fprintf(Port_stream,"WORKER %d %d %d %d\n",Port_teams,Port_worker,Port_context.Port_level[Port_worker],Port_context.Port_active_level[Port_worker]);
  }
  Port_teams++; if(Port_callee) Port_eigen_teams++; else Port_target_teams++;
}

static void Port_coefficients(int Port_noncol,int Port_dimension,int Port_spin,double Port_kx,double Port_ky,
                              double Port_kz,double *Port_w,Port_complex **Port_coef,double *Port_fd,double Port_chem) {
  int Port_states=CDDF_max_unoccupied_state;
  Port_require(Port_states>0 && Port_states<=Port_dimension,"consumed optical state extent");
  fprintf(Port_stream,"COEFFICIENTS %d %d %d %d %d\n",Port_coeffs++,Port_noncol,Port_dimension,Port_states,Port_spin);
  double Port_point[]={Port_kx,Port_ky,Port_kz,Port_chem}; Port_vector("optical_point",Port_point,4);
  Port_vector("optical_eigenvalues",Port_w+1,Port_states); Port_vector("optical_occupations",Port_fd,Port_states);
  if(Port_noncol) {
    for(int Port_state=0;Port_state<Port_states;Port_state++) {
      fprintf(Port_stream,"D optical_coefficients %d",2*Port_dimension);
      for(int Port_orb=0;Port_orb<Port_dimension;Port_orb++) {
        Port_bits(Port_coef[Port_state][Port_orb].r); Port_bits(Port_coef[Port_state][Port_orb].i);
      }
      fputc('\n',Port_stream);
    }
  } else Port_matrix("optical_coefficients",Port_coef,Port_dimension,Port_states);
}
void __real_Calc_band_optical_col_1(double,double,double,int,int,double *,Port_complex **,double *,double);
void __wrap_Calc_band_optical_col_1(double Port_x,double Port_y,double Port_z,int Port_spin,int Port_d,
                                   double *Port_w,Port_complex **Port_c,double *Port_fd,double Port_chem) {
  if(Port_active) Port_coefficients(0,Port_d,Port_spin,Port_x,Port_y,Port_z,Port_w,Port_c,Port_fd,Port_chem);
  __real_Calc_band_optical_col_1(Port_x,Port_y,Port_z,Port_spin,Port_d,Port_w,Port_c,Port_fd,Port_chem);
}
void __real_Calc_band_optical_noncol_1(double,double,double,int,double *,Port_complex **,double *,double);
void __wrap_Calc_band_optical_noncol_1(double Port_x,double Port_y,double Port_z,int Port_d,
                                      double *Port_w,Port_complex **Port_c,double *Port_fd,double Port_chem) {
  if(Port_active) Port_coefficients(1,Port_d,3,Port_x,Port_y,Port_z,Port_w,Port_c,Port_fd,Port_chem);
  __real_Calc_band_optical_noncol_1(Port_x,Port_y,Port_z,Port_d,Port_w,Port_c,Port_fd,Port_chem);
}
static void Port_response(int Port_d,double Port_weight) {
  Port_require(Port_responses++==0 && CDDF_freq_grid_total_number>=2,"one defined optical aggregation");
  fprintf(Port_stream,"RESPONSE %d %d %d %d\n",Port_d,total_spins,CDDF_freq_grid_total_number,CDDF_max_unoccupied_state);
  Port_vector("sum_weights",&Port_weight,1);
  for(int Port_sp=0;Port_sp<total_spins;Port_sp++) for(int Port_i=0;Port_i<3;Port_i++) for(int Port_j=0;Port_j<3;Port_j++) {
    for(int Port_kind=0;Port_kind<2;Port_kind++) {
      Port_complex *Port_values0=(Port_kind ? df_tensor:cd_tensor)[Port_sp][Port_i][Port_j];
      fprintf(Port_stream,"D %s %d",Port_kind ? "df_tensor":"cd_tensor",2*CDDF_freq_grid_total_number);
      for(int Port_k=0;Port_k<CDDF_freq_grid_total_number;Port_k++) { Port_bits(Port_values0[Port_k].r); Port_bits(Port_values0[Port_k].i); }
      fputc('\n',Port_stream);
    }
  }
}
void __real_Calc_optical_col_2(int,double);
void __wrap_Calc_optical_col_2(int Port_d,double Port_weight) {
  if(Port_active) Port_response(Port_d,Port_weight);
  __real_Calc_optical_col_2(Port_d,Port_weight);
}
void __real_Calc_optical_noncol_2(int,double);
void __wrap_Calc_optical_noncol_2(int Port_d,double Port_weight) {
  if(Port_active) Port_response(Port_d,Port_weight);
  __real_Calc_optical_noncol_2(Port_d,Port_weight);
}

static void Port_copy_outputs(void) {
  MPI_Barrier(mpi_comm_level1);
  if(Port_rank==0) {
    char Port_directory[4096];
    int Port_length=snprintf(Port_directory,sizeof(Port_directory),"%s/%s-w%d",getenv("OPENMX_OPTICAL_OUTPUTS"),Port_unit,Port_workers);
    Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_directory) && mkdir(Port_directory,0700)==0,"new output snapshot directory");
    for(size_t Port_i=0;Port_i<sizeof(Port_suffixes)/sizeof(*Port_suffixes);Port_i++) {
      char Port_from[4096],Port_to[4096];
      Port_length=snprintf(Port_from,sizeof(Port_from),"%s%s%s",filepath,filename,Port_suffixes[Port_i]);
      Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_from),"original optical filename");
      Port_length=snprintf(Port_to,sizeof(Port_to),"%s/%s%s",Port_directory,filename,Port_suffixes[Port_i]);
      Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_to),"snapshot optical filename");
      FILE *Port_in=fopen(Port_from,"rb"),*Port_out=fopen(Port_to,"wb");
      Port_require(Port_in && Port_out,"all nine original optical outputs");
      unsigned char Port_buffer[65536]; size_t Port_count;
      while((Port_count=fread(Port_buffer,1,sizeof(Port_buffer),Port_in))!=0)
        Port_require(fwrite(Port_buffer,1,Port_count,Port_out)==Port_count,"snapshot write");
      Port_require(!ferror(Port_in) && fclose(Port_in)==0 && fclose(Port_out)==0,"snapshot close");
    }
  }
  MPI_Barrier(mpi_comm_level1);
}
static void Port_begin(const char *Port_name,int Port_worker) {
  Port_unit=Port_name; Port_workers=Port_worker;
  MPI_Comm_rank(mpi_comm_level1,&Port_rank); MPI_Comm_size(mpi_comm_level1,&Port_ranks);
  Port_n=0; double Port_core=0.0;
  for(int Port_a=1;Port_a<=atomnum;Port_a++) { Port_n+=Spe_Total_CNO[WhatSpecies[Port_a]]; Port_core+=Spe_Core_Charge[WhatSpecies[Port_a]]; }
  Port_require(!Port_active && !Port_eigen_depth && !Port_done && CDDF_on && !Cnt_switch && !CWF_Calc && !LNAO_calc_flag && !LNBO_calc_flag,"original finite optical profile");
  Port_require(scf_convergence_flag==1 && Port_n>0 && (SpinP_switch==0 || SpinP_switch==3),"converged original SCF");
  Port_require(getenv("OPENMX_OPTICAL_SNAPSHOT") && getenv("OPENMX_OPTICAL_OUTPUTS"),"snapshot destinations");
  char Port_file[4096]; int Port_provided;
  int Port_length=snprintf(Port_file,sizeof(Port_file),"%s.%s-w%d.rank%d",getenv("OPENMX_OPTICAL_SNAPSHOT"),Port_name,Port_worker,Port_rank);
  Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_file),"state filename");
  Port_stream=fopen(Port_file,"w"); Port_require(Port_stream!=NULL,"state open");
  Port_teams=Port_target_teams=Port_eigen_teams=Port_eigens=Port_coeffs=Port_responses=0; Port_values=0;
  MPI_Query_thread(&Port_provided); Port_require(Port_provided>=MPI_THREAD_MULTIPLE,"MULTIPLE MPI profile");
  fprintf(Port_stream,"PROFILE %s %d %d %d %d %d %d %d %d %d %d %d %d %d %d\n",Port_name,Port_ranks,Port_rank,Port_worker,SpinP_switch,SO_switch,Solver,Port_n,atomnum,scf_convergence_flag,Cnt_switch,Port_provided,CDDF_approach,Port_capacity_S,Port_capacity_C);
  fprintf(Port_stream,"SETTINGS %d %d %d %d %d\n",CDDF_Kspace_grid1,CDDF_Kspace_grid2,CDDF_Kspace_grid3,CDDF_freq_grid_number,CDDF_max_unoccupied_state);
  double Port_settings[]={CDDF_min_eV,CDDF_max_eV,CDDF_FWHM,CDDF_Shift_ChemP,Port_core,system_charge};
  Port_vector("optical_settings",Port_settings,6); Port_vector("Uele",&Uele,1); Port_vector("ChemP",&ChemP,1); Port_vector("NormRD0",NormRD,1);
  for(int Port_a=1;Port_a<=atomnum;Port_a++) fprintf(Port_stream,"BASIS %d %d %d\n",Port_a,WhatSpecies[Port_a],Spe_Total_CNO[WhatSpecies[Port_a]]);
  if(Port_rank==0) { printf("PORT_OPTICAL_ENTER %s %d\n",Port_unit,Port_workers); fflush(stdout); }
  Port_require(fflush(Port_stream)==0,"entry flush"); omp_set_dynamic(0); omp_set_num_threads(Port_worker); Port_active=1;
}
static void Port_end(void) {
  Port_active=0; Port_require(!Port_eigen_depth && Port_responses==1,"optical entry returned after aggregation");
  Port_vector("Uele_after",&Uele,1); Port_vector("ChemP_after",&ChemP,1); Port_vector("NormRD0_after",NormRD,1);
  fprintf(Port_stream,"RETURNED %s %d\n",Port_unit,CDDF_max_unoccupied_state);
  fprintf(Port_stream,"END %" PRIu64 " %d %d %d %d %d %d\n",Port_values,Port_teams,Port_target_teams,Port_eigen_teams,Port_eigens,Port_coeffs,Port_responses);
  Port_require(fclose(Port_stream)==0,"state close"); Port_copy_outputs();
  if(Port_rank==0) { printf("PORT_OPTICAL_RETURNED %s %d\n",Port_unit,Port_workers); fflush(stdout); }
}
static double **Port_storage(int Port_n0) {
  double **Port_result=malloc(sizeof(*Port_result)*(size_t)(Port_n0+1));
  Port_require(Port_result!=NULL,"missing API row storage");
  for(int Port_i=0;Port_i<=Port_n0;Port_i++) {
    Port_result[Port_i]=malloc(sizeof(**Port_result)*(size_t)(Port_n0+1));
    Port_require(Port_result[Port_i]!=NULL,"missing API column storage");
  }
  return Port_result;
}
static void Port_free_storage(double **Port_value,int Port_n0) {
  for(int Port_i=0;Port_i<=Port_n0;Port_i++) free(Port_value[Port_i]);
  free(Port_value);
}

double __real_Band_DFT_NonCol_Optical(int,double *,Port_complex **,int,int,int,int,double *****,double *****,double ****,double *****,double *****,double *,double *);
double __wrap_Band_DFT_NonCol_Optical(int Port_iter,double *Port_ko,Port_complex **Port_s,int Port_i,int Port_j,int Port_k,int Port_spin,
  double *****Port_h,double *****Port_im,double ****Port_olp,double *****Port_dm,double *****Port_edm,double *Port_e0,double *Port_e1) {
  Port_require(getenv("OPENMX_OPTICAL_SNAPSHOT") && Port_iter==1 && Solver==3 && Port_spin==3 && omp_get_max_threads()==1,"original Band CDDF dispatch");
  double Port_time=0.0;
  for(size_t Port_step=0;Port_step<3;Port_step++) {
    Port_begin("Band",Port_sequence[Port_step]);
    double Port_core=0.0; for(int Port_a=1;Port_a<=atomnum;Port_a++) Port_core+=Spe_Core_Charge[WhatSpecies[Port_a]];
    double Port_lumos=(Port_core-system_charge)*0.2; if(Port_lumos<60.0) Port_lumos=200.0;
    int Port_max=(int)((Port_core-system_charge)+(int)Port_lumos);
    Port_require(Port_max<=2*Port_n,"original Band MaxN within defined eigenspace");
    fprintf(Port_stream,"ENTRY %d %d %d %d %d\n",Port_iter,Port_i,Port_j,Port_k,Port_max);
    Port_time=__real_Band_DFT_NonCol_Optical(Port_iter,Port_ko,Port_s,Port_i,Port_j,Port_k,Port_spin,Port_h,Port_im,Port_olp,Port_dm,Port_edm,Port_e0,Port_e1);
    Port_end();
  }
  omp_set_num_threads(1); Port_done=1; return Port_time;
}

double Cluster_DFT_Optical(char *,int,int,double ***,double **,double *****,double *****,double ****,double *****,double *****,void *,Port_complex ****,double *,double *,double *);
double __real_Cluster_DFT_Optical_ScaLAPACK(char *,int,int,double **,double *****,double *****,double ****,double *****,double *****,void *,Port_complex ****,double *,double *,double *,int,int *,int *,int *,int *,MPI_Comm *,int *,int *,double *,double *,double *,double *,int,int *,int *,double **,double *);
double __wrap_Cluster_DFT_Optical_ScaLAPACK(char *Port_mode,int Port_iter,int Port_spin,double **Port_ko,
  double *****Port_h,double *****Port_im,double ****Port_olp,double *****Port_dm,double *****Port_edm,void *Port_exx,Port_complex ****Port_exxdm,double *Port_uexx,double *Port_e0,double *Port_e1,
  int Port_world,int *Port_ids,int *Port_comm,int *Port_procs,int *Port_starts,MPI_Comm *Port_worlds,int *Port_is,int *Port_ie,
  double *Port_ss,double *Port_cs,double *Port_hs,double *Port_dm1,int Port_size,int *Port_zeros,int *Port_atoms,double **Port_evec,double *Port_work) {
  Port_require(getenv("OPENMX_OPTICAL_SNAPSHOT") && !strcmp(Port_mode,"scf") && Port_iter==1 && Solver==2 && omp_get_max_threads()==1,"original Cluster CDDF dispatch");
  int Port_dimension=Size_Total_Matrix; double **Port_saved_S=S; double ***Port_c=NULL; double Port_time=0.0;
  Port_require(Port_dimension>0 && !Port_saved_S,"known missing original global S storage");
  if(Port_spin==3) { S=Port_storage(Port_dimension); Port_capacity_S=1; }
  for(size_t Port_step=0;Port_step<3;Port_step++) {
    Port_begin("Sca",Port_sequence[Port_step]); fprintf(Port_stream,"ENTRY %d 1 1 1 %d\n",Port_iter,Port_spin==3 ? 2*Port_dimension:Port_dimension);
    Port_time=__real_Cluster_DFT_Optical_ScaLAPACK(Port_mode,Port_iter,Port_spin,Port_ko,Port_h,Port_im,Port_olp,Port_dm,Port_edm,Port_exx,Port_exxdm,Port_uexx,Port_e0,Port_e1,
      Port_world,Port_ids,Port_comm,Port_procs,Port_starts,Port_worlds,Port_is,Port_ie,Port_ss,Port_cs,Port_hs,Port_dm1,Port_size,Port_zeros,Port_atoms,Port_evec,Port_work);
    Port_end();
  }
  if(Port_spin==0) {
    S=Port_storage(Port_dimension); Port_capacity_S=1;
    Port_c=malloc(sizeof(*Port_c)*(size_t)(Port_spin+1)); Port_require(Port_c!=NULL,"legacy coefficient storage");
    for(int Port_s=0;Port_s<=Port_spin;Port_s++) Port_c[Port_s]=Port_storage(Port_dimension);
    Port_capacity_C=1;
  }
  for(size_t Port_step=0;Port_step<3;Port_step++) {
    Port_begin("Legacy",Port_sequence[Port_step]); fprintf(Port_stream,"ENTRY %d 1 1 1 %d\n",Port_iter,Port_spin==3 ? 2*Port_dimension:Port_dimension);
    Port_time=Cluster_DFT_Optical(Port_mode,Port_iter,Port_spin,Port_c,Port_ko,Port_h,Port_im,Port_olp,Port_dm,Port_edm,Port_exx,Port_exxdm,Port_uexx,Port_e0,Port_e1);
    Port_end();
  }
  if(Port_c) { for(int Port_s=0;Port_s<=Port_spin;Port_s++) Port_free_storage(Port_c[Port_s],Port_dimension); free(Port_c); }
  Port_free_storage(S,Port_dimension); S=Port_saved_S;
  omp_set_num_threads(1); Port_done=1; return Port_time;
}
void __real_free_OLP_r(void);
void __wrap_free_OLP_r(void) { __real_free_OLP_r(); if(Port_done) Port_olp_freed++; }
double __real_Mulliken_Charge(char *);
double __wrap_Mulliken_Charge(char *Port_mode) {
  if(Port_done && !strcmp(Port_mode,"write")) {
    Port_require(omp_get_max_threads()==1 && Port_olp_freed==(CDDF_approach==1),"original optical caller returned and freed its storage");
    if(Port_rank==0) { puts("PORT_OPTICAL_HISTORY_RETURNED: finite prefix after original CDDF caller"); fflush(stdout); }
    MPI_Finalize(); exit(0);
  }
  return __real_Mulliken_Charge(Port_mode);
}
