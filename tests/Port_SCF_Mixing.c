/* Finite observer for the actual Mixing_V / DIIS_Mixing_Rhok entries.
 * Numerical work, FFTs, BLAS/LAPACK and MPI copies use the linked product.
 * Allocator observers never initialize scratch. Only defined cells are read.
 */
#include <inttypes.h>
#include <math.h>
#include <mpi.h>
#include <omp.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "openmx_common.h"
#include "tran_variables.h"

enum { PORT_H = 5, PORT_S = 3, PORT_N = 20, PORT_R = 2 };
static int Port_rank, Port_world, Port_workers, Port_kind, Port_case, Port_step;
static int Port_active, Port_diis, Port_num_mix, Port_capture_done, Port_alloc_index, Port_teams;
static double *Port_alden, *Port_My_NMat, *Port_NMat, **Port_A, **Port_IA;
static double Port_re[PORT_H][PORT_S][PORT_N], Port_im[PORT_H][PORT_S][PORT_N];
static double *Port_re_s[PORT_H][PORT_S], *Port_im_s[PORT_H][PORT_S];
static double **Port_re_h[PORT_H], **Port_im_h[PORT_H];
static double Port_rr[PORT_S][PORT_H*PORT_N], Port_ri[PORT_S][PORT_H*PORT_N];
static double *Port_rr_s[PORT_S], *Port_ri_s[PORT_S];
static double Port_v[4][PORT_N], Port_b[4][PORT_N], Port_d[4][PORT_N];
static double *Port_v_s[4], *Port_b_s[4], *Port_d_s[4];
static double Port_ReVk[PORT_N], Port_ImVk[PORT_N], Port_ReAtom[PORT_N], Port_ImAtom[PORT_N];

static void Port_require(int condition)
{
  if (!condition) {
    fprintf(stderr, "SCF mixing invariant failed: rank=%d case=%d step=%d\n", Port_rank, Port_case, Port_step);
    MPI_Abort(MPI_COMM_WORLD, 93);
    abort();
  }
}

static void Port_values(const char *name, const double *values, int count)
{
  printf("@VALUES %s %d", name, count);
  for (int i=0; i<count; i++) {
    uint64_t bits;
    Port_require(isfinite(values[i]));
    memcpy(&bits, values+i, sizeof bits);
    printf(" %016" PRIx64, bits);
  }
  putchar('\n');
}

static void Port_capture(void)
{
  if (!Port_diis || !Port_num_mix || Port_capture_done) return;
  Port_require(Port_alden && Port_A && Port_IA && Port_My_NMat && Port_NMat);
  Port_values("alden", Port_alden+1, Port_num_mix);
  for (int i=0; i<=Port_num_mix; i++) {
    Port_values("A.row", Port_A[i], Port_num_mix+1);
    Port_values("IA.row", Port_IA[i], Port_num_mix+1);
  }
  Port_values("My_NMat", Port_My_NMat, PORT_H*PORT_H);
  Port_values("NMat", Port_NMat, (Port_num_mix+1)*(Port_num_mix+1));
  Port_capture_done=1;
}

static void Port_allocated(void *pointer, size_t bytes)
{
  if (!Port_active || !Port_diis) return;
  int index=Port_alloc_index++;
  int negf=Port_kind==2;
  if (index==0) { Port_require(bytes==sizeof(double)*PORT_H); Port_alden=pointer; }
  if (index==(negf?1:3)) { Port_require(bytes==sizeof(double)*PORT_H*PORT_H); Port_My_NMat=pointer; }
  if (index==(negf?2:4)) { Port_require(bytes==sizeof(double)*PORT_H*PORT_H); Port_NMat=pointer; }
  if (index==(negf?3:5)) { Port_require(bytes==sizeof(double*)*PORT_H); Port_A=pointer; }
  if (index==(negf?2*PORT_H+5:PORT_H+6)) {
    Port_require(bytes==sizeof(double*)*PORT_H); Port_IA=pointer;
  }
}

