/* Test-only input/model/observation. No OpenMX or ELPA solver is supplied. */
#include <math.h>
#include <stdint.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <mpi.h>
typedef struct {double r,i;} port_complex; /* Fortran complex(kind=8) layout */
extern void elpa_solve_evp_real_2stage_double_impl_(int*,int*,double*,int*,double*,double*,int*,int*,int*,int*,int*,int*);
extern void elpa_solve_evp_complex_2stage_double_impl_(int*,int*,port_complex*,int*,double*,port_complex*,int*,int*,int*,int*,int*,int*);
/* The ELPA1 drivers of OpenMX (source/solve_evp_real.f90, solve_evp_complex.f90). */
extern void solve_evp_real_(int*,int*,double*,int*,double*,double*,int*,int*,int*,int*);
extern void solve_evp_complex_(int*,int*,port_complex*,int*,double*,port_complex*,int*,int*,int*,int*);
static void port_value(double x) {uint64_t u;memcpy(&u,&x,8);printf("%016" PRIx64 "\n",u);}
/* One Hermitian case; raw prints the eigenvectors instead of the projector. */
static void port_complex_case(int comm,int na,int nev,int nblk,int pad,int kind,int partial,int raw,int elpa1) {
  int lda=na+pad, ldq=lda, matrixCols=na;
  port_complex *a=malloc(sizeof(port_complex)*lda*na),*before=malloc(sizeof(port_complex)*lda*na);
  port_complex *q=malloc(sizeof(port_complex)*ldq*na);
  double *ev=malloc(sizeof(double)*na);
  if(!a||!before||!q||!ev) abort();
  for(int j=0;j<na;j++)for(int i=0;i<lda;i++) {
    port_complex x={3.625,3.625};
    if(i<na) {
      int r=i>j?i:j, c=i>j?j:i; /* value of the lower element (r,c); upper = conjugate */
      if(kind==0)x=(r==c)?(port_complex){1.0+r*0.27,0.0}:(port_complex){sin((r+1)*(c+1)*0.173)/(na+1),cos((r+2)*(c+1)*0.091)/(na+3)};
      else if(kind==1)x=(r==c)?(port_complex){((r%2)?-0.7:0.8)*(r+1),0.0}:(port_complex){cos((r+c+2)*0.113)/(na+2),sin((r-c)*0.37)/(na+2)};
      else if(kind==2)x=(port_complex){(r==c)?(r%3-1)*1.0:0.0,0.0};
      else x=(port_complex){0.0,0.0};
      if(i<j)x.i=-x.i;
    }
    a[i+j*lda]=before[i+j*lda]=x;q[i+j*ldq]=(port_complex){3.625,3.625};
  }
  for(int i=0;i<na;i++)ev[i]=3.625;
  /* ELPA1 overwrites a with its Householder vectors, ELPA2 with its band
     reduction once n exceeds one band block; the final a is observed below. */
  if(elpa1)solve_evp_complex_(&na,&nev,a,&lda,ev,q,&ldq,&nblk,&comm,&comm);
  else elpa_solve_evp_complex_2stage_double_impl_(&na,&nev,a,&lda,ev,q,&ldq,&nblk,&matrixCols,&comm,&comm,&comm);
  double scale=1.0;
  for(int j=0;j<na;j++)for(int i=0;i<na;i++){double m=hypot(before[i+j*lda].r,before[i+j*lda].i);if(m>scale)scale=m;}
  for(int k=0;k<nev;k++) {
    if(!isfinite(ev[k])||(k&&ev[k]<ev[k-1]))abort();
    for(int i=0;i<na;i++) {
      double rr=0.0,ri=0.0;
      for(int j=0;j<na;j++){port_complex b=before[i+j*lda],v=q[j+k*ldq];rr+=b.r*v.r-b.i*v.i;ri+=b.r*v.i+b.i*v.r;}
      rr-=ev[k]*q[i+k*ldq].r;ri-=ev[k]*q[i+k*ldq].i;
      if(!isfinite(rr)||!isfinite(ri)||hypot(rr,ri)>1e-12*scale*na) {
        fprintf(stderr,"complex residual n=%d block=%d kind=%d partial=%d i=%d k=%d: %.17g\n",na,nblk,kind,partial,i,k,hypot(rr,ri));MPI_Abort(MPI_COMM_WORLD,94);
      }
    }
    for(int l=0;l<nev;l++) {
      double dr=0.0,di=0.0;
      for(int i=0;i<na;i++){port_complex u=q[i+k*ldq],v=q[i+l*ldq];dr+=u.r*v.r+u.i*v.i;di+=u.r*v.i-u.i*v.r;}
      if(!isfinite(dr)||!isfinite(di)||hypot(dr-(k==l),di)>1e-12*na)MPI_Abort(MPI_COMM_WORLD,95);
    }
  }
  for(int j=0;j<na;j++)for(int i=na;i<ldq;i++)if(q[i+j*ldq].r!=3.625||q[i+j*ldq].i!=3.625)abort();
  printf("%s %d %d %d %d %d %d\n",elpa1?"EZCASE":raw?"QZCASE":"ZCASE",na,nev,nblk,pad,kind,partial);
  for(int i=0;i<na;i++)port_value(ev[i]);
  if(raw) {
    /* The requested eigenvectors themselves, phases included. */
    for(int k=0;k<nev;k++)for(int i=0;i<na;i++){port_value(q[i+k*ldq].r);port_value(q[i+k*ldq].i);}
  } else
  /* Projector sum_k q_ik conj(q_jk): independent of each eigenvector's phase. */
  for(int j=0;j<na;j++)for(int i=0;i<na;i++) {
    double pr=0.0,pi=0.0;
    for(int k=0;k<nev;k++){port_complex u=q[i+k*ldq],v=q[j+k*ldq];pr+=u.r*v.r+u.i*v.i;pi+=u.i*v.r-u.r*v.i;}
    port_value(pr);port_value(pi);
  }
  /* The overwritten input, padding included. */
  for(int k=0;k<lda*na;k++){port_value(a[k].r);port_value(a[k].i);}
  free(a);free(before);free(q);free(ev);
}
/* Hermitian inputs; the same sizes, blocks, padding and partial spectra as the real cases. */
static int port_complex_cases(int comm) {
  const int ns[]={1,2,3,5,8,12,16,24,32};
  const int blocks[]={1,4,8};
  int cases=0;
  for(size_t ni=0;ni<sizeof(ns)/sizeof(ns[0]);ni++)
  for(size_t bi=0;bi<sizeof(blocks)/sizeof(blocks[0]);bi++)
  for(int pad=0;pad<=3;pad+=3)
  for(int kind=0;kind<4;kind++)
  for(int partial=0;partial<2;partial++) {
    port_complex_case(comm,ns[ni],partial?ns[ni]/2+1:ns[ni],blocks[bi],pad,kind,partial,0,0);cases++;
  }
  return cases;
}
/* One real case: input kind, padding and requested spectrum; prints CASE and
   the projector, or QCASE and the eigenvectors themselves (signs included). */
