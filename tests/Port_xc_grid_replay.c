/* Test-only replay of the actual Set_XC_Grid entry with captured initialized
 * inputs. This file supplies no exchange-correlation or interpolation formula.
 * Profile: Linux x86_64, one MPI rank/worker, spin off, GGA-PBE potential.
 */
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "mpi.h"
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-variable"
#include "openmx_common.h"
#pragma GCC diagnostic pop

static FILE *Port_file(const char *Port_dir,const char *Port_name,const char *Port_mode) {
  size_t Port_size=strlen(Port_dir)+strlen(Port_name)+2;
  char *Port_path=malloc(Port_size);
  if (!Port_path) abort();
  snprintf(Port_path,Port_size,"%s/%s",Port_dir,Port_name);
  FILE *Port_fp=fopen(Port_path,Port_mode);
  if (!Port_fp) { perror(Port_path);abort(); }
  free(Port_path);
  return Port_fp;
}

static void Port_close(FILE *Port_fp) { if (fclose(Port_fp)) abort(); }

static double *Port_load(const char *Port_dir,const char *Port_name) {
  double *Port_values=malloc(sizeof(double)*(size_t)My_NumGridD);
  if (!Port_values) abort();
  FILE *Port_fp=Port_file(Port_dir,Port_name,"rb");
  if (fread(Port_values,sizeof(double),(size_t)My_NumGridD,Port_fp)!=(size_t)My_NumGridD
      || fgetc(Port_fp)!=EOF) abort();
  Port_close(Port_fp);
  return Port_values;
}

static void Port_save(const char *Port_dir,const char *Port_name,double *Port_values) {
  FILE *Port_fp=Port_file(Port_dir,Port_name,"wbx");
  if (fwrite(Port_values,sizeof(double),(size_t)My_NumGridD,Port_fp)!=(size_t)My_NumGridD) abort();
  Port_close(Port_fp);
}

int main(int argc,char **argv) {
  if (argc!=3 || sizeof(int)!=4 || sizeof(double)!=8) abort();
  MPI_Init(&argc,&argv);
  mpi_comm_level1=MPI_COMM_WORLD;
  int Port_ranks;
  MPI_Comm_size(mpi_comm_level1,&Port_ranks);
  if (Port_ranks!=1) abort();
  SpinP_switch=0;
  openmp_threads_num=1;
  int SCF_iter,XC_P_switch,XC_switch;
  FILE *Port_fp=Port_file(argv[1],"XC.mapping.txt","r");
  if (fscanf(Port_fp,"XC %d %d %d %d %d %d %d\n",&SCF_iter,&XC_P_switch,&XC_switch,
             &My_NumGridD,&My_NumGridB_AB,&PCC_switch,&dc_Type)!=7) abort();
  if (SCF_iter!=1 || XC_P_switch!=1 || XC_switch!=4 || My_NumGridD<=0
      || (PCC_switch!=0 && PCC_switch!=1)) abort();
  if (fscanf(Port_fp,"D_BOUNDS %d %d %d %d %d %d\n",&Min_Grid_Index_D[1],&Max_Grid_Index_D[1],
             &Min_Grid_Index_D[2],&Max_Grid_Index_D[2],&Min_Grid_Index_D[3],&Max_Grid_Index_D[3])!=6) abort();
  for (int Port_i=1;Port_i<=3;Port_i++)
    for (int Port_j=1;Port_j<=3;Port_j++) {
      int Port_x,Port_y;uint64_t Port_tv,Port_gtv;
      if (fscanf(Port_fp,"VECTORS %d %d %" SCNx64 " %" SCNx64 "\n",&Port_x,&Port_y,&Port_tv,&Port_gtv)!=4
          || Port_x!=Port_i || Port_y!=Port_j) abort();
      memcpy(&tv[Port_i][Port_j],&Port_tv,sizeof(double));
      memcpy(&gtv[Port_i][Port_j],&Port_gtv,sizeof(double));
    }
  /* B2D is the caller's scatter map; Set_XC_Grid itself uses partition D. */
  Port_close(Port_fp);
  double *Den0=Port_load(argv[1],"XC.Den0.bin");
  double *Den1=Port_load(argv[1],"XC.Den1.bin");
  double *Vxc0=malloc(sizeof(double)*(size_t)My_NumGridD);
  double *Vxc1=malloc(sizeof(double)*(size_t)My_NumGridD);
  if (!Vxc0 || !Vxc1) abort();
  if (PCC_switch) {
    PCCDensity_Grid_D=malloc(2*sizeof(double *));
    if (!PCCDensity_Grid_D) abort();
    PCCDensity_Grid_D[0]=Port_load(argv[1],"XC.PCC0.bin");
    PCCDensity_Grid_D[1]=Port_load(argv[1],"XC.PCC1.bin");
  }
  Set_XC_Grid(SCF_iter,XC_P_switch,XC_switch,Den0,Den1,NULL,NULL,Vxc0,Vxc1,NULL,NULL,NULL,NULL);
  Port_save(argv[2],"XC.Vxc0.bin",Vxc0);Port_save(argv[2],"XC.Vxc1.bin",Vxc1);
  if (PCC_switch) {
    free(PCCDensity_Grid_D[0]);free(PCCDensity_Grid_D[1]);free(PCCDensity_Grid_D);
  }
  free(Den0);free(Den1);free(Vxc0);free(Vxc1);
  MPI_Finalize();
  return 0;
}
