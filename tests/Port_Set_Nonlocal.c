/* Real-input prefix observer; all numerical kernels and clocks remain real.
 * Stop after the first Set_Nonlocal returns. Worker observations are counters
 * only; physical arrays are emitted after joins or on the serial MPI path. */
#include <stdint.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <omp.h>
#include <mpi.h>

extern int atomnum,Matomnum,SpinP_switch,SO_switch,List_YOUSO[60];
extern int *M2G,*FNAN,**natn,**ncn,*WhatSpecies,*F_G2M;
extern int *Spe_Total_NO,*Spe_Total_VPS_Pro,*VPS_j_dependency,*F_Rcv_Num_WK,**Rcv_GAN;
extern double **Gxyz,**atv,**Dis,*Spe_Atom_Cut1;
extern double ******DS_NL,*****HNL,*****iHNL,*****iHNL0;
static FILE *Port_stream;
static int Port_active,Port_rank,Port_ranks,Port_workers,Port_regions,Port_pairs;
static int Port_remote_pending;
static void (*Port_functions[2])(void *);
static uint64_t Port_calls[2],Port_ticks[2][4],Port_allocs[2][4],Port_frees[2][4];
static uint64_t Port_root_frees[2][4],Port_barriers[2][4],Port_xyz[2][4],Port_damping[2][4];
static uint64_t Port_remote_buffers,Port_sends,Port_receives,Port_values,Port_self_pairs;
static _Thread_local int Port_region=-1,Port_worker=-1,Port_pair,Port_local,Port_h;
static _Thread_local size_t Port_root_at[10],Port_root_size[10];
static _Thread_local void *Port_roots[10];
static _Thread_local int Port_root_count;

static void Port_require(int Port_condition,const char *Port_message) {
  if(!Port_condition) {
    fprintf(stderr,"Port_Set_Nonlocal: %s rank=%d region=%d worker=%d\n",Port_message,Port_rank,Port_region,Port_worker);
    MPI_Abort(MPI_COMM_WORLD,94);abort();
  }
}
static void Port_vector(const char *Port_name,const double *Port_array,int Port_count) {
  fprintf(Port_stream,"D %s %d",Port_name,Port_count);
  for(int Port_i=0;Port_i<Port_count;Port_i++) {
    uint64_t Port_bits;memcpy(&Port_bits,&Port_array[Port_i],sizeof(Port_bits));
    fprintf(Port_stream," %016" PRIx64,Port_bits);
  }
  fputc('\n',Port_stream);Port_values+=(uint64_t)Port_count;
}
static void Port_DS(int Port_mc,int Port_global,int Port_derivatives) {
  int Port_species=WhatSpecies[Port_global];
  fprintf(Port_stream,"DS_BLOCK %d %d %d\n",Port_mc,Port_global,Port_derivatives);
  for(int Port_neighbor=0;Port_neighbor<=FNAN[Port_global];Port_neighbor++) {
    int Port_other=WhatSpecies[natn[Port_global][Port_neighbor]];
    for(int Port_so=0;Port_so<=VPS_j_dependency[Port_other];Port_so++)
      for(int Port_derivative=0;Port_derivative<Port_derivatives;Port_derivative++)
        for(int Port_i=0;Port_i<Spe_Total_NO[Port_species];Port_i++)
          Port_vector("DS_NL",DS_NL[Port_so][Port_derivative][Port_mc][Port_neighbor][Port_i],Spe_Total_VPS_Pro[Port_other]);
  }
}
static void Port_H(int Port_remote_only) {
  fprintf(Port_stream,"H_BLOCK %d\n",Port_remote_only);
  for(int Port_mc=1;Port_mc<=Matomnum;Port_mc++) {
    int Port_global=M2G[Port_mc],Port_species=WhatSpecies[Port_global];
    for(int Port_neighbor=0;Port_neighbor<=FNAN[Port_global];Port_neighbor++) {
      int Port_j=natn[Port_global][Port_neighbor],Port_other=WhatSpecies[Port_j];
      if(Port_remote_only && F_G2M[Port_j]<=Matomnum) continue;
      for(int Port_spin=0;Port_spin<List_YOUSO[5];Port_spin++)
        for(int Port_i=0;Port_i<Spe_Total_NO[Port_species];Port_i++) {
          Port_vector("HNL",HNL[Port_spin][Port_mc][Port_neighbor][Port_i],Spe_Total_NO[Port_other]);
          if(SO_switch==1) {
            Port_vector("iHNL",iHNL[Port_spin][Port_mc][Port_neighbor][Port_i],Spe_Total_NO[Port_other]);
            Port_vector("iHNL0",iHNL0[Port_spin][Port_mc][Port_neighbor][Port_i],Spe_Total_NO[Port_other]);
          }
        }
    }
  }
}
static void Port_select_pair(int Port_index) {
  Port_local=1;
  while(Port_local<=Matomnum && Port_index>FNAN[M2G[Port_local]]) {
    Port_index-=FNAN[M2G[Port_local]]+1;Port_local++;
  }
  Port_require(Port_local<=Matomnum,"flattened pair bound");Port_h=Port_index;
}
static void Port_clock_observe(void) {
  if(Port_region>=0) {
    uint64_t Port_tick=Port_ticks[Port_region][Port_worker]++;
    if(Port_tick%2==0) {
      Port_pair=Port_worker*Port_pairs/Port_workers+(int)(Port_tick/2);
      Port_require(Port_pair<(Port_worker+1)*Port_pairs/Port_workers,"Nloop worker bound");
      Port_select_pair(Port_pair);
    }
  } else if(Port_active && Port_remote_pending) {
    /* The real MPI_Recv has returned and Nonlocal0 has unpacked this atom's
     * k=0 DS_NL into its serial receive slot, before the first multiply. */
    Port_DS(Matomnum+1,Port_remote_pending,1);
    Port_remote_pending=0;Port_remote_buffers++;
  }
}
#ifdef PORT_RUST
void __real_port_dtime(double *);
void __wrap_port_dtime(double *Port_t) { Port_clock_observe();__real_port_dtime(Port_t); }
#else
void __real_dtime(double *);
void __wrap_dtime(double *Port_t) { Port_clock_observe();__real_dtime(Port_t); }
#endif

