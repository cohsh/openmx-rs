/* First real Stress entry after an unchanged one-worker input prefix.
 * Original kernels, grids, clocks, reductions and communication run directly.
 * The observer records only defined extents and stops after this entry returns. */
#include <stdint.h>
#include <stdbool.h>
#include <stdatomic.h>
#include <sched.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <omp.h>
#include <mpi.h>

extern int atomnum,Matomnum,SpeciesNum,SpinP_switch,SO_switch,Cnt_switch,ProExpn_VNA;
extern int F_VNA_flag,F_NL_flag,Hub_U_switch,Hub_U_occupation,Exc0_correction_flag,XC_switch,scf_stress_flag;
extern int My_NumGridB_AB,Max_GridN_Atom,List_YOUSO[60];
extern int *M2G,*FNAN,*WhatSpecies,*Spe_Total_CNO,*GridN_Atom,**GridListAtom,**NumOLG;
extern int **natn,*F_Rcv_Num,*TGN_EH0,*Spe_Spe2Ban;
extern double **Gxyz,**Density_Grid_B,**Vxc_Grid_B,*dVHart_Grid_B,*time_per_atom;
extern double *****H0,******DS_NL,*****OLP,******DM,*****EDM,Stress_Tensor[9];
struct WORK_DORBITAL { double **RF,**dRF,**AF,**dAFQ,**dAFP; };

enum { Port_size,Port_atoms,Port_grid,Port_fine,Port_species,Port_cutoff,Port_U };
enum { Port_max_teams=1024,Port_recent_count=64 };
struct Port_site {int Port_line,Port_kind,Port_count,Port_atom,Port_species;};
struct Port_row {
  uint64_t Port_ticks,Port_allocs,Port_frees,Port_bytes,Port_alloc_hash,Port_free_hash;
  uint64_t Port_explicit,Port_implicit,Port_grid,Port_init,Port_release;
  int Port_level,Port_active_level;void *Port_roots[5];
};
struct Port_context {
  void (*Port_function)(void *);void *Port_data;struct Port_site Port_site;
  struct Port_row Port_rows[4];
};
struct Port_allocation {void *Port_pointer;uint64_t Port_order;struct Port_allocation *Port_next;};
struct Port_recent {void *Port_pointer;size_t Port_size;};
static struct Port_site Port_plan[Port_max_teams];
static struct Port_recent Port_recent[Port_recent_count];
static int Port_plan_count,Port_next,Port_active,Port_child,Port_rank,Port_ranks,Port_workers,Port_remote;
static uint64_t Port_values,Port_mpi,Port_child_teams,Port_recent_next;
static FILE *Port_stream;
static int Port_ordered,Port_merge_events,Port_merge_extent,*Port_merge_trace;
static _Atomic int Port_merge_turn;
static int Port_pending,Port_partial_line,Port_partial_rows,Port_partial_mpi;
static double **Port_partial,*Port_cutoff_array,*Port_fine_r,**Port_fine_xyz[3];
static void *Port_partial_allocations[4];
static double **Port_Vpot_grid,***Port_dChi0,**Port_dxyz;
static double *Port_dChi_copy,*Port_Vpot_copy,*Port_dxyz_copy;
static size_t *Port_dChi_offset,*Port_point_offset;
static _Thread_local struct Port_context *Port_context;
static _Thread_local struct Port_row *Port_row;
static _Thread_local struct Port_allocation *Port_live;
static _Thread_local int Port_merge_inside,Port_merge_seen;
static _Thread_local int Port_worker=-1,Port_mc,Port_grid_next,Port_grid_last,Port_static_calls,Port_reduction_next;