static void Port_freeing(void *pointer)
{
  if (Port_active && Port_diis && Port_num_mix && !Port_capture_done &&
      (pointer==Port_alden || (Port_IA && pointer==Port_IA[0]))) Port_capture();
}

/* Original-target translation units use a forced-include macro for these two
 * observers; the Rust object uses the existing native allocation ABI wrappers.
 * The source bodies and requested allocation sizes remain unchanged.
 */
void *Port_scf_malloc(size_t bytes) { void *p=malloc(bytes); Port_require(p || !bytes); Port_allocated(p,bytes); return p; }
void Port_scf_free(void *p) { Port_freeing(p); free(p); }
#ifdef PORT_SCF_RUST
extern void *__real_port_malloc(size_t);
extern void __real_port_free(void*);
void *__wrap_port_malloc(size_t bytes) { void *p=__real_port_malloc(bytes); Port_require(p || !bytes); Port_allocated(p,bytes); return p; }
void __wrap_port_free(void *p) { Port_freeing(p); __real_port_free(p); }
#endif

void __wrap_PrintMemory(char *name, long bytes, char *mode)
{
  Port_require(mode==NULL);
  printf("@MEM %s %ld\n", name, bytes);
}
void __wrap_port_PrintMemory(char *name, long bytes, char *mode) { __wrap_PrintMemory(name,bytes,mode); }

struct Port_team {
  void (*function)(void*); void *data;
  int seen[4], size[4], id_calls[4], size_calls[4];
};
static _Thread_local struct Port_team *Port_current_team;
extern int __real_omp_get_thread_num(void), __real_omp_get_num_threads(void);
int __wrap_omp_get_thread_num(void)
{
  int id=__real_omp_get_thread_num();
  if (Port_current_team) Port_current_team->id_calls[id]++;
  return id;
}
int __wrap_omp_get_num_threads(void)
{
  int size=__real_omp_get_num_threads();
  if (Port_current_team) Port_current_team->size_calls[__real_omp_get_thread_num()]++;
  return size;
}
static void Port_worker(void *pointer)
{
  struct Port_team *team=pointer;
  int id=__real_omp_get_thread_num();
  Port_require(id>=0 && id<4 && omp_get_level()==1);
  team->seen[id]++; team->size[id]=__real_omp_get_num_threads();
  Port_current_team=team; team->function(team->data); Port_current_team=NULL;
}
extern void __real_GOMP_parallel(void(*)(void*),void*,unsigned,unsigned);
void __wrap_GOMP_parallel(void(*function)(void*),void *data,unsigned requested,unsigned flags)
{
  struct Port_team team={.function=function,.data=data};
  Port_require(Port_active && Port_num_mix>0 && Port_kind!=2 && requested==0 && flags==0);
  __real_GOMP_parallel(Port_worker,&team,requested,flags);
  printf("@TEAM %d %d %d", Port_teams++, My_NumGridB_CB, Port_workers);
  for (int id=0; id<4; id++) {
    int present=id<Port_workers;
    Port_require(team.seen[id]==present);
    if (present) Port_require(team.size[id]==Port_workers && team.id_calls[id]==1 && team.size_calls[id]==1);
    printf(" %d %d %d %d",present, present?My_NumGridB_CB*id/Port_workers:0,
           present?My_NumGridB_CB*(id+1)/Port_workers:0,team.id_calls[id]);
  }
  putchar('\n');
}

/* Small actual AB/CA/CB layouts. Each table enumerates the same Cartesian
 * points at both endpoints. D deliberately lives on the opposite rank.
 */
