/* Whole, unchanged GR_Pulay_DM.c plus actual Simple/common/PrintMemory.
 * MPI observers call actual MPI. malloc initialization is explicit fixture
 * input, never silently imposed as the normal malloc numerical domain. */
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <inttypes.h>
#include <string.h>
#include <math.h>
#include <unistd.h>
#include <mpi.h>
#include <omp.h>
void *diis_malloc(size_t,int);
void diis_free(void*,int);
int diis_size(MPI_Comm,int*),diis_rank(MPI_Comm,int*);
int diis_sum(const void*,void*,int,MPI_Datatype,MPI_Op,MPI_Comm);
void diis_memory(char*,long int,char*);
#define malloc(bytes) diis_malloc((bytes),__LINE__)
#define free(pointer) diis_free((pointer),__LINE__)
#define MPI_Comm_size diis_size
#define MPI_Comm_rank diis_rank
#define MPI_Allreduce diis_sum
#define PrintMemory diis_memory
/* Include exactly once, before fixture dimension macros. The reference
 * common header is intentionally unguarded. This also exposes static Inverse
 * to a separate direct-helper test, without changing static/local semantics. */
#include "GR_Pulay_DM.c"
#undef malloc
#undef free
#undef MPI_Comm_size
#undef MPI_Comm_rank
#undef MPI_Allreduce
#undef PrintMemory
void PrintMemory(char*,long int,char*);

#define B 5
#define H 4
#define S 4
#define A 3
#define G 4
#define N 3
#define W 3
#define BANK (S*A*N*W*W)
#define HEAP (B*H*BANK+16)
#define TOTAL (HEAP+15)
#define MAX_CAP 8
static double data[HEAP];
static int initialization,iteration,capacity;
static size_t alloc_count;
static double *coefficients;
static double **matrix_a,**matrix_ia;
static unsigned char coefficient_known[MAX_CAP],matrix_known[MAX_CAP][MAX_CAP],inverse_known[MAX_CAP][MAX_CAP];
static double coefficient_snapshot[MAX_CAP],matrix_snapshot[MAX_CAP][MAX_CAP],inverse_snapshot[MAX_CAP][MAX_CAP];

static void emit(double v){uint64_t b;memcpy(&b,&v,8);printf(" %016"PRIx64,b);}
static double real(void){uint64_t b;double v;if(scanf("%"SCNx64,&b)!=1)exit(2);memcpy(&v,&b,8);return v;}
static double *slot(int p){
 if(p<0||p>=TOTAL)exit(2);if(p<HEAP)return data+p;p-=HEAP;
 switch(p){case 0:return &Min_Mixing_weight;case 1:return &Max_Mixing_weight;case 2:return &Max_Mixing_weight2;case 3:return &Mixing_weight;case 4:return &Uele;default:return p<10?NormRD+(p-5):History_Uele+(p-10);}
}
static const char *allocation_name(int line){
 switch(line){case 58:return"alden";case 60:return"A";case 62:return"A.row";case 65:return"IA";case 67:return"IA.row";
 case 73:case 75:case 90:case 102:case 104:return"OptRDM";
 case 556:return"Inverse.x";case 557:return"Inverse.y";case 559:return"Inverse.da";case 561:return"Inverse.da.row";default:exit(2);}
}
static const char *free_name(int line){
 switch(line){case 480:return"alden";case 483:return"A.row";case 485:return"A";case 488:return"IA.row";case 490:return"IA";
 case 521:case 523:case 525:case 527:case 529:return"OptRDM";
 case 638:return"Inverse.x";case 639:return"Inverse.y";case 642:return"Inverse.da.row";case 644:return"Inverse.da";default:exit(2);}
}
static void capture_private(void){
 int mixes=(iteration-2)/2+1;if(mixes>=Num_Mixing_pDM)mixes=Num_Mixing_pDM;
 if(iteration==1||iteration==2||iteration%2==1)mixes=-2;
 memset(coefficient_known,initialization?1:0,sizeof coefficient_known);
 memset(matrix_known,initialization?1:0,sizeof matrix_known);memset(inverse_known,initialization?1:0,sizeof inverse_known);
 if(mixes>=0){
  for(int i=0;i<=mixes;i++){coefficient_known[i]=1;for(int j=0;j<=mixes;j++){matrix_known[i][j]=1;inverse_known[i][j]=1;}}
 }else if(mixes==-1){for(int i=0;i<capacity;i++)for(int j=0;j<capacity;j++)matrix_known[i][j]=1;}
 for(int i=0;i<capacity;i++){
  if(coefficient_known[i])coefficient_snapshot[i]=coefficients[i];
  for(int j=0;j<capacity;j++){
   if(matrix_known[i][j])matrix_snapshot[i][j]=matrix_a[i][j];
   if(inverse_known[i][j])inverse_snapshot[i][j]=matrix_ia[i][j];
  }
 }
}
void *diis_malloc(size_t bytes,int line){
 void *p=malloc(bytes);printf("@ALLOC %s %zu\n",allocation_name(line),bytes);
 if(initialization&&p)memset(p,0,bytes);
 if(alloc_count==0)coefficients=p;
 if(alloc_count==1)matrix_a=p;
 if(alloc_count==(size_t)capacity+2)matrix_ia=p;
 alloc_count++;return p;
}
void diis_free(void *p,int line){if(line==480)capture_private();printf("@FREE %s\n",free_name(line));free(p);}