static void port_real_case(int comm,int na,int nev,int nblk,int pad,int kind,int partial,int raw,int elpa1) {
  int lda=na+pad, ldq=lda, matrixCols=na;
  double *a=malloc(sizeof(double)*lda*na),*before=malloc(sizeof(double)*lda*na);
  double *q=malloc(sizeof(double)*ldq*na),*ev=malloc(sizeof(double)*na);
  if(!a||!before||!q||!ev) abort();
  for(int j=0;j<na;j++)for(int i=0;i<lda;i++) {
    double x;
    if(i>=na)x=3.625;
    else if(kind==0)x=(i==j)?1.0+i*0.27:sin((i+1)*(j+1)*0.173)/(na+1);
    else if(kind==1)x=(i==j)?((i%2)?-0.7:0.8)*(i+1):cos((i+j+2)*0.113)/(na+2);
    else if(kind==2)x=(i==j)?(i%3-1)*1.0:0.0;
    else x=0.0;
    a[i+j*lda]=before[i+j*lda]=x;q[i+j*ldq]=3.625;
  }
  for(int i=0;i<na;i++)ev[i]=3.625;
  /* As for the complex case, the final a is observed below. */
  if(elpa1)solve_evp_real_(&na,&nev,a,&lda,ev,q,&ldq,&nblk,&comm,&comm);
  else elpa_solve_evp_real_2stage_double_impl_(&na,&nev,a,&lda,ev,q,&ldq,&nblk,&matrixCols,&comm,&comm,&comm);
  double scale=1.0;
  for(int j=0;j<na;j++)for(int i=0;i<na;i++)if(fabs(before[i+j*lda])>scale)scale=fabs(before[i+j*lda]);
  for(int k=0;k<nev;k++) {
    if(!isfinite(ev[k])||(k&&ev[k]<ev[k-1]))abort();
    for(int i=0;i<na;i++) {
      double r=0.0;for(int j=0;j<na;j++)r+=before[i+j*lda]*q[j+k*ldq];
      r-=ev[k]*q[i+k*ldq];
      if(!isfinite(r)||fabs(r)>1e-12*scale*na) {
        fprintf(stderr,"residual n=%d block=%d kind=%d partial=%d i=%d k=%d: %.17g\n",na,nblk,kind,partial,i,k,r);MPI_Abort(MPI_COMM_WORLD,92);
      }
    }
    for(int l=0;l<nev;l++) {
      double dot=0.0;for(int i=0;i<na;i++)dot+=q[i+k*ldq]*q[i+l*ldq];
      if(!isfinite(dot)||fabs(dot-(k==l))>1e-12*na)MPI_Abort(MPI_COMM_WORLD,93);
    }
  }
  for(int j=0;j<na;j++)for(int i=na;i<ldq;i++)if(q[i+j*ldq]!=3.625)abort();
  printf("%s %d %d %d %d %d %d\n",elpa1?"ECASE":raw?"QCASE":"CASE",na,nev,nblk,pad,kind,partial);
  for(int i=0;i<na;i++)port_value(ev[i]);
  if(raw) {
    for(int k=0;k<nev;k++)for(int i=0;i<na;i++)port_value(q[i+k*ldq]);
  } else
  for(int j=0;j<na;j++)for(int i=0;i<na;i++) {
    double p=0.0;for(int k=0;k<nev;k++)p+=q[i+k*ldq]*q[j+k*ldq];port_value(p);
  }
  for(int k=0;k<lda*na;k++)port_value(a[k]);
  free(a);free(before);free(q);free(ev);
}
int Port_elpa2_fixture(void) {
  MPI_Init(NULL,NULL);
  int comm=MPI_Comm_c2f(MPI_COMM_WORLD), rank, size;
  MPI_Comm_rank(MPI_COMM_WORLD,&rank);MPI_Comm_size(MPI_COMM_WORLD,&size);
  if(rank!=0||size!=1) MPI_Abort(MPI_COMM_WORLD,91);
  const int ns[]={1,2,3,5,8,12,16,24,32};
  const int blocks[]={1,4,8};
  int cases=0;
  for(size_t ni=0;ni<sizeof(ns)/sizeof(ns[0]);ni++)
  for(size_t bi=0;bi<sizeof(blocks)/sizeof(blocks[0]);bi++)
  for(int pad=0;pad<=3;pad+=3)
  for(int kind=0;kind<4;kind++)
  for(int partial=0;partial<2;partial++) {
    port_real_case(comm,ns[ni],partial?ns[ni]/2+1:ns[ni],blocks[bi],pad,kind,partial,0,0);cases++;
  }
  /* One band block (nbw=64): the two-part tridiagonal subdivision (nev<na, na>32)
     and several eigenvector stripes (nev>48). partial: 0 all, 1 na/2+1, 2 na-1. */
  const int ms[]={33,40,47,52,64};
  const int mblocks[]={4,8,16,32};
  for(size_t ni=0;ni<sizeof(ms)/sizeof(ms[0]);ni++)
  for(size_t bi=0;bi<sizeof(mblocks)/sizeof(mblocks[0]);bi++)
  for(int pad=0;pad<=3;pad+=3)
  for(int kind=0;kind<4;kind++)
  for(int partial=0;partial<3;partial++) {
    int na=ms[ni];
    port_real_case(comm,na,partial==0?na:(partial==1?na/2+1:na-1),mblocks[bi],pad,kind,partial,0,0);cases++;
  }
  cases+=port_complex_cases(comm);
  /* Several band blocks (real nbw=(63/nblk+1)*nblk, complex nbw=(31/nblk+1)*nblk),
     with the OpenMX block sizes (128 halved until it fits n) among them; the
     eigenvectors themselves are observed. partial: 0 all, 1 na/2+1, 2 na-1. */
  /* No size here leaves a last band block of one column (na = k*nbw+1): there the
     original sends that block's single Householder vector to itself with no
     matching receive. Above Open MPI's 1024-byte self eager limit (nbw=128) its
     MPI_Waitall never returns; below it the stale message is matched by a later
     call with another size, whose own send then never completes. */
  const int rpairs[][2]={{66,4},{70,32},{66,64},{100,16},{100,64},{130,32},{130,128},{200,64},{200,128}};
  const int zpairs[][2]={{34,4},{40,32},{52,32},{64,8},{66,64},{100,32},{100,64},{130,128}};
  for(size_t pi=0;pi<sizeof(rpairs)/sizeof(rpairs[0]);pi++)
  for(int pad=0;pad<=3;pad+=3)
  for(int kind=0;kind<4;kind++)
  for(int partial=0;partial<3;partial++) {
    int na=rpairs[pi][0];
    port_real_case(comm,na,partial==0?na:(partial==1?na/2+1:na-1),rpairs[pi][1],pad,kind,partial,1,0);cases++;
  }
  for(size_t pi=0;pi<sizeof(zpairs)/sizeof(zpairs[0]);pi++)
  for(int pad=0;pad<=3;pad+=3)
  for(int kind=0;kind<4;kind++)
  for(int partial=0;partial<3;partial++) {
    int na=zpairs[pi][0];
    port_complex_case(comm,na,partial==0?na:(partial==1?na/2+1:na-1),zpairs[pi][1],pad,kind,partial,1,0);cases++;
  }
  /* Large matrices with the OpenMX block size 128. */
  for(int kind=0;kind<2;kind++)
  for(int partial=0;partial<2;partial++) {
    port_real_case(comm,600,partial?301:600,128,0,kind,partial,1,0);cases++;
    port_complex_case(comm,500,partial?251:500,128,0,kind,partial,1,0);cases++;
  }
  /* ELPA1 (OpenMX's solve_evp_real/solve_evp_complex): small and divided
     tridiagonal problems, the OpenMX block size (128 halved until it fits n)
     and 4; eigenvectors observed. partial: 0 all, 1 na/2+1, 2 na-1. */
  const int ens[]={1,2,3,5,8,16,33,40,52,64,65,100,129,200};
  for(size_t ni=0;ni<sizeof(ens)/sizeof(ens[0]);ni++) {
    int na=ens[ni], omx=128;
    while(omx>na&&omx>1)omx/=2;
    const int eblocks[]={omx,4};
    for(int bi=0;bi<(omx==4?1:2);bi++)
    for(int pad=0;pad<=(na<100?3:0);pad+=3)
    for(int kind=0;kind<4;kind++)
    for(int partial=0;partial<(na>32?3:2);partial++) {
      int nev=partial==0?na:(partial==1?na/2+1:na-1);
      port_real_case(comm,na,nev,eblocks[bi],pad,kind,partial,1,1);cases++;
      /* For na=1 the original complex tridiag_complex stores a(1,1)=1 before
         d(1)=a(1,1), so its eigenvalue is 1 whatever the matrix: not modelled. */
      if(na>1){port_complex_case(comm,na,nev,eblocks[bi],pad,kind,partial,1,1);cases++;}
    }
  }
  for(int kind=0;kind<2;kind++)
  for(int partial=0;partial<2;partial++) {
    port_real_case(comm,600,partial?301:600,128,0,kind,partial,1,1);cases++;
    port_complex_case(comm,500,partial?251:500,128,0,kind,partial,1,1);cases++;
  }
  printf("END %d\n",cases);MPI_Finalize();return 0;
}
#ifdef PORT_C_MAIN
int main(void) {return Port_elpa2_fixture();}
#endif
