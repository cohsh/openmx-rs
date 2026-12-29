/* Finite real-input observations of the core-hole/XMCD/Voronoi source group.
 * Core-hole: original DFT initialization; Voronoi: original post-SCF caller.
 * XMCD: explicit API history using original CH_NC OLP/spin and its real .lcao.
 * Missing H_XMCD storage is malloc-only. No physical value is fabricated. */
#include <inttypes.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <mpi.h>
#include <omp.h>
#include "Port_local_orbitals.h"

extern MPI_Comm mpi_comm_level1;
extern int atomnum,Matomnum,SpinP_switch,SO_switch,Solver,Cnt_switch,List_YOUSO[60];
extern int core_hole_state_flag,F_CH_flag,xmcd_calc,xanes_gs_fileout;
extern int Voronoi_Charge_flag,scf_convergence_flag;
extern int *M2G,*FNAN,*WhatSpecies,*Spe_Total_NO,*F_G2M,*G2ID;
extern int **natn,**GridListAtom,**CellListAtom,**MGridListAtom,**NumOLG;
extern int ***RMI1;
extern int *F_Rcv_Num_WK,**Rcv_GAN;
extern double *****HCH,*****iHCH,*****iHNL,*****OLP,*****OLP_CH,*****H_XMCD;
extern double **Density_Grid,**Gxyz,**Dis,**atv,*Spe_Atom_Cut1,GridVol;
extern double Total_SpinS,Total_SpinAngle0,Total_SpinAngle1;
extern double Total_SpinSx,Total_SpinSy,Total_SpinSz,Uele,ChemP,NormRD[];
extern double base_core_hole_penalty_value,core_hole_state_ev;
extern char filepath[],filename[],xanes_gs_file[];

enum { Port_core=1,Port_voronoi=2,Port_xmcd=3 };
static FILE *Port_stream;
static int Port_active,Port_rank,Port_ranks,Port_workers,Port_teams,Port_pairs,Port_done;
static int Port_bcasts,Port_reduces,Port_remote_pending,Port_remote_blocks;
static int Port_sends,Port_receives;
static uint64_t Port_values;
static uint64_t Port_ticks[4],Port_barriers[4],Port_grid[4],Port_fuzzy[4],Port_xyz[4];
static uint64_t Port_allocs[4],Port_frees[4];
static _Thread_local int Port_worker=-1,Port_mc,Port_nog;
static const char *Port_unit;
static char Port_call[128];
static const int Port_sequence[]={1,2,4};
static double Port_lcao_spin[3];

