/* Whole, unchanged DIIS_Mixing_DM.c plus actual Simple/common/PrintMemory.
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
#ifdef PORT_DIIS_RUST
/* Product mode imports globals and calls the actual Rust source symbol. */
#include "openmx_common.h"
#else
#define malloc(bytes) diis_malloc((bytes),__LINE__)
#define free(pointer) diis_free((pointer),__LINE__)
#define MPI_Comm_size diis_size
#define MPI_Comm_rank diis_rank
#define MPI_Allreduce diis_sum
#define PrintMemory diis_memory
/* Include exactly once, before fixture dimension macros. The reference
 * common header is intentionally unguarded. This also exposes static Inverse
 * to a separate direct-helper test, without changing static/local semantics. */
#include "DIIS_Mixing_DM.c"
#undef malloc
#undef free
#undef MPI_Comm_size
#undef MPI_Comm_rank
#undef MPI_Allreduce
#undef PrintMemory
#endif
void PrintMemory(char*,long int,char*);

#define B 4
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

#ifdef PORT_DIIS_PROGRAM
/* Generated from the existing event_inventory(Case), not from Rust output. */
struct Port_diis_allocation {const char *name;size_t bytes;};
#include "Port_diis_allocation_plan.h"
static int Port_case_id,Port_rank,Port_world,Port_workers;
static size_t Port_alloc_index,Port_live_count;
static struct {void *pointer;const char *name;} Port_live[1024];
static void Port_require(int Port_condition) {
 if(!Port_condition){fprintf(stderr,"DIIS fixture invariant failed on rank %d\n",Port_rank);MPI_Abort(MPI_COMM_WORLD,3);}
}
static const char *Port_record_allocation(void *p,size_t bytes,const char *name) {
 Port_require(Port_alloc_index<Port_diis_plan_counts[Port_case_id]&&Port_live_count<1024);
 const struct Port_diis_allocation *Port_expected=Port_diis_plans[Port_case_id]+Port_alloc_index++;
 Port_require(bytes==Port_expected->bytes&&(!name||!strcmp(name,Port_expected->name)));
 if(!name)name=Port_expected->name;
 Port_live[Port_live_count].pointer=p;Port_live[Port_live_count++].name=name;
 return name;
}
static const char *Port_record_free(void *p) {
 for(size_t i=0;i<Port_live_count;i++)if(Port_live[i].pointer==p){Port_live[i].pointer=NULL;return Port_live[i].name;}
 Port_require(0);return NULL;
}
struct Port_diis_team {
 void (*function)(void*);void *data;int seen[4],size[4],active[4],loop[4];unsigned masks[4];
};
static _Thread_local struct Port_diis_team *Port_current_team;
static int Port_team_count;
static void Port_diis_worker(void *p) {
 struct Port_diis_team *team=p;int tid=omp_get_thread_num();
 Port_require(tid>=0&&tid<4&&omp_get_level()==1);
 team->seen[tid]++;team->size[tid]=omp_get_num_threads();team->active[tid]=omp_get_active_level();
 Port_current_team=team;team->function(team->data);Port_current_team=NULL;
}
extern void __real_GOMP_parallel(void(*)(void*),void*,unsigned,unsigned);
void __wrap_GOMP_parallel(void(*fn)(void*),void *data,unsigned requested,unsigned flags) {
 struct Port_diis_team team={.function=fn,.data=data};
 Port_require(requested==(SpinP_switch>1?0U:1U)&&flags==0);
 __real_GOMP_parallel(Port_diis_worker,&team,requested,flags);
 int actual=SpinP_switch>1?Port_workers:1;unsigned expected[4]={0};
 for(int spin=0;spin<=SpinP_switch;spin++)expected[spin%actual]|=1U<<spin;
 printf("@TEAM %d %u %d %d",Port_team_count++,requested,actual,actual>1);
 for(int tid=0;tid<4;tid++) {
  Port_require(team.seen[tid]==(tid<actual));
  if(tid<actual)Port_require(team.size[tid]==actual&&team.active[tid]==(actual>1));
#ifdef PORT_DIIS_RUST
  Port_require(team.loop[tid]==(tid<actual));
#endif
  if(team.loop[tid])Port_require(team.masks[tid]==expected[tid]);
  printf(" %u %d",team.loop[tid]?team.masks[tid]:expected[tid],team.loop[tid]);
 }
 putchar('\n');
}
extern _Bool __real_GOMP_loop_static_start(long,long,long,long,long*,long*);
extern _Bool __real_GOMP_loop_static_next(long*,long*);
static void Port_observe_range(long first,long last) {
 int tid=omp_get_thread_num();Port_require(Port_current_team&&first>=0&&last<=SpinP_switch+1);
 for(long spin=first;spin<last;spin++)Port_current_team->masks[tid]|=1U<<spin;
}
_Bool __wrap_GOMP_loop_static_start(long start,long end,long increment,long chunk,long *first,long *last) {
 Port_require(Port_current_team&&start==0&&end==SpinP_switch+1&&increment==1&&chunk==1);
 Port_current_team->loop[omp_get_thread_num()]++;
 _Bool result=__real_GOMP_loop_static_start(start,end,increment,chunk,first,last);
 if(result)Port_observe_range(*first,*last);return result;
}
_Bool __wrap_GOMP_loop_static_next(long *first,long *last) {
 _Bool result=__real_GOMP_loop_static_next(first,last);
 if(result)Port_observe_range(*first,*last);return result;
}
#endif

