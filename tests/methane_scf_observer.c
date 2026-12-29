/* Test-only observations at real SCF/output boundaries. This object supplies
 * no OpenMX calculation. Link the identical object into independent original
 * and Rust executables. Serialize only initialized physical array extents. */
#include <inttypes.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "openmx_common.h"
#include "mpi.h"

extern double **ko_col; /* Original DFT.c-owned cluster eigenvalues. */
extern double *ko_noncol; /* The same for the noncollinear cluster solver. */
static FILE *port_stream;
static size_t port_values;
static int port_iterations;
static FILE *port_open_stream(const char *path, int rank, int size) {
  if (size==1) return fopen(path,"w");
  int length=snprintf(NULL,0,"%s.rank%d",path,rank);
  if (length<0) exit(91);
  char *name=malloc((size_t)length+1);
  if (!name) exit(91);
  snprintf(name,(size_t)length+1,"%s.rank%d",path,rank);
  FILE *stream=fopen(name,"w");
  free(name);
  return stream;
}

static void port_double(const char *quantity, int index, double value) {
  uint64_t bits;
  memcpy(&bits, &value, sizeof(bits));
  fprintf(port_stream,"F %s %d %016" PRIx64 "\n",quantity,index,bits);
  port_values++;
}

void __real_outputfile1(int,int,int,int,int,char *,double *);
void __wrap_outputfile1(int f_switch,int MD_iter,int orbitalOpt_iter,
                       int Cnt_Now,int SCF_iter,char *fname,double ChemP_e0[2]) {
  __real_outputfile1(f_switch,MD_iter,orbitalOpt_iter,Cnt_Now,SCF_iter,fname,ChemP_e0);
  const char *path=getenv("OPENMX_SCF_SNAPSHOT");
  if (!path || (f_switch!=1 && f_switch!=2)) return;
  int rank,size;
  MPI_Comm_rank(mpi_comm_level1,&rank);
  MPI_Comm_size(mpi_comm_level1,&size);
  /* Every solver (only the cluster solver's eigenvalues are global), collinear
     or noncollinear (3) spin, optional contraction; one stream per rank. */
  if (size<1 || rank<0 || rank>=size || Solver<1 || Solver>12
      || (SpinP_switch!=0 && SpinP_switch!=1 && SpinP_switch!=3)
      || (Cnt_switch!=0 && Cnt_switch!=1)) exit(91);
  if (!port_stream) {
    port_stream=port_open_stream(path,rank,size);
    if (!port_stream) exit(92);
    fprintf(port_stream,"PROFILE %d %d %d %d %d %d\n",size,openmp_threads_num,Solver,SpinP_switch,Cnt_switch,scf_eigen_lib_flag);
    if (size>1) fprintf(port_stream,"RANK %d\n",rank);
  }
  fprintf(port_stream,"EVENT %d %d %d %d %d\n",f_switch,MD_iter,orbitalOpt_iter,Cnt_Now,SCF_iter);
  if (f_switch==1) port_iterations++;
  else fprintf(port_stream,"CONVERGED %d\n",scf_convergence_flag);
  port_double("energy",0,Uele);
  port_double("residual",0,NormRD[0]);
  port_double("residual",1,sqrt(fabs(NormRD[0])));
  port_double("eigenvalue",0,ChemP);
  int n=0;
  for (int GA_AN=1;GA_AN<=atomnum;GA_AN++) n+=Spe_Total_CNO[WhatSpecies[GA_AN]];
  fprintf(port_stream,"SHAPE %d %d %d\n",atomnum,Matomnum,n);
  /* Only the cluster solver owns ko_col (ko_noncol, 2n states, when noncollinear);
     the other solvers keep their eigenvalues private. */
  if (Solver==2 && rank==Host_ID && SpinP_switch==3)
    for (int i=1;i<=2*n;i++) port_double("eigenvalue",i,ko_noncol[i]);
  else if (Solver==2 && rank==Host_ID)
    for (int spin=0;spin<=SpinP_switch;spin++)
      for (int i=1;i<=n;i++) port_double("eigenvalue",spin*(n+1)+i,ko_col[spin][i]);
  double up=0.0,down=0.0;
  for (int GA_AN=1;GA_AN<=atomnum;GA_AN++) {
    port_double("charge",2*GA_AN,InitN_USpin[GA_AN]);
    port_double("charge",2*GA_AN+1,InitN_DSpin[GA_AN]);
    up+=InitN_USpin[GA_AN];down+=InitN_DSpin[GA_AN];
  }
  port_double("charge",0,up);port_double("charge",1,down);
  port_double("charge",2*atomnum+2,up+down);
  int index=0;
  for (int spin=0;spin<=SpinP_switch;spin++) {
    if (spin) fprintf(port_stream,"SPIN %d\n",spin);
    for (int MA_AN=1;MA_AN<=Matomnum;MA_AN++) {
      int GA_AN=M2G[MA_AN],tnoA=Spe_Total_CNO[WhatSpecies[GA_AN]];
      fprintf(port_stream,"ATOM %d %d %d %d\n",MA_AN,GA_AN,tnoA,FNAN[GA_AN]);
      for (int LB_AN=0;LB_AN<=FNAN[GA_AN];LB_AN++) {
        int GB_AN=natn[GA_AN][LB_AN],tnoB=Spe_Total_CNO[WhatSpecies[GB_AN]];
        fprintf(port_stream,"NEIGHBOR %d %d %d\n",LB_AN,GB_AN,tnoB);
        for (int i=0;i<tnoA;i++) for (int j=0;j<tnoB;j++)
          port_double("density",index++,DM[0][spin][MA_AN][LB_AN][i][j]);
      }
    }
  }
  /* Noncollinear spin: the two imaginary density components as well. */
  if (SpinP_switch==3)
    for (int k=0;k<2;k++) {
      fprintf(port_stream,"IMAG %d\n",k);
      for (int MA_AN=1;MA_AN<=Matomnum;MA_AN++) {
        int GA_AN=M2G[MA_AN],tnoA=Spe_Total_CNO[WhatSpecies[GA_AN]];
        fprintf(port_stream,"ATOM %d %d %d %d\n",MA_AN,GA_AN,tnoA,FNAN[GA_AN]);
        for (int LB_AN=0;LB_AN<=FNAN[GA_AN];LB_AN++) {
          int GB_AN=natn[GA_AN][LB_AN],tnoB=Spe_Total_CNO[WhatSpecies[GB_AN]];
          fprintf(port_stream,"NEIGHBOR %d %d %d\n",LB_AN,GB_AN,tnoB);
          for (int i=0;i<tnoA;i++) for (int j=0;j<tnoB;j++)
            port_double("density",index++,iDM[0][k][MA_AN][LB_AN][i][j]);
        }
      }
    }
  if (f_switch==2) {
    if (rank==Host_ID) {
    /* This MD step's cell, coordinates, forces and stress (DFT computes Force and
       Stress before this event). */
    for (int i=1;i<=3;i++) for (int j=1;j<=3;j++) port_double("geometry",3*(i-1)+(j-1),tv[i][j]);
    for (int GA_AN=1;GA_AN<=atomnum;GA_AN++) for (int k=1;k<=3;k++) {
      port_double("geometry",9+3*(GA_AN-1)+(k-1),Gxyz[GA_AN][k]);
      port_double("force",3*(GA_AN-1)+(k-1),Gxyz[GA_AN][16+k]);
    }
    for (int i=0;i<9;i++) port_double("stress",i,Stress_Tensor[i]);
    const double energies[]={Ukin,UH0,UH1,Una,Unl,Uxc0,Uxc1,Ucore,Uhub,Ucs,Uzs,Uzo,Uef,UvdW,Uch,Utot,UpV,Utot+UpV};
    for (size_t i=0;i<sizeof(energies)/sizeof(*energies);i++) port_double("energy",(int)i+1,energies[i]);
    }
    /* One segment per MD step (one original DFT call); later steps continue the stream. */
    fprintf(port_stream,"END %d %zu\n",port_iterations,port_values);
    port_iterations=0;
    port_values=0;
    if (fflush(port_stream)) exit(93);
  } else if (fflush(port_stream)) exit(94);
}
