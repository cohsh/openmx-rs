/* Whole unchanged Set_OLP_Kin, one MPI rank / one OpenMP thread.
 * T. Ozaki / A. M. Ito, GNU GPL. The common rnd body and libc rand run;
 * wrappers only record their integer and floating results. */
#include <inttypes.h>
#include <stdint.h>
#include <omp.h>
#include "SetPara_DFT.c"

typedef struct {
  int id,l0,l1,intervals,norm_count,norm_capacity,value_capacity;
  int basis0,basis1,ac0,mc0,ac1,mc1,scratch_l,scratch_m,neighbors,rows,columns;
  unsigned seed;
  double maximum_k,coordinates[9],*norm,****rf;
  int *basis[2];
  double *****s,*****k,*****angular;
  int returned;
} Case;
static Case *current;
static int *random_integers;
static double *random_values,*random_widths;
static size_t random_count,random_capacity,integer_count;
static const uint64_t marker=UINT64_C(0x40b123456789abcd);

static void reserve_random(void){
  if(integer_count>=random_capacity){
    random_capacity=random_capacity?2*random_capacity:64;
    random_integers=realloc(random_integers,random_capacity*sizeof(int));
    random_values=realloc(random_values,random_capacity*sizeof(double));
    random_widths=realloc(random_widths,random_capacity*sizeof(double));
    if(!random_integers||!random_values||!random_widths)_Exit(2);
  }
}
int oracle_rand(void){int v=rand();reserve_random();random_integers[integer_count++]=v;return v;}
double reference_rnd(double);
double rnd(double width){
  double v=reference_rnd(width);
  if(integer_count!=random_count+1)_Exit(2);
  random_values[random_count]=v;random_widths[random_count++]=width;return v;
}
static double number(void){uint64_t b;double v;if(scanf("%" SCNx64,&b)!=1)exit(2);memcpy(&v,&b,8);return v;}
static void emit(double v){uint64_t b;memcpy(&b,&v,8);printf(" %016" PRIx64,b);}
static double sentinel(size_t n){uint64_t b=marker+17*n;double v;memcpy(&v,&b,8);return v;}
static double *****matrix(int components,int rows,int columns,size_t *counter){
  double *****a=calloc((size_t)components,sizeof(double****));
  for(int d=0;d<components;d++){
    a[d]=calloc(2,sizeof(double***));
    for(int mc=0;mc<2;mc++){
      a[d][mc]=calloc(3,sizeof(double**));
      for(int h=0;h<3;h++){
        a[d][mc][h]=calloc((size_t)rows,sizeof(double*));
        for(int i=0;i<rows;i++){
          a[d][mc][h][i]=calloc((size_t)columns,sizeof(double));
          for(int j=0;j<columns;j++)a[d][mc][h][i][j]=sentinel((*counter)++);
        }
      }
    }
  }
  return a;
}
static void free_matrix(double *****a,int components,int rows){
  for(int d=0;d<components;d++){
    for(int mc=0;mc<2;mc++){
      for(int h=0;h<3;h++){for(int i=0;i<rows;i++)free(a[d][mc][h][i]);free(a[d][mc][h]);}
      free(a[d][mc]);
    }
    free(a[d]);
  }
  free(a);
}
static void dump(Case *c){
  printf("@CASE %d %d %zu %d",c->id,c->returned,random_count,RAND_MAX);
  for(size_t i=0;i<random_count;i++){printf(" %d",random_integers[i]);emit(random_widths[i]);emit(random_values[i]);}
  double *****sets[3]={c->s,c->k,c->angular};int sizes[3]={4,4,3};
  for(int set=0;set<3;set++)for(int d=0;d<sizes[set];d++)for(int mc=0;mc<2;mc++)for(int h=0;h<3;h++)
    for(int i=0;i<c->rows;i++)for(int j=0;j<c->columns;j++)emit(sets[set][d][mc][h][i][j]);
  for(int i=0;i<c->norm_capacity;i++)emit(c->norm[i]);
  for(int species=0;species<2;species++)for(int l=0;l<(species?c->ac1:c->ac0);l++)
    for(int m=0;m<(species?c->mc1:c->mc0);m++)for(int i=0;i<c->value_capacity;i++)emit(c->rf[species][l][m][i]);
  for(int i=0;i<9;i++)emit(c->coordinates[i]);
  for(int l=0;l<=YOUSO36;l++)for(int i=0;i<31;i++)for(int j=0;j<31;j++){emit(Comp2Real[l][i][j].r);emit(Comp2Real[l][i][j].i);}
  putchar('\n');fflush(stdout);
}
static void finish(void){
  if(current)dump(current);
  int finalized;MPI_Finalized(&finalized);if(!finalized)MPI_Finalize();
}
int main(int argc,char **argv){
  _Static_assert(sizeof(int)==4&&sizeof(double)==8,"C32 / IEEE binary64 required");
  MPI_Init(&argc,&argv);mpi_comm_level1=MPI_COMM_WORLD;
  int size;MPI_Comm_size(mpi_comm_level1,&size);if(size!=1)return 2;
  omp_set_dynamic(0);omp_set_num_threads(1);atexit(finish);
  Case c;
  while(scanf("%d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %d %u",
    &c.id,&c.l0,&c.l1,&c.intervals,&c.norm_count,&c.norm_capacity,&c.value_capacity,
    &c.basis0,&c.basis1,&c.ac0,&c.mc0,&c.ac1,&c.mc1,&c.scratch_l,&c.scratch_m,&c.neighbors,&c.rows,&c.columns,&c.seed)==19){
    c.maximum_k=number();for(int i=0;i<9;i++)c.coordinates[i]=number();
    c.norm=calloc((size_t)c.norm_capacity,sizeof(double));for(int i=0;i<c.norm_capacity;i++)c.norm[i]=number();
    for(int s=0;s<2;s++){int n=s?c.basis1:c.basis0;c.basis[s]=calloc((size_t)n,sizeof(int));for(int i=0;i<n;i++)if(scanf("%d",&c.basis[s][i])!=1)return 2;}
    c.rf=calloc(2,sizeof(double***));
    for(int s=0;s<2;s++){
      int ac=s?c.ac1:c.ac0,mc=s?c.mc1:c.mc0;c.rf[s]=calloc((size_t)ac+1,sizeof(double**));
      for(int l=0;l<ac;l++){
        c.rf[s][l]=calloc((size_t)mc+1,sizeof(double*));
        for(int m=0;m<mc;m++){c.rf[s][l][m]=calloc((size_t)c.value_capacity,sizeof(double));for(int i=0;i<c.value_capacity;i++)c.rf[s][l][m][i]=number();}
      }
    }
    size_t counter=0;c.s=matrix(4,c.rows,c.columns,&counter);c.k=matrix(4,c.rows,c.columns,&counter);c.angular=matrix(3,c.rows,c.columns,&counter);
    OLP_L=c.angular;Matomnum=1;
    int map[2]={0,1},species[3]={0,0,1},fneighbors[3]={0,c.neighbors,0};
    int atomrow[3]={1,2,0},cellrow[3]={0,1,0};int *atoms[3]={NULL,atomrow,NULL},*cells[3]={NULL,cellrow,NULL};
    M2G=map;WhatSpecies=species;FNAN=fneighbors;natn=atoms;ncn=cells;
    double center[4]={0,c.coordinates[0],c.coordinates[1],c.coordinates[2]};
    double neighbor[4]={0,c.coordinates[3],c.coordinates[4],c.coordinates[5]};
    double zero[4]={0},translation[4]={0,c.coordinates[6],c.coordinates[7],c.coordinates[8]};
    double *positions[3]={zero,center,neighbor},*translations[2]={zero,translation},times[3]={0};
    Gxyz=positions;atv=translations;time_per_atom=times;
    int max_l[2]={c.l0,c.l1};Spe_MaxL_Basis=max_l;Spe_Num_Basis=c.basis;Spe_RF_Bessel=c.rf;
    OneD_Grid=c.intervals;Ngrid_NormK=c.norm_count;NormK=c.norm;PAO_Nkmax=c.maximum_k;
    List_YOUSO[25]=c.scratch_l;List_YOUSO[24]=c.scratch_m;memoryusage_fileout=0;
    for(int l=0;l<=YOUSO36;l++)for(int i=0;i<31;i++)for(int j=0;j<31;j++){
      double re=sentinel(counter++),im=sentinel(counter++);Comp2Real[l][i][j]=Complex(re,im);
    }
    Set_Comp2Real();
    random_count=integer_count=0;srand(c.seed);c.returned=0;current=&c;
    Set_OLP_Kin(c.s,c.k);c.returned=1;dump(&c);current=NULL;
    free_matrix(c.s,4,c.rows);free_matrix(c.k,4,c.rows);free_matrix(c.angular,3,c.rows);
    free(c.norm);for(int s=0;s<2;s++){for(int l=0;l<(s?c.ac1:c.ac0);l++){for(int m=0;m<(s?c.mc1:c.mc0);m++)free(c.rf[s][l][m]);free(c.rf[s][l]);}free(c.rf[s]);free(c.basis[s]);}free(c.rf);
  }
  MPI_Finalize();return 0;
}