static void Port_require(int Port_ok,const char *Port_message) {
  if(!Port_ok) {
    fprintf(stderr,"Port_CoreHole_XMCD_Voronoi: %s unit=%s rank=%d worker=%d\n",
            Port_message,Port_unit ? Port_unit:"prefix",Port_rank,Port_worker);
    fflush(stderr); MPI_Abort(MPI_COMM_WORLD,94); abort();
  }
}
static void Port_bits(double Port_value) {
  uint64_t Port_word; memcpy(&Port_word,&Port_value,sizeof(Port_word));
  fprintf(Port_stream," %016" PRIx64,Port_word); Port_values++;
}
static void Port_vector(const char *Port_name,const double *Port_data,int Port_count) {
  fprintf(Port_stream,"D %s %d",Port_name,Port_count);
  for(int Port_i=0;Port_i<Port_count;Port_i++) Port_bits(Port_data[Port_i]);
  fputc('\n',Port_stream);
}
static void Port_matrix(const char *Port_name,double *****Port_data,int Port_components,int Port_selection) {
  PORT_FOR_LOCAL_COMPONENTS(Port_p, Port_components, Port_a, Port_g, Port_ni, Spe_Total_NO) {
    for(int Port_h=0;Port_h<=FNAN[Port_g];Port_h++) {
      int Port_j=natn[Port_g][Port_h],Port_nj=Spe_Total_NO[WhatSpecies[Port_j]];
      int Port_local=F_G2M[Port_j]<=Matomnum;
      if((Port_selection==1 && !Port_local) || (Port_selection==2 && Port_local)) continue;
      fprintf(Port_stream,"BLOCK %s %d %d %d %d %d %d\n",Port_name,Port_p,Port_a,Port_h,Port_ni,Port_nj,Port_local);
      for(int Port_i=0;Port_i<Port_ni;Port_i++) Port_vector(Port_name,Port_data[Port_p][Port_a][Port_h][Port_i],Port_nj);
    }
  }
}
static void Port_remote_olp(void) {
  int Port_g=Port_remote_pending,Port_ni=Spe_Total_NO[WhatSpecies[Port_g]];
  fprintf(Port_stream,"REMOTE_OLP %d\n",Port_g);
  for(int Port_h=0;Port_h<=FNAN[Port_g];Port_h++) {
    int Port_nj=Spe_Total_NO[WhatSpecies[natn[Port_g][Port_h]]];
    for(int Port_i=0;Port_i<Port_ni;Port_i++) Port_vector("remote_OLP_CH",OLP_CH[0][Matomnum+1][Port_h][Port_i],Port_nj);
  }
  Port_remote_pending=0; Port_remote_blocks++;
}
static void Port_clock(void) {
  if(Port_worker>=0) Port_ticks[Port_worker]++;
  else if(Port_active==Port_core && Port_remote_pending) Port_remote_olp();
}
#ifdef PORT_RUST
void __real_port_dtime(double *);
void __wrap_port_dtime(double *Port_value) { Port_clock(); __real_port_dtime(Port_value); }
#else
void __real_dtime(double *);
void __wrap_dtime(double *Port_value) { Port_clock(); __real_dtime(Port_value); }
#endif

struct Port_context { void (*Port_function)(void *); void *Port_data; int Port_seen[4],Port_level[4],Port_active_level[4]; };
static void Port_callback(void *Port_raw) {
  struct Port_context *Port_context=Port_raw;
  Port_require(Port_worker==-1,"no nested target region");
  Port_worker=omp_get_thread_num();
  Port_require(Port_worker>=0 && Port_worker<Port_workers && omp_get_num_threads()==Port_workers,"real requested team");
  Port_context->Port_seen[Port_worker]++;
  Port_context->Port_level[Port_worker]=omp_get_level();
  Port_context->Port_active_level[Port_worker]=omp_get_active_level();
  Port_mc=1+Port_worker; Port_nog=0;
  Port_context->Port_function(Port_context->Port_data);
  Port_worker=-1;
}
void __real_GOMP_parallel(void (*)(void *),void *,unsigned,unsigned);
void __wrap_GOMP_parallel(void (*Port_function)(void *),void *Port_data,unsigned Port_threads,unsigned Port_flags) {
  if(!Port_active) { __real_GOMP_parallel(Port_function,Port_data,Port_threads,Port_flags); return; }
  Port_require(Port_teams++==0 && !Port_threads && !Port_flags && !omp_get_level(),"one original default parallel region");
  if(Port_active==Port_core) {
    Port_require(!Port_remote_pending,"all remote overlaps unpacked before parallel region");
    Port_matrix("remote_HCH",HCH,List_YOUSO[5],2);
  }
  struct Port_context Port_context={.Port_function=Port_function,.Port_data=Port_data};
  __real_GOMP_parallel(Port_callback,&Port_context,Port_threads,Port_flags);
  for(int Port_w=0;Port_w<Port_workers;Port_w++) {
    Port_require(Port_context.Port_seen[Port_w]==1,"each original worker joined");
    fprintf(Port_stream,"TEAM %d %d %d\n",Port_w,Port_context.Port_level[Port_w],Port_context.Port_active_level[Port_w]);
  }
  fprintf(Port_stream,"JOIN\n");
}
void __real_GOMP_barrier(void);
void __wrap_GOMP_barrier(void) {
  if(Port_worker>=0) Port_barriers[Port_worker]++;
  __real_GOMP_barrier();
}
void *__real_malloc(size_t);
void *__wrap_malloc(size_t Port_bytes) {
  void *Port_pointer=__real_malloc(Port_bytes);
  if(Port_worker>=0) Port_allocs[Port_worker]++;
  return Port_pointer;
}
void __real_free(void *);
void __wrap_free(void *Port_pointer) {
  if(Port_worker>=0) Port_frees[Port_worker]++;
  __real_free(Port_pointer);
}
void *__wrap_port_malloc(size_t Port_bytes) { return __wrap_malloc(Port_bytes); }
void __wrap_port_free(void *Port_pointer) { __wrap_free(Port_pointer); }