int diis_size(MPI_Comm c,int *v){int r=MPI_Comm_size(c,v);printf("@SIZE %d\n",*v);return r;}
int diis_rank(MPI_Comm c,int *v){int r=MPI_Comm_rank(c,v);printf("@RANK %d\n",*v);return r;}
int diis_sum(const void *in,void *out,int n,MPI_Datatype t,MPI_Op op,MPI_Comm c){
 if(n!=1||t!=MPI_DOUBLE||op!=MPI_SUM)exit(2);int r=MPI_Allreduce(in,out,n,t,op,c);
 printf("@SUM");emit(*(const double*)in);emit(*(double*)out);putchar('\n');return r;
}
void diis_memory(char *name,long int bytes,char *mode){
 if(mode!=NULL)exit(2);printf("@MEM %s %lu\n",strstr(name,"iOptRDM")?"iOptRDM":"OptRDM",(unsigned long)bytes);PrintMemory(name,bytes,mode);
}
int main(int argc,char **argv){
 _Static_assert(sizeof(int)==4&&sizeof(double)==8,"C32/binary64 required");
 MPI_Init(&argc,&argv);mpi_comm_level1=MPI_COMM_WORLD;int world;MPI_Comm_size(mpi_comm_level1,&world);if(world!=1||omp_get_max_threads()!=1)return 2;
 printf("@PROCESS %ld %ld\n",(long)getpid(),(long)getpgrp());fflush(stdout);
 if(argc>1&&strcmp(argv[1],"--inverse")==0){
  int id,n,na,ni;double pool[144],*ar[MAX_CAP],*ir[MAX_CAP];
  while(scanf("%d%d%d%d%d%d",&id,&capacity,&n,&initialization,&na,&ni)==6){
   if(capacity < -1||capacity>MAX_CAP||na<0||na>MAX_CAP||ni<0||ni>MAX_CAP)return 2;
   for(int p=0;p<144;p++)pool[p]=real();
   for(int i=0;i<na;i++){int p;if(scanf("%d",&p)!=1||p<0||p>=144)return 2;ar[i]=pool+p;}
   for(int i=0;i<ni;i++){int p;if(scanf("%d",&p)!=1||p<0||p>=144)return 2;ir[i]=pool+p;}
   List_YOUSO[16]=capacity;alloc_count=1000;printf("@ISTART %d\n",id);Inverse(n,ar,ir);
   printf("@INVERSE %d",id);for(int p=0;p<144;p++)emit(pool[p]);putchar('\n');
  }MPI_Finalize();return 0;
 }
 int id,spin,local,atoms,history,renzoku,repeat,flags[5];
 while(scanf("%d%d%d%d%d%d%d%d%d%d",&id,&iteration,&spin,&local,&atoms,&history,&capacity,&initialization,&renzoku,&repeat)==10){
  if(capacity < -1||capacity>MAX_CAP||repeat<1)return 2;
  for(int i=0;i<5;i++)if(scanf("%d",flags+i)!=1)return 2;
  int map[A],which[G],fans[G],primitive[3],contracted[3],nb_data[G][N],*nb[G];
  for(int i=0;i<A;i++)if(scanf("%d",map+i)!=1)return 2;
  for(int i=0;i<G;i++)if(scanf("%d",which+i)!=1)return 2;
  for(int i=0;i<G;i++)if(scanf("%d",fans+i)!=1)return 2;
  for(int i=0;i<3;i++)if(scanf("%d",primitive+i)!=1)return 2;
  for(int i=0;i<3;i++)if(scanf("%d",contracted+i)!=1)return 2;
  for(int i=0;i<G;i++){nb[i]=nb_data[i];for(int j=0;j<N;j++)if(scanf("%d",&nb_data[i][j])!=1)return 2;}
  for(int i=0;i<TOTAL;i++)*slot(i)=real();
  double *rows[B][H][S][A][N][W],**neighbor[B][H][S][A][N],***atom[B][H][S][A],****plane[B][H][S],*****hist[B][H];
  for(int b=0;b<B;b++)for(int h=0;h<H;h++){
   hist[b][h]=plane[b][h];for(int s=0;s<S;s++){plane[b][h][s]=atom[b][h][s];for(int a=0;a<A;a++){atom[b][h][s][a]=neighbor[b][h][s][a];for(int n=0;n<N;n++){neighbor[b][h][s][a][n]=rows[b][h][s][a][n];for(int i=0;i<W;i++){int p;if(scanf("%d",&p)!=1)return 2;rows[b][h][s][a][n][i]=slot(p);}}}}
  }
  Matomnum=local;atomnum=atoms;SpinP_switch=spin;SO_switch=flags[0];Hub_U_switch=flags[1];Constraint_NCS_switch=flags[2];Zeeman_NCS_switch=flags[3];Zeeman_NCO_switch=flags[4];
  M2G=map;WhatSpecies=which;FNAN=fans;Spe_Total_NO=primitive;Spe_Total_CNO=contracted;natn=nb;SCF_RENZOKU=renzoku;Num_Mixing_pDM=history;List_YOUSO[16]=capacity;DM=hist[0];iDM=hist[1];iResidualDM=hist[3];PDM=hist[4][0];memoryusage_fileout=0;
  printf("@START %d\n",id);
  for(int step=0;step<repeat;step++){
   printf("@CALL %d\n",step);alloc_count=0;GR_Pulay_DM(iteration,hist[2]);
   printf("@STATE %d %d %d %d",id,step,SCF_RENZOKU,fans[0]);for(int i=0;i<TOTAL;i++)emit(*slot(i));putchar('\n');
   printf("@PRIVATE %d %d",id,step);
   for(int i=0;i<capacity;i++){if(coefficient_known[i])emit(coefficient_snapshot[i]);else printf(" ?");}
   for(int b=0;b<2;b++)for(int i=0;i<capacity;i++)for(int j=0;j<capacity;j++){
    if(b==0?matrix_known[i][j]:inverse_known[i][j])emit(b==0?matrix_snapshot[i][j]:inverse_snapshot[i][j]);else printf(" ?");
   }putchar('\n');
  }
  printf("@INPUT %d",id);for(int i=0;i<A;i++)printf(" %d",map[i]);for(int i=0;i<G;i++)printf(" %d %d",which[i],fans[i]);for(int i=0;i<3;i++)printf(" %d %d",primitive[i],contracted[i]);for(int i=0;i<G;i++)for(int j=0;j<N;j++)printf(" %d",nb_data[i][j]);putchar('\n');
 }
 MPI_Finalize();return 0;
}