struct Port_map {
  int snd[PORT_R],rcv[PORT_R],si[PORT_R][PORT_N],ri[PORT_R][PORT_N];
  int *sp[PORT_R],*rp[PORT_R],sid[PORT_R],rid[PORT_R],sgp[PORT_R+1],rgp[PORT_R+1];
  int ns,nr,ms,mr;
};
static struct Port_map Port_maps[3];
static int Port_fast(int layout) { return layout==1?Ngrid2:layout==2?Ngrid1:Ngrid3; }
static int Port_begin(int layout,int rank)
{
  int planes=Ngrid1*Ngrid2*Ngrid3/Port_fast(layout);
  if (layout==3) rank=Port_world-1-rank;
  return ((rank*planes+Port_world-1)/Port_world)*Port_fast(layout);
}
static int Port_count(int layout,int rank)
{
  int planes=Ngrid1*Ngrid2*Ngrid3/Port_fast(layout);
  if (layout==3) rank=Port_world-1-rank;
  return (((rank+1)*planes+Port_world-1)/Port_world-(rank*planes+Port_world-1)/Port_world)*Port_fast(layout);
}
static int Port_index(int layout,int a,int b,int c)
{ return layout==1?(c*Ngrid1+a)*Ngrid2+b:layout==2?(c*Ngrid2+b)*Ngrid1+a:(a*Ngrid2+b)*Ngrid3+c; }
static int Port_owner(int layout,int index)
{
  for (int rank=0; rank<Port_world; rank++)
    if (Port_begin(layout,rank)<=index && index<Port_begin(layout,rank)+Port_count(layout,rank)) return rank;
  Port_require(0); return -1;
}
static void Port_map_grid(struct Port_map *map,int from,int to)
{
  memset(map,0,sizeof *map);
  for (int rank=0; rank<Port_world; rank++) { map->sp[rank]=map->si[rank]; map->rp[rank]=map->ri[rank]; }
  for (int a=0; a<Ngrid1; a++) for (int b=0; b<Ngrid2; b++) for (int c=0; c<Ngrid3; c++) {
    int s=Port_index(from,a,b,c),r=Port_index(to,a,b,c),sr=Port_owner(from,s),rr=Port_owner(to,r);
    if (sr==Port_rank) map->si[rr][map->snd[rr]++]=s-Port_begin(from,sr);
    if (rr==Port_rank) map->ri[sr][map->rcv[sr]++]=r-Port_begin(to,rr);
  }
  for (int rank=0; rank<Port_world; rank++) {
    if (map->snd[rank]) { int n=map->ns++; map->sid[n]=rank; map->sgp[n+1]=map->sgp[n]+map->snd[rank]; }
    if (map->rcv[rank]) { int n=map->nr++; map->rid[n]=rank; map->rgp[n+1]=map->rgp[n]+map->rcv[rank]; }
    if (map->ms<map->snd[rank]) map->ms=map->snd[rank];
    if (map->mr<map->rcv[rank]) map->mr=map->rcv[rank];
  }
}
#define PORT_MAP(G,INDEX) do { struct Port_map *p=Port_maps+INDEX; \
  Num_Snd_Grid_##G=p->snd; Num_Rcv_Grid_##G=p->rcv; Index_Snd_Grid_##G=p->sp; Index_Rcv_Grid_##G=p->rp; \
  ID_NN_##G##_S=p->sid; ID_NN_##G##_R=p->rid; GP_##G##_S=p->sgp; GP_##G##_R=p->rgp; \
  NN_##G##_S=p->ns; NN_##G##_R=p->nr; Max_Num_Snd_Grid_##G=p->ms; Max_Num_Rcv_Grid_##G=p->mr; } while(0)

static double Port_seed(int h,int s,int k,int salt)
{ return ((h*137+s*59+k*23+salt*83+h*k*31+salt*k*k*7)%1009-504)/1024.0; }