void __real_Get_Grid_XYZ(int,double *);
void __wrap_Get_Grid_XYZ(int Port_gn,double *Port_xyz0) {
  if(Port_active==Port_voronoi && Port_worker>=0) {
    while(Port_mc<=Matomnum && Port_nog==NumOLG[Port_mc][0]) { Port_mc+=Port_workers; Port_nog=0; }
    Port_require(Port_mc<=Matomnum && Port_gn==GridListAtom[Port_mc][Port_nog],"original atom/grid worker distribution");
    Port_grid[Port_worker]++;
  }
  __real_Get_Grid_XYZ(Port_gn,Port_xyz0);
}
double __real_Fuzzy_Weight(int,int,int,double,double,double);
double __wrap_Fuzzy_Weight(int Port_g,int Port_m,int Port_r,double Port_x,double Port_y,double Port_z) {
  if(Port_active==Port_voronoi && Port_worker>=0) {
    Port_require(Port_mc==Port_m && M2G[Port_mc]==Port_g && Port_r==0,"original fuzzy atom arguments");
    Port_fuzzy[Port_worker]++; Port_nog++;
  }
  return __real_Fuzzy_Weight(Port_g,Port_m,Port_r,Port_x,Port_y,Port_z);
}
void __real_xyz2spherical(double,double,double,double,double,double,double *);
void __wrap_xyz2spherical(double Port_x,double Port_y,double Port_z,double Port_x0,double Port_y0,double Port_z0,double *Port_s) {
  if(Port_active==Port_voronoi && Port_worker>=0) Port_xyz[Port_worker]++;
  __real_xyz2spherical(Port_x,Port_y,Port_z,Port_x0,Port_y0,Port_z0,Port_s);
}
int __real_MPI_Isend(const void *,int,MPI_Datatype,int,int,MPI_Comm,MPI_Request *);
int __wrap_MPI_Isend(const void *Port_data,int Port_count,MPI_Datatype Port_type,int Port_peer,int Port_tag,MPI_Comm Port_comm,MPI_Request *Port_request) {
  if(Port_active==Port_core) {
    fprintf(Port_stream,"SEND %d %d %d\n",Port_peer,Port_count,Port_type==MPI_DOUBLE);
    if(Port_type==MPI_DOUBLE) { Port_vector("send_OLP_CH",Port_data,Port_count); Port_sends++; }
    else Port_require(Port_type==MPI_INT && Port_count==1,"original size message");
  }
  return __real_MPI_Isend(Port_data,Port_count,Port_type,Port_peer,Port_tag,Port_comm,Port_request);
}
int __real_MPI_Recv(void *,int,MPI_Datatype,int,int,MPI_Comm,MPI_Status *);
int __wrap_MPI_Recv(void *Port_data,int Port_count,MPI_Datatype Port_type,int Port_peer,int Port_tag,MPI_Comm Port_comm,MPI_Status *Port_status) {
  int Port_result=__real_MPI_Recv(Port_data,Port_count,Port_type,Port_peer,Port_tag,Port_comm,Port_status);
  if(Port_active==Port_core) {
    fprintf(Port_stream,"RECEIVE %d %d %d\n",Port_peer,Port_count,Port_type==MPI_DOUBLE);
    if(Port_type==MPI_DOUBLE) {
      Port_require(!Port_remote_pending,"previous receive observed");
      Port_vector("receive_OLP_CH",Port_data,Port_count); Port_receives++;
      Port_remote_pending=Rcv_GAN[Port_peer][F_Rcv_Num_WK[Port_peer]];
    } else Port_require(Port_type==MPI_INT && Port_count==1,"original size receive");
  }
  return Port_result;
}
int __real_MPI_Bcast(void *,int,MPI_Datatype,int,MPI_Comm);
int __wrap_MPI_Bcast(void *Port_data,int Port_count,MPI_Datatype Port_type,int Port_root,MPI_Comm Port_comm) {
  int Port_result=__real_MPI_Bcast(Port_data,Port_count,Port_type,Port_root,Port_comm);
  if(Port_active==Port_voronoi) {
    int Port_g=Port_bcasts%atomnum+1,Port_component=Port_bcasts/atomnum;
    int Port_components=SpinP_switch==3 ? 4:2;
    static const char *Port_names[]={"VC0","VC1","VC2","VC3","Voronoi_Vol"};
    Port_require(Port_count==1 && Port_type==MPI_DOUBLE && Port_root==G2ID[Port_g] && Port_component<=Port_components,"original Voronoi broadcast extent/order");
    fprintf(Port_stream,"BCAST %d %d %d\n",Port_component,Port_g,Port_root);
    Port_vector(Port_names[Port_component==Port_components ? 4:Port_component],Port_data,1); Port_bcasts++;
  } else if(Port_active==Port_xmcd) {
    Port_require(!Port_bcasts++ && Port_count==3 && Port_type==MPI_DOUBLE && Port_root==0,"original pre_spin_moment broadcast");
    Port_vector("pre_spin_moment",Port_data,3);
    Port_require(memcmp(Port_data,Port_lcao_spin,3*sizeof(double))==0,"actual original lcao spin read");
  }
  return Port_result;
}
int __wrap_port_MPI_Bcast(void *Port_data,int Port_count,MPI_Datatype Port_type,int Port_root,MPI_Comm Port_comm) {
  return __wrap_MPI_Bcast(Port_data,Port_count,Port_type,Port_root,Port_comm);
}
int __real_MPI_Allreduce(const void *,void *,int,MPI_Datatype,MPI_Op,MPI_Comm);
int __wrap_MPI_Allreduce(const void *Port_send,void *Port_receive,int Port_count,MPI_Datatype Port_type,MPI_Op Port_op,MPI_Comm Port_comm) {
  if(Port_active==Port_xmcd) {
    /* Do not dereference Partial[3]. Original MPI call and printf still run. */
    static const int Port_indices[]={0,2,3};
    Port_require(Port_reduces<3 && Port_count==1 && Port_type==MPI_DOUBLE && Port_op==MPI_SUM,"original XMCD diagnostic reduction");
    fprintf(Port_stream,"DIAGNOSTIC_REDUCE %d\n",Port_indices[Port_reduces++]);
  }
  return __real_MPI_Allreduce(Port_send,Port_receive,Port_count,Port_type,Port_op,Port_comm);
}

