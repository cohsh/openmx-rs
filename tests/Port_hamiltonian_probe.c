/* Test-only observations at the unchanged Hamiltonian construction boundary.
 * No OpenMX formula is supplied here. Dump initialized, reached extents only.
 * This probe is for one MPI rank, one worker, collinear uncontracted inputs.
 */
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "mpi.h"
#pragma GCC diagnostic push
/* The unchanged reference header defines translation-unit static constants. */
#pragma GCC diagnostic ignored "-Wunused-variable"
#include "openmx_common.h"
#pragma GCC diagnostic pop

static int Port_active;
static double *****Port_active_H;
static unsigned long Port_set_calls,Port_vpot_calls,Port_ai_calls;
static FILE *Port_events;
static int Port_xc_active;
static FILE *Port_pbe;
static unsigned long Port_pbe_calls;
static unsigned long Port_getrf_calls,Port_getri_calls;

static FILE *Port_file(const char *Port_label,const char *Port_quantity) {
  const char *Port_directory=getenv("PORT_HAMILTONIAN_DIRECTORY");
  if (!Port_directory) abort();
  size_t Port_n=strlen(Port_directory)+strlen(Port_label)+strlen(Port_quantity)+4;
  char *Port_path=malloc(Port_n);
  if (!Port_path) abort();
  snprintf(Port_path,Port_n,"%s/%s.%s",Port_directory,Port_label,Port_quantity);
  FILE *Port_output=fopen(Port_path,"wx");
  if (!Port_output) { perror(Port_path); abort(); }
  free(Port_path);
  return Port_output;
}

static uint64_t Port_bits(double Port_value) {
  uint64_t Port_bits;
  memcpy(&Port_bits,&Port_value,sizeof(Port_bits));
  return Port_bits;
}

static void Port_write(FILE *Port_output,const void *Port_data,size_t Port_size,size_t Port_count) {
  if (fwrite(Port_data,Port_size,Port_count,Port_output)!=Port_count) abort();
}

static void Port_close(FILE *Port_output) {
  if (fclose(Port_output)) abort();
}

static void Port_matrix(const char *Port_label,const char *Port_name,double ****Port_matrix) {
  if (!Port_matrix) abort();
  FILE *Port_output=Port_file(Port_label,Port_name);
  for (int Port_M=1;Port_M<=Matomnum;Port_M++) {
    int Port_G=M2G[Port_M],Port_A=Spe_Total_NO[WhatSpecies[Port_G]];
    if (Port_A!=Spe_Total_CNO[WhatSpecies[Port_G]]) abort();
    for (int Port_L=0;Port_L<=FNAN[Port_G];Port_L++) {
      int Port_B=Spe_Total_NO[WhatSpecies[natn[Port_G][Port_L]]];
      for (int Port_i=0;Port_i<Port_A;Port_i++)
        Port_write(Port_output,Port_matrix[Port_M][Port_L][Port_i],sizeof(double),(size_t)Port_B);
    }
  }
  Port_close(Port_output);
}

static void Port_mapping(const char *Port_label) {
  FILE *Port_output=Port_file(Port_label,"mapping.txt");
  fprintf(Port_output,"PROFILE %d %d %d %d %d %d %d\n",Matomnum,SpinP_switch,Cnt_switch,Ngrid1,Ngrid2,Ngrid3,My_NumGridB_AB);
  fprintf(Port_output,"CELL %016" PRIx64 " %016" PRIx64 " %016" PRIx64 "\n",Port_bits(GridVol),Port_bits(Cell_Volume),Port_bits(Utot));
  fprintf(Port_output,"FLAGS %d %d %d %d %d\n",ProExpn_VNA,F_Kin_flag,F_NL_flag,F_VNA_flag,My_NumGridC);
  for (int Port_M=1;Port_M<=Matomnum;Port_M++) {
    int Port_G=M2G[Port_M],Port_species=WhatSpecies[Port_G];
    fprintf(Port_output,"ATOM %d %d %d %d %d %d\n",Port_M,Port_G,Spe_Total_NO[Port_species],Spe_Total_CNO[Port_species],FNAN[Port_G],GridN_Atom[Port_G]);
    for (int Port_L=0;Port_L<=FNAN[Port_G];Port_L++) {
      int Port_G2=natn[Port_G][Port_L],Port_cell=ncn[Port_G][Port_L];
      fprintf(Port_output,"NEIGHBOR %d %d %d %d %d %d %d\n",Port_L,Port_G2,Spe_Total_NO[WhatSpecies[Port_G2]],Port_cell,atv_ijk[Port_cell][1],atv_ijk[Port_cell][2],atv_ijk[Port_cell][3]);
    }
  }
  Port_close(Port_output);
}