void *__real_malloc(size_t);
void *__real_calloc(size_t,size_t);
void __real_free(void *);
static void Port_require(int Port_ok,const char *Port_message) {
  if(!Port_ok) {
    fprintf(stderr,"Port_Stress: %s rank=%d call=%d worker=%d\n",Port_message,Port_rank,Port_next,Port_worker);
    MPI_Abort(MPI_COMM_WORLD,94);abort();
  }
}
static void *Port_allocate(size_t Port_size_bytes) {
  void *Port_pointer=__real_malloc(Port_size_bytes?Port_size_bytes:1);
  Port_require(Port_pointer!=NULL,"observer allocation");return Port_pointer;
}
static uint64_t Port_bits(double Port_value) {
  uint64_t Port_result;memcpy(&Port_result,&Port_value,sizeof(Port_result));return Port_result;
}
static void Port_vector(const char *Port_name,const double *Port_array,size_t Port_count) {
  fprintf(Port_stream,"D %s %zu",Port_name,Port_count);
  for(size_t Port_i=0;Port_i<Port_count;Port_i++)fprintf(Port_stream," %016" PRIx64,Port_bits(Port_array[Port_i]));
  fputc('\n',Port_stream);Port_values+=Port_count;
}
static void Port_float_vector(const char *Port_name,const float *Port_array,size_t Port_count) {
  fprintf(Port_stream,"F %s %zu",Port_name,Port_count);
  for(size_t Port_i=0;Port_i<Port_count;Port_i++) {
    uint32_t Port_value;memcpy(&Port_value,Port_array+Port_i,sizeof(Port_value));
    fprintf(Port_stream," %08" PRIx32,Port_value);
  }
  fputc('\n',Port_stream);
}
static void Port_integers(const char *Port_name,const int *Port_array,size_t Port_count) {
  fprintf(Port_stream,"I %s %zu",Port_name,Port_count);
  for(size_t Port_i=0;Port_i<Port_count;Port_i++)fprintf(Port_stream," %d",Port_array[Port_i]);
  fputc('\n',Port_stream);
}
static struct Port_recent Port_recent_at(int Port_back) {
  Port_require(Port_back>0 && Port_back<=Port_recent_count && Port_recent_next>=(uint64_t)Port_back,"recent original allocation");
  return Port_recent[(Port_recent_next-(uint64_t)Port_back)%Port_recent_count];
}
static void Port_add(int Port_line,int Port_kind,int Port_count,int Port_atom,int Port_species_index) {
  Port_require(Port_plan_count<Port_max_teams,"finite original-input team inventory");
  Port_plan[Port_plan_count++]=(struct Port_site){Port_line,Port_kind,Port_count,Port_atom,Port_species_index};
}
static void Port_make_plan(void) {
  Port_add(712,Port_size,0,0,0);Port_add(729,Port_atoms,Matomnum,0,0);
  if(Exc0_correction_flag) {
    Port_add(1054,Port_size,0,0,0);
    for(int Port_m=1;Port_m<=Matomnum;Port_m++)Port_add(1132,Port_fine,150,Port_m,0);
  }
  Port_add(1392,Port_size,0,0,0);Port_add(1405,Port_atoms,Matomnum,0,0);
  Port_add(2260,Port_grid,0,0,0);Port_add(3057,Port_size,0,0,0);
  for(int Port_r=0;Port_r<Port_remote;Port_r++)Port_add(3380,Port_atoms,Matomnum,0,0);
  Port_add(3629,Port_atoms,Matomnum,0,0);
  Port_add(1877,Port_size,0,0,0);Port_add(1889,Port_atoms,Matomnum,0,0);
  Port_add(4664,Port_size,0,0,0);Port_add(5355,Port_atoms,Matomnum,0,0);
  Port_add(3916,Port_size,0,0,0);Port_add(3932,Port_atoms,Matomnum,0,0);
  Port_add(4161,Port_species,SpeciesNum,0,0);
  for(int Port_a=0;Port_a<SpeciesNum;Port_a++)for(int Port_b=0;Port_b<SpeciesNum;Port_b++) {
    Port_add(8722,Port_size,0,Port_b,Port_a);Port_add(8734,Port_cutoff,0,Port_b,Port_a);
  }
  Port_add(4277,Port_size,0,0,0);Port_add(4292,Port_atoms,Matomnum,0,0);
  if(Hub_U_switch && Hub_U_occupation==2) {
    Port_add(5884,Port_size,0,0,0);Port_add(5899,Port_U,Matomnum,0,0);
  }
}
static void Port_static_bounds(int Port_n,int Port_w,int *Port_first,int *Port_last) {
  int Port_q=Port_n/Port_workers,Port_r=Port_n%Port_workers;
  *Port_first=Port_w*Port_q+(Port_w<Port_r?Port_w:Port_r);
  *Port_last=*Port_first+Port_q+(Port_w<Port_r);
}
static void Port_prepare_grid(void) {
  Port_require(!Port_partial,"prior kinetic fold freed before Stress3");
  struct Port_recent Port_a=Port_recent_at(7),Port_b=Port_recent_at(5),Port_c=Port_recent_at(2);
  Port_require(Port_a.Port_size==sizeof(double *)*(size_t)(SpinP_switch+1) &&
      Port_b.Port_size==sizeof(double **)*(size_t)Max_GridN_Atom &&
      Port_c.Port_size==sizeof(double *)*(size_t)Max_GridN_Atom,"original Stress3 shared allocation roots");
  Port_Vpot_grid=Port_a.Port_pointer;Port_dChi0=Port_b.Port_pointer;Port_dxyz=Port_c.Port_pointer;
  Port_dChi_offset=Port_allocate(sizeof(size_t)*(size_t)(Matomnum+2));
  Port_point_offset=Port_allocate(sizeof(size_t)*(size_t)(Matomnum+2));
  Port_dChi_offset[1]=Port_point_offset[1]=0;
  for(int Port_m=1;Port_m<=Matomnum;Port_m++) {
    size_t Port_n=(size_t)GridN_Atom[M2G[Port_m]];
    Port_point_offset[Port_m+1]=Port_point_offset[Port_m]+Port_n;
    Port_dChi_offset[Port_m+1]=Port_dChi_offset[Port_m]+Port_n*(size_t)Spe_Total_CNO[WhatSpecies[M2G[Port_m]]]*3;
  }
  Port_dChi_copy=Port_allocate(sizeof(double)*Port_dChi_offset[Matomnum+1]);
  Port_Vpot_copy=Port_allocate(sizeof(double)*Port_point_offset[Matomnum+1]*(size_t)(SpinP_switch+1));
  Port_dxyz_copy=Port_allocate(sizeof(double)*Port_point_offset[Matomnum+1]*3);
}
static void Port_emit_grid(void) {
  for(int Port_m=1;Port_m<=Matomnum;Port_m++) {
    int Port_n=GridN_Atom[M2G[Port_m]];fprintf(Port_stream,"STRESS3_ATOM %d %d\n",Port_m,Port_n);
    for(int Port_w=0;Port_w<Port_workers;Port_w++) {
      int Port_a,Port_b;Port_static_bounds(Port_n,Port_w,&Port_a,&Port_b);
      fprintf(Port_stream,"STATIC %d %d %d %d\n",Port_m,Port_w,Port_a,Port_b);
    }
    Port_vector("dChi0",Port_dChi_copy+Port_dChi_offset[Port_m],Port_dChi_offset[Port_m+1]-Port_dChi_offset[Port_m]);
    Port_vector("Vpot_grid",Port_Vpot_copy+Port_point_offset[Port_m]*(size_t)(SpinP_switch+1),(size_t)Port_n*(size_t)(SpinP_switch+1));
    Port_vector("dxyz",Port_dxyz_copy+Port_point_offset[Port_m]*3,(size_t)Port_n*3);
  }
  __real_free(Port_dChi_copy);__real_free(Port_Vpot_copy);__real_free(Port_dxyz_copy);
  __real_free(Port_dChi_offset);__real_free(Port_point_offset);
}
static void Port_clock_observe(void) {
  if(!Port_row)return;
  uint64_t Port_tick=Port_row->Port_ticks++;
  if(Port_context->Port_site.Port_line==729) {
    if(Port_tick%2==0) {
      Port_mc=Port_worker*Matomnum/Port_workers+1+(int)(Port_tick/2);
      Port_require(Port_mc<(Port_worker+1)*Matomnum/Port_workers+1,"original atom division");
      Port_grid_next=0;Port_grid_last=GridN_Atom[M2G[Port_mc]];
    } else Port_require(Port_grid_next==Port_grid_last,"all original atom-grid points visited");
  } else if(Port_context->Port_site.Port_line==2260) {
    if(Port_tick%3==0) {
      Port_mc=(int)(Port_tick/3)+1;Port_require(Port_mc<=Matomnum,"Stress3 original atom order");
      Port_static_bounds(GridN_Atom[M2G[Port_mc]],Port_worker,&Port_grid_next,&Port_grid_last);
      Port_reduction_next=0;
    } else if(Port_tick%3==1) {
      int Port_a,Port_b,Port_no=Spe_Total_CNO[WhatSpecies[M2G[Port_mc]]];
      Port_static_bounds(GridN_Atom[M2G[Port_mc]],Port_worker,&Port_a,&Port_b);
      Port_require(Port_grid_next==Port_grid_last,"first omp-for completed its actual grid range");
      for(int Port_nc=Port_a;Port_nc<Port_b;Port_nc++) {
        for(int Port_i=0;Port_i<Port_no;Port_i++)
          memcpy(Port_dChi_copy+Port_dChi_offset[Port_mc]+((size_t)Port_nc*(size_t)Port_no+(size_t)Port_i)*3,Port_dChi0[Port_nc][Port_i],3*sizeof(double));
        memcpy(Port_dxyz_copy+(Port_point_offset[Port_mc]+(size_t)Port_nc)*3,Port_dxyz[Port_nc],3*sizeof(double));
        for(int Port_s=0;Port_s<=SpinP_switch;Port_s++)
          Port_Vpot_copy[(Port_point_offset[Port_mc]+(size_t)Port_nc)*(size_t)(SpinP_switch+1)+(size_t)Port_s]=Port_Vpot_grid[Port_s][Port_nc];
      }
    }
  }
}
#ifdef PORT_RUST
void __real_port_dtime(double *);
void __wrap_port_dtime(double *Port_time) {Port_clock_observe();__real_port_dtime(Port_time);}
#else
void __real_dtime(double *);
void __wrap_dtime(double *Port_time) {Port_clock_observe();__real_dtime(Port_time);}
#endif

