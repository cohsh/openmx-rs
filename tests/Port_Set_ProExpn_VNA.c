/* Observe the real VNA prefix. Numerical kernels, arrays and clocks are real;
 * physical rows are emitted only after joins or on the serial MPI path. */
#include <stdint.h>
#include <stdbool.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <omp.h>
#include <mpi.h>
#include "Port_local_orbitals.h"

extern int atomnum,Matomnum,SpeciesNum,List_YOUSO[60];
extern int *M2G,*FNAN,**natn,**ncn,*WhatSpecies,*F_G2M,***RMI1;
extern int *Spe_Total_NO,*Spe_MaxL_Basis,**Spe_Num_Basis,*F_Rcv_Num_WK,**Rcv_GAN,*F_TopMAN;
extern double **Gxyz,**atv,**Dis,*Spe_Atom_Cut1,GL_NormK[302];
extern float *****DS_VNA;
extern double ****HVNA,*****HVNA2,*****HVNA3;
static FILE *Port_stream;
static int Port_active,Port_rank,Port_ranks,Port_workers,Port_phase,Port_pairs;
static int Port_bessel_total,Port_bessel_spe,Port_bessel_l,Port_bessel_mul;
static size_t Port_bessel_nodes,Port_serial_allocs;
static double ****Port_Bessel_Pro00,****Port_Bessel_Pro01,**Port_NLH,*Port_cond_snapshot;
static int Port_remote_global,Port_remote_original,Port_remote_pending,Port_remote_active;
static int Port_serial_tick,Port_serial_mc,Port_search_j,Port_search_k,Port_cond_j,Port_cond_k;
static uint64_t Port_calls[6],Port_ticks[6][4],Port_allocs[6][4],Port_frees[6][4];
static uint64_t Port_root_frees[6][4],Port_pair_root_frees[6][4],Port_xyz[6][4],Port_damping[6][4],Port_rf[4];
static uint64_t Port_float_values,Port_double_values,Port_sends,Port_receives,Port_remote_buffers,Port_onsite;
static _Thread_local int Port_region=-1,Port_worker=-1,Port_local,Port_h,Port_loop_calls;
static _Thread_local size_t Port_root_at[12],Port_root_size[12],Port_alloc_base,Port_pair_alloc_base,Port_pair_extent;
static _Thread_local void *Port_roots[12],*Port_pair_roots[4];
static _Thread_local int Port_root_count,Port_pair_freed,Port_pair_allocated;

