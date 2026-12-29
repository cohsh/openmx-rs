/* Independent original-ABI ELPA1 fixture: block-cyclic input, full dense
 * residual/orthogonality checks, padding canaries and per-rank observations.
 * The same object links with the original Fortran and the Rust implementation. */
#include <inttypes.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <mpi.h>
#ifdef PORT_ELPA_WORKER_PROFILE
#include <omp.h>
#endif
typedef struct { double r,i; } port_complex;
extern void solve_evp_real_(int*,int*,double*,int*,double*,double*,int*,int*,int*,int*);
extern void solve_evp_complex_(int*,int*,port_complex*,int*,double*,port_complex*,int*,int*,int*,int*);
#ifdef PORT_ELPA2
extern void elpa_solve_evp_real_2stage_double_impl_(int*,int*,double*,int*,double*,double*,int*,int*,int*,int*,int*,int*);
extern void elpa_solve_evp_complex_2stage_double_impl_(int*,int*,port_complex*,int*,double*,port_complex*,int*,int*,int*,int*,int*,int*);
#endif

#ifdef PORT_ELPA_WORKER_PROFILE
/* Observe the real libgomp teams and external BLAS calls. Numerical arrays,
 * arithmetic and MPI calls are forwarded unchanged. Each slot has one writer
 * and is read only after the original parallel join. */
static int Port_requested_workers,Port_supplied_threads,Port_omp_active;
static uint64_t Port_teams[5][5],Port_blas[4][6],Port_shapes[4][6],Port_scratch;
struct Port_elpa_team {
  void (*Port_function)(void *); void *Port_data;
  int Port_seen[4],Port_actual[4];
  const void *Port_hv[4],*Port_hd[4],*Port_hs[4],*Port_h[4];
};
static _Thread_local struct Port_elpa_team *Port_current_team;
static void Port_require(int Port_condition) {
  if(!Port_condition)MPI_Abort(MPI_COMM_WORLD,110);
}
static void Port_elpa_worker(void *Port_raw) {
  struct Port_elpa_team *Port_team=Port_raw,*Port_parent=Port_current_team;
  int OMPID=omp_get_thread_num(),Nthrds=omp_get_num_threads();
  Port_require(OMPID>=0&&OMPID<4&&Nthrds>=1&&Nthrds<=4&&omp_get_level()==1);
  Port_team->Port_seen[OMPID]++;
  Port_team->Port_actual[OMPID]=Nthrds;
  Port_current_team=Port_team;
  Port_team->Port_function(Port_team->Port_data);
  Port_current_team=Port_parent;
}
extern void __real_GOMP_parallel(void (*)(void *),void *,unsigned,unsigned);
void __wrap_GOMP_parallel(void (*Port_function)(void *),void *Port_data,unsigned Port_threads,unsigned Port_flags) {
  if(!Port_omp_active) {
    __real_GOMP_parallel(Port_function,Port_data,Port_threads,Port_flags);return;
  }
  Port_require(Port_threads<=4&&Port_flags==0);
  struct Port_elpa_team Port_team={.Port_function=Port_function,.Port_data=Port_data};
  __real_GOMP_parallel(Port_elpa_worker,&Port_team,Port_threads,Port_flags);
  int Nthrds=Port_threads?(int)Port_threads:Port_requested_workers;
  Port_require(Nthrds>=1&&Nthrds<=4);
  for(int OMPID=0;OMPID<4;OMPID++) {
    Port_require(Port_team.Port_seen[OMPID]==(OMPID<Nthrds));
    if(OMPID<Nthrds)Port_require(Port_team.Port_actual[OMPID]==Nthrds);
    const void *Port_private[]={Port_team.Port_hv[OMPID],Port_team.Port_hd[OMPID],Port_team.Port_hs[OMPID],Port_team.Port_h[OMPID]};
    for(int Port_k=0;Port_k<4;Port_k++)if(Port_private[Port_k]) {
      Port_scratch++;
      for(int Port_other=OMPID+1;Port_other<4;Port_other++) {
        const void *Port_roots[]={Port_team.Port_hv[Port_other],Port_team.Port_hd[Port_other],Port_team.Port_hs[Port_other],Port_team.Port_h[Port_other]};
        for(int Port_l=0;Port_l<4;Port_l++)if(Port_roots[Port_l])Port_require(Port_private[Port_k]!=Port_roots[Port_l]);
      }
    }
  }
  Port_teams[Port_threads][Nthrds]++;
}
static void Port_blas_call(int Port_kind,char Port_a,char Port_b,int Port_m,int Port_n,int Port_k,int Port_lda) {
  if(!Port_omp_active||!omp_get_level())return;
  int OMPID=omp_get_thread_num();Port_require(OMPID>=0&&OMPID<4&&Port_current_team);
  Port_blas[OMPID][Port_kind]++;
  const uint64_t Port_fields[]={(unsigned char)Port_a,(unsigned char)Port_b,(uint32_t)Port_m,(uint32_t)Port_n,(uint32_t)Port_k,(uint32_t)Port_lda};
  for(int Port_i=0;Port_i<6;Port_i++)Port_shapes[OMPID][Port_kind]=
    (Port_shapes[OMPID][Port_kind]^Port_fields[Port_i])*UINT64_C(1099511628211);
}
/* SYMV/HEMV appear in the worker pipeline, where hv/hd and GEMV's hs/h
 * are the original private arrays. No pointer address enters the comparison. */
