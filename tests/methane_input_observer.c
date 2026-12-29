/* Test-only observation after the real readfile returns. No OpenMX numerical
 * routine is supplied here. The same object observes original C and Rust.
 * Only source-written/logically initialized extents are serialized; physical
 * allocation padding and clock samples are not numerical observations. */
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "openmx_common.h"
#include "mpi.h"

/* series_compare enables this external-MPI adaptation only for its explicit
 * multiworker C profile. The default one-worker C link retains MPI_Init.
 * No input-state field or OpenMX numerical statement is changed. */
int __wrap_MPI_Init(int *Port_argc, char ***Port_argv) {
  int Port_provided=MPI_THREAD_SINGLE;
  int Port_result=MPI_Init_thread(Port_argc,Port_argv,MPI_THREAD_MULTIPLE,&Port_provided);
  if(Port_result!=MPI_SUCCESS) {
    fprintf(stderr,"PORT_SERIES_C_MPI_INIT_FAILED error=%d\n",Port_result);
    exit(78);
  }
  int Port_rank;
  MPI_Comm_rank(MPI_COMM_WORLD,&Port_rank);
  fprintf(stderr,"PORT_SERIES_C_MPI_THREAD rank=%d requested=%d provided=%d\n",
          Port_rank,MPI_THREAD_MULTIPLE,Port_provided);
  fflush(stderr);
  if(Port_provided<MPI_THREAD_MULTIPLE) {
    MPI_Abort(MPI_COMM_WORLD,78);
    exit(78);
  }
  return Port_result;
}

static FILE *port_stream;
static size_t port_values;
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
static void port_double(double value) {
  uint64_t bits;
  memcpy(&bits, &value, sizeof(bits));
  fprintf(port_stream, "%016" PRIx64 "\n", bits);
  port_values++;
}
static void port_integer(const char *name, int value) {
  fprintf(port_stream, "I %s %d\n", name, value);
}
static void port_vector(const char *name, const double *values, int count) {
  fprintf(port_stream, "V %s %d\n", name, count);
  for (int i=0; i<count; i++) port_double(values[i]);
}