/* GCC may combine an original malloc and zero loop into calloc.
 * Observe the real allocation extent and lifetime for either lowering. */
static void Port_allocated(void *Port_pointer,size_t Port_bytes) {
  if(Port_row) {
    Port_require(Port_pointer!=NULL,"original worker allocation");
    struct Port_allocation *Port_node=Port_allocate(sizeof(*Port_node));
    *Port_node=(struct Port_allocation){Port_pointer,++Port_row->Port_allocs,Port_live};Port_live=Port_node;
    Port_row->Port_bytes+=Port_bytes;Port_row->Port_alloc_hash=(Port_row->Port_alloc_hash^(uint64_t)Port_bytes)*UINT64_C(1099511628211);
  } else if(Port_active && !Port_child) {
    Port_recent[Port_recent_next++%Port_recent_count]=(struct Port_recent){Port_pointer,Port_bytes};
    if(Port_pending==8722) {
      Port_require(Port_bytes==sizeof(double)*(size_t)Port_workers,"cutoff worker sum extent");
      Port_cutoff_array=Port_pointer;Port_pending=0;
    } else if(Port_pending) {
      if(!Port_partial) {
        Port_require(Port_bytes==sizeof(double *)*(size_t)Port_workers,"original stress-worker root extent");
        Port_partial=Port_pointer;Port_partial_rows=0;Port_partial_mpi=0;
      } else {
        Port_require(Port_partial_rows<Port_workers && Port_bytes==9*sizeof(double),"original stress-worker row extent");
        Port_partial_allocations[Port_partial_rows++]=Port_pointer;
        if(Port_partial_rows==Port_workers)Port_pending=0;
      }
    }
  }
}
void *__wrap_malloc(size_t Port_bytes) {
  void *Port_pointer=__real_malloc(Port_bytes);Port_allocated(Port_pointer,Port_bytes);return Port_pointer;
}
void *__wrap_calloc(size_t Port_count,size_t Port_size_bytes) {
  void *Port_pointer=__real_calloc(Port_count,Port_size_bytes);
  Port_allocated(Port_pointer,Port_count*Port_size_bytes);return Port_pointer;
}
void __wrap_free(void *Port_pointer) {
  if(Port_row && Port_pointer) {
    struct Port_allocation **Port_at=&Port_live;
    while(*Port_at && (*Port_at)->Port_pointer!=Port_pointer)Port_at=&(*Port_at)->Port_next;
    Port_require(*Port_at!=NULL,"private scratch freed by its original worker");
    struct Port_allocation *Port_node=*Port_at;*Port_at=Port_node->Port_next;
    Port_row->Port_frees++;Port_row->Port_free_hash=(Port_row->Port_free_hash^Port_node->Port_order)*UINT64_C(1099511628211);
    __real_free(Port_node);
  } else if(Port_active && !Port_child && Port_pointer) {
    if(Port_pointer==Port_partial) {
      Port_require(Port_partial_line==1132 || Port_partial_mpi==1,"original worker fold reached MPI before free");
      Port_partial=NULL;
    }
    if(Port_pointer==Port_cutoff_array)Port_cutoff_array=NULL;
  }
  __real_free(Port_pointer);
}
void *__wrap_port_malloc(size_t Port_bytes) {return __wrap_malloc(Port_bytes);}
void __wrap_port_free(void *Port_pointer) {__wrap_free(Port_pointer);}
void __real_Get_Grid_XYZ(int,double[4]);
void __wrap_Get_Grid_XYZ(int Port_gn,double Port_xyz[4]) {
  if(Port_row) {
    Port_require(Port_context->Port_site.Port_line==729 || Port_context->Port_site.Port_line==2260,"original grid caller");
    Port_require(Port_grid_next<Port_grid_last && Port_gn==GridListAtom[Port_mc][Port_grid_next],"actual worker grid order");
    Port_grid_next++;Port_row->Port_grid++;
  }
  __real_Get_Grid_XYZ(Port_gn,Port_xyz);
}
void __real_Get_dOrbitals_init(struct WORK_DORBITAL *);
void __wrap_Get_dOrbitals_init(struct WORK_DORBITAL *Port_buffer) {
  __real_Get_dOrbitals_init(Port_buffer);
  if(Port_active) {
    Port_require(Port_row && Port_context->Port_site.Port_line==2260 && Port_row->Port_init++==0,"private work_dObs initialization");
    void *Port_roots[5]={Port_buffer->RF,Port_buffer->dRF,Port_buffer->AF,Port_buffer->dAFQ,Port_buffer->dAFP};
    memcpy(Port_row->Port_roots,Port_roots,sizeof(Port_roots));
  }
}
void __real_Get_dOrbitals_free(struct WORK_DORBITAL);
void __wrap_Get_dOrbitals_free(struct WORK_DORBITAL Port_buffer) {
  if(Port_active) {
    Port_require(Port_row && Port_context->Port_site.Port_line==2260 && Port_row->Port_release++==0,"private work_dObs release");
    void *Port_roots[5]={Port_buffer.RF,Port_buffer.dRF,Port_buffer.AF,Port_buffer.dAFQ,Port_buffer.dAFP};
    Port_require(memcmp(Port_row->Port_roots,Port_roots,sizeof(Port_roots))==0,"same original work_dObs roots");
  }
  __real_Get_dOrbitals_free(Port_buffer);
}
/* This explicit observer profile chooses one legal reduction arrival order.
 * Only Stress3's twelve-sum merges are gated; real libgomp locks and every
 * original arithmetic operation execute. Other critical regions pass through. */