static void Port_grids(const char *Port_label) {
  FILE *Port_output=Port_file(Port_label,"Vpot_Grid_B.bin");
  Port_write(Port_output,Vpot_Grid_B[0],sizeof(double),(size_t)My_NumGridB_AB);Port_close(Port_output);
  Port_output=Port_file(Port_label,"Vpot_Grid.bin");
  Port_write(Port_output,Vpot_Grid[0],sizeof(double),(size_t)My_NumGridC);Port_close(Port_output);
  Port_output=Port_file(Port_label,"Density_Grid_B.bin");
  Port_write(Port_output,Density_Grid_B[0],sizeof(double),(size_t)My_NumGridB_AB);Port_close(Port_output);
  Port_output=Port_file(Port_label,"dVHart_Grid_B.bin");
  Port_write(Port_output,dVHart_Grid_B,sizeof(double),(size_t)My_NumGridB_AB);Port_close(Port_output);
  Port_output=Port_file(Port_label,"Vxc_Grid_B.bin");
  Port_write(Port_output,Vxc_Grid_B[0],sizeof(double),(size_t)My_NumGridB_AB);Port_close(Port_output);
  Port_output=Port_file(Port_label,"Orbs_Grid.bin");
  for (int Port_M=1;Port_M<=Matomnum;Port_M++) {
    int Port_G=M2G[Port_M],Port_A=Spe_Total_NO[WhatSpecies[Port_G]];
    for (int Port_N=0;Port_N<GridN_Atom[Port_G];Port_N++)
      Port_write(Port_output,Orbs_Grid[Port_M][Port_N],sizeof(Type_Orbs_Grid),(size_t)Port_A);
  }
  Port_close(Port_output);
  Port_output=Port_file(Port_label,"grid-mapping.txt");
  for (int Port_M=1;Port_M<=Matomnum;Port_M++) {
    int Port_G=M2G[Port_M];
    for (int Port_N=0;Port_N<GridN_Atom[Port_G];Port_N++)
      fprintf(Port_output,"GRID %d %d %d\n",Port_M,Port_N,MGridListAtom[Port_M][Port_N]);
    for (int Port_L=0;Port_L<=FNAN[Port_G];Port_L++) {
      int Port_G2=natn[Port_G][Port_L];
      fprintf(Port_output,"PAIR %d %d %d %d %d\n",Port_M,Port_L,G2ID[Port_G2],F_G2M[Port_G2],NumOLG[Port_M][Port_L]);
      for (int Port_N=0;Port_N<NumOLG[Port_M][Port_L];Port_N++)
        fprintf(Port_output,"POINT %d %d\n",GListTAtoms1[Port_M][Port_L][Port_N],GListTAtoms2[Port_M][Port_L][Port_N]);
    }
  }
  Port_close(Port_output);
}

double __real_Set_Hamiltonian(char *,int,int,int,int,int,int,double *****,double *****,double *****,double *****);
double __wrap_Set_Hamiltonian(char *mode,int MD_iter,int SCF_iter,int SCF_iter0,int TRAN_Poisson_flag2,int SucceedReadingDMfile,int Cnt_kind,double *****H0,double *****HNL,double *****CDM,double *****H) {
  if (!Port_events) Port_events=Port_file("probe","events.txt");
  Port_set_calls++;
  int Port_MD=getenv("PORT_HAMILTONIAN_MD")?atoi(getenv("PORT_HAMILTONIAN_MD")):43;
  int Port_SCF=getenv("PORT_HAMILTONIAN_SCF")?atoi(getenv("PORT_HAMILTONIAN_SCF")):1;
  Port_active=MD_iter==Port_MD && SCF_iter==Port_SCF;
  Port_active_H=Port_active?H:NULL;
  if (Port_active) {
    if (Cnt_kind || Cnt_switch || SpinP_switch || openmp_threads_num!=1) abort();
    fprintf(Port_events,"TARGET %d %d %d %d %d %d\n",MD_iter,SCF_iter,SCF_iter0,TRAN_Poisson_flag2,SucceedReadingDMfile,Cnt_kind);fflush(Port_events);
    Port_mapping("entry");
    Port_matrix("entry","H0.bin",H0[0]);
    Port_matrix("entry","HNL.bin",HNL[0]);
    Port_matrix("entry","CDM.bin",CDM[0]);
    if (ProExpn_VNA) Port_matrix("entry","HVNA.bin",HVNA);
  }
  double Port_time=__real_Set_Hamiltonian(mode,MD_iter,SCF_iter,SCF_iter0,TRAN_Poisson_flag2,SucceedReadingDMfile,Cnt_kind,H0,HNL,CDM,H);
  if (Port_active) {
    Port_mapping("exit");Port_matrix("exit","H.bin",H[0]);Port_grids("exit");
  }
  Port_active=0;
  Port_active_H=NULL;
  return Port_time;
}