static void Port_setup(int large,int spin,int kind)
{
  SpinP_switch=spin; Solver=kind==2 || kind==3?4:2; TRAN_Poisson_flag=kind==3?2:1;
  Ngrid1=large?3:1; Ngrid2=3; Ngrid3=large?2:1; GridVol=0.125;
  My_NumGridB_AB=Port_count(0,Port_rank); My_NumGridB_CA=Port_count(1,Port_rank);
  My_NumGridB_CB=Port_count(2,Port_rank); My_NumGridD=Port_count(3,Port_rank);
  My_Max_NumGridB=Ngrid1*Ngrid2*Ngrid3; Port_require(My_Max_NumGridB<PORT_N);
  List_YOUSO[17]=3; List_YOUSO[38]=PORT_H; Num_Mixing_pDM=3;
  Pulay_SCF=large?4:2; EveryPulay_SCF=2; Kerker_factor=0.75;
  SCF_RENZOKU=large && spin==3?1000:-1;
  Min_Mixing_weight=0.01; Max_Mixing_weight=0.4; Max_Mixing_weight2=0.4; Mixing_weight=0.125;
  memset(rtv,0,sizeof(double)*16);
  rtv[1][1]=1.0; rtv[1][2]=0.125; rtv[2][2]=1.25; rtv[2][3]=0.25; rtv[3][1]=0.125; rtv[3][3]=1.5;
  for (int i=0; i<5; i++) { NormRD[i]=1.0/(i+1); History_Uele[i]=-2.0+i*0.0625; }
  for (int h=0; h<PORT_H; h++) {
    Port_re_h[h]=Port_re_s[h]; Port_im_h[h]=Port_im_s[h];
    for (int s=0; s<PORT_S; s++) {
      Port_re_s[h][s]=Port_re[h][s]; Port_im_s[h][s]=Port_im[h][s];
      for (int k=0; k<PORT_N; k++) {
        Port_re[h][s][k]=Port_seed(h,s,k+Port_begin(2,Port_rank),1);
        Port_im[h][s][k]=Port_seed(h,s,k+Port_begin(2,Port_rank),2);
      }
    }
  }
  for (int s=0; s<PORT_S; s++) {
    Port_rr_s[s]=Port_rr[s]; Port_ri_s[s]=Port_ri[s];
    for (int k=0; k<PORT_H*PORT_N; k++) { Port_rr[s][k]=Port_seed(1,s,k,3); Port_ri[s][k]=Port_seed(2,s,k,4); }
  }
  for (int s=0; s<4; s++) {
    Port_v_s[s]=Port_v[s]; Port_b_s[s]=Port_b[s]; Port_d_s[s]=Port_d[s];
    for (int k=0; k<PORT_N; k++) Port_v[s][k]=Port_b[s][k]=Port_d[s][k]=-32.0-s-k/32.0;
  }
  for (int k=0; k<PORT_N; k++) {
    Port_ReVk[k]=Port_ImVk[k]=-64.0-k;
    Port_ReAtom[k]=Port_seed(1,0,k,5); Port_ImAtom[k]=Port_seed(2,0,k,6);
  }
  ReVKSk=Port_re_h; ImVKSk=Port_im_h; Residual_ReVKSk=Port_rr_s; Residual_ImVKSk=Port_ri_s;
  Vpot_Grid_B=Port_v_s; Density_Grid_B=Port_b_s; Density_Grid_D=Port_d_s;
  Port_map_grid(Port_maps,0,1); Port_map_grid(Port_maps+1,1,2); Port_map_grid(Port_maps+2,0,3);
  PORT_MAP(B_AB2CA,0); PORT_MAP(B_CA2CB,1); PORT_MAP(B2D,2);
}

static void Port_state(void)
{
  printf("@SCALARS %d\n",SCF_RENZOKU);
  double scalars[]={Mixing_weight,Min_Mixing_weight,Max_Mixing_weight,Max_Mixing_weight2,Uele};
  Port_values("mixing",scalars,5); Port_values("NormRD",NormRD,5); Port_values("History_Uele",History_Uele,5);
  for (int h=0; h<PORT_H; h++) for (int s=0; s<PORT_S; s++) {
    Port_values("Re_history",Port_re[h][s],PORT_N); Port_values("Im_history",Port_im[h][s],PORT_N);
  }
  for (int s=0; s<PORT_S; s++) {
    Port_values("Residual_Re",Port_rr[s],PORT_H*PORT_N); Port_values("Residual_Im",Port_ri[s],PORT_H*PORT_N);
  }
  for (int s=0; s<4; s++) {
    Port_values("Vpot_B",Port_v[s],PORT_N); Port_values("Density_B",Port_b[s],PORT_N); Port_values("Density_D",Port_d[s],PORT_N);
  }
  Port_values("ReVk",Port_ReVk,PORT_N); Port_values("ImVk",Port_ImVk,PORT_N);
  Port_values("ReRhoAtomk",Port_ReAtom,PORT_N); Port_values("ImRhoAtomk",Port_ImAtom,PORT_N);
}

