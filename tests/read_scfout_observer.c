/* Test-only observations of original public reader state and free/re-read.
 * This object implements no reader or numerical processing. */
#include <errno.h>
#include <inttypes.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
#include <mpi.h>
#include "read_scfout.h"

static FILE *port_stream;
static size_t port_values;
static char **port_argv;
static int port_rank;

static FILE *port_open(const char *path,FILE *stream) {
  char *name=malloc(strlen(path)+40);
  if(!name)MPI_Abort(MPI_COMM_WORLD,92);
  sprintf(name,"%s.rank%d",path,port_rank);
  FILE *result=stream ? freopen(name,"w",stream) : fopen(name,"wx");
  free(name);
  if(!result)MPI_Abort(MPI_COMM_WORLD,93);
  return result;
}

int __real_MPI_Init(int *argc,char ***argv);
int __wrap_MPI_Init(int *argc,char ***argv) {
  int status=__real_MPI_Init(argc,argv);
  int size;
  MPI_Comm_rank(MPI_COMM_WORLD,&port_rank);
  MPI_Comm_size(MPI_COMM_WORLD,&size);
  /* Each rank restores the same fixed filename. Give it a private copy
   * of the same input under the original argv[1], without a write race. */
  if(size>1) {
    char folder[40];
    sprintf(folder,"reader-rank%d",port_rank);
    if(chdir(folder))MPI_Abort(MPI_COMM_WORLD,94);
  }
  const char *path=getenv("OPENMX_READER_STDOUT");
  if(path)port_open(path,stdout);
  return status;
}
int __real_MPI_Abort(MPI_Comm comm,int code);
int __wrap_MPI_Abort(MPI_Comm comm,int code) {
  if(code==1 && comm==MPI_COMM_WORLD) {
    FILE *file=port_open("reader-end",NULL);
    fprintf(file,"MPI_Abort %d\n",code);
    fclose(file);
  }
  return __real_MPI_Abort(comm,code);
}
static void port_value(double x) {
  uint64_t u;
  if(!isfinite(x))MPI_Abort(MPI_COMM_WORLD,91);
  memcpy(&u,&x,sizeof u);fprintf(port_stream,"%016" PRIx64 "\n",u);port_values++;
}
static void port_matrix(double ****a) {
  for(int ct_AN=1;ct_AN<=atomnum;ct_AN++)for(int h_AN=0;h_AN<=FNAN[ct_AN];h_AN++) {
    int Gh_AN=natn[ct_AN][h_AN];
    for(int i=0;i<Total_NumOrbs[ct_AN];i++)for(int j=0;j<Total_NumOrbs[Gh_AN];j++)
      port_value(a[ct_AN][h_AN][i][j]);
  }
}
static void port_snapshot(int round) {
  if(cc_vec!=NULL || Total_NumOrbs[0]!=1 || FNAN[0]!=0)MPI_Abort(MPI_COMM_WORLD,95);
  fprintf(port_stream,"ROUND %d %d %d %d %d %d %d %d %d %d %d\n",round,atomnum,Catomnum,Latomnum,Ratomnum,SpinP_switch,TCpyCell,Solver,version,order_max,Valence_Electrons);
  port_value(ChemP);port_value(E_Temp);port_value(Total_SpinS);
  for(int k=1;k<=3;k++){port_value(dipole_moment_core[k]);port_value(dipole_moment_background[k]);}
  for(int Rn=0;Rn<=TCpyCell;Rn++) {
    fprintf(port_stream,"CELL %d %d %d %d\n",atv_ijk[Rn][0],atv_ijk[Rn][1],atv_ijk[Rn][2],atv_ijk[Rn][3]);
    for(int k=0;k<4;k++)port_value(atv[Rn][k]);
  }
  for(int k=1;k<=3;k++)for(int j=0;j<4;j++){port_value(tv[k][j]);port_value(rtv[k][j]);}
  for(int ct_AN=1;ct_AN<=atomnum;ct_AN++) {
    fprintf(port_stream,"ATOM %d %d %d\n",ct_AN,Total_NumOrbs[ct_AN],FNAN[ct_AN]);
    for(int k=0;k<4;k++)port_value(Gxyz[ct_AN][k]);
    for(int h_AN=0;h_AN<=FNAN[ct_AN];h_AN++)fprintf(port_stream,"NEIGHBOR %d %d\n",natn[ct_AN][h_AN],ncn[ct_AN][h_AN]);
  }
  for(int spin=0;spin<=SpinP_switch;spin++)port_matrix(Hks[spin]);
  if(SpinP_switch==3)for(int spin=0;spin<3;spin++)port_matrix(iHks[spin]);
  port_matrix(OLP);
  for(int direction=0;direction<3;direction++)for(int order=0;order<order_max;order++)port_matrix(OLPpo[direction][order]);
  for(int direction=0;direction<3;direction++)port_matrix(OLPmo[direction]);
  for(int spin=0;spin<=SpinP_switch;spin++)port_matrix(DM[spin]);
  for(int spin=0;spin<2;spin++)port_matrix(iDM[spin]);
  fprintf(port_stream,"END %zu\n",port_values);
}
void __real_read_scfout(char **argv);
void __wrap_read_scfout(char **argv) {
  __real_read_scfout(argv);
  const char *path=getenv("OPENMX_READER_SNAPSHOT");
  if(!path)return;
  /* Save the first restore in this rank's directory. A second write must
   * create a fresh file. Leave the blocked-output directory in place. */
  struct stat info;
  if(lstat(PORT_RESTORED,&info)==0) {
    if(!S_ISDIR(info.st_mode) &&
       (!S_ISREG(info.st_mode) || rename(PORT_RESTORED,PORT_RESTORED ".first")))
      MPI_Abort(MPI_COMM_WORLD,96);
  } else if(errno!=ENOENT) {
    MPI_Abort(MPI_COMM_WORLD,96);
  }
  port_stream=port_open(path,NULL);
  port_argv=argv;port_snapshot(1);
}
int __real_MPI_Finalize(void);
int __wrap_MPI_Finalize(void) {
  if(port_stream) {
    /* Original public free/re-read, observing only live data each time. */
    free_scfout();__real_read_scfout(port_argv);port_snapshot(2);free_scfout();
    fprintf(port_stream,"FREED\n");fclose(port_stream);port_stream=NULL;
  }
  FILE *file=port_open("reader-end",NULL);
  int status=__real_MPI_Finalize();
  fprintf(file,"MPI_Finalize %d\n",status);
  fclose(file);
  return status;
}