struct Port_context { void (*Port_function)(void *); void *Port_data; int Port_id; };
static void Port_callback(void *Port_raw) {
  struct Port_context *Port_context=Port_raw;
  Port_require(Port_region==-1,"unexpected nested region");
  Port_region=Port_context->Port_id;Port_worker=omp_get_thread_num();
  Port_require(omp_get_num_threads()==Port_workers && Port_worker>=0 && Port_worker<Port_workers,"real OpenMP team size");
  memset(Port_roots,0,sizeof(Port_roots));
  if(Port_region==0) {
    size_t Port_a=(size_t)List_YOUSO[25]+1,Port_b=(size_t)List_YOUSO[24];
    size_t Port_c=2*Port_a+1,Port_d=(size_t)List_YOUSO[19];
    size_t Port_tmp=1+Port_a+Port_a*Port_b+Port_a*Port_b*Port_c+Port_a*Port_b*Port_c*Port_d;
    size_t Port_sum=1+Port_a+Port_a*Port_b,Port_mat=1+Port_c;
    Port_root_count=10;
    for(int Port_i=0;Port_i<4;Port_i++) { Port_root_at[Port_i]=(size_t)Port_i*Port_tmp;Port_root_size[Port_i]=sizeof(void *)*Port_a; }
    for(int Port_i=0;Port_i<2;Port_i++) { Port_root_at[4+Port_i]=4*Port_tmp+(size_t)Port_i*Port_sum;Port_root_size[4+Port_i]=sizeof(void *)*Port_a; }
    for(int Port_i=0;Port_i<4;Port_i++) { Port_root_at[6+Port_i]=4*Port_tmp+2*Port_sum+(size_t)Port_i*Port_mat;Port_root_size[6+Port_i]=sizeof(void *)*Port_c; }
  } else { Port_root_count=1;Port_root_at[0]=0;Port_root_size[0]=3*sizeof(void *); }
  Port_context->Port_function(Port_context->Port_data);
  int Port_count=(Port_worker+1)*Port_pairs/Port_workers-Port_worker*Port_pairs/Port_workers;
  Port_require(Port_ticks[Port_region][Port_worker]==2*(uint64_t)Port_count,"one start/end clock per assigned pair");
  Port_require(Port_allocs[Port_region][Port_worker]==Port_frees[Port_region][Port_worker],"worker allocation/free balance");
  Port_require(Port_root_frees[Port_region][Port_worker]==(uint64_t)Port_root_count,"same-worker scratch root free");
  if(Port_region==0) Port_require(Port_xyz[0][Port_worker]==(uint64_t)Port_count,"xyz2spherical per assigned pair");
  Port_region=-1;Port_worker=-1;
}
void __real_GOMP_parallel(void (*)(void *),void *,unsigned,unsigned);
void __wrap_GOMP_parallel(void (*Port_function)(void *),void *Port_data,unsigned Port_threads,unsigned Port_flags) {
  if(!Port_active) { __real_GOMP_parallel(Port_function,Port_data,Port_threads,Port_flags);return; }
  int Port_id=0;while(Port_id<Port_regions && Port_functions[Port_id]!=Port_function) Port_id++;
  if(Port_id==Port_regions) { Port_require(Port_regions<2,"unexpected parallel region");Port_functions[Port_regions++]=Port_function; }
  Port_calls[Port_id]++;Port_require(Port_calls[Port_id]==1,"unexpected repeated region");
  if(Port_id==1) Port_H(1);
  struct Port_context Port_context={Port_function,Port_data,Port_id};
  __real_GOMP_parallel(Port_callback,&Port_context,Port_threads,Port_flags);
  fprintf(Port_stream,"JOIN %d\n",Port_id);
  if(Port_id==0) for(int Port_mc=1;Port_mc<=Matomnum;Port_mc++) Port_DS(Port_mc,M2G[Port_mc],4);
  else Port_H(0);
}
void __real_GOMP_barrier(void);
void __wrap_GOMP_barrier(void) {
  if(Port_region>=0) { Port_require(Port_region==1,"barrier region");Port_barriers[1][Port_worker]++; }
  __real_GOMP_barrier();
}
void *__real_malloc(size_t);
void *__wrap_malloc(size_t Port_size) {
  void *Port_pointer=__real_malloc(Port_size);
  if(Port_region>=0) {
    uint64_t Port_index=Port_allocs[Port_region][Port_worker]++;
    for(int Port_i=0;Port_i<Port_root_count;Port_i++) if(Port_index==Port_root_at[Port_i]) {
      Port_require(Port_size==Port_root_size[Port_i] && Port_pointer!=NULL,"original private root dimensions");
      Port_roots[Port_i]=Port_pointer;
    }
  }
  return Port_pointer;
}
void __real_free(void *);
void __wrap_free(void *Port_pointer) {
  if(Port_region>=0) {
    Port_frees[Port_region][Port_worker]++;
    for(int Port_i=0;Port_i<Port_root_count;Port_i++) if(Port_pointer && Port_pointer==Port_roots[Port_i]) {
      Port_roots[Port_i]=NULL;Port_root_frees[Port_region][Port_worker]++;
    }
  }
  __real_free(Port_pointer);
}
void *__wrap_port_malloc(size_t Port_size) { return __wrap_malloc(Port_size); }
void __wrap_port_free(void *Port_pointer) { __wrap_free(Port_pointer); }
void __real_xyz2spherical(double,double,double,double,double,double,double *);
void __wrap_xyz2spherical(double Port_x,double Port_y,double Port_z,double Port_xo,double Port_yo,double Port_zo,double *Port_s) {
  if(Port_region==0) {
    int Port_global=M2G[Port_local],Port_other=natn[Port_global][Port_h],Port_cell=ncn[Port_global][Port_h];
    double Port_expected[3];for(int Port_i=0;Port_i<3;Port_i++) Port_expected[Port_i]=Gxyz[Port_other][Port_i+1]+atv[Port_cell][Port_i+1]-Gxyz[Port_global][Port_i+1];
    Port_require(Port_x==Port_expected[0] && Port_y==Port_expected[1] && Port_z==Port_expected[2] && Port_xo==0 && Port_yo==0 && Port_zo==0,"original pair coordinates");
    Port_xyz[0][Port_worker]++;
  }
  __real_xyz2spherical(Port_x,Port_y,Port_z,Port_xo,Port_yo,Port_zo,Port_s);
}
double __real_dampingF(double,double);
double __wrap_dampingF(double Port_cut,double Port_distance) {
  if(Port_region==1) {
    int Port_global=M2G[Port_local],Port_other=natn[Port_global][Port_h];
    Port_require(F_G2M[Port_other]<=Matomnum && Port_cut==Spe_Atom_Cut1[WhatSpecies[Port_global]]+Spe_Atom_Cut1[WhatSpecies[Port_other]] && Port_distance==Dis[Port_global][Port_h],"original local HNL pair");
    Port_damping[1][Port_worker]++;
  }
  return __real_dampingF(Port_cut,Port_distance);
}
int __real_MPI_Isend(const void *,int,MPI_Datatype,int,int,MPI_Comm,MPI_Request *);
int __wrap_MPI_Isend(const void *Port_buffer,int Port_count,MPI_Datatype Port_type,int Port_dest,int Port_tag,MPI_Comm Port_comm,MPI_Request *Port_request) {
  if(Port_active && Port_type==MPI_DOUBLE) {
    Port_require(Port_region==-1,"serial send path");Port_sends++;
    fprintf(Port_stream,"SEND %d %d\n",Port_dest,Port_count);Port_vector("send_DS_NL",Port_buffer,Port_count);
  }
  return __real_MPI_Isend(Port_buffer,Port_count,Port_type,Port_dest,Port_tag,Port_comm,Port_request);
}
int __real_MPI_Recv(void *,int,MPI_Datatype,int,int,MPI_Comm,MPI_Status *);
int __wrap_MPI_Recv(void *Port_buffer,int Port_count,MPI_Datatype Port_type,int Port_source,int Port_tag,MPI_Comm Port_comm,MPI_Status *Port_status) {
  int Port_result=__real_MPI_Recv(Port_buffer,Port_count,Port_type,Port_source,Port_tag,Port_comm,Port_status);
  if(Port_active && Port_type==MPI_DOUBLE) {
    Port_require(Port_region==-1 && !Port_remote_pending,"serial receive path");Port_receives++;
    fprintf(Port_stream,"RECEIVE %d %d\n",Port_source,Port_count);Port_vector("receive_DS_NL",Port_buffer,Port_count);
    Port_remote_pending=Rcv_GAN[Port_source][F_Rcv_Num_WK[Port_source]];
  }
  return Port_result;
}
double __real_Set_Nonlocal(double *****,double ******);
double __wrap_Set_Nonlocal(double *****Port_hnl,double ******Port_ds) {
  const char *Port_path=getenv("OPENMX_NONLOCAL_SNAPSHOT");
  MPI_Comm_rank(MPI_COMM_WORLD,&Port_rank);MPI_Comm_size(MPI_COMM_WORLD,&Port_ranks);
  Port_workers=omp_get_max_threads();
  Port_require(Port_path && Port_hnl==HNL && Port_ds==DS_NL && Matomnum>0 && (Port_workers==1 || Port_workers==2 || Port_workers==4),"finite prefix entry");
  char Port_name[4096];int Port_length=snprintf(Port_name,sizeof(Port_name),"%s.rank%d",Port_path,Port_rank);
  Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_name),"snapshot path");
  Port_stream=fopen(Port_name,"w");Port_require(Port_stream!=NULL,"snapshot open");
  int Port_vps[2]={0,0};
  fprintf(Port_stream,"PROFILE %d %d %d %d %d %d %d\n",Port_ranks,Port_rank,Port_workers,atomnum,Matomnum,SpinP_switch,SO_switch);
  for(int Port_mc=1;Port_mc<=Matomnum;Port_mc++) {
    int Port_global=M2G[Port_mc];Port_pairs+=FNAN[Port_global]+1;
    for(int Port_neighbor=0;Port_neighbor<=FNAN[Port_global];Port_neighbor++) {
      int Port_other=natn[Port_global][Port_neighbor];Port_vps[VPS_j_dependency[WhatSpecies[Port_other]]]++;
      if(Port_neighbor==0) Port_self_pairs++;
      fprintf(Port_stream,"PAIR %d %d %d\n",Port_mc,Port_neighbor,F_G2M[Port_other]<=Matomnum);
    }
  }
  Port_active=1;(void)__real_Set_Nonlocal(Port_hnl,Port_ds);Port_active=0;
  Port_require(Port_regions==2 && !Port_remote_pending && Port_remote_buffers==Port_receives,"complete regions and remote buffers");
  fprintf(Port_stream,"RETURNED_SET_NONLOCAL\n");Port_H(0);
  for(int Port_id=0;Port_id<2;Port_id++) for(int Port_worker0=0;Port_worker0<Port_workers;Port_worker0++) {
    Port_require(Port_barriers[Port_id][Port_worker0]==(uint64_t)Port_id,"one original explicit barrier per worker");
    fprintf(Port_stream,"WORKER %d %d %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 "\n",Port_id,Port_worker0,Port_ticks[Port_id][Port_worker0],Port_allocs[Port_id][Port_worker0],Port_frees[Port_id][Port_worker0],Port_root_frees[Port_id][Port_worker0],Port_barriers[Port_id][Port_worker0],Port_xyz[Port_id][Port_worker0],Port_damping[Port_id][Port_worker0]);
  }
  fprintf(Port_stream,"COVERAGE %d %d %d %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 "\n",Port_pairs,Port_vps[0],Port_vps[1],Port_self_pairs,Port_sends,Port_receives,Port_remote_buffers);
  fprintf(Port_stream,"END %" PRIu64 "\n",Port_values);Port_require(fclose(Port_stream)==0,"snapshot close");
  if(Port_rank==0) puts("PORT_SET_NONLOCAL_RETURNED: finite prefix; SCF not executed");
  MPI_Finalize();exit(0);
}