static void Port_require(int Port_condition,const char *Port_message) {
  if(!Port_condition) { fprintf(stderr,"Port_Set_ProExpn_VNA: %s rank=%d phase=%d worker=%d\n",Port_message,Port_rank,Port_phase,Port_worker);MPI_Abort(MPI_COMM_WORLD,94);abort(); }
}
static void Port_double(const char *Port_name,const double *Port_array,int Port_count) {
  fprintf(Port_stream,"D %s %d",Port_name,Port_count);
  for(int Port_i=0;Port_i<Port_count;Port_i++) { uint64_t Port_bits;memcpy(&Port_bits,Port_array+Port_i,sizeof(Port_bits));fprintf(Port_stream," %016" PRIx64,Port_bits); }
  fputc('\n',Port_stream);Port_double_values+=(uint64_t)Port_count;
}
static void Port_float(const char *Port_name,const float *Port_array,int Port_count) {
  fprintf(Port_stream,"F %s %d",Port_name,Port_count);
  for(int Port_i=0;Port_i<Port_count;Port_i++) { uint32_t Port_bits;memcpy(&Port_bits,Port_array+Port_i,sizeof(Port_bits));fprintf(Port_stream," %08" PRIx32,Port_bits); }
  fputc('\n',Port_stream);Port_float_values+=(uint64_t)Port_count;
}
static void Port_DS(int Port_mc,int Port_global,int Port_derivatives) {
  int Port_columns=(List_YOUSO[35]+1)*(List_YOUSO[35]+1)*List_YOUSO[34];
  fprintf(Port_stream,"DS_BLOCK %d %d %d\n",Port_mc,Port_global,Port_derivatives);
  for(int Port_h0=0;Port_h0<=FNAN[Port_global];Port_h0++) for(int Port_k=0;Port_k<Port_derivatives;Port_k++)
    for(int Port_i=0;Port_i<Spe_Total_NO[WhatSpecies[Port_global]];Port_i++) Port_float("DS_VNA",DS_VNA[Port_k][Port_mc][Port_h0][Port_i],Port_columns);
}
static void Port_H(int Port_remote_only) {
  fprintf(Port_stream,"HVNA_BLOCK %d\n",Port_remote_only);
  PORT_FOR_LOCAL_ORBITALS(Port_mc, Port_global, Port_count, Spe_Total_NO) {
    for(int Port_h0=0;Port_h0<=FNAN[Port_global];Port_h0++) {
      int Port_other=natn[Port_global][Port_h0];if(Port_remote_only && F_G2M[Port_other]<=Matomnum)continue;
      for(int Port_i=0;Port_i<Port_count;Port_i++) Port_double("HVNA",HVNA[Port_mc][Port_h0][Port_i],Spe_Total_NO[WhatSpecies[Port_other]]);
    }
  }
}
static void Port_H23(int Port_three) {
  double *****Port_array=Port_three?HVNA3:HVNA2;
  for(int Port_mc=1;Port_mc<=Matomnum;Port_mc++) for(int Port_h0=0;Port_h0<=FNAN[M2G[Port_mc]];Port_h0++) {
    int Port_global=Port_three?natn[M2G[Port_mc]][Port_h0]:M2G[Port_mc],Port_count=Spe_Total_NO[WhatSpecies[Port_global]];
    fprintf(Port_stream,"H23_BLOCK %d %d %d %d\n",Port_three,Port_mc,Port_h0,Port_count);
    for(int Port_k=0;Port_k<4;Port_k++) for(int Port_i=0;Port_i<Port_count;Port_i++) Port_double(Port_three?"HVNA3":"HVNA2",Port_array[Port_k][Port_mc][Port_h0][Port_i],Port_count);
  }
}
static void Port_onsite_check(void) {
  PORT_FOR_LOCAL_ORBITALS(Port_mc, Port_global, Port_count, Spe_Total_NO) {
    for(int Port_i=0;Port_i<Port_count;Port_i++) for(int Port_j=0;Port_j<Port_count;Port_j++) {
      double Port_sum=0.0;for(int Port_h0=0;Port_h0<=FNAN[M2G[Port_mc]];Port_h0++) Port_sum+=HVNA2[0][Port_mc][Port_h0][Port_i][Port_j];
      Port_require(memcmp(&Port_sum,&HVNA[Port_mc][0][Port_i][Port_j],sizeof(Port_sum))==0,"original ascending h_AN onsite aggregation");Port_onsite++;
    }
  }
}
static void Port_select_pair(int Port_index) {
  Port_local=1;while(Port_local<=Matomnum && Port_index>FNAN[M2G[Port_local]]) { Port_index-=FNAN[M2G[Port_local]]+1;Port_local++; }
  Port_require(Port_local<=Matomnum,"flattened pair bound");Port_h=Port_index;
}
static int Port_next_conditional(void) {
  int Port_global=M2G[Port_serial_mc];
  for(;Port_search_j<=FNAN[Port_global];Port_search_j++,Port_search_k=0) {
    if(F_G2M[natn[Port_global][Port_search_j]]!=Port_remote_original)continue;
    for(;Port_search_k<=FNAN[Port_global];Port_search_k++) if(RMI1[Port_serial_mc][Port_search_j][Port_search_k]>=0) {
      Port_cond_j=Port_search_j;Port_cond_k=Port_search_k++;return 1;
    }
  }
  return 0;
}
static void Port_clock_observe(void) {
  if(Port_region==1 || Port_region>=3) {
    uint64_t Port_tick=Port_ticks[Port_region][Port_worker]++;
    if(Port_tick%2==0) {
      if(Port_region==3) { Port_local=Port_worker*Matomnum/Port_workers+1+(int)(Port_tick/2);Port_h=-1;Port_require(Port_local<(Port_worker+1)*Matomnum/Port_workers+1,"original atom bounds"); }
      else { int Port_pair=Port_worker*Port_pairs/Port_workers+(int)(Port_tick/2);Port_require(Port_pair<(Port_worker+1)*Port_pairs/Port_workers,"original pair bounds");Port_select_pair(Port_pair); }
      if(Port_region>=4) {
        int Port_global=Port_region==5?natn[M2G[Port_local]][Port_h]:M2G[Port_local];
        Port_pair_extent=(size_t)(2*Spe_MaxL_Basis[WhatSpecies[Port_global]]+3);
        Port_pair_alloc_base=Port_allocs[Port_region][Port_worker];Port_pair_freed=0;Port_pair_allocated=0;memset(Port_pair_roots,0,sizeof(Port_pair_roots));
      }
    } else if(Port_region>=4) Port_require(Port_pair_freed==4 && Port_pair_allocated==4,"four same-worker per-pair SphB roots");
  } else if(Port_active && Port_phase==2 && Port_remote_active) {
    if(Port_serial_tick%2==0) {
      Port_serial_mc=Port_serial_tick/2+1;Port_search_j=0;Port_search_k=0;
      if(Port_remote_pending) { Port_DS(Matomnum+1,Port_remote_global,1);Port_remote_pending=0;Port_remote_buffers++; }
    } else { Port_require(!Port_next_conditional(),"all original conditional k loops ran");if(Port_serial_mc==Matomnum)Port_remote_active=0; }
    Port_serial_tick++;
  }
}
#ifdef PORT_RUST
void __real_port_dtime(double *);
void __wrap_port_dtime(double *Port_t) { Port_clock_observe();__real_port_dtime(Port_t); }
#else
void __real_dtime(double *);
void __wrap_dtime(double *Port_t) { Port_clock_observe();__real_dtime(Port_t); }
#endif