void __real_Calc_MatrixElements_dVH_Vxc_VNA_by_AI(int);
void __wrap_Calc_MatrixElements_dVH_Vxc_VNA_by_AI(int Cnt_kind) {
  Port_ai_calls++;
  if (Port_active) Port_matrix("AI-entry","H.bin",H[0]);
  __real_Calc_MatrixElements_dVH_Vxc_VNA_by_AI(Cnt_kind);
  if (Port_active) Port_matrix("AI-exit","H.bin",H[0]);
}

void __real_Set_Vpot(int,int,int,int,int);
void __wrap_Set_Vpot(int MD_iter,int SCF_iter,int SCF_iter0,int TRAN_Poisson_flag2,int XC_P_switch) {
  Port_vpot_calls++;
  __real_Set_Vpot(MD_iter,SCF_iter,SCF_iter0,TRAN_Poisson_flag2,XC_P_switch);
  if (Port_active) {
    Port_mapping("Vpot");Port_grids("Vpot");
    Port_matrix("Vpot","H.bin",Port_active_H[0]);
  }
}

void __real_Set_XC_Grid(int,int,int,double *,double *,double *,double *,
                        double *,double *,double *,double *,double ***,double ***);
void __wrap_Set_XC_Grid(int SCF_iter,int XC_P_switch,int XC_switch,
                        double *Den0,double *Den1,double *Den2,double *Den3,
                        double *Vxc0,double *Vxc1,double *Vxc2,double *Vxc3,
                        double ***dEXC_dGD,double ***dDen_Grid) {
  int Port_observe=Port_active && getenv("PORT_XC_TRACE");
  if (Port_observe) {
    if (XC_switch!=4 || XC_P_switch!=1 || SpinP_switch || dEXC_dGD || dDen_Grid) abort();
    FILE *Port_output=Port_file("XC","mapping.txt");
    fprintf(Port_output,"XC %d %d %d %d %d %d %d\n",SCF_iter,XC_P_switch,XC_switch,My_NumGridD,My_NumGridB_AB,PCC_switch,dc_Type);
    fprintf(Port_output,"D_BOUNDS %d %d %d %d %d %d\n",Min_Grid_Index_D[1],Max_Grid_Index_D[1],Min_Grid_Index_D[2],Max_Grid_Index_D[2],Min_Grid_Index_D[3],Max_Grid_Index_D[3]);
    for (int Port_i=1;Port_i<=3;Port_i++)
      for (int Port_j=1;Port_j<=3;Port_j++)
        fprintf(Port_output,"VECTORS %d %d %016" PRIx64 " %016" PRIx64 "\n",Port_i,Port_j,Port_bits(tv[Port_i][Port_j]),Port_bits(gtv[Port_i][Port_j]));
    fprintf(Port_output,"B2D %d\n",Num_Rcv_Grid_B2D[0]);
    for (int Port_i=0;Port_i<Num_Rcv_Grid_B2D[0];Port_i++)
      fprintf(Port_output,"INDEX %d %d\n",Index_Rcv_Grid_B2D[0][Port_i],Index_Snd_Grid_B2D[0][Port_i]);
    Port_close(Port_output);
    Port_output=Port_file("XC","Den0.bin");Port_write(Port_output,Den0,sizeof(double),(size_t)My_NumGridD);Port_close(Port_output);
    Port_output=Port_file("XC","Den1.bin");Port_write(Port_output,Den1,sizeof(double),(size_t)My_NumGridD);Port_close(Port_output);
    if (PCC_switch==1) {
      Port_output=Port_file("XC","PCC0.bin");Port_write(Port_output,PCCDensity_Grid_D[0],sizeof(double),(size_t)My_NumGridD);Port_close(Port_output);
      Port_output=Port_file("XC","PCC1.bin");Port_write(Port_output,PCCDensity_Grid_D[1],sizeof(double),(size_t)My_NumGridD);Port_close(Port_output);
    }
    Port_pbe=Port_file("XC","PBE.bin");
    Port_pbe_calls=0;
    Port_xc_active=1;
  }
  __real_Set_XC_Grid(SCF_iter,XC_P_switch,XC_switch,Den0,Den1,Den2,Den3,Vxc0,Vxc1,Vxc2,Vxc3,dEXC_dGD,dDen_Grid);
  if (Port_observe) {
    Port_xc_active=0;
    Port_close(Port_pbe);Port_pbe=NULL;
    FILE *Port_output=Port_file("XC","Vxc0.bin");Port_write(Port_output,Vxc0,sizeof(double),(size_t)My_NumGridD);Port_close(Port_output);
    Port_output=Port_file("XC","Vxc1.bin");Port_write(Port_output,Vxc1,sizeof(double),(size_t)My_NumGridD);Port_close(Port_output);
    fprintf(Port_events,"XC_PBE_CALLS %lu\n",Port_pbe_calls);fflush(Port_events);
  }
}