static void emit(double v){uint64_t b;memcpy(&b,&v,8);printf(" %016"PRIx64,b);}
static double real(void){uint64_t b;double v;if(scanf("%"SCNx64,&b)!=1)exit(2);memcpy(&v,&b,8);return v;}
static double *slot(int p){
 if(p<0||p>=TOTAL)exit(2);if(p<HEAP)return data+p;p-=HEAP;
 switch(p){case 0:return &Min_Mixing_weight;case 1:return &Max_Mixing_weight;case 2:return &Max_Mixing_weight2;case 3:return &Mixing_weight;case 4:return &Uele;default:return p<10?NormRD+(p-5):History_Uele+(p-10);}
}
static const char *allocation_name(int line){
 switch(line){case 64:return"alden";case 66:return"A";case 68:return"A.row";case 71:return"IA";case 73:return"IA.row";
 case 79:case 81:case 96:case 108:case 110:return"OptRDM";
 case 126:case 128:case 143:case 155:case 157:return"iOptRDM";
 case 754:return"Inverse.x";case 755:return"Inverse.y";case 757:return"Inverse.da";case 759:return"Inverse.da.row";default:exit(2);}
}
static const char *free_name(int line){
 switch(line){case 634:return"alden";case 637:return"A.row";case 639:return"A";case 642:return"IA.row";case 644:return"IA";
 case 675:case 677:case 679:case 681:case 683:return"OptRDM";
 case 716:case 718:case 720:case 722:case 724:return"iOptRDM";
 case 836:return"Inverse.x";case 837:return"Inverse.y";case 840:return"Inverse.da.row";case 842:return"Inverse.da";default:exit(2);}
}
static void capture_private(void){
 int mixes=iteration-1<Num_Mixing_pDM?iteration-1:Num_Mixing_pDM;
 if(iteration==1||iteration==2)mixes=-2;
 memset(coefficient_known,initialization?1:0,sizeof coefficient_known);
 memset(matrix_known,initialization?1:0,sizeof matrix_known);memset(inverse_known,initialization?1:0,sizeof inverse_known);
 if(mixes>=0){
  for(int i=0;i<=mixes;i++)for(int j=0;j<=mixes;j++){matrix_known[i][j]=1;inverse_known[i][j]=1;}
  int fallback=0;for(int i=1;i<=mixes;i++)if(!isfinite(matrix_ia[i-1][mixes]))fallback=1;
  for(int i=1;i<=mixes;i++)coefficient_known[i]=1;
  if(fallback){coefficient_known[1]=1;coefficient_known[2]=1;}
 }
 for(int i=0;i<capacity;i++){
  if(coefficient_known[i])coefficient_snapshot[i]=coefficients[i];
  for(int j=0;j<capacity;j++){
   if(matrix_known[i][j])matrix_snapshot[i][j]=matrix_a[i][j];
   if(inverse_known[i][j])inverse_snapshot[i][j]=matrix_ia[i][j];
  }
 }
}
void *diis_malloc(size_t bytes,int line){
 void *p=malloc(bytes);const char *name=allocation_name(line);
#ifdef PORT_DIIS_PROGRAM
 name=Port_record_allocation(p,bytes,name);
#endif
 printf("@ALLOC %s %zu\n",name,bytes);
 if(initialization&&p)memset(p,0,bytes);
 if(alloc_count==0)coefficients=p;
 if(alloc_count==1)matrix_a=p;
 if(alloc_count==(size_t)capacity+2)matrix_ia=p;
 alloc_count++;return p;
}
void diis_free(void *p,int line){if(line==634)capture_private();
#ifdef PORT_DIIS_PROGRAM
 Port_require(!strcmp(Port_record_free(p),free_name(line)));
#endif
 printf("@FREE %s\n",free_name(line));free(p);}