struct Port_context { void (*Port_function)(void *);void *Port_data;int Port_id,Port_team,Port_rows,Port_columns;int Port_levels[4],Port_active_levels[4]; };
static void Port_static_bounds(int Port_rows,int Port_team,int Port_id,int *Port_first,int *Port_last) {
  int Port_q=Port_rows/Port_team,Port_r=Port_rows%Port_team;
  *Port_first=Port_id*Port_q+(Port_id<Port_r?Port_id:Port_r);*Port_last=*Port_first+Port_q+(Port_id<Port_r);
}
static void Port_callback(void *Port_raw) {
  struct Port_context *Port_context=Port_raw;Port_require(Port_region==-1,"unexpected nesting");
  Port_region=Port_context->Port_id;Port_worker=omp_get_thread_num();Port_loop_calls=0;
  Port_require(omp_get_num_threads()==Port_context->Port_team && Port_worker>=0 && Port_worker<Port_context->Port_team,"actual team size");
  Port_context->Port_levels[Port_worker]=omp_get_level();Port_context->Port_active_levels[Port_worker]=omp_get_active_level();
  Port_root_count=0;memset(Port_roots,0,sizeof(Port_roots));Port_alloc_base=Port_allocs[Port_region][Port_worker];
  uint64_t Port_tick_base=Port_ticks[Port_region][Port_worker],Port_rf_base=Port_rf[Port_worker];
  size_t Port_a=(size_t)List_YOUSO[25]+1,Port_b=(size_t)List_YOUSO[24],Port_c=2*Port_a+1,Port_mat=1+Port_c;
  if(Port_region==1) {
    size_t Port_d=(size_t)(List_YOUSO[34]*(List_YOUSO[35]+1)),Port_tmp=1+Port_a+Port_a*Port_b+Port_a*Port_b*Port_c+Port_a*Port_b*Port_c*Port_d,Port_sum=1+Port_a+Port_a*Port_b;
    Port_root_count=12;
    for(int Port_i=0;Port_i<4;Port_i++) { Port_root_at[Port_i]=(size_t)Port_i*Port_tmp;Port_root_size[Port_i]=sizeof(void *)*Port_a; }
    for(int Port_i=0;Port_i<2;Port_i++) { Port_root_at[4+Port_i]=4*Port_tmp+(size_t)Port_i*Port_sum;Port_root_size[4+Port_i]=sizeof(void *)*Port_a; }
    for(int Port_i=0;Port_i<4;Port_i++) { Port_root_at[6+Port_i]=4*Port_tmp+2*Port_sum+(size_t)Port_i*Port_mat;Port_root_size[6+Port_i]=sizeof(void *)*Port_c; }
    for(int Port_i=0;Port_i<2;Port_i++) { Port_root_at[10+Port_i]=4*Port_tmp+2*Port_sum+4*Port_mat+(size_t)Port_i;Port_root_size[10+Port_i]=300*sizeof(double); }
  } else if(Port_region==3) { Port_root_count=1;Port_root_at[0]=0;Port_root_size[0]=(size_t)List_YOUSO[7]*sizeof(void *); }
  else if(Port_region>=4) {
    size_t Port_tmp=1+Port_a+Port_a*Port_b+Port_a*Port_b*Port_c+Port_a*Port_b*Port_c*Port_a+Port_a*Port_b*Port_c*Port_a*Port_b;Port_root_count=8;
    for(int Port_i=0;Port_i<4;Port_i++) { Port_root_at[Port_i]=(size_t)Port_i*Port_tmp;Port_root_size[Port_i]=sizeof(void *)*Port_a;Port_root_at[4+Port_i]=4*Port_tmp+(size_t)Port_i*Port_mat;Port_root_size[4+Port_i]=sizeof(void *)*Port_c; }
  }
  Port_context->Port_function(Port_context->Port_data);
  if(Port_region==0) Port_require(Port_rf[Port_worker]-Port_rf_base==(uint64_t)((Port_worker+1)*300/Port_workers-Port_worker*300/Port_workers),"GL300 worker bounds");
  else if(Port_region==2) {
    int Port_first,Port_last;Port_static_bounds(Port_context->Port_rows,Port_context->Port_team,Port_worker,&Port_first,&Port_last);
#ifdef PORT_RUST
    Port_require(Port_loop_calls==1,"actual libgomp static range");
#endif
    for(int Port_m=Port_first;Port_m<Port_last;Port_m++) memcpy(Port_cond_snapshot+(size_t)Port_m*Port_context->Port_columns,Port_NLH[Port_m],sizeof(double)*(size_t)Port_context->Port_columns);
  } else {
    int Port_count=Port_region==3?Matomnum:Port_pairs;
    Port_require(Port_ticks[Port_region][Port_worker]-Port_tick_base==2*(uint64_t)((Port_worker+1)*Port_count/Port_workers-Port_worker*Port_count/Port_workers),"actual atom/pair visit count");
    Port_require(Port_allocs[Port_region][Port_worker]==Port_frees[Port_region][Port_worker],"worker allocation/free balance");
    Port_require(Port_root_frees[Port_region][Port_worker]==(uint64_t)Port_root_count,"same-worker persistent root frees");
  }
  Port_region=-1;Port_worker=-1;
}
void *__real_malloc(size_t);
void __real_free(void *);
void __real_GOMP_parallel(void (*)(void *),void *,unsigned,unsigned);
void __wrap_GOMP_parallel(void (*Port_function)(void *),void *Port_data,unsigned Port_threads,unsigned Port_flags) {
  if(!Port_active) { __real_GOMP_parallel(Port_function,Port_data,Port_threads,Port_flags);return; }
  int Port_id=Port_phase;Port_require(Port_id>=0 && Port_id<6,"original six regions");Port_calls[Port_id]++;
  struct Port_context Port_context={.Port_function=Port_function,.Port_data=Port_data,.Port_id=Port_id,.Port_team=Port_workers};
  if(Port_id==2) {
    Port_require(Port_remote_active && Port_next_conditional(),"original remote j/k order");
    Port_context.Port_rows=Spe_Total_NO[WhatSpecies[M2G[Port_serial_mc]]];Port_context.Port_columns=Spe_Total_NO[WhatSpecies[Port_remote_global]];
    Port_context.Port_team=Port_context.Port_rows>8?Port_workers:1;
    Port_require(Port_threads==(unsigned)(Port_context.Port_rows>8?0:1),"original if clause team request");
    Port_cond_snapshot=__real_malloc(sizeof(double)*(size_t)Port_context.Port_rows*Port_context.Port_columns);Port_require(Port_cond_snapshot!=NULL,"observer snapshot allocation");
    fprintf(Port_stream,"CONDITIONAL %d %d %d %d %d\n",Port_serial_mc,Port_cond_j,Port_cond_k,Port_context.Port_rows,Port_context.Port_columns);
  } else Port_require(Port_threads==0,"original default team request");
  if(Port_id==3)Port_H(1);
  if(Port_id==5) { Port_onsite_check();Port_H(0); }
  __real_GOMP_parallel(Port_callback,&Port_context,Port_threads,Port_flags);
  fprintf(Port_stream,"TEAM %d %" PRIu64 " %u %d",Port_id,Port_calls[Port_id],Port_threads,Port_context.Port_team);
  for(int Port_w=0;Port_w<Port_context.Port_team;Port_w++) { Port_require(Port_context.Port_levels[Port_w]==1 && Port_context.Port_active_levels[Port_w]==(Port_context.Port_team>1),"parallel and active nesting levels");fprintf(Port_stream," %d %d",Port_context.Port_levels[Port_w],Port_context.Port_active_levels[Port_w]); }fputc('\n',Port_stream);
  if(Port_id==0) {
    Port_double("Bessel_Pro00",Port_Bessel_Pro00[Port_bessel_spe][Port_bessel_l][Port_bessel_mul],300);Port_double("Bessel_Pro01",Port_Bessel_Pro01[Port_bessel_spe][Port_bessel_l][Port_bessel_mul],300);
    Port_bessel_mul++;
    while(Port_bessel_spe<SpeciesNum && Port_bessel_mul>=Spe_Num_Basis[Port_bessel_spe][Port_bessel_l]) { Port_bessel_mul=0;Port_bessel_l++;if(Port_bessel_l>Spe_MaxL_Basis[Port_bessel_spe]) { Port_bessel_l=0;Port_bessel_spe++; } }
    if(Port_calls[0]==(uint64_t)Port_bessel_total)Port_phase=1;
  } else if(Port_id==1) { for(int Port_mc=1;Port_mc<=Matomnum;Port_mc++)Port_DS(Port_mc,M2G[Port_mc],4);Port_phase=2; }
  else if(Port_id==2) {
    for(int Port_w=0;Port_w<Port_context.Port_team;Port_w++) { int Port_first,Port_last;Port_static_bounds(Port_context.Port_rows,Port_context.Port_team,Port_w,&Port_first,&Port_last);fprintf(Port_stream,"STATIC %d %d %d\n",Port_w,Port_first,Port_last); }
    Port_double("NLH",Port_cond_snapshot,Port_context.Port_rows*Port_context.Port_columns);__real_free(Port_cond_snapshot);Port_cond_snapshot=NULL;
  } else if(Port_id==3) { Port_H(0);Port_phase=4; }
  else { Port_H23(Port_id==5);Port_phase=Port_id+1; }
}
bool __real_GOMP_loop_static_start(long,long,long,long,long *,long *);
bool __wrap_GOMP_loop_static_start(long Port_start,long Port_end,long Port_increment,long Port_chunk,long *Port_first,long *Port_last) {
  bool Port_result=__real_GOMP_loop_static_start(Port_start,Port_end,Port_increment,Port_chunk,Port_first,Port_last);
  if(Port_region==2) { int Port_a,Port_b;Port_static_bounds((int)Port_end,omp_get_num_threads(),Port_worker,&Port_a,&Port_b);Port_require(Port_start==0 && Port_increment==1 && Port_chunk==0 && Port_result && *Port_first==Port_a && *Port_last==Port_b,"default static quotient/remainder bounds");Port_loop_calls++; }
  return Port_result;
}
void __real_GOMP_barrier(void);
void __wrap_GOMP_barrier(void) { Port_require(Port_region<0,"no original explicit barrier in VNA regions");__real_GOMP_barrier(); }
void *__wrap_malloc(size_t Port_size) {
  void *Port_pointer=__real_malloc(Port_size);
  if(Port_region>=0) {
    size_t Port_index=(size_t)Port_allocs[Port_region][Port_worker]++-Port_alloc_base;
    for(int Port_i=0;Port_i<Port_root_count;Port_i++) if(Port_index==Port_root_at[Port_i]) { Port_require(Port_size==Port_root_size[Port_i] && Port_pointer!=NULL,"private root dimensions");Port_roots[Port_i]=Port_pointer; }
    if(Port_region>=4 && Port_ticks[Port_region][Port_worker]%2) {
      size_t Port_pair_index=(size_t)Port_allocs[Port_region][Port_worker]-1-Port_pair_alloc_base,Port_at[4]={0,1+Port_pair_extent,2*(1+Port_pair_extent),2*(1+Port_pair_extent)+1};
      for(int Port_i=0;Port_i<4;Port_i++) if(Port_pair_index==Port_at[Port_i]) { Port_require(Port_size==Port_pair_extent*(Port_i<2?sizeof(void *):sizeof(double)) && Port_pointer!=NULL,"per-pair SphB dimensions");Port_pair_roots[Port_i]=Port_pointer;Port_pair_allocated++; }
    }
  } else if(Port_active && Port_phase==0) {
    if(Port_serial_allocs==4)Port_Bessel_Pro00=Port_pointer;
    if(Port_serial_allocs==4+Port_bessel_nodes)Port_Bessel_Pro01=Port_pointer;
    Port_serial_allocs++;
  } else if(Port_active && Port_phase==2 && Port_NLH==NULL) { Port_require(Port_size==(size_t)List_YOUSO[7]*sizeof(double *),"serial shared NLH root");Port_NLH=Port_pointer; }
  return Port_pointer;
}
void __wrap_free(void *Port_pointer) {
  if(Port_region>=0) {
    Port_frees[Port_region][Port_worker]++;
    for(int Port_i=0;Port_i<Port_root_count;Port_i++) if(Port_pointer && Port_pointer==Port_roots[Port_i]) { Port_roots[Port_i]=NULL;Port_root_frees[Port_region][Port_worker]++; }
    if(Port_region>=4) for(int Port_i=0;Port_i<4;Port_i++) if(Port_pointer && Port_pointer==Port_pair_roots[Port_i]) { Port_pair_roots[Port_i]=NULL;Port_pair_freed++;Port_pair_root_frees[Port_region][Port_worker]++; }
  } else if(Port_active && Port_phase==2 && Port_pointer==Port_NLH) { Port_require(!Port_remote_active && !Port_remote_pending,"complete remote path");Port_NLH=NULL;Port_phase=3; }
  __real_free(Port_pointer);
}
void *__wrap_port_malloc(size_t Port_size) { return __wrap_malloc(Port_size); }
void __wrap_port_free(void *Port_pointer) { __wrap_free(Port_pointer); }
double __real_RF_BesselF(int,int,int,double);
double __wrap_RF_BesselF(int Port_spe,int Port_l,int Port_mul,double Port_r) {
  if(Port_region==0) { int Port_count=(Port_worker+1)*300/Port_workers-Port_worker*300/Port_workers;int Port_i=Port_worker*300/Port_workers+(int)(Port_rf[Port_worker]%(uint64_t)Port_count);Port_require(Port_spe==Port_bessel_spe && Port_l==Port_bessel_l && Port_mul==Port_bessel_mul && Port_r==GL_NormK[Port_i],"original RF_BesselF grid and species");Port_rf[Port_worker]++; }
  return __real_RF_BesselF(Port_spe,Port_l,Port_mul,Port_r);
}
void __real_xyz2spherical(double,double,double,double,double,double,double *);
void __wrap_xyz2spherical(double Port_x,double Port_y,double Port_z,double Port_xo,double Port_yo,double Port_zo,double *Port_s) {
  if(Port_region==1 || Port_region>=4) {
    int Port_global=M2G[Port_local],Port_other=natn[Port_global][Port_h],Port_cell=ncn[Port_global][Port_h];double Port_expected[3];
    for(int Port_i=0;Port_i<3;Port_i++)Port_expected[Port_i]=Port_region==5?Gxyz[Port_global][Port_i+1]-Gxyz[Port_other][Port_i+1]-atv[Port_cell][Port_i+1]:Gxyz[Port_other][Port_i+1]+atv[Port_cell][Port_i+1]-Gxyz[Port_global][Port_i+1];
    Port_require(Port_x==Port_expected[0] && Port_y==Port_expected[1] && Port_z==Port_expected[2] && Port_xo==0 && Port_yo==0 && Port_zo==0,"original pair coordinates");Port_xyz[Port_region][Port_worker]++;
  }
  __real_xyz2spherical(Port_x,Port_y,Port_z,Port_xo,Port_yo,Port_zo,Port_s);
}
double __real_dampingF(double,double);
double __wrap_dampingF(double Port_cut,double Port_distance) {
  if(Port_region==3) {
    int Port_global=M2G[Port_local];do { Port_h++; } while(Port_h<=FNAN[Port_global] && F_G2M[natn[Port_global][Port_h]]>Matomnum);
    Port_require(Port_h<=FNAN[Port_global],"local HVNA neighbor order");int Port_other=natn[Port_global][Port_h];
    Port_require(Port_cut==Spe_Atom_Cut1[WhatSpecies[Port_global]]+Spe_Atom_Cut1[WhatSpecies[Port_other]] && Port_distance==Dis[Port_global][Port_h],"local HVNA damping arguments");Port_damping[3][Port_worker]++;
  }
  return __real_dampingF(Port_cut,Port_distance);
}
int __real_MPI_Isend(const void *,int,MPI_Datatype,int,int,MPI_Comm,MPI_Request *);
int __wrap_MPI_Isend(const void *Port_buffer,int Port_count,MPI_Datatype Port_type,int Port_dest,int Port_tag,MPI_Comm Port_comm,MPI_Request *Port_request) {
  if(Port_active && Port_type==MPI_FLOAT) { Port_require(Port_region==-1 && Port_phase==2,"serial float send");Port_sends++;fprintf(Port_stream,"SEND %d %d\n",Port_dest,Port_count);Port_float("send_DS_VNA",Port_buffer,Port_count); }
  return __real_MPI_Isend(Port_buffer,Port_count,Port_type,Port_dest,Port_tag,Port_comm,Port_request);
}
int __real_MPI_Recv(void *,int,MPI_Datatype,int,int,MPI_Comm,MPI_Status *);
int __wrap_MPI_Recv(void *Port_buffer,int Port_count,MPI_Datatype Port_type,int Port_source,int Port_tag,MPI_Comm Port_comm,MPI_Status *Port_status) {
  int Port_result=__real_MPI_Recv(Port_buffer,Port_count,Port_type,Port_source,Port_tag,Port_comm,Port_status);
  if(Port_active && Port_type==MPI_FLOAT) { Port_require(Port_region==-1 && Port_phase==2 && !Port_remote_active,"serial float receive");Port_receives++;fprintf(Port_stream,"RECEIVE %d %d\n",Port_source,Port_count);Port_float("receive_DS_VNA",Port_buffer,Port_count);int Port_n=F_Rcv_Num_WK[Port_source];Port_remote_global=Rcv_GAN[Port_source][Port_n];Port_remote_original=F_TopMAN[Port_source]+Port_n;Port_remote_pending=1;Port_remote_active=1;Port_serial_tick=0; }
  return Port_result;
}
double __real_Set_ProExpn_VNA(double ****,double *****,float *****);
double __wrap_Set_ProExpn_VNA(double ****Port_h,double *****Port_h2,float *****Port_ds) {
  const char *Port_path=getenv("OPENMX_PROEXPN_SNAPSHOT");MPI_Comm_rank(MPI_COMM_WORLD,&Port_rank);MPI_Comm_size(MPI_COMM_WORLD,&Port_ranks);Port_workers=omp_get_max_threads();
  Port_require(Port_path && Port_h==HVNA && Port_h2==HVNA2 && Port_ds==DS_VNA && Matomnum>0 && (Port_workers==1 || Port_workers==2 || Port_workers==4),"finite prefix entry");
  char Port_name[4096];int Port_length=snprintf(Port_name,sizeof(Port_name),"%s.rank%d",Port_path,Port_rank);Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_name),"snapshot path");Port_stream=fopen(Port_name,"w");Port_require(Port_stream!=NULL,"snapshot open");
  fprintf(Port_stream,"PROFILE %d %d %d %d %d %d\n",Port_ranks,Port_rank,Port_workers,atomnum,Matomnum,SpeciesNum);Port_bessel_nodes=1;
  for(int Port_spe=0;Port_spe<SpeciesNum;Port_spe++) { fprintf(Port_stream,"SPECIES %d %d %d\n",Port_spe,Spe_Total_NO[Port_spe],Spe_MaxL_Basis[Port_spe]);Port_bessel_nodes++;for(int Port_l=0;Port_l<=Spe_MaxL_Basis[Port_spe];Port_l++) { Port_bessel_nodes+=1+(size_t)Spe_Num_Basis[Port_spe][Port_l];Port_bessel_total+=Spe_Num_Basis[Port_spe][Port_l]; } }
  while(Spe_Num_Basis[Port_bessel_spe][Port_bessel_l]==0) { Port_bessel_l++;if(Port_bessel_l>Spe_MaxL_Basis[Port_bessel_spe]) { Port_bessel_l=0;Port_bessel_spe++; } }
  for(int Port_mc=1;Port_mc<=Matomnum;Port_mc++) for(int Port_h0=0;Port_h0<=FNAN[M2G[Port_mc]];Port_h0++) { Port_pairs++;fprintf(Port_stream,"PAIR %d %d %d\n",Port_mc,Port_h0,F_G2M[natn[M2G[Port_mc]][Port_h0]]<=Matomnum); }
  Port_double("GL_NormK",GL_NormK,300);Port_active=1;(void)__real_Set_ProExpn_VNA(Port_h,Port_h2,Port_ds);Port_active=0;
  Port_require(Port_phase==6 && Port_remote_buffers==Port_receives,"complete original caller chain");fprintf(Port_stream,"RETURNED_SET_PROEXPN_VNA\n");Port_onsite_check();Port_H(0);
  for(int Port_id=0;Port_id<6;Port_id++) for(int Port_w=0;Port_w<Port_workers;Port_w++) fprintf(Port_stream,"WORKER %d %d %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 "\n",Port_id,Port_w,Port_ticks[Port_id][Port_w],Port_allocs[Port_id][Port_w],Port_frees[Port_id][Port_w],Port_root_frees[Port_id][Port_w],Port_pair_root_frees[Port_id][Port_w],Port_xyz[Port_id][Port_w],Port_damping[Port_id][Port_w]);
  fprintf(Port_stream,"COVERAGE %d %d %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 "\n",Port_pairs,Port_bessel_total,Port_sends,Port_receives,Port_remote_buffers,Port_onsite);
  fprintf(Port_stream,"END %" PRIu64 " %" PRIu64 "\n",Port_float_values,Port_double_values);Port_require(fclose(Port_stream)==0,"snapshot close");
  if(Port_rank==0)puts("PORT_SET_PROEXPN_VNA_RETURNED: finite prefix; SCF not executed");
  MPI_Finalize();exit(0);
}
