/* Whole unchanged Eigen_lapack.c + three original real DSTE wrappers.
 * OpenMX scratch malloc is initialized to zero by an explicit fixture.
 * Actual external LAPACK and original dtime/MPI_Finalize are never stubbed. */
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <inttypes.h>
#include <string.h>
#include "mpi.h"
static int id,entry,n,ev,fault,calls,count,ko_offset,dste;
static double *arena,*D,*E;
static double **rows;
static int finalized=0;
extern void oracle_real_dtime(double*);
static void observed_dtime(double *t){oracle_real_dtime(t);uint64_t b;memcpy(&b,t,8);printf("@CLOCK %d %016"PRIx64"\n",id,b);}
void* fixture_malloc(size_t size){void*p=calloc(size?size:1,1);return p;}
static void emit(int code){
 printf("@STATE %d %d %d %d",id,code,calls,finalized);
 for(int i=0;i<count;i++){uint64_t b;memcpy(&b,arena+i,8);printf(" %016"PRIx64,b);}puts("");
 printf("@DE %d",id);for(int i=0;i<n;i++){uint64_t b;memcpy(&b,D+i,8);printf(" %016"PRIx64,b);}for(int i=0;i<n;i++){uint64_t b;memcpy(&b,E+i,8);printf(" %016"PRIx64,b);}puts("");fflush(stdout);
}
void observed_exit(int code){emit(code);exit(code);}
int observed_finalize(void){finalized++;return MPI_Finalize();}
void observed_dsyevx(char*,char*,char*,int*,double*,int*,double*,double*,int*,int*,double*,int*,double*,double*,int*,double*,int*,int*,int*,int*);
void observed_dsyevd(char*,char*,int*,double*,int*,double*,double*,int*,int*,int*,int*);
void observed_dsyevr(char*,char*,char*,int*,double*,int*,double*,double*,int*,int*,double*,int*,double*,double*,int*,int*,double*,int*,int*,int*,int*);
int observed_dstegr(char*,char*,int*,double*,double*,double*,double*,int*,int*,double*,int*,double*,double*,int*,int*,double*,int*,int*,int*,int*);
int observed_dstedc(char*,int*,double*,double*,double*,int*,double*,int*,int*,int*,int*);
int observed_dstevx(char*,char*,int*,double*,double*,double*,double*,int*,int*,double*,int*,double*,double*,int*,double*,int*,int*,int*);
#define malloc fixture_malloc
#define dtime observed_dtime
#define exit observed_exit
#define MPI_Finalize observed_finalize
#define dsyevx_ observed_dsyevx
#define dsyevd_ observed_dsyevd
#define dsyevr_ observed_dsyevr
#define dstegr_ observed_dstegr
#define dstedc_ observed_dstedc
#define dstevx_ observed_dstevx
#include "Eigen_lapack.c"
#undef malloc
#undef dtime
#undef exit
#undef MPI_Finalize
#undef dsyevx_
#undef dsyevd_
#undef dsyevr_
#undef dstegr_
#undef dstedc_
#undef dstevx_
__typeof__(observed_dsyevx) dsyevx_;
__typeof__(observed_dsyevd) dsyevd_;
__typeof__(observed_dsyevr) dsyevr_;
__typeof__(observed_dstegr) dstegr_;
__typeof__(observed_dstedc) dstedc_;
__typeof__(observed_dstevx) dstevx_;
static void logcall(int kind,int info,int m){calls++;printf("@CALL %d %d %d %d\n",id,kind,info,m);}
static void perturb(double*z,int length,int*info){
 /* Explicit failure-API fixtures, never successful numerical evidence. */
 if(fault==1||fault==2){for(int i=0;i<length;i++)z[i]=0.;}
 if(fault==3)*info=-10;
 if(fault==4)*info=2;
}
void observed_dsyevx(char*j,char*r,char*u,int*nn,double*a,int*ld,double*vl,double*vu,int*il,int*iu,double*t,int*m,double*w,double*z,int*lz,double*wk,int*lw,int*iw,int*f,int*info){dsyevx_(j,r,u,nn,a,ld,vl,vu,il,iu,t,m,w,z,lz,wk,lw,iw,f,info);perturb(z,(*nn)*(*nn),info);logcall(0,*info,*info<0?-999:*m);}
void observed_dsyevd(char*j,char*u,int*nn,double*a,int*ld,double*w,double*wk,int*lw,int*iw,int*li,int*info){dsyevd_(j,u,nn,a,ld,w,wk,lw,iw,li,info);if(fault==1||fault==2)for(int i=0;i<(*nn)*(*nn);i++)a[i]=0.;if(fault==3)*info=-10;if(fault==4)*info=2;logcall(1,*info,*info<0?-999:*nn);}
void observed_dsyevr(char*j,char*r,char*u,int*nn,double*a,int*ld,double*vl,double*vu,int*il,int*iu,double*t,int*m,double*w,double*z,int*lz,int*s,double*wk,int*lw,int*iw,int*li,int*info){dsyevr_(j,r,u,nn,a,ld,vl,vu,il,iu,t,m,w,z,lz,s,wk,lw,iw,li,info);perturb(z,(*nn)*(*nn),info);logcall(2,*info,*info<0?-999:*m);}
int observed_dstegr(char*j,char*r,int*nn,double*d,double*e,double*vl,double*vu,int*il,int*iu,double*t,int*m,double*w,double*z,int*lz,int*s,double*wk,int*lw,int*iw,int*li,int*info){dstegr_(j,r,nn,d,e,vl,vu,il,iu,t,m,w,z,lz,s,wk,lw,iw,li,info);if(fault==2)perturb(z,(*nn)*(*nn),info);if(fault==3)*info=-10;if(fault==4)*info=2;logcall(3,*info,*info<0?-999:*m);return 0;}
int observed_dstedc(char*c,int*nn,double*d,double*e,double*z,int*lz,double*wk,int*lw,int*iw,int*li,int*info){dstedc_(c,nn,d,e,z,lz,wk,lw,iw,li,info);if(fault==2)perturb(z,(*nn)*(*nn),info);if(fault==3)*info=-10;if(fault==4)*info=2;logcall(4,*info,*info<0?-999:*nn);return 0;}
int observed_dstevx(char*j,char*r,int*nn,double*d,double*e,double*vl,double*vu,int*il,int*iu,double*t,int*m,double*w,double*z,int*lz,double*wk,int*iw,int*f,int*info){dstevx_(j,r,nn,d,e,vl,vu,il,iu,t,m,w,z,lz,wk,iw,f,info);if(fault==2)perturb(z,(*nn)*(*nn),info);if(fault==3)*info=-10;if(fault==4)*info=2;logcall(5,*info,*info<0?-999:*m);return 0;}
int main(int argc,char**argv){MPI_Init(&argc,&argv);
 while(scanf("%d%d%d%d%d%d%d%d",&id,&entry,&n,&ev,&dste,&fault,&count,&ko_offset)==8){
  int rowcount;if(scanf("%d",&rowcount)!=1||count<1||rowcount<0||ko_offset<0||ko_offset>=count)return 2;
  rows=calloc((size_t)rowcount,sizeof(*rows));int*offsets=calloc((size_t)rowcount,sizeof(int));
  for(int i=0;i<rowcount;i++)if(scanf("%d",offsets+i)!=1||offsets[i]<0||offsets[i]>=count)return 2;
  arena=calloc((size_t)count,8);for(int i=0;i<count;i++){uint64_t b;if(scanf("%"SCNx64,&b)!=1)return 2;memcpy(arena+i,&b,8);}
  for(int i=0;i<rowcount;i++)rows[i]=arena+offsets[i];free(offsets);
  D=calloc((size_t)(n>0?n:1),8);E=calloc((size_t)(n>0?n:1),8);
  for(int i=0;i<n;i++){uint64_t b;if(scanf("%"SCNx64,&b)!=1)return 2;memcpy(D+i,&b,8);}
  for(int i=0;i<n;i++){uint64_t b;if(scanf("%"SCNx64,&b)!=1)return 2;memcpy(E+i,&b,8);}
  calls=0;dste_flag=dste;printf("@BEGIN %d\n",id);
  switch(entry){case 0:Eigen_lapack(rows,arena+ko_offset,n,ev);break;case 1:Eigen_lapack_x(rows,arena+ko_offset,n,ev);break;case 2:Eigen_lapack_d(rows,arena+ko_offset,n,ev);break;case 3:Eigen_lapack_r(rows,arena+ko_offset,n,ev);break;case 4:Eigen_HH(rows,arena+ko_offset,n,ev);break;case 5:Eigen_HHQR(rows,arena+ko_offset,n,ev);break;case 6:lapack_dstegr1(n,ev,D,E,arena+ko_offset,rows);break;case 7:lapack_dstedc1(n,D,E,arena+ko_offset,rows);break;case 8:lapack_dstevx1(n,ev,D,E,arena+ko_offset,rows);break;default:return 2;}
  emit(0);free(rows);free(arena);free(D);free(E);
 }
 MPI_Finalize();return 0;
}
