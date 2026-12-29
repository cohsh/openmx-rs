/* Whole unchanged Set_XC_Grid + original XC helpers and real LP64 LAPACK.
 * Wrappers only observe malloc/free and delegate DGETRF/DGETRI unchanged. */
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <inttypes.h>
#include <string.h>
#include "openmx_common.h"
#include "lapack_prototypes.h"
#include "mpi.h"
#include <omp.h>
#define MAX_ALLOC 128
static int allocation_count,den_start,exc_start,logical_points,call_count;
static void *den_rows[2][3],*exc_rows[2][3];
static double *den_snapshot[2][3],*exc_snapshot[2][3];
static int call_info[8];
static int row_for(int ordinal,int start,int *s,int *a){
 if(start<0)return 0;int n=ordinal-start;if(n>=2&&n<=4){*s=0;*a=n-2;return 1;}if(n>=6&&n<=8){*s=1;*a=n-6;return 1;}return 0;
}
void *xc_grid_malloc(size_t bytes){void *p=malloc(bytes);int s,a,n=allocation_count++;if(n>=MAX_ALLOC)exit(2);if(row_for(n,den_start,&s,&a))den_rows[s][a]=p;if(row_for(n,exc_start,&s,&a))exc_rows[s][a]=p;return p;}
void xc_grid_free(void *p){
 if(p)for(int s=0;s<2;s++)for(int a=0;a<3;a++){
  if(p==den_rows[s][a]){for(int n=0;n<logical_points;n++)den_snapshot[s][a][n]=((double*)p)[n];den_rows[s][a]=NULL;}
  if(p==exc_rows[s][a]){for(int n=0;n<logical_points;n++)exc_snapshot[s][a][n]=((double*)p)[n];exc_rows[s][a]=NULL;}
 }free(p);
}
void xc_grid_dgetrf_(int*m,int*n,double*a,int*lda,int*piv,int*info){dgetrf_(m,n,a,lda,piv,info);if(call_count>=8)exit(2);call_info[call_count++]=*info;}
void xc_grid_dgetri_(int*n,double*a,int*lda,int*piv,double*w,int*lw,int*info){dgetri_(n,a,lda,piv,w,lw,info);if(call_count>=8)exit(2);call_info[call_count++]=*info;}
static double real(void){uint64_t b;double x;if(scanf("%"SCNx64,&b)!=1)exit(2);memcpy(&x,&b,8);return x;}
static void emit(double x){uint64_t b;memcpy(&b,&x,8);printf(" %016"PRIx64,b);}
int main(int argc,char**argv){
 _Static_assert(sizeof(int)==4&&sizeof(double)==8,"C32/binary64 required");MPI_Init(&argc,&argv);mpi_comm_level1=MPI_COMM_WORLD;int size;MPI_Comm_size(mpi_comm_level1,&size);if(size!=1)return 2;omp_set_dynamic(0);omp_set_num_threads(1);
 int id,xc,ps,spin,pcc,iteration,dc,n1,n2,n3,count,storage,gden,gexc,alias,pattern;
 while(scanf("%d%d%d%d%d%d%d%d%d%d%d%d%d%d%d%d",&id,&xc,&ps,&spin,&pcc,&iteration,&dc,&n1,&n2,&n3,&count,&storage,&gden,&gexc,&alias,&pattern)==16){
  if(count<0||storage<0||count>storage)return 2;
  My_NumGridD=count;SpinP_switch=spin;PCC_switch=pcc;dc_Type=dc;
  for(int a=1;a<4;a++){Min_Grid_Index_D[a]=a-2;Max_Grid_Index_D[a]=(a==1?n1:a==2?n2:n3)+a-3;}
  double *density[4],*core[2];for(int s=0;s<4;s++){density[s]=calloc((size_t)storage,8);for(int n=0;n<storage;n++)density[s][n]=real();}for(int s=0;s<2;s++){core[s]=calloc((size_t)storage,8);for(int n=0;n<storage;n++)core[s][n]=real();}PCCDensity_Grid_D=core;
  for(int a=0;a<4;a++)for(int b=0;b<4;b++)gtv[a][b]=real();
  double *arena=calloc((size_t)16*storage,8);for(int n=0;n<16*storage;n++)arena[n]=real();
  int offsets[4]={0,storage,2*storage,3*storage};if(alias==1)for(int s=0;s<4;s++)offsets[s]=0;if(alias==2){offsets[0]=0;offsets[1]=1;offsets[2]=storage;offsets[3]=storage+1;}if(alias==4){offsets[0]=4*storage;offsets[1]=13*storage;}
  double *v[4];for(int s=0;s<4;s++)v[s]=pattern==9?NULL:arena+offsets[s];
  double *drow[2][3],**dplanes[2]={drow[0],drow[1]},*xrow[2][3],**xplanes[2]={xrow[0],xrow[1]};
  for(int s=0;s<2;s++)for(int a=0;a<3;a++){drow[s][a]=arena+(4+3*s+a)*storage;xrow[s][a]=arena+((alias==3?4:10)+3*s+a)*storage;den_rows[s][a]=exc_rows[s][a]=NULL;den_snapshot[s][a]=calloc((size_t)count,8);exc_snapshot[s][a]=calloc((size_t)count,8);}
  allocation_count=0;logical_points=count;call_count=0;den_start=xc==4&&!gden?62:-1;exc_start=xc==4&&!gexc?62+(!gden?9:0):-1;
  Set_XC_Grid(iteration,ps,xc,density[0],density[1],density[2],density[3],v[0],v[1],v[2],v[3],gexc?xplanes:NULL,gden?dplanes:NULL);
  printf("@CASE %d %d",id,call_count);for(int c=0;c<call_count;c++)printf(" %d",call_info[c]);
  for(int n=0;n<16*storage;n++)emit(arena[n]);if(xc==4&&!gden)for(int s=0;s<2;s++)for(int a=0;a<3;a++)for(int n=0;n<count;n++)emit(den_snapshot[s][a][n]);if(xc==4&&!gexc)for(int s=0;s<2;s++)for(int a=0;a<3;a++)for(int n=0;n<count;n++)emit(exc_snapshot[s][a][n]);
  for(int s=0;s<4;s++)for(int n=0;n<storage;n++)emit(density[s][n]);for(int s=0;s<2;s++)for(int n=0;n<storage;n++)emit(core[s][n]);for(int a=0;a<4;a++)for(int b=0;b<4;b++)emit(gtv[a][b]);for(int a=0;a<4;a++)printf(" %d %d",Min_Grid_Index_D[a],Max_Grid_Index_D[a]);putchar('\n');
  free(arena);for(int s=0;s<4;s++)free(density[s]);for(int s=0;s<2;s++)free(core[s]);for(int s=0;s<2;s++)for(int a=0;a<3;a++){free(den_snapshot[s][a]);free(exc_snapshot[s][a]);}
 }
 MPI_Finalize();return 0;
}