void __real_XC_PBE(int,double[2],double[3][2],double[2],double[2],double[2],double[3][2],double[3][2]);
void __wrap_XC_PBE(int SCF_iter,double dens[2],double GDENS[3][2],double Exc[2],
                   double DEXDD[2],double DECDD[2],double DEXDGD[3][2],double DECDGD[3][2]) {
  /* The record contains the eight input doubles, eighteen output doubles and
     the two possibly clamped input densities after the actual original call. */
  double Port_record[28];
  if (Port_xc_active) {
    memcpy(Port_record,dens,2*sizeof(double));
    memcpy(Port_record+2,GDENS,6*sizeof(double));
  }
  __real_XC_PBE(SCF_iter,dens,GDENS,Exc,DEXDD,DECDD,DEXDGD,DECDGD);
  if (Port_xc_active) {
    memcpy(Port_record+8,Exc,2*sizeof(double));
    memcpy(Port_record+10,DEXDD,2*sizeof(double));
    memcpy(Port_record+12,DECDD,2*sizeof(double));
    memcpy(Port_record+14,DEXDGD,6*sizeof(double));
    memcpy(Port_record+20,DECDGD,6*sizeof(double));
    memcpy(Port_record+26,dens,2*sizeof(double));
    Port_write(Port_pbe,Port_record,sizeof(double),28);
    Port_pbe_calls++;
  }
}

static void Port_inverse_matrix(const char *Port_kind,unsigned long Port_call,
                                 const char *Port_stage,double *Port_A) {
  char Port_label[80];
  snprintf(Port_label,sizeof(Port_label),"XC-%s-%lu-%s",Port_kind,Port_call,Port_stage);
  FILE *Port_output=Port_file(Port_label,"A.bin");
  Port_write(Port_output,Port_A,sizeof(double),27*27);Port_close(Port_output);
}

void __real_dgetrf_(int *,int *,double *,int *,int *,int *);
void __wrap_dgetrf_(int *M,int *N,double *A,int *LDA,int *IPIV,int *INFO) {
  unsigned long Port_call=0;
  if (Port_xc_active) {
    if (*M!=27 || *N!=27 || *LDA!=27) abort();
    Port_call=++Port_getrf_calls;
    Port_inverse_matrix("dgetrf",Port_call,"before",A);
  }
  __real_dgetrf_(M,N,A,LDA,IPIV,INFO);
  if (Port_call) {
    Port_inverse_matrix("dgetrf",Port_call,"after",A);
    fprintf(Port_events,"DGETRF %lu %d\n",Port_call,*INFO);fflush(Port_events);
    if (*INFO>=0) {
      char Port_label[80];snprintf(Port_label,sizeof(Port_label),"XC-dgetrf-%lu",Port_call);
      FILE *Port_output=Port_file(Port_label,"IPIV.bin");
      Port_write(Port_output,IPIV,sizeof(int),27);Port_close(Port_output);
    }
  }
}

void __real_dgetri_(int *,double *,int *,int *,double *,int *,int *);
void __wrap_dgetri_(int *N,double *A,int *LDA,int *IPIV,double *WORK,int *LWORK,int *INFO) {
  unsigned long Port_call=0;
  if (Port_xc_active) {
    if (*N!=27 || *LDA!=27) abort();
    Port_call=++Port_getri_calls;
    Port_inverse_matrix("dgetri",Port_call,"before",A);
  }
  __real_dgetri_(N,A,LDA,IPIV,WORK,LWORK,INFO);
  if (Port_call) {
    Port_inverse_matrix("dgetri",Port_call,"after",A);
    fprintf(Port_events,"DGETRI %lu %d %d\n",Port_call,*LWORK,*INFO);fflush(Port_events);
  }
}

__attribute__((destructor)) static void Port_finish(void) {
  if (Port_events) {
    fprintf(Port_events,"COUNTS %lu %lu %lu\n",Port_set_calls,Port_vpot_calls,Port_ai_calls);
    Port_close(Port_events);
  }
}