#define PORT_ELPA_MV(Port_name,Port_type,Port_kind) \
extern void __real_##Port_name(const char*,const int*,const Port_type*,const Port_type*,const int*,const Port_type*,const int*,const Port_type*,Port_type*,const int*,size_t); \
void __wrap_##Port_name(const char*u,const int*n,const Port_type*alpha,const Port_type*a,const int*lda,const Port_type*x,const int*incx,const Port_type*beta,Port_type*y,const int*incy,size_t len) { \
  Port_blas_call(Port_kind,*u,0,*n,*n,0,*lda); \
  if(Port_omp_active&&Port_current_team) {int OMPID=omp_get_thread_num(); \
    Port_current_team->Port_hv[OMPID]=x;Port_current_team->Port_hd[OMPID]=y;} \
  __real_##Port_name(u,n,alpha,a,lda,x,incx,beta,y,incy,len); \
}
PORT_ELPA_MV(dsymv_,double,0)
PORT_ELPA_MV(zhemv_,port_complex,1)
#undef PORT_ELPA_MV
#define PORT_ELPA_GEMV(Port_name,Port_type,Port_kind) \
extern void __real_##Port_name(const char*,const int*,const int*,const Port_type*,const Port_type*,const int*,const Port_type*,const int*,const Port_type*,Port_type*,const int*,size_t); \
void __wrap_##Port_name(const char*t,const int*m,const int*n,const Port_type*alpha,const Port_type*a,const int*lda,const Port_type*x,const int*incx,const Port_type*beta,Port_type*y,const int*incy,size_t len) { \
  Port_blas_call(Port_kind,*t,0,*m,*n,0,*lda); \
  if(Port_omp_active&&Port_current_team) {int OMPID=omp_get_thread_num(); \
    if(*t=='N')Port_current_team->Port_hs[OMPID]=y;else Port_current_team->Port_h[OMPID]=y-1;} \
  __real_##Port_name(t,m,n,alpha,a,lda,x,incx,beta,y,incy,len); \
}
PORT_ELPA_GEMV(dgemv_,double,2)
PORT_ELPA_GEMV(zgemv_,port_complex,3)
#undef PORT_ELPA_GEMV
/* GEMM uses the existing OpenMX C declaration (the Rust caller also uses
 * these 13 arguments); do not read nonexistent trailing Rust arguments. */