int Port_SCF_Mixing_main(int argc,char **argv)
{
  int provided;
  MPI_Init_thread(&argc,&argv,MPI_THREAD_MULTIPLE,&provided);
  Port_require(provided>=MPI_THREAD_MULTIPLE && argc==2);
  MPI_Comm_rank(MPI_COMM_WORLD,&Port_rank); MPI_Comm_size(MPI_COMM_WORLD,&Port_world);
  Port_require(Port_world==1 || Port_world==2); mpi_comm_level1=MPI_COMM_WORLD;
  Port_workers=omp_get_max_threads(); Port_require(Port_workers==1 || Port_workers==2 || Port_workers==4);
  char path[4096]; snprintf(path,sizeof path,"%s.rank%d",argv[1],Port_rank); Port_require(freopen(path,"w",stdout)!=NULL);
  printf("@CONTEXT %d %d %d\n",Port_rank,Port_world,Port_workers);
  int spins[]={0,1,3},iterations[]={1,2,3,4,5,7,8};
  for (int kind=0; kind<4; kind++) for (int si=0; si<3; si++) for (int large=0; large<2; large++) {
    if (kind==3 && (si!=2 || large!=0)) continue;
    Port_kind=kind; Port_setup(large,spins[si],kind);
    printf("@CASE %d %d %d %d %d %d %d %d\n",Port_case,kind,spins[si],large,My_NumGridB_AB,My_NumGridB_CA,My_NumGridB_CB,My_NumGridD);
    for (Port_step=0; Port_step<7; Port_step++) {
      int iteration=iterations[Port_step],spinmax=spins[si]==0?1:spins[si]==1?2:3;
      int inner=kind==0 && iteration>6?iteration-(Pulay_SCF-3):iteration;
      Port_diis=kind!=0 || (iteration!=1 && iteration>=Pulay_SCF);
      Port_num_mix=Port_diis && inner>2?(inner-1<Num_Mixing_pDM?inner-1:Num_Mixing_pDM):0;
      Port_capture_done=Port_alloc_index=Port_teams=0; Port_alden=Port_My_NMat=Port_NMat=NULL; Port_A=Port_IA=NULL;
      for (int s=0; s<spinmax; s++) for (int k=0; k<My_NumGridB_CB; k++) {
        int g=k+Port_begin(2,Port_rank); double scale=Port_step%2?0.25:0.125;
        Port_re[0][s][k]=Port_re[1][s][k]+scale*Port_seed(Port_step,s,g,7);
        Port_im[0][s][k]=Port_im[1][s][k]+scale*Port_seed(Port_step,s,g,8);
      }
      Uele=-3.0+0.03125*Port_step*(Port_step%2?1:-1);
      printf("@CALL %d %d %d %d %d\n",Port_case,Port_step,iteration,inner,Port_num_mix);
      Port_active=1;
      if (kind==0) {
        double elapsed=Mixing_V(1,iteration,Port_step==0?1:iteration);
        Port_require(isfinite(elapsed) && elapsed>=0);
      } else {
        DIIS_Mixing_Rhok(iteration,Mixing_weight,Port_re_h,Port_im_h,Port_rr_s,Port_ri_s,
                         Port_ReVk,Port_ImVk,Port_ReAtom,Port_ImAtom);
      }
      Port_active=0;
      Port_require(Port_capture_done==(Port_num_mix>0));
      int expected=kind==2?0:Port_num_mix*(1+(inner%EveryPulay_SCF==0));
      Port_require(Port_teams==expected);
      Port_state(); printf("@ENDCALL %d %d %d\n",Port_case,Port_step,Port_teams);
    }
    Port_case++;
  }
  printf("@END %d\n",Port_case); fflush(stdout); MPI_Finalize(); return 0;
}
#ifdef PORT_SCF_MAIN
int main(int argc,char **argv) { return Port_SCF_Mixing_main(argc,argv); }
#endif