#ifdef PORT_DIIS_RUST
extern void *__real_port_malloc(size_t);
extern void __real_port_free(void*);
extern int __real_port_MPI_Comm_size(MPI_Comm,int*),__real_port_MPI_Comm_rank(MPI_Comm,int*);
extern int __real_MPI_Allreduce(const void*,void*,int,MPI_Datatype,MPI_Op,MPI_Comm);
extern void __real_port_PrintMemory(char*,long int,char*);
void *__wrap_port_malloc(size_t bytes) {
 void *p=__real_port_malloc(bytes);const char *name=Port_record_allocation(p,bytes,NULL);
 printf("@ALLOC %s %zu\n",name,bytes);if(initialization&&p)memset(p,0,bytes);
 if(alloc_count==0)coefficients=p;if(alloc_count==1)matrix_a=p;
 if(alloc_count==(size_t)capacity+2)matrix_ia=p;alloc_count++;return p;
}
void __wrap_port_free(void *p) {
 const char *name=Port_record_free(p);if(!strcmp(name,"alden"))capture_private();
 printf("@FREE %s\n",name);__real_port_free(p);
}
int __wrap_port_MPI_Comm_size(MPI_Comm c,int *v){int r=__real_port_MPI_Comm_size(c,v);printf("@SIZE %d\n",*v);return r;}
int __wrap_port_MPI_Comm_rank(MPI_Comm c,int *v){int r=__real_port_MPI_Comm_rank(c,v);printf("@RANK %d\n",*v);return r;}
int __wrap_MPI_Allreduce(const void *in,void *out,int n,MPI_Datatype t,MPI_Op op,MPI_Comm c){return diis_sum(in,out,n,t,op,c);}
void __wrap_port_PrintMemory(char *name,long int bytes,char *mode){diis_memory(name,bytes,mode);}
#endif

int diis_size(MPI_Comm c,int *v){int r=MPI_Comm_size(c,v);printf("@SIZE %d\n",*v);return r;}
int diis_rank(MPI_Comm c,int *v){int r=MPI_Comm_rank(c,v);printf("@RANK %d\n",*v);return r;}
int diis_sum(const void *in,void *out,int n,MPI_Datatype t,MPI_Op op,MPI_Comm c){
 if(n!=1||t!=MPI_DOUBLE||op!=MPI_SUM)exit(2);
#ifdef PORT_DIIS_RUST
 int r=__real_MPI_Allreduce(in,out,n,t,op,c);
#else
 int r=MPI_Allreduce(in,out,n,t,op,c);
#endif
 printf("@SUM");emit(*(const double*)in);emit(*(double*)out);putchar('\n');return r;
}
void diis_memory(char *name,long int bytes,char *mode){
 if(mode!=NULL)exit(2);printf("@MEM %s %lu\n",strstr(name,"iOptRDM")?"iOptRDM":"OptRDM",(unsigned long)bytes);
#ifdef PORT_DIIS_RUST
 __real_port_PrintMemory(name,bytes,mode);
#else
 PrintMemory(name,bytes,mode);
#endif
}
int main(int argc,char **argv){
 _Static_assert(sizeof(int)==4&&sizeof(double)==8,"C32/binary64 required");
#ifdef PORT_DIIS_PROGRAM
 int provided;MPI_Init_thread(&argc,&argv,MPI_THREAD_MULTIPLE,&provided);mpi_comm_level1=MPI_COMM_WORLD;
 MPI_Comm_size(mpi_comm_level1,&Port_world);MPI_Comm_rank(mpi_comm_level1,&Port_rank);Port_workers=omp_get_max_threads();
 Port_require(provided>=MPI_THREAD_MULTIPLE&&argc==3&&(Port_world==1||Port_world==2)&&Port_workers>=1&&Port_workers<=4&&!omp_get_dynamic());
 char path[4096];snprintf(path,sizeof path,"%s.rank%d",argv[1],Port_rank);Port_require(freopen(path,"r",stdin)!=NULL);
 snprintf(path,sizeof path,"%s.rank%d",argv[2],Port_rank);Port_require(freopen(path,"w",stdout)!=NULL);
#else
 MPI_Init(&argc,&argv);mpi_comm_level1=MPI_COMM_WORLD;int world;MPI_Comm_size(mpi_comm_level1,&world);if(world!=1||omp_get_max_threads()!=1)return 2;
#endif
 printf("@PROCESS %ld %ld\n",(long)getpid(),(long)getpgrp());fflush(stdout);
#ifndef PORT_DIIS_PROGRAM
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
#endif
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
  M2G=map;WhatSpecies=which;FNAN=fans;Spe_Total_NO=primitive;Spe_Total_CNO=contracted;natn=nb;SCF_RENZOKU=renzoku;Num_Mixing_pDM=history;List_YOUSO[16]=capacity;DM=hist[0];iDM=hist[1];memoryusage_fileout=0;
  printf("@START %d\n",id);
  for(int step=0;step<repeat;step++){
   printf("@CALL %d\n",step);alloc_count=0;
#ifdef PORT_DIIS_PROGRAM
   Port_require(id>=0&&id<Port_diis_plan_cases);Port_case_id=id;Port_alloc_index=0;Port_live_count=0;Port_team_count=0;
#endif
   DIIS_Mixing_DM(iteration,hist[2],hist[3]);
#ifdef PORT_DIIS_PROGRAM
   Port_require(Port_alloc_index==Port_diis_plan_counts[id]);
   for(size_t p=0;p<Port_live_count;p++)Port_require(Port_live[p].pointer==NULL);
#endif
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