#define PORT_ELPA_GEMM(Port_name,Port_type,Port_kind) \
extern void __real_##Port_name(const char*,const char*,const int*,const int*,const int*,const Port_type*,const Port_type*,const int*,const Port_type*,const int*,const Port_type*,Port_type*,const int*); \
void __wrap_##Port_name(const char*ta,const char*tb,const int*m,const int*n,const int*k,const Port_type*alpha,const Port_type*a,const int*lda,const Port_type*b,const int*ldb,const Port_type*beta,Port_type*c,const int*ldc) { \
  Port_blas_call(Port_kind,*ta,*tb,*m,*n,*k,*lda); \
  __real_##Port_name(ta,tb,m,n,k,alpha,a,lda,b,ldb,beta,c,ldc); \
}
PORT_ELPA_GEMM(dgemm_,double,4)
PORT_ELPA_GEMM(zgemm_,port_complex,5)
#undef PORT_ELPA_GEMM
static void Port_worker_start(void) {
  memset(Port_teams,0,sizeof Port_teams);memset(Port_blas,0,sizeof Port_blas);
  memset(Port_shapes,0,sizeof Port_shapes);Port_scratch=0;Port_omp_active=1;
}
static void Port_worker_end(FILE *stream,int na,int complex) {
  Port_omp_active=0;
  fprintf(stream,"WORKERS %d %d %d %d %" PRIu64 "\n",na,complex,Port_requested_workers,Port_supplied_threads,Port_scratch);
  for(int Port_req=0;Port_req<=4;Port_req++)for(int Port_n=1;Port_n<=4;Port_n++)
    if(Port_teams[Port_req][Port_n])fprintf(stream,"TEAM %d %d %" PRIu64 "\n",Port_req,Port_n,Port_teams[Port_req][Port_n]);
  for(int OMPID=0;OMPID<Port_requested_workers;OMPID++)for(int Port_k=0;Port_k<6;Port_k++)
    fprintf(stream,"BLAS %d %d %" PRIu64 " %016" PRIx64 "\n",OMPID,Port_k,Port_blas[OMPID][Port_k],Port_shapes[OMPID][Port_k]);
}
#endif