double __real_readfile(char *argv[]);
double __wrap_readfile(char *argv[]) {
  double time0 = __real_readfile(argv);
  const char *path = getenv("OPENMX_INPUT_SNAPSHOT");
  if (path == NULL) return time0;
  int rank,size;
  MPI_Comm_rank(MPI_COMM_WORLD,&rank);
  MPI_Comm_size(MPI_COMM_WORLD,&size);
  port_stream = port_open_stream(path,rank,size);
  if (!port_stream) exit(91);
  if (size>1) fprintf(port_stream,"MPI %d %d\n",rank,size);
#define PORT_I(name) port_integer(#name, name)
  PORT_I(atomnum); PORT_I(SpeciesNum); PORT_I(Matomnum);
  PORT_I(Solver); PORT_I(SpinP_switch); PORT_I(SO_switch); PORT_I(MD_switch);
  PORT_I(scf_eigen_lib_flag); PORT_I(Mixing_switch); PORT_I(Cnt_switch);
  PORT_I(XC_switch); PORT_I(openmp_threads_num); PORT_I(NUMPROCS_MPI_COMM_WORLD);
  PORT_I(ProExpn_VNA); PORT_I(Ngrid_NormK);
  PORT_I(Ngrid1); PORT_I(Ngrid2); PORT_I(Ngrid3);
  PORT_I(DFTSCF_loop);
  port_vector("scf.energycutoff",&Grid_Ecut,1);
  port_vector("scf.temperature",&E_Temp,1);
  port_vector("scf.criterion",&SCF_Criterion,1);
  fprintf(port_stream,"S filename %s\nS filepath %s\nS DATA.PATH %s\n",filename,filepath,DFT_DATA_PATH);
  for(int i=0;i<NYOUSO;i++) fprintf(port_stream,"Y %d %d\n",i,List_YOUSO[i]);
  for(int i=1;i<=3;i++) port_vector("tv",&tv[i][1],3);
  for(int i=1;i<=3;i++) port_vector("rtv",&rtv[i][1],3);
  for(int i=1;i<=atomnum;i++) {
    fprintf(port_stream,"A %d %d\n",i,WhatSpecies[i]);
    port_vector("Gxyz",&Gxyz[i][1],3);
    port_double(InitN_USpin[i]); port_double(InitN_DSpin[i]);
  }
  for(int i=1;i<=Matomnum;i++) fprintf(port_stream,"M %d %d\n",i,M2G[i]);
  port_vector("NormK",NormK,Ngrid_NormK);
  if(ProExpn_VNA) port_vector("GL_NormK",GL_NormK,GL_Mesh);
  for(int spe=0;spe<SpeciesNum;spe++) {
    int np=Spe_Num_Mesh_PAO[spe],nv=Spe_Num_Mesh_VPS[spe];
    fprintf(port_stream,"SPECIES %d %s %d %d %d %d %d\n",spe,SpeName[spe],np,nv,Spe_MaxL_Basis[spe],Spe_Num_RVPS[spe],Spe_Total_CNO[spe]);
    port_double(Spe_Atom_Cut1[spe]); port_double(Spe_Core_Charge[spe]);
    port_vector("PAO.R",Spe_PAO_RV[spe],np);
    port_vector("PAO.X",Spe_PAO_XV[spe],np);
    port_vector("PAO.rho",Spe_Atomic_Den[spe],np);
    port_vector("VPS.R",Spe_VPS_RV[spe],nv);
    port_vector("VPS.X",Spe_VPS_XV[spe],nv);
    port_vector("Vna",Spe_Vna[spe],nv);
    port_vector("VH",Spe_VH_Atom[spe],nv+2);
    for(int L=0;L<=Spe_MaxL_Basis[spe];L++) {
      fprintf(port_stream,"B %d %d %d\n",L,Spe_Num_Basis[spe][L],Spe_Num_CBasis[spe][L]);
      for(int Mul=0;Mul<Spe_Num_Basis[spe][L];Mul++) {
        port_vector("PAO.RWF",Spe_PAO_RWF[spe][L][Mul],np);
        port_vector("FT.PAO",Spe_RF_Bessel[spe][L][Mul],Ngrid_NormK);
      }
    }
    /* This goal is spin off; observe the actual scalar projector component. */
    for(int L=1;L<=Spe_Num_RVPS[spe];L++) {
      port_integer("VPS.L",Spe_VPS_List[spe][L]);
      port_double(Spe_VNLE[0][spe][L]);
      port_vector("VNL",Spe_VNL[0][spe][L],nv);
      port_vector("FT.NLP",Spe_NLRF_Bessel[0][spe][L],Ngrid_NormK);
    }
    if(ProExpn_VNA) {
      port_vector("FT.CrudeVNA",Spe_CrudeVNA_Bessel[spe],GL_Mesh);
      for(int L=0;L<=List_YOUSO[35];L++)
        for(int Mul=0;Mul<List_YOUSO[34];Mul++)
          port_vector("FT.ProVNA",Spe_VNA_Bessel[spe][L][Mul],GL_Mesh);
      for(int L1=0;L1<=Spe_MaxL_Basis[spe];L1++)
        for(int Mul1=0;Mul1<Spe_Num_Basis[spe][L1];Mul1++)
          for(int L2=L1;L2<=Spe_MaxL_Basis[spe];L2++)
            for(int Mul2=0;Mul2<Spe_Num_Basis[spe][L2];Mul2++)
              for(int l=0;l<=2*L2;l++)
                port_vector("FT.ProductPAO",Spe_ProductRF_Bessel[spe][L1][Mul1][L2][Mul2][l],GL_Mesh);
    }
  }
  fprintf(port_stream,"END %zu\n",port_values);
  if(fclose(port_stream)) exit(92);
  /* Input-only test content, not a timeout and not whole-program acceptance. */
  if(getenv("OPENMX_INPUT_STOP")) { MPI_Finalize(); exit(0); }
  return time0;
}