static void Port_begin(int Port_kind,int Port_w,int Port_m,int Port_scf) {
  Port_workers=Port_w;
  Port_unit=Port_kind==Port_core ? "Core":Port_kind==Port_voronoi ? "Voronoi":"XMCD";
  if(Port_kind==Port_xmcd) snprintf(Port_call,sizeof(Port_call),"XMCD-w%d-m%d-i%d",Port_w,Port_m,Port_scf);
  else snprintf(Port_call,sizeof(Port_call),"%s-w%d",Port_unit,Port_w);
  char Port_path[4096];
  int Port_length=snprintf(Port_path,sizeof(Port_path),"%s.%s.rank%d",getenv("OPENMX_COREGROUP_SNAPSHOT"),Port_call,Port_rank);
  Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_path),"snapshot path");
  Port_stream=fopen(Port_path,"w"); Port_require(Port_stream!=NULL,"snapshot open");
  Port_values=0; Port_teams=0; Port_bcasts=0; Port_reduces=0; Port_sends=0; Port_receives=0; Port_remote_blocks=0; Port_remote_pending=0;
  memset(Port_ticks,0,sizeof(Port_ticks)); memset(Port_barriers,0,sizeof(Port_barriers));
  memset(Port_grid,0,sizeof(Port_grid)); memset(Port_fuzzy,0,sizeof(Port_fuzzy)); memset(Port_xyz,0,sizeof(Port_xyz));
  memset(Port_allocs,0,sizeof(Port_allocs)); memset(Port_frees,0,sizeof(Port_frees));
  fprintf(Port_stream,"PROFILE %s %d %d %d %d %d %d %d %d %d %d %d %d\n",Port_unit,
          Port_ranks,Port_rank,Port_w,atomnum,Matomnum,SpinP_switch,SO_switch,Solver,Cnt_switch,scf_convergence_flag,Port_m,Port_scf);
  fprintf(Port_stream,"SETTINGS %d %d %d %d %d %d %d\n",List_YOUSO[5],List_YOUSO[7],core_hole_state_flag,F_CH_flag,Voronoi_Charge_flag,xmcd_calc,xanes_gs_fileout);
  Port_pairs=0;
  for(int Port_a=1;Port_a<=atomnum;Port_a++) {
    fprintf(Port_stream,"ATOM %d %d %d\n",Port_a,WhatSpecies[Port_a],Spe_Total_NO[WhatSpecies[Port_a]]);
    Port_vector("Gxyz",Gxyz[Port_a]+1,3);
  }
  for(int Port_a=1;Port_a<=Matomnum;Port_a++) {
    int Port_g=M2G[Port_a]; fprintf(Port_stream,"OWNED %d %d %d\n",Port_a,Port_g,NumOLG[Port_a][0]);
    for(int Port_h=0;Port_h<=FNAN[Port_g];Port_h++) {
      int Port_j=natn[Port_g][Port_h]; Port_pairs++;
      fprintf(Port_stream,"PAIR %d %d %d %d\n",Port_a,Port_h,Port_j,F_G2M[Port_j]<=Matomnum);
      if(Port_kind==Port_core) {
        int Port_count=0;
        if(F_G2M[Port_j]<=Matomnum) for(int Port_k=0;Port_k<=FNAN[Port_g];Port_k++) Port_count+=RMI1[Port_a][Port_h][Port_k]>=0;
        fprintf(Port_stream,"MULTIPLY %d %d %d\n",Port_a,Port_h,Port_count);
      }
    }
  }
  if(Port_kind==Port_core) {
    double Port_parameters[]={base_core_hole_penalty_value,core_hole_state_ev};
    Port_vector("core_parameters",Port_parameters,2); Port_matrix("input_OLP",OLP,4,0);
  } else if(Port_kind==Port_xmcd) {
    double Port_spin[]={Total_SpinS,Total_SpinAngle0,Total_SpinAngle1,Total_SpinSx,Total_SpinSy,Total_SpinSz};
    Port_vector("actual_SCF_spin",Port_spin,6); Port_vector("original_lcao_spin",Port_lcao_spin,3);
    Port_matrix("input_OLP",OLP,1,1);
  } else {
    double Port_scf[]={Uele,ChemP,NormRD[0],GridVol}; Port_vector("actual_SCF",Port_scf,4);
    for(int Port_a=1;Port_a<=Matomnum;Port_a++) for(int Port_n=0;Port_n<NumOLG[Port_a][0];Port_n++) {
      int Port_mn=MGridListAtom[Port_a][Port_n];
      fprintf(Port_stream,"GRID %d %d %d %d %d\n",Port_a,Port_n,GridListAtom[Port_a][Port_n],CellListAtom[Port_a][Port_n],Port_mn);
      fprintf(Port_stream,"D input_Density_Grid %d",SpinP_switch==3 ? 4:2);
      for(int Port_p=0;Port_p<(SpinP_switch==3 ? 4:2);Port_p++) Port_bits(Density_Grid[Port_p][Port_mn]);
      fputc('\n',Port_stream);
    }
  }
  omp_set_dynamic(0); omp_set_num_threads(Port_w); Port_active=Port_kind;
  if(Port_rank==0) { printf("PORT_COREGROUP_ENTER %s\n",Port_call); fflush(stdout); }
}
static void Port_end(void) {
  int Port_kind=Port_active; Port_active=0;
  Port_require(Port_teams==1 && !Port_remote_pending,"target joined with all remote slots observed");
  if(Port_kind==Port_core) {
    Port_matrix("HCH",HCH,List_YOUSO[5],0); Port_matrix("OLP_CH",OLP_CH,4,0);
    if(SO_switch==1) { Port_matrix("iHCH",iHCH,List_YOUSO[5],0); Port_matrix("iHNL",iHNL,List_YOUSO[5],0); }
    Port_require(Port_receives==Port_remote_blocks,"every received overlap observed");
  } else if(Port_kind==Port_xmcd) {
    Port_require(Port_bcasts==1 && Port_reduces==3,"original XMCD collectives");
    Port_matrix("H_XMCD",H_XMCD,4,1);
  } else Port_require(Port_bcasts==(SpinP_switch==3 ? 5:3)*atomnum,"all defined Voronoi components");
  for(int Port_w=0;Port_w<Port_workers;Port_w++) {
    int Port_count=(Port_w+1)*Port_pairs/Port_workers-Port_w*Port_pairs/Port_workers;
    uint64_t Port_expected_grid=0,Port_expected_atoms=0;
    for(int Port_a=Port_w+1;Port_a<=Matomnum;Port_a+=Port_workers) { Port_expected_grid+=(uint64_t)NumOLG[Port_a][0]; Port_expected_atoms++; }
    Port_require(Port_ticks[Port_w]==(uint64_t)(Port_kind==Port_core ? 2*Port_count:Port_kind==Port_xmcd ? Port_count:0),"original per-pair timing calls");
    Port_require(Port_barriers[Port_w]==(uint64_t)(Port_kind!=Port_voronoi),"original explicit barrier");
    Port_require(Port_grid[Port_w]==(Port_kind==Port_voronoi ? Port_expected_grid:0) && Port_fuzzy[Port_w]==Port_grid[Port_w],"original grid/fuzzy counts");
    Port_require(Port_xyz[Port_w]==(Port_kind==Port_voronoi && SpinP_switch==3 ? Port_expected_atoms:0),"original spherical call per NC atom");
    Port_require(Port_allocs[Port_w]==Port_frees[Port_w],"worker scratch allocation/free balance");
    fprintf(Port_stream,"WORKER %d %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 "\n",Port_w,Port_ticks[Port_w],Port_barriers[Port_w],Port_grid[Port_w],Port_fuzzy[Port_w],Port_xyz[Port_w],Port_allocs[Port_w],Port_frees[Port_w]);
  }
  fprintf(Port_stream,"COVERAGE %d %d %d %d %d %d\nRETURNED\nEND %" PRIu64 "\n",Port_pairs,Port_bcasts,Port_reduces,Port_sends,Port_receives,Port_remote_blocks,Port_values);
  Port_require(fclose(Port_stream)==0,"snapshot close"); Port_stream=NULL;
  if(Port_rank==0) { printf("PORT_COREGROUP_RETURNED %s\n",Port_call); fflush(stdout); }
}
static void Port_initialize(void) {
  MPI_Comm_rank(mpi_comm_level1,&Port_rank); MPI_Comm_size(mpi_comm_level1,&Port_ranks);
  Port_require(getenv("OPENMX_COREGROUP_SNAPSHOT") && getenv("OPENMX_COREGROUP_OUTPUTS") && omp_get_max_threads()==1 && !Cnt_switch,"original one-worker prefix and uncontracted input");
}
double __real_Set_CoreHoleMatrix(double *****);
double __wrap_Set_CoreHoleMatrix(double *****Port_h) {
  Port_initialize();
  Port_require(Port_h==HCH && core_hole_state_flag==1 && SpinP_switch==1 && SO_switch==0 && !Port_done,"original C2H2 core-hole dispatch");
  for(int Port_step=0;Port_step<3;Port_step++) {
    Port_begin(Port_core,Port_sequence[Port_step],-1,-1);
    (void)__real_Set_CoreHoleMatrix(Port_h); Port_end();
  }
  if(Port_rank==0) { puts("PORT_COREGROUP_CORE_RETURNED: original initialization; SCF not executed"); fflush(stdout); }
  MPI_Finalize(); exit(0);
}
static void Port_copy_voronoi(void) {
  MPI_Barrier(mpi_comm_level1);
  if(Port_rank==0) {
    char Port_source[4096],Port_destination[4096];
    int Port_n=snprintf(Port_source,sizeof(Port_source),"%s%s.VC",filepath,filename);
    Port_require(Port_n>0 && (size_t)Port_n<sizeof(Port_source),"VC source path");
    Port_n=snprintf(Port_destination,sizeof(Port_destination),"%s/%s.VC",getenv("OPENMX_COREGROUP_OUTPUTS"),Port_call);
    Port_require(Port_n>0 && (size_t)Port_n<sizeof(Port_destination),"VC destination path");
    FILE *Port_in=fopen(Port_source,"rb"),*Port_out=fopen(Port_destination,"wb");
    Port_require(Port_in && Port_out,"original VC output");
    char Port_buffer[8192]; size_t Port_count;
    while((Port_count=fread(Port_buffer,1,sizeof(Port_buffer),Port_in))) Port_require(fwrite(Port_buffer,1,Port_count,Port_out)==Port_count,"VC copy");
    Port_require(!ferror(Port_in) && fclose(Port_in)==0 && fclose(Port_out)==0,"VC copy complete");
  }
}
static double *****Port_xmcd_storage(void) {
  double *****Port_h=malloc(4*sizeof(*Port_h)); Port_require(Port_h!=NULL,"XMCD component storage");
  for(int Port_p=0;Port_p<4;Port_p++) {
    Port_h[Port_p]=malloc((size_t)(Matomnum+1)*sizeof(**Port_h)); Port_require(Port_h[Port_p]!=NULL,"XMCD atom storage");
    Port_h[Port_p][0]=NULL;
    PORT_FOR_LOCAL_ORBITALS(Port_a, Port_g, Port_ni, Spe_Total_NO) {
      Port_h[Port_p][Port_a]=malloc((size_t)(FNAN[Port_g]+1)*sizeof(***Port_h)); Port_require(Port_h[Port_p][Port_a]!=NULL,"XMCD pair storage");
      for(int Port_h0=0;Port_h0<=FNAN[Port_g];Port_h0++) {
        int Port_nj=Spe_Total_NO[WhatSpecies[natn[Port_g][Port_h0]]];
        Port_h[Port_p][Port_a][Port_h0]=malloc((size_t)Port_ni*sizeof(****Port_h)); Port_require(Port_h[Port_p][Port_a][Port_h0]!=NULL,"XMCD row storage");
        for(int Port_i=0;Port_i<Port_ni;Port_i++) {
          Port_h[Port_p][Port_a][Port_h0][Port_i]=malloc((size_t)Port_nj*sizeof(double));
          Port_require(Port_h[Port_p][Port_a][Port_h0][Port_i]!=NULL,"XMCD numerical storage without initialization");
        }
      }
    }
  }
  return Port_h;
}
static void Port_xmcd_free(double *****Port_h) {
  for(int Port_p=0;Port_p<4;Port_p++) {
    PORT_FOR_LOCAL_ORBITALS(Port_a, Port_g, Port_ni, Spe_Total_NO) {
      for(int Port_h0=0;Port_h0<=FNAN[Port_g];Port_h0++) {
        for(int Port_i=0;Port_i<Port_ni;Port_i++) free(Port_h[Port_p][Port_a][Port_h0][Port_i]);
        free(Port_h[Port_p][Port_a][Port_h0]);
      }
      free(Port_h[Port_p][Port_a]);
    }
    free(Port_h[Port_p]);
  }
  free(Port_h);
}
double Set_XMCD_penalty(int,double *,int);
static void Port_xmcd_history(void) {
  double *****Port_saved=H_XMCD; char Port_saved_file[500]; double Port_pre[3];
  Port_require(SpinP_switch==3 && !xmcd_calc && xanes_gs_fileout==1 && !Port_saved,"explicit XMCD API storage profile");
  memcpy(Port_saved_file,xanes_gs_file,sizeof(Port_saved_file));
  int Port_length=snprintf(xanes_gs_file,500,"%s.lcao",filename);
  Port_require(Port_length>0 && Port_length<500,"original lcao basename");
  if(Port_rank==0) {
    char Port_path[4096]; Port_length=snprintf(Port_path,sizeof(Port_path),"%s%s",filepath,xanes_gs_file);
    Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_path),"original lcao path");
    FILE *Port_file=fopen(Port_path,"rb"); int Port_header[5]; double Port_energy;
    Port_require(Port_file!=NULL && fread(Port_header,sizeof(int),5,Port_file)==5 && fread(&Port_energy,sizeof(double),1,Port_file)==1 && fread(Port_lcao_spin,sizeof(double),3,Port_file)==3,"original full lcao header");
    Port_require(Port_header[0]==5 && Port_header[1]==10 && Port_header[4]==3 && isfinite(Port_energy),"original CH_NC lcao extent");
    int Port_count=0; double Port_value;
    while(fread(&Port_value,sizeof(double),1,Port_file)==1) { Port_require(isfinite(Port_value),"original finite lcao coefficient"); Port_count++; }
    Port_require(Port_count==4*Port_header[0]*Port_header[1] && !ferror(Port_file) && fclose(Port_file)==0,"full original lcao coefficient payload");
  }
  MPI_Bcast(Port_lcao_spin,3,MPI_DOUBLE,0,mpi_comm_level1);
  H_XMCD=Port_xmcd_storage();
  for(int Port_step=0;Port_step<3;Port_step++) for(int Port_scf=0;Port_scf<=1;Port_scf++) for(int Port_m=0;Port_m<=1;Port_m++) {
    Port_begin(Port_xmcd,Port_sequence[Port_step],Port_m,Port_scf);
    (void)Set_XMCD_penalty(Port_m,Port_pre,Port_scf); Port_end();
  }
  Port_xmcd_free(H_XMCD); H_XMCD=Port_saved; memcpy(xanes_gs_file,Port_saved_file,sizeof(Port_saved_file));
}
void __real_Voronoi_Charge(void);
void __wrap_Voronoi_Charge(void) {
  Port_initialize();
  Port_require(Voronoi_Charge_flag==1 && scf_convergence_flag==1 && !Port_done,"original post-SCF Voronoi caller");
  for(int Port_step=0;Port_step<3;Port_step++) {
    Port_begin(Port_voronoi,Port_sequence[Port_step],-1,-1);
    __real_Voronoi_Charge(); Port_end(); Port_copy_voronoi();
  }
  if(SpinP_switch==3) Port_xmcd_history();
  omp_set_num_threads(1); Port_done=1;
}
void __real_Make_FracCoord(char *);
void __wrap_Make_FracCoord(char *Port_input) {
  if(Port_done) {
    Port_require(omp_get_max_threads()==1 && !Port_active,"original Voronoi caller resumed");
    if(Port_rank==0) { puts("PORT_COREGROUP_POST_SCF_RETURNED: original Voronoi caller; XMCD explicit API history"); fflush(stdout); }
    MPI_Finalize(); exit(0);
  }
  __real_Make_FracCoord(Port_input);
}