static port_complex port_input(int i,int j,int na,int kind,int complex) {
  int r=i>j?i:j,c=i>j?j:i;
  if(kind==2)return (port_complex){0.0,0.0};
  if(kind==1)return (port_complex){r==c?(r%3-1)*1.0:0.0,0.0};
  port_complex x=r==c?(port_complex){1.0+r*0.27,0.0}:
    (port_complex){sin((r+1)*(c+1)*0.173)/(na+1),complex?cos((r+2)*(c+1)*0.091)/(na+3):0.0};
  if(i<j)x.i=-x.i;
  return x;
}
static int port_local(int global,int block,int coord,int size) {
  return global/block%size==coord?global/(block*size)*block+global%block:-1;
}
static int port_count(int na,int block,int coord,int size) {
  int n=0;for(int i=0;i<na;i++)if(port_local(i,block,coord,size)>=0)n++;return n;
}
static void port_value(FILE *stream,double x) {
  uint64_t u;if(!isfinite(x))MPI_Abort(MPI_COMM_WORLD,96);
  memcpy(&u,&x,8);fprintf(stream,"%016" PRIx64 "\n",u);
}
static void port_case(FILE *stream,MPI_Comm comm,int rows,int cols,int row,int col,
                      int na,int nev,int block,int pad,int kind,int complex) {
  int nr=port_count(na,block,row,rows),nc=port_count(na,block,col,cols);
  int lda=nr+pad,ldq=lda,parts=complex?2:1;  /* 0 without a row and without padding, as OpenMX passes it */
  size_t slots=(size_t)lda*(nc?nc:1),count=slots*parts;
  double *a=malloc(count*sizeof(double)),*q=malloc(count*sizeof(double)),*ev=malloc(na*sizeof(double));
  double *owned=calloc((size_t)parts*na*nev,sizeof(double)),*global=calloc((size_t)parts*na*nev,sizeof(double));
  if(!a||!q||!ev||!owned||!global)MPI_Abort(MPI_COMM_WORLD,97);
  for(size_t k=0;k<count;k++)a[k]=q[k]=3.625;
  for(int j=0;j<na;j++) {
    int lc=port_local(j,block,col,cols);if(lc<0)continue;
    for(int i=0;i<na;i++) {
      int lr=port_local(i,block,row,rows);if(lr<0)continue;
      port_complex x=port_input(i,j,na,kind,complex);
      a[parts*(lr+lc*lda)]=x.r;
      if(complex)a[parts*(lr+lc*lda)+1]=x.i;
    }
  }
  for(int i=0;i<na;i++)ev[i]=3.625;
  MPI_Comm cr,cc;MPI_Comm_split(comm,col,row,&cr);MPI_Comm_split(comm,row,col,&cc);
  int fr=MPI_Comm_c2f(cr),fc=MPI_Comm_c2f(cc);
#ifdef PORT_ELPA2
  int fa=MPI_Comm_c2f(comm);
#ifdef PORT_ELPA_WORKER_PROFILE
  Port_worker_start();
#endif
  if(complex)elpa_solve_evp_complex_2stage_double_impl_(&na,&nev,(port_complex*)a,&lda,ev,(port_complex*)q,&ldq,&block,&nc,&fr,&fc,&fa);
  else elpa_solve_evp_real_2stage_double_impl_(&na,&nev,a,&lda,ev,q,&ldq,&block,&nc,&fr,&fc,&fa);
#ifdef PORT_ELPA_WORKER_PROFILE
  Port_worker_end(stream,na,complex);
#endif
#else
  if(complex)solve_evp_complex_(&na,&nev,(port_complex*)a,&lda,ev,(port_complex*)q,&ldq,&block,&fr,&fc);
  else solve_evp_real_(&na,&nev,a,&lda,ev,q,&ldq,&block,&fr,&fc);
#endif
  MPI_Comm_free(&cr);MPI_Comm_free(&cc);
  for(int j=0;j<nc;j++)for(int i=nr;i<lda;i++)for(int p=0;p<parts;p++)
    if(q[parts*(i+j*lda)+p]!=3.625)MPI_Abort(MPI_COMM_WORLD,98);
  for(int j=0;j<nev;j++) {
    int lc=port_local(j,block,col,cols);if(lc<0)continue;
    for(int i=0;i<na;i++) {
      int lr=port_local(i,block,row,rows);if(lr<0)continue;
      for(int p=0;p<parts;p++)owned[parts*(i+j*na)+p]=q[parts*(lr+lc*lda)+p];
    }
  }
  MPI_Allreduce(owned,global,parts*na*nev,MPI_DOUBLE,MPI_SUM,comm);
  double scale=1.0;
  for(int i=0;i<na;i++)for(int j=0;j<na;j++) {
    port_complex x=port_input(i,j,na,kind,complex);double m=hypot(x.r,x.i);if(m>scale)scale=m;
  }
  for(int k=0;k<nev;k++) {
    if(!isfinite(ev[k])||(k&&ev[k]<ev[k-1]))MPI_Abort(MPI_COMM_WORLD,99);
    for(int i=0;i<na;i++) {
      double rr=0.0,ri=0.0;
      for(int j=0;j<na;j++) {
        port_complex b=port_input(i,j,na,kind,complex);
        double vr=global[parts*(j+k*na)],vi=complex?global[parts*(j+k*na)+1]:0.0;
        rr+=b.r*vr-b.i*vi;ri+=b.r*vi+b.i*vr;
      }
      rr-=ev[k]*global[parts*(i+k*na)];if(complex)ri-=ev[k]*global[parts*(i+k*na)+1];
      if(!isfinite(rr)||!isfinite(ri)||hypot(rr,ri)>1e-12*scale*na) {
        fprintf(stderr,"residual n=%d nev=%d block=%d kind=%d complex=%d row=%d col=%d i=%d k=%d %.17g\n",
                na,nev,block,kind,complex,row,col,i,k,hypot(rr,ri));MPI_Abort(MPI_COMM_WORLD,100);
      }
    }
    for(int l=0;l<nev;l++) {
      double dr=0.0,di=0.0;
      for(int i=0;i<na;i++) {
        double ur=global[parts*(i+k*na)],vr=global[parts*(i+l*na)];
        double ui=complex?global[parts*(i+k*na)+1]:0.0,vi=complex?global[parts*(i+l*na)+1]:0.0;
        dr+=ur*vr+ui*vi;di+=ur*vi-ui*vr;
      }
      if(!isfinite(dr)||!isfinite(di)||hypot(dr-(k==l),di)>1e-12*na)MPI_Abort(MPI_COMM_WORLD,101);
    }
  }
  fprintf(stream,"CASE %d %d %d %d %d %d %d %d %d %zu\n",na,nev,block,pad,kind,complex,row,col,nr,(size_t)na+2*count);
  for(int i=0;i<na;i++)port_value(stream,ev[i]);
  for(size_t i=0;i<count;i++)port_value(stream,q[i]);
  for(size_t i=0;i<count;i++)port_value(stream,a[i]);
  free(a);free(q);free(ev);free(owned);free(global);
}
int Port_elpa2_fixture(void) {
  int supplied,rank,size;
#ifdef PORT_ELPA_WORKER_PROFILE
  MPI_Init_thread(NULL,NULL,MPI_THREAD_MULTIPLE,&supplied);
  Port_supplied_threads=supplied;Port_requested_workers=omp_get_max_threads();
  Port_require(supplied>=MPI_THREAD_MULTIPLE&&Port_requested_workers>=1&&Port_requested_workers<=4);
  Port_require(!omp_get_dynamic());
#else
  MPI_Init_thread(NULL,NULL,MPI_THREAD_FUNNELED,&supplied);
#endif
  MPI_Comm_rank(MPI_COMM_WORLD,&rank);MPI_Comm_size(MPI_COMM_WORLD,&size);
  const char *path=getenv("OPENMX_ELPA_STATE"),*r=getenv("OPENMX_ELPA_ROWS");
  if(!path||!r||supplied<MPI_THREAD_FUNNELED)MPI_Abort(MPI_COMM_WORLD,102);
  int rows=atoi(r),cols=rows>0?size/rows:0;
  if(rows<1||cols<1||rows*cols!=size)MPI_Abort(MPI_COMM_WORLD,103);
  MPI_Comm comm;MPI_Comm_split(MPI_COMM_WORLD,0,getenv("OPENMX_ELPA_REVERSE")?size-1-rank:rank,&comm);
  int coord;MPI_Comm_rank(comm,&coord);int row=coord/cols,col=coord%cols;
  char *name=malloc(strlen(path)+40);if(!name)MPI_Abort(MPI_COMM_WORLD,104);
  sprintf(name,"%s.rank%d",path,rank);FILE *stream=fopen(name,"w");free(name);
  if(!stream)MPI_Abort(MPI_COMM_WORLD,105);
  fprintf(stream,"GRID %d %d %d %d %d\n",rows,cols,rank,row,col);
#ifdef PORT_ELPA_WORKER_PROFILE
  int cases=0;
  for(int complex=0;complex<2;complex++) {
    /* Small full, repeated-spectrum and sparse-worker/partial states. */
    port_case(stream,comm,rows,cols,row,col,5,5,1,3,0,complex);cases++;
    port_case(stream,comm,rows,cols,row,col,16,3,4,0,1,complex);cases++;
    int nbw=complex?32:64;
    port_case(stream,comm,rows,cols,row,col,nbw+2,1,4,3,0,complex);cases++;
    /* Eight band blocks per rank reach the original 1/2/4-worker pipeline.
     * Two columns in the last block avoid the known singleton-band defect. */
    int na=nbw*(8*size-1)+2;
    port_case(stream,comm,rows,cols,row,col,na,7,4,3,0,complex);cases++;
  }
#else
#ifdef PORT_ELPA2
  /* Reuse the serial ELPA2 fixture's known original-protocol exclusion:
   * na=k*nbw+1 sends the last block's Householder vector with no receive.
   * Sizes 34,66,130 exercise several bands without leaving that singleton.
   * Keep the original defect explicit; do not repair the reference here. */
  const int sizes[]={5,16,34,66,130},blocks[]={1,4,16};
#else
  const int sizes[]={5,16,33,65,129},blocks[]={1,4,16};
#endif
  int cases=0;
  int pilot=getenv("OPENMX_ELPA_PILOT")!=NULL;
  for(size_t ni=0;ni<sizeof(sizes)/sizeof(*sizes);ni++) {
    int na=sizes[ni];
#ifndef PORT_ELPA2
    if(pilot&&na!=16&&na!=65)continue;
#endif
    for(size_t bi=0;bi<sizeof(blocks)/sizeof(*blocks);bi++) {
      int block=blocks[bi],valid=1;
#ifdef PORT_ELPA2
      if(pilot&&block!=4)continue;
#endif
      for(int c=0;c<cols;c++)if(!port_count(na,block,c,cols))valid=0;
      if(!valid)continue; /* The original rejects any zero-width processor column. */
      for(int pad=0;pad<=3;pad+=3)for(int kind=0;kind<3;kind++)for(int partial=0;partial<3;partial++) {
#ifdef PORT_ELPA2
        if(pilot&&(pad!=3||kind!=0||partial==2))continue;
#endif
        int nev=partial==0?na:partial==1?na/2+1:na-1;
        for(int complex=0;complex<2;complex++) {
          port_case(stream,comm,rows,cols,row,col,na,nev,block,pad,kind,complex);cases++;
        }
      }
    }
  }
#endif
  fprintf(stream,"END %d\n",cases);fclose(stream);MPI_Comm_free(&comm);MPI_Finalize();return 0;
}
#ifdef PORT_C_MAIN
int main(void) {return Port_elpa2_fixture();}
#endif