static void Port_merge_wait(void) {
  if(Port_ordered && Port_row && Port_context->Port_site.Port_line==2260) {
    Port_require(Port_row->Port_ticks%3==2 && !Port_merge_inside,"only the original Stress3 neighbor reduction is ordered");
    while(atomic_load_explicit(&Port_merge_turn,memory_order_acquire)!=Port_worker)sched_yield();
    Port_merge_inside=1;
  }
}
static void Port_merge_acquired(void) {
  if(Port_merge_inside) {
    Port_require(Port_merge_events<Port_merge_extent,"bounded original merge inventory");
    Port_merge_trace[Port_merge_events++]=Port_worker;Port_merge_seen++;
  }
}
static void Port_merge_released(void) {
  if(Port_merge_inside) {
    Port_require(atomic_load_explicit(&Port_merge_turn,memory_order_relaxed)==Port_worker,"same worker releases its original reduction lock");
    Port_merge_inside=0;
    atomic_store_explicit(&Port_merge_turn,(Port_worker+1)%Port_workers,memory_order_release);
  }
}
void __real_GOMP_atomic_start(void);
void __real_GOMP_atomic_end(void);
void __real_GOMP_critical_start(void);
void __real_GOMP_critical_end(void);
void __wrap_GOMP_atomic_start(void) {Port_merge_wait();__real_GOMP_atomic_start();Port_merge_acquired();}
void __wrap_GOMP_atomic_end(void) {__real_GOMP_atomic_end();Port_merge_released();}
void __wrap_GOMP_critical_start(void) {Port_merge_wait();__real_GOMP_critical_start();Port_merge_acquired();}
void __wrap_GOMP_critical_end(void) {__real_GOMP_critical_end();Port_merge_released();}
static void Port_barrier_observe(void) {
  if(Port_row) {
    Port_require(Port_context->Port_site.Port_line==2260,"Stress3 original barrier caller");
    if(Port_row->Port_ticks%3==0)Port_row->Port_explicit++;
    else Port_row->Port_implicit++;
  }
}
void __real_GOMP_barrier(void);
void __wrap_GOMP_barrier(void) {Port_barrier_observe();__real_GOMP_barrier();}
void __real_GOMP_loop_end(void);
void __wrap_GOMP_loop_end(void) {Port_barrier_observe();__real_GOMP_loop_end();}
void __real_GOMP_loop_end_nowait(void);
void __wrap_GOMP_loop_end_nowait(void) {
  if(Port_row)Port_require(Port_context->Port_site.Port_line==2260 && Port_row->Port_ticks%3==2,"reduction merge precedes its implicit barrier");
  __real_GOMP_loop_end_nowait();
}
bool __real_GOMP_loop_static_start(long,long,long,long,long *,long *);
bool __wrap_GOMP_loop_static_start(long Port_start,long Port_end,long Port_increment,long Port_chunk,long *Port_first,long *Port_last) {
  bool Port_result=__real_GOMP_loop_static_start(Port_start,Port_end,Port_increment,Port_chunk,Port_first,Port_last);
  if(Port_row) {
    Port_require(Port_context->Port_site.Port_line==2260,"Stress3 static worksharing caller");
    int Port_n;
    if(Port_row->Port_ticks%3==1)Port_n=GridN_Atom[M2G[Port_mc]];
    else {
      Port_require(Port_row->Port_ticks%3==2 && Port_reduction_next<=FNAN[M2G[Port_mc]],"original neighbor reduction order");
      Port_n=NumOLG[Port_mc][Port_reduction_next++];
    }
    int Port_a,Port_b;Port_static_bounds(Port_n,Port_worker,&Port_a,&Port_b);
    Port_require(Port_start==0 && Port_end==Port_n && Port_increment==1 && Port_chunk==0,"original static iteration request");
    Port_require(Port_result==(Port_a<Port_b) && (!Port_result || (*Port_first==Port_a && *Port_last==Port_b)),"actual static quotient/remainder bounds");
    Port_static_calls++;
  }
  return Port_result;
}
static void Port_callback(void *Port_raw) {
  Port_require(Port_context==NULL,"no additional nested Stress team");Port_context=Port_raw;Port_worker=omp_get_thread_num();
  Port_require(omp_get_num_threads()==Port_workers && Port_worker>=0 && Port_worker<Port_workers,"actual original team size");
  Port_row=&Port_context->Port_rows[Port_worker];Port_live=NULL;Port_static_calls=0;Port_merge_seen=0;
  Port_require(!Port_merge_inside,"no pending observer merge on entry");
  Port_row->Port_level=omp_get_level();Port_row->Port_active_level=omp_get_active_level();
  Port_context->Port_function(Port_context->Port_data);
  Port_require(!Port_live && Port_row->Port_allocs==Port_row->Port_frees,"all private scratch released before join");
  if(Port_context->Port_site.Port_line==2260) {
    int Port_for_count=Matomnum;
    for(int Port_m=1;Port_m<=Matomnum;Port_m++)Port_for_count+=FNAN[M2G[Port_m]]+1;
    Port_require(Port_row->Port_ticks==3*(uint64_t)Matomnum && Port_row->Port_explicit==(uint64_t)Matomnum && Port_row->Port_implicit==(uint64_t)Port_for_count,"Stress3 original clocks and barriers");
    Port_require(Port_row->Port_init==1 && Port_row->Port_release==1,"original private derivative-work lifecycle");
    if(Port_ordered)Port_require(Port_merge_seen==Port_for_count-Matomnum && !Port_merge_inside,"one ordered merge per original neighbor reduction");
#ifdef PORT_RUST
    Port_require(Port_static_calls==Port_for_count,"actual static calls for grid and every neighbor reduction");
#endif
  }
  Port_row=NULL;Port_context=NULL;Port_worker=-1;
}
void __real_GOMP_parallel(void (*)(void *),void *,unsigned,unsigned);
void __wrap_GOMP_parallel(void (*Port_function)(void *),void *Port_data,unsigned Port_threads,unsigned Port_flags) {
  if(!Port_active || Port_child) {
    if(Port_active)Port_child_teams++;
    __real_GOMP_parallel(Port_function,Port_data,Port_threads,Port_flags);return;
  }
  Port_require(Port_next<Port_plan_count && Port_threads==0 && Port_flags==0,"original Stress team inventory");
  int Port_id=Port_next++;struct Port_site Port_site=Port_plan[Port_id];
  if(Port_site.Port_kind==Port_cutoff)Port_site.Port_count=TGN_EH0[Spe_Spe2Ban[Port_site.Port_species]];
  if(Port_site.Port_kind==Port_grid) {
    Port_prepare_grid();
    if(Port_ordered) {
      int Port_cycles=0;
      for(int Port_m=1;Port_m<=Matomnum;Port_m++)Port_cycles+=FNAN[M2G[Port_m]]+1;
      Port_merge_extent=Port_cycles*Port_workers;Port_merge_events=0;
      Port_merge_trace=Port_allocate(sizeof(int)*(size_t)Port_merge_extent);
      atomic_store_explicit(&Port_merge_turn,0,memory_order_relaxed);
    }
  }
  if(Port_site.Port_kind==Port_fine) {
    Port_require(!Port_partial,"previous fine array freed");
    struct Port_recent Port_root=Port_recent_at(Port_workers+1);
    Port_require(Port_root.Port_size==sizeof(double *)*(size_t)Port_workers,"fine stress-worker root");
    Port_partial=Port_root.Port_pointer;Port_partial_rows=Port_workers;
    for(int Port_w=0;Port_w<Port_workers;Port_w++) {
      struct Port_recent Port_row_alloc=Port_recent_at(Port_workers-Port_w);
      Port_require(Port_row_alloc.Port_size==9*sizeof(double),"fine stress-worker row");Port_partial_allocations[Port_w]=Port_row_alloc.Port_pointer;
    }
    Port_fine_r=Port_recent_at(5+4*Port_workers).Port_pointer;
    for(int Port_axis=0;Port_axis<3;Port_axis++)Port_fine_xyz[Port_axis]=Port_recent_at(4+4*Port_workers-Port_axis*(Port_workers+1)).Port_pointer;
  }
  if(Port_site.Port_kind==Port_atoms || Port_site.Port_kind==Port_fine || Port_site.Port_kind==Port_U) {
    Port_require(Port_partial && Port_partial_rows==Port_workers,"original per-worker stress matrix");
    for(int Port_w=0;Port_w<Port_workers;Port_w++)Port_require(Port_partial[Port_w]==Port_partial_allocations[Port_w],"original row allocation ownership");
  }
  struct Port_context Port_call={.Port_function=Port_function,.Port_data=Port_data,.Port_site=Port_site};
  __real_GOMP_parallel(Port_callback,&Port_call,Port_threads,Port_flags);
  fprintf(Port_stream,"TEAM %d %d %d %d %d\n",Port_id,Port_site.Port_line,Port_site.Port_count,Port_site.Port_atom,Port_workers);
  for(int Port_w=0;Port_w<Port_workers;Port_w++) {
    struct Port_row *Port_r=&Port_call.Port_rows[Port_w];
    fprintf(Port_stream,"WORKER %d %d %d %d %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 "\n",Port_id,Port_w,Port_r->Port_level,Port_r->Port_active_level,Port_r->Port_ticks,Port_r->Port_allocs,Port_r->Port_frees,Port_r->Port_bytes,Port_r->Port_alloc_hash,Port_r->Port_free_hash,Port_r->Port_explicit,Port_r->Port_implicit,Port_r->Port_grid,Port_r->Port_init,Port_r->Port_release);
    if(Port_site.Port_kind==Port_grid)for(int Port_i=0;Port_i<5;Port_i++)for(int Port_v=0;Port_v<Port_w;Port_v++)for(int Port_j=0;Port_j<5;Port_j++)
      Port_require(Port_r->Port_roots[Port_i]!=Port_call.Port_rows[Port_v].Port_roots[Port_j],"simultaneously live derivative-work roots are worker-private");
  }
  if(Port_site.Port_kind==Port_grid && Port_ordered) {
    Port_require(Port_merge_events==Port_merge_extent && atomic_load_explicit(&Port_merge_turn,memory_order_relaxed)==0,"all original ordered merges joined");
    fprintf(Port_stream,"MERGE_ORDER %d %d",Port_id,Port_merge_events);
    for(int Port_i=0;Port_i<Port_merge_events;Port_i++)fprintf(Port_stream," %d",Port_merge_trace[Port_i]);
    fputc('\n',Port_stream);__real_free(Port_merge_trace);Port_merge_trace=NULL;
  }
  if(Port_site.Port_kind==Port_size && Port_site.Port_line!=1054) {
    Port_require(!Port_partial && !Port_pending,"previous matrix folded and freed");Port_pending=Port_site.Port_line;
  } else if(Port_site.Port_kind==Port_grid)Port_emit_grid();
  else if(Port_site.Port_kind==Port_cutoff) {
    Port_require(Port_cutoff_array!=NULL,"cutoff sum array");fprintf(Port_stream,"CUTOFF %d %d\n",Port_site.Port_species,Port_site.Port_atom);
    Port_vector("my_sum_threads",Port_cutoff_array,(size_t)Port_workers);
  } else if(Port_site.Port_kind==Port_atoms || Port_site.Port_kind==Port_fine || Port_site.Port_kind==Port_U) {
    Port_partial_line=Port_site.Port_line;fprintf(Port_stream,"PARTIAL %d\n",Port_partial_line);
    for(int Port_w=0;Port_w<Port_workers;Port_w++)Port_vector("My_Stress_threads",Port_partial[Port_w],9);
    if(Port_site.Port_kind==Port_fine) {
      int Port_n=FNAN[M2G[Port_site.Port_atom]]+1;fprintf(Port_stream,"FINE %d %d\n",Port_site.Port_atom,Port_n);
      Port_vector("My_sumr",Port_fine_r,(size_t)Port_workers);
      for(int Port_axis=0;Port_axis<3;Port_axis++)for(int Port_w=0;Port_w<Port_workers;Port_w++)
        Port_vector("My_sumr_xyz",Port_fine_xyz[Port_axis][Port_w],(size_t)Port_n);
    }
  }
}

void __real_Set_XC_Grid(int,int,int,double *,double *,double *,double *,double *,double *,double *,double *,double ***,double ***);
void __wrap_Set_XC_Grid(int Port_iter,int Port_mode,int Port_xc,double *Port_d0,double *Port_d1,double *Port_d2,double *Port_d3,
    double *Port_v0,double *Port_v1,double *Port_v2,double *Port_v3,double ***Port_grad,double ***Port_dexc) {
  int Port_was_child=Port_child;
  if(Port_active) {Port_child=1;fprintf(Port_stream,"XC_CALL %d %d %d\n",Port_iter,Port_mode,Port_xc);}
  __real_Set_XC_Grid(Port_iter,Port_mode,Port_xc,Port_d0,Port_d1,Port_d2,Port_d3,Port_v0,Port_v1,Port_v2,Port_v3,Port_grad,Port_dexc);
  Port_child=Port_was_child;
}
int __real_MPI_Allreduce(const void *,void *,int,MPI_Datatype,MPI_Op,MPI_Comm);
int __wrap_MPI_Allreduce(const void *Port_send,void *Port_receive,int Port_count,MPI_Datatype Port_type,MPI_Op Port_op,MPI_Comm Port_comm) {
  if(Port_active && !Port_child && Port_type==MPI_DOUBLE) {
    Port_require(!Port_row,"original serial MPI reduction after team join");fprintf(Port_stream,"ALLREDUCE %d\n",Port_count);
    Port_vector("mpi_send",Port_send==MPI_IN_PLACE?Port_receive:Port_send,(size_t)Port_count);
    if(Port_partial) {
      Port_require(Port_count==9 && Port_send!=MPI_IN_PLACE && Port_op==MPI_SUM,"stress worker fold to MPI");
      if(Port_partial_line==5355) {
        /* HNL first adds its original serial contribution to My_Stress.
         * Compare the full worker matrix and actual MPI input independently. */
        fprintf(Port_stream,"SERIAL_BASE_FOLD %d\n",Port_partial_line);
      } else {
        double Port_sum[9]={0};
        for(int Port_w=0;Port_w<Port_workers;Port_w++)for(int Port_i=0;Port_i<9;Port_i++)
          Port_sum[Port_i]+=Port_partial_line==3932?0.5*Port_partial[Port_w][Port_i]:Port_partial[Port_w][Port_i];
        Port_require(memcmp(Port_sum,Port_send,sizeof(Port_sum))==0,"original ascending-worker fold equals actual MPI input");
        fprintf(Port_stream,"FOLD %d\n",Port_partial_line);
      }
      Port_partial_mpi++;
    }
  }
  int Port_result=__real_MPI_Allreduce(Port_send,Port_receive,Port_count,Port_type,Port_op,Port_comm);
  if(Port_active && !Port_child && Port_type==MPI_DOUBLE) {Port_vector("mpi_receive",Port_receive,(size_t)Port_count);Port_mpi++;}
  return Port_result;
}
static void Port_payload(const char *Port_name,const void *Port_buffer,int Port_count,MPI_Datatype Port_type) {
  if(Port_type==MPI_DOUBLE)Port_vector(Port_name,Port_buffer,(size_t)Port_count);
  else if(Port_type==MPI_FLOAT)Port_float_vector(Port_name,Port_buffer,(size_t)Port_count);
  else {Port_require(Port_type==MPI_INT,"original Stress MPI payload datatype");Port_integers(Port_name,Port_buffer,(size_t)Port_count);}
}
int __real_MPI_Isend(const void *,int,MPI_Datatype,int,int,MPI_Comm,MPI_Request *);
int __wrap_MPI_Isend(const void *Port_buffer,int Port_count,MPI_Datatype Port_type,int Port_peer,int Port_tag,MPI_Comm Port_comm,MPI_Request *Port_request) {
  if(Port_active && !Port_child) {
    Port_require(!Port_row,"original serial send");fprintf(Port_stream,"SEND %d %d %d\n",Port_peer,Port_tag,Port_count);Port_payload("send",Port_buffer,Port_count,Port_type);
  }
  return __real_MPI_Isend(Port_buffer,Port_count,Port_type,Port_peer,Port_tag,Port_comm,Port_request);
}
int __real_MPI_Recv(void *,int,MPI_Datatype,int,int,MPI_Comm,MPI_Status *);
int __wrap_MPI_Recv(void *Port_buffer,int Port_count,MPI_Datatype Port_type,int Port_peer,int Port_tag,MPI_Comm Port_comm,MPI_Status *Port_status) {
  int Port_result=__real_MPI_Recv(Port_buffer,Port_count,Port_type,Port_peer,Port_tag,Port_comm,Port_status);
  if(Port_active && !Port_child) {
    Port_require(!Port_row,"original serial receive");fprintf(Port_stream,"RECEIVE %d %d %d\n",Port_peer,Port_tag,Port_count);Port_payload("receive",Port_buffer,Port_count,Port_type);
  }
  return Port_result;
}
double __real_Stress(double *****,double ******,double *****,double *****,double *****);
double __wrap_Stress(double *****Port_h,double ******Port_ds,double *****Port_olp,double *****Port_dm,double *****Port_edm) {
  const char *Port_path=getenv("OPENMX_FORCE_ENERGY_SNAPSHOT"),*Port_requested=getenv("OPENMX_FORCE_ENERGY_WORKERS");
  MPI_Comm_rank(MPI_COMM_WORLD,&Port_rank);MPI_Comm_size(MPI_COMM_WORLD,&Port_ranks);
  Port_workers=Port_requested?atoi(Port_requested):0;
  const char *Port_order=getenv("OPENMX_STRESS_REDUCTION_ORDER");
  Port_require(!Port_order || strcmp(Port_order,"uncontrolled")==0 || strcmp(Port_order,"worker-ascending")==0,"explicit original reduction schedule profile");
  Port_ordered=Port_order && strcmp(Port_order,"worker-ascending")==0;
  Port_require(Port_path && (Port_workers==1 || Port_workers==2 || Port_workers==4) && Matomnum>0 && (Port_ranks==1 || Port_ranks==2),"finite original Stress input profile");
  Port_require(omp_get_max_threads()==1 && Cnt_switch==0 && ProExpn_VNA==1 && F_VNA_flag==1 && F_NL_flag==1 && scf_stress_flag==1,"unchanged one-worker prefix and selected original branches");
  Port_require(Port_h==H0 && Port_ds==DS_NL && Port_olp==OLP && Port_dm==DM[0] && Port_edm==EDM,"original Stress argument identity");
  for(int Port_r=0;Port_r<Port_ranks;Port_r++)Port_remote+=F_Rcv_Num[Port_r];
  char Port_name[4096];int Port_length=snprintf(Port_name,sizeof(Port_name),"%s.rank%d",Port_path,Port_rank);
  Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_name),"snapshot path");Port_stream=fopen(Port_name,"w");Port_require(Port_stream!=NULL,"snapshot open");
  fprintf(Port_stream,"PROFILE %d %d %d %d %d %d %d %d %d\n",Port_ranks,Port_rank,Port_workers,atomnum,Matomnum,SpeciesNum,SpinP_switch,SO_switch,Port_remote);
  fprintf(Port_stream,"FLAGS %d %d %d %d %d %d %d %d %d\n",Cnt_switch,ProExpn_VNA,F_VNA_flag,F_NL_flag,Exc0_correction_flag,Hub_U_switch,Hub_U_occupation,XC_switch,scf_stress_flag);
  if(Port_ordered)fprintf(Port_stream,"REDUCTION_ORDER worker-ascending\n");
  for(int Port_m=1;Port_m<=Matomnum;Port_m++) {
    int Port_g=M2G[Port_m],Port_no=Spe_Total_CNO[WhatSpecies[Port_g]];
    fprintf(Port_stream,"ATOM %d %d %d %d\n",Port_m,Port_g,GridN_Atom[Port_g],FNAN[Port_g]);
    Port_vector("Gxyz1",Gxyz[Port_g]+1,3);
    for(int Port_h0=0;Port_h0<=FNAN[Port_g];Port_h0++) {
      int Port_nj=Spe_Total_CNO[WhatSpecies[natn[Port_g][Port_h0]]];
      for(int Port_s=0;Port_s<=SpinP_switch;Port_s++)for(int Port_i=0;Port_i<Port_no;Port_i++) {
        Port_vector("DM",DM[0][Port_s][Port_m][Port_h0][Port_i],(size_t)Port_nj);
        if(Port_s<2)Port_vector("EDM",EDM[Port_s][Port_m][Port_h0][Port_i],(size_t)Port_nj);
      }
    }
  }
  Port_vector("dVHart_Grid_B",dVHart_Grid_B,(size_t)My_NumGridB_AB);
  for(int Port_s=0;Port_s<=SpinP_switch;Port_s++) {
    Port_vector("Density_Grid_B",Density_Grid_B[Port_s],(size_t)My_NumGridB_AB);
    Port_vector("Vxc_Grid_B",Vxc_Grid_B[Port_s],(size_t)My_NumGridB_AB);
  }
  double *Port_times=Port_allocate(sizeof(double)*(size_t)Matomnum);
  for(int Port_m=1;Port_m<=Matomnum;Port_m++)Port_times[Port_m-1]=time_per_atom[M2G[Port_m]];
  Port_make_plan();fflush(stdout);MPI_Barrier(MPI_COMM_WORLD);
  if(Port_rank==0) {puts("PORT_STRESS_ENTERED: finite prefix");fflush(stdout);}
  MPI_Barrier(MPI_COMM_WORLD);omp_set_dynamic(0);omp_set_num_threads(Port_workers);Port_active=1;
  double Port_elapsed=__real_Stress(Port_h,Port_ds,Port_olp,Port_dm,Port_edm);Port_active=0;
  Port_require(isfinite(Port_elapsed) && Port_elapsed>=0.0,"original finite elapsed clock");
  Port_require(Port_next==Port_plan_count && !Port_partial && !Port_pending && !Port_cutoff_array,"all selected original teams and worker arrays completed");
  fprintf(Port_stream,"RETURNED_STRESS\n");Port_vector("Stress_Tensor",Stress_Tensor,9);
  for(int Port_m=1;Port_m<=Matomnum;Port_m++) {
    Port_vector("Gxyz41",Gxyz[M2G[Port_m]]+41,3);
    Port_require(isfinite(time_per_atom[M2G[Port_m]]) && time_per_atom[M2G[Port_m]]>=Port_times[Port_m-1],"real per-atom clocks remain finite and accumulate");
  }
  __real_free(Port_times);
  fprintf(Port_stream,"END %" PRIu64 " %d %" PRIu64 " %" PRIu64 "\n",Port_values,Port_next,Port_mpi,Port_child_teams);
  Port_require(fclose(Port_stream)==0,"snapshot close");
  if(Port_rank==0)puts("PORT_STRESS_RETURNED: finite prefix");
  MPI_Finalize();exit(0);
}
