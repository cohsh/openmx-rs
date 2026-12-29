/* Whole unmodified EigenBand_lapack.c and its three complex DSTE wrappers.
 * T. Ozaki, OpenMX GNU GPL. Numerical calls use actual external LP64 LAPACK.
 * A seeded malloc is an explicit conditional fixture, never original default. */
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <inttypes.h>
#include <string.h>
#include <unistd.h>
#include <mpi.h>
typedef struct {double r,i;} dcomplex;
#define ___dcomplex_definition___
int dste_flag;
static int id,entry,order,selected,evflag,seeded,fault,arena_count,row_count,d_count,e_count;
static uint64_t seed_bits;
static double *arena,*diag,*off;
static unsigned char *known,*dknown,*eknown;
static dcomplex **rows;
static int call_count,finalized;
struct record {int kind,info,found,actual_info;};
static struct record calls[32];
static void enter(int kind,int n,double*d,double*e){
 printf("@BEFORE %d",id);for(int i=0;i<arena_count;i++){if(!known[i])printf(" ?");else{uint64_t b;memcpy(&b,arena+i,8);printf(" %016"PRIx64,b);}}puts("");
 int dc=kind>=2&&n>0?n:0,ec=kind>=2&&n>0?(kind==2?n:n-1):0;
 printf("@ENTER %d %d %d %d",id,kind,dc,ec);
 for(int set=0;set<2;set++){double*p=set?e:d;int count=set?ec:dc;for(int i=0;i<count;i++){uint64_t b;memcpy(&b,p+i,8);printf(" %016"PRIx64,b);}}puts("");fflush(stdout);
}
static void args(int kind,char job,char range,char uplo,int n,int lda,int il,int iu,int ldz,int lw,int liw,double tol){uint64_t raw;memcpy(&raw,&tol,8);printf("@ARGS %d %d %c %c %c %d %d %d %d %d %d %d %016"PRIx64"\n",id,kind,job,range,uplo,n,lda,il,iu,ldz,lw,liw,raw);fflush(stdout);}
static void record_call(int kind,int info,int found,int actual){if(call_count>=32)exit(2);calls[call_count++]=(struct record){kind,info,found,actual};}
static void emit(int status){
 if(entry>=4&&entry<=6){int copies=entry==6?(evflag==1?selected:0):order;
  for(int i=0;i<copies;i++)for(int j=0;j<order;j++){ptrdiff_t base=(double*)rows[i+1]-arena;known[base+2*(j+1)]=1;known[base+2*(j+1)+1]=1;}}
 printf("@STATE %d %d %d %d",id,status,finalized,call_count);
 for(int i=0;i<call_count;i++)printf(" %d %d %d %d",calls[i].kind,calls[i].info,calls[i].found,calls[i].actual_info);
 for(int set=0;set<3;set++){
  int count=set==0?arena_count:set==1?d_count:e_count;
  double*p=set==0?arena:set==1?diag:off;unsigned char*k=set==0?known:set==1?dknown:eknown;
  for(int i=0;i<count;i++){if(!k[i])printf(" ?");else{uint64_t b;memcpy(&b,p+i,8);printf(" %016"PRIx64,b);}}
 }
 puts("");fflush(stdout);
}
void observed_exit(int status){emit(status);exit(status);}
int observed_finalize(void){finalized=1;return MPI_Finalize();}
void*observed_malloc(size_t n){void*p=malloc(n);if(p&&seeded){unsigned char b[8];memcpy(b,&seed_bits,8);for(size_t i=0;i<n;i++)((unsigned char*)p)[i]=b[i%8];}return p;}
void zheev_(char*,char*,int*,dcomplex*,int*,double*,dcomplex*,int*,double*,int*);
void zheevx_(char*,char*,char*,int*,dcomplex*,int*,double*,double*,int*,int*,double*,int*,double*,dcomplex*,int*,dcomplex*,int*,double*,int*,int*,int*);
int dstegr_(char*,char*,int*,double*,double*,double*,double*,int*,int*,double*,int*,double*,double*,int*,int*,double*,int*,int*,int*,int*);
int dstedc_(char*,int*,double*,double*,double*,int*,double*,int*,int*,int*,int*);
int dstevx_(char*,char*,int*,double*,double*,double*,double*,int*,int*,double*,int*,double*,double*,int*,double*,int*,int*,int*);
void observed_zheev(char*,char*,int*,dcomplex*,int*,double*,dcomplex*,int*,double*,int*);
void observed_zheevx(char*,char*,char*,int*,dcomplex*,int*,double*,double*,int*,int*,double*,int*,double*,dcomplex*,int*,dcomplex*,int*,double*,int*,int*,int*);
int observed_dstegr(char*,char*,int*,double*,double*,double*,double*,int*,int*,double*,int*,double*,double*,int*,int*,double*,int*,int*,int*,int*);
int observed_dstedc(char*,int*,double*,double*,double*,int*,double*,int*,int*,int*,int*);
int observed_dstevx(char*,char*,int*,double*,double*,double*,double*,int*,int*,double*,int*,double*,double*,int*,double*,int*,int*,int*);
#define malloc observed_malloc
#define exit observed_exit
#define MPI_Finalize observed_finalize
#define zheev_ observed_zheev
#define zheevx_ observed_zheevx
#define dstegr_ observed_dstegr
#define dstedc_ observed_dstedc
#define dstevx_ observed_dstevx
#include "EigenBand_lapack.c"
#undef dstevx_
#undef dstedc_
#undef dstegr_
#undef zheevx_
#undef zheev_
#undef MPI_Finalize
#undef exit
#undef malloc
void observed_zheev(char*j,char*u,int*n,dcomplex*a,int*l,double*w,dcomplex*work,int*lw,double*rw,int*info){
 enter(0,*n,0,0);
 args(0,*j,'-',*u,*n,*l,-999,-999,-999,*lw,-999,0.);
 zheev_(j,u,n,a,l,w,work,lw,rw,info);int actual=*info;if(fault&&call_count==0)*info=fault==1?1:-10;record_call(0,*info,-999,actual);
}
void observed_zheevx(char*j,char*r,char*u,int*n,dcomplex*a,int*l,double*vl,double*vu,int*il,int*iu,double*tol,int*m,double*w,dcomplex*z,int*ld,dcomplex*work,int*lw,double*rw,int*iw,int*failed,int*info){
 enter(1,*n,0,0);
 args(1,*j,*r,*u,*n,*l,*il,*iu,*ld,*lw,-999,*tol);
 zheevx_(j,r,u,n,a,l,vl,vu,il,iu,tol,m,w,z,ld,work,lw,rw,iw,failed,info);
 int actual=*info;if(fault&&call_count==0)*info=fault==1?1:-10;
 record_call(1,*info,*info>=0?*m:-999,actual);
}
int observed_dstegr(char*j,char*r,int*n,double*d,double*e,double*vl,double*vu,int*il,int*iu,double*tol,int*m,double*w,double*z,int*ld,int*support,double*work,int*lw,int*iw,int*liw,int*info){
 enter(2,*n,d,e);
 args(2,*j,*r,'-',*n,-999,*il,*iu,*ld,*lw,*liw,*tol);
 dstegr_(j,r,n,d,e,vl,vu,il,iu,tol,m,w,z,ld,support,work,lw,iw,liw,info);record_call(2,*info,*info>=0?*m:-999,*info);return 0;
}
int observed_dstedc(char*c,int*n,double*d,double*e,double*z,int*ld,double*work,int*lw,int*iw,int*liw,int*info){
 enter(3,*n,d,e);
 args(3,*c,'-','-',*n,-999,-999,-999,*ld,*lw,*liw,0.);
 dstedc_(c,n,d,e,z,ld,work,lw,iw,liw,info);record_call(3,*info,-999,*info);return 0;
}
int observed_dstevx(char*j,char*r,int*n,double*d,double*e,double*vl,double*vu,int*il,int*iu,double*tol,int*m,double*w,double*z,int*ld,double*work,int*iw,int*failed,int*info){
 enter(4,*n,d,e);
 args(4,*j,*r,'-',*n,-999,*il,*iu,*ld,-999,-999,*tol);
 dstevx_(j,r,n,d,e,vl,vu,il,iu,tol,m,w,z,ld,work,iw,failed,info);record_call(4,*info,*info>=0?*m:-999,*info);return 0;
}
static int load(double*p,unsigned char*k,int count){for(int i=0;i<count;i++){char text[32];if(scanf("%31s",text)!=1)return 0;if(strcmp(text,"?")){uint64_t b=strtoull(text,0,16);double value;memcpy(&value,&b,8);p[i]=value;k[i]=1;}}return 1;}
int main(int argc,char**argv){
 _Static_assert(sizeof(int)==4&&sizeof(double)==8&&sizeof(dcomplex)==16,"C32 LP64 complex ABI");
 MPI_Init(&argc,&argv);
 printf("@PROCESS %ld %ld\n",(long)getpid(),(long)getpgrp());fflush(stdout);
 while(scanf("%d%d%d%d%d%d%d%"SCNx64"%d%d%d%d%d",&id,&entry,&order,&selected,&evflag,&dste_flag,&seeded,&seed_bits,&fault,&arena_count,&row_count,&d_count,&e_count)==13){
  if(arena_count<0||row_count<0||d_count<0||e_count<0)return 2;
  arena=malloc((size_t)arena_count*8);known=calloc((size_t)arena_count,1);
  rows=malloc((size_t)row_count*sizeof(*rows));
  for(int i=0;i<row_count;i++){int base,length;if(scanf("%d%d",&base,&length)!=2||base<0||length<0||base>arena_count)return 2;rows[i]=(dcomplex*)(arena+base);}
  int wbase,wlen;if(scanf("%d%d",&wbase,&wlen)!=2||wbase<0||wbase>arena_count||wlen<0)return 2;
  diag=malloc((size_t)d_count*8);off=malloc((size_t)e_count*8);dknown=calloc((size_t)d_count,1);eknown=calloc((size_t)e_count,1);
  if(!load(arena,known,arena_count)||!load(diag,dknown,d_count)||!load(off,eknown,e_count))return 2;
  call_count=0;finalized=0;
  switch(entry){case 0:EigenBand_lapack(rows,arena+wbase,order,selected,evflag);break;case 1:Eigen_HH(rows,arena+wbase,order,selected,evflag);break;case 2:Eigen_zheev(rows,arena+wbase,order);break;case 3:(void)Eigen_zheevx(rows,arena+wbase,order,selected,evflag);break;case 4:lapack_dstegr2(order,selected,diag,off,arena+wbase,rows);break;case 5:lapack_dstedc2(order,diag,off,arena+wbase,rows);break;case 6:lapack_dstevx2(order,selected,diag,off,arena+wbase,rows,evflag);break;default:return 2;}
  emit(0);free(rows);free(arena);free(known);free(diag);free(off);free(dknown);free(eknown);
 }
 if(!finalized)MPI_Finalize();return 0;
}
