/* Observe the first real Force call after an unchanged input's one-worker
 * SCF. Only this entry selects 1/2/4 workers. Numerical kernels and clocks
 * remain real; snapshots contain original defined extents, never padding. */
#include <stdint.h>
#include <stdbool.h>
#include <inttypes.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <omp.h>
#include <mpi.h>
#include "Port_local_orbitals.h"

extern int atomnum,Matomnum,SpinP_switch,SO_switch,Cnt_switch,ProExpn_VNA;
extern int F_VNA_flag,F_NL_flag,Hub_U_switch,Hub_U_occupation,Constraint_NCS_switch;
extern int core_hole_state_flag,Solver,level_stdout,List_YOUSO[60];
extern int My_NumGridC,My_NumGridB_AB;
extern int *M2G,*FNAN,**natn,*WhatSpecies,*GridN_Atom,**GridListAtom;
extern int ***RMI1;
extern int *Spe_Total_NO,*Spe_Total_CNO,*Spe_Total_VPS_Pro,*VPS_j_dependency;
extern int *F_Snd_Num,*F_Rcv_Num,*F_Snd_Num_WK,*F_Rcv_Num_WK;
extern double **Gxyz,*time_per_atom,*RefVxc_Grid_B,*RefVxc_Grid;
extern double *dVHart_Grid_B,*dVHart_Grid,**Vxc_Grid_B,**Vxc_Grid;
extern double **Density_Grid_B,**Density_Grid;
extern double *****H0,*****OLP,******DM,*****EDM,******DS_NL;
extern float *****DS_VNA;
struct WORK_DORBITAL { double **RF,**dRF,**AF,**dAFQ,**dAFP; };

static FILE *Port_stream;
static int Port_active,Port_rank,Port_ranks,Port_workers,Port_regions,Port_remote;
static uint64_t Port_double_values,Port_float_values,Port_integer_values;
static uint64_t Port_sends,Port_receives,Port_ireceives,Port_alloc_total,Port_free_total;
static double **Port_Vpot_grid,***Port_dChi0,*Port_dChi_copy,*Port_Vpot_copy,*Port_master_copy;
static size_t *Port_dChi_offset,*Port_Vpot_offset;
static int Port_force3_allocs;
static int Port_fold_pending,Port_fold_allocs,Port_fold_check,Port_fold_mc,Port_fold_count;
static int Port_vna_mc,Port_hnl_mc,*Port_h_AN,*Port_q_AN;
static double *Port_dEx,*Port_dEy,*Port_dEz,Port_fold_expected[3];
static void (*Port_functions[12])(void *);
static const int Port_source_lines[12]={717,924,2230,5018,5233,5440,5806,5847,1517,4018,4545,4588};

struct Port_allocation { void *Port_pointer;size_t Port_size;uint64_t Port_order;struct Port_allocation *Port_next; };
struct Port_worker_row {
  uint64_t Port_ticks,Port_allocs,Port_frees,Port_bytes,Port_alloc_hash,Port_free_hash;
  uint64_t Port_explicit,Port_implicit,Port_grid,Port_init,Port_release,Port_master;
  int Port_level,Port_active_level;
  void *Port_roots[5];
};
struct Port_context {
  void (*Port_function)(void *);void *Port_data;int Port_id,Port_line;
  struct Port_worker_row Port_rows[4];
};
static _Thread_local struct Port_context *Port_context;
static _Thread_local struct Port_worker_row *Port_row;
static _Thread_local struct Port_allocation *Port_live;
static _Thread_local int Port_worker=-1,Port_mc,Port_grid_next,Port_grid_last,Port_static_calls;

void *__real_malloc(size_t);
void __real_free(void *);
static void Port_require(int Port_ok,const char *Port_message) {
  if(!Port_ok) {
    fprintf(stderr,"Port_Force: %s rank=%d call=%d worker=%d\n",Port_message,Port_rank,Port_regions,Port_worker);
    MPI_Abort(MPI_COMM_WORLD,94);abort();
  }
}
static void *Port_allocate(size_t Port_size) {
  void *Port_pointer=__real_malloc(Port_size?Port_size:1);
  Port_require(Port_pointer!=NULL,"observer allocation");return Port_pointer;
}
static void Port_double(const char *Port_name,const double *Port_array,size_t Port_count) {
  fprintf(Port_stream,"D %s %zu",Port_name,Port_count);
  for(size_t Port_i=0;Port_i<Port_count;Port_i++) { uint64_t Port_bits;memcpy(&Port_bits,Port_array+Port_i,sizeof(Port_bits));fprintf(Port_stream," %016" PRIx64,Port_bits); }
  fputc('\n',Port_stream);Port_double_values+=Port_count;
}
static void Port_float(const char *Port_name,const float *Port_array,size_t Port_count) {
  fprintf(Port_stream,"F %s %zu",Port_name,Port_count);
  for(size_t Port_i=0;Port_i<Port_count;Port_i++) { uint32_t Port_bits;memcpy(&Port_bits,Port_array+Port_i,sizeof(Port_bits));fprintf(Port_stream," %08" PRIx32,Port_bits); }
  fputc('\n',Port_stream);Port_float_values+=Port_count;
}
static void Port_integer(const char *Port_name,const int *Port_array,size_t Port_count) {
  fprintf(Port_stream,"I %s %zu",Port_name,Port_count);
  for(size_t Port_i=0;Port_i<Port_count;Port_i++)fprintf(Port_stream," %d",Port_array[Port_i]);
  fputc('\n',Port_stream);Port_integer_values+=Port_count;
}
static void Port_forces(int Port_auxiliary) {
  for(int Port_m=1;Port_m<=Matomnum;Port_m++) {
    fprintf(Port_stream,"FORCE_ATOM %d %d\n",Port_m,M2G[Port_m]);
    Port_double("Gxyz17",Gxyz[M2G[Port_m]]+17,3);
    if(Port_auxiliary)Port_double("Gxyz41",Gxyz[M2G[Port_m]]+41,3);
  }
}
static void Port_projectors(void) {
  int Port_columns=(List_YOUSO[35]+1)*(List_YOUSO[35]+1)*List_YOUSO[34];
  PORT_FOR_LOCAL_ORBITALS(Port_m, Port_global, Port_no, Spe_Total_NO) {
    for(int Port_h=0;Port_h<=FNAN[Port_global];Port_h++) {
      int Port_other=WhatSpecies[natn[Port_global][Port_h]];
      fprintf(Port_stream,"PROJECTOR_BLOCK %d %d %d %d\n",Port_m,Port_h,Port_no,Port_other);
      for(int Port_so=0;Port_so<=VPS_j_dependency[Port_other];Port_so++)
        for(int Port_k=0;Port_k<4;Port_k++)for(int Port_i=0;Port_i<Port_no;Port_i++)
          Port_double("DS_NL",DS_NL[Port_so][Port_k][Port_m][Port_h][Port_i],(size_t)Spe_Total_VPS_Pro[Port_other]);
      for(int Port_k=0;Port_k<4;Port_k++)for(int Port_i=0;Port_i<Port_no;Port_i++)
        Port_float("DS_VNA",DS_VNA[Port_k][Port_m][Port_h][Port_i],(size_t)Port_columns);
    }
  }
}
static void Port_input(void) {
  fprintf(Port_stream,"INPUT\n");
  for(int Port_g=1;Port_g<=atomnum;Port_g++)Port_double("Gxyz1",Gxyz[Port_g]+1,3);
  Port_double("dVHart_Grid_B",dVHart_Grid_B,(size_t)My_NumGridB_AB);
  for(int Port_spin=0;Port_spin<=SpinP_switch;Port_spin++) {
    Port_double("Vxc_Grid_B",Vxc_Grid_B[Port_spin],(size_t)My_NumGridB_AB);
    Port_double("Density_Grid_B",Density_Grid_B[Port_spin],(size_t)My_NumGridB_AB);
  }
  PORT_FOR_LOCAL_ORBITALS(Port_m, Port_g, Port_no, Spe_Total_CNO) {
    fprintf(Port_stream,"ATOM %d %d %d %d %d\n",Port_m,Port_g,WhatSpecies[Port_g],GridN_Atom[Port_g],FNAN[Port_g]);
    for(int Port_h=0;Port_h<=FNAN[Port_g];Port_h++) {
      int Port_nj=Spe_Total_CNO[WhatSpecies[natn[Port_g][Port_h]]];
      for(int Port_spin=0;Port_spin<=SpinP_switch;Port_spin++)for(int Port_i=0;Port_i<Port_no;Port_i++) {
        Port_double("CDM",DM[0][Port_spin][Port_m][Port_h][Port_i],(size_t)Port_nj);
        /* Force reads EDM[0], or EDM[0:2] for either polarized case. */
        if(Port_spin<2)Port_double("EDM",EDM[Port_spin][Port_m][Port_h][Port_i],(size_t)Port_nj);
      }
      for(int Port_k=0;Port_k<4;Port_k++)for(int Port_i=0;Port_i<Port_no;Port_i++) {
        Port_double("H0",H0[Port_k][Port_m][Port_h][Port_i],(size_t)Port_nj);
        Port_double("OLP",OLP[Port_k][Port_m][Port_h][Port_i],(size_t)Port_nj);
      }
    }
  }
  Port_projectors();
}
static void Port_grid_state(void) {
  fprintf(Port_stream,"COPIED_GRIDS %d %d\n",My_NumGridB_AB,My_NumGridC);
  Port_double("RefVxc_Grid_B",RefVxc_Grid_B,(size_t)My_NumGridB_AB);
  Port_double("RefVxc_Grid",RefVxc_Grid,(size_t)My_NumGridC);
  Port_double("dVHart_Grid",dVHart_Grid,(size_t)My_NumGridC);
  for(int Port_spin=0;Port_spin<(SpinP_switch==3?4:2);Port_spin++) {
    Port_double("Vxc_Grid_B",Vxc_Grid_B[Port_spin],(size_t)My_NumGridB_AB);
    Port_double("Density_Grid_B",Density_Grid_B[Port_spin],(size_t)My_NumGridB_AB);
    Port_double("Vxc_Grid",Vxc_Grid[Port_spin],(size_t)My_NumGridC);
    Port_double("Density_Grid",Density_Grid[Port_spin],(size_t)My_NumGridC);
  }
}
static void Port_static_bounds(int Port_n,int Port_w,int *Port_first,int *Port_last) {
  int Port_q=Port_n/Port_workers,Port_r=Port_n%Port_workers;
  *Port_first=Port_w*Port_q+(Port_w<Port_r?Port_w:Port_r);
  *Port_last=*Port_first+Port_q+(Port_w<Port_r);
}
static int Port_line_at(int Port_call) {
  if(Port_call<4)return Port_source_lines[Port_call];
  Port_call-=4;
  if(Port_call<Port_remote)return 5233;
  Port_call-=Port_remote;
  if(Port_call==0)return 5440;
  Port_call--;
  if(Port_call<2*Matomnum)return Port_call%2?5847:5806;
  Port_call-=2*Matomnum;
  if(Port_call==0)return 1517;
  if(Port_call==1)return 4018;
  Port_call-=2;
  if(Port_call<2*Matomnum)return Port_call%2?4588:4545;
  Port_require(0,"unexpected additional Force parallel call");return 0;
}
static void Port_force3_prepare(void) {
  Port_require(Port_force3_allocs==5 && Port_Vpot_grid && Port_dChi0,"original Force3 five shared allocations");
  Port_dChi_offset=Port_allocate(sizeof(size_t)*(size_t)(Matomnum+2));
  Port_Vpot_offset=Port_allocate(sizeof(size_t)*(size_t)(Matomnum+2));
  Port_dChi_offset[1]=Port_Vpot_offset[1]=0;
  for(int Port_m=1;Port_m<=Matomnum;Port_m++) {
    size_t Port_n=(size_t)GridN_Atom[M2G[Port_m]];
    Port_dChi_offset[Port_m+1]=Port_dChi_offset[Port_m]+Port_n*(size_t)Spe_Total_CNO[WhatSpecies[M2G[Port_m]]]*3;
    Port_Vpot_offset[Port_m+1]=Port_Vpot_offset[Port_m]+Port_n*(size_t)(SpinP_switch+1);
  }
  Port_dChi_copy=Port_allocate(sizeof(double)*Port_dChi_offset[Matomnum+1]);
  Port_Vpot_copy=Port_allocate(sizeof(double)*Port_Vpot_offset[Matomnum+1]);
  Port_master_copy=Port_allocate(sizeof(double)*(size_t)Matomnum*3);
}
static void Port_force3_emit(void) {
  for(int Port_m=1;Port_m<=Matomnum;Port_m++) {
    int Port_n=GridN_Atom[M2G[Port_m]];
    fprintf(Port_stream,"FORCE3_ATOM %d %d\n",Port_m,Port_n);
    for(int Port_w=0;Port_w<Port_workers;Port_w++) {
      int Port_first,Port_last;Port_static_bounds(Port_n,Port_w,&Port_first,&Port_last);
      fprintf(Port_stream,"STATIC %d %d %d %d\n",Port_m,Port_w,Port_first,Port_last);
    }
    Port_double("dChi0",Port_dChi_copy+Port_dChi_offset[Port_m],Port_dChi_offset[Port_m+1]-Port_dChi_offset[Port_m]);
    Port_double("Vpot_grid",Port_Vpot_copy+Port_Vpot_offset[Port_m],Port_Vpot_offset[Port_m+1]-Port_Vpot_offset[Port_m]);
    Port_double("master_Gxyz17",Port_master_copy+3*(size_t)(Port_m-1),3);
  }
  __real_free(Port_dChi_copy);__real_free(Port_Vpot_copy);__real_free(Port_master_copy);
  __real_free(Port_dChi_offset);__real_free(Port_Vpot_offset);
}
static void Port_clock_observe(void) {
  if(!Port_row)return;
  uint64_t Port_tick=Port_row->Port_ticks++;
  if(Port_context->Port_line==717) {
    if(Port_tick%2==0) {
      Port_mc=Port_worker*Matomnum/Port_workers+1+(int)(Port_tick/2);
      Port_require(Port_mc<(Port_worker+1)*Matomnum/Port_workers+1,"Force1 original atom bounds");
      Port_grid_next=0;Port_grid_last=GridN_Atom[M2G[Port_mc]];
    } else Port_require(Port_grid_next==Port_grid_last,"Force1 all original grid points");
  } else if(Port_context->Port_line==2230) {
    if(Port_tick%3==0) {
      Port_mc=(int)(Port_tick/3)+1;Port_require(Port_mc<=Matomnum,"Force3 original atom order");
      Port_static_bounds(GridN_Atom[M2G[Port_mc]],Port_worker,&Port_grid_next,&Port_grid_last);
    } else if(Port_tick%3==1) {
      int Port_first,Port_last,Port_no=Spe_Total_CNO[WhatSpecies[M2G[Port_mc]]];
      Port_static_bounds(GridN_Atom[M2G[Port_mc]],Port_worker,&Port_first,&Port_last);
      Port_require(Port_grid_next==Port_grid_last,"Force3 complete static grid range before master");
      for(int Port_nc=Port_first;Port_nc<Port_last;Port_nc++) {
        for(int Port_i=0;Port_i<Port_no;Port_i++)
          memcpy(Port_dChi_copy+Port_dChi_offset[Port_mc]+((size_t)Port_nc*(size_t)Port_no+(size_t)Port_i)*3,Port_dChi0[Port_nc][Port_i],3*sizeof(double));
        for(int Port_spin=0;Port_spin<=SpinP_switch;Port_spin++)
          Port_Vpot_copy[Port_Vpot_offset[Port_mc]+(size_t)Port_nc*(size_t)(SpinP_switch+1)+(size_t)Port_spin]=Port_Vpot_grid[Port_spin][Port_nc];
      }
    } else if(Port_worker==0)memcpy(Port_master_copy+3*(size_t)(Port_mc-1),Gxyz[M2G[Port_mc]]+17,3*sizeof(double));
  }
}
#ifdef PORT_RUST
void __real_port_dtime(double *);
void __wrap_port_dtime(double *Port_t) { Port_clock_observe();__real_port_dtime(Port_t); }
void __real_port_PrintMemory(char *,long,char *);
void __wrap_port_PrintMemory(char *Port_name,long Port_size,char *Port_mode) {
  if(Port_active) { Port_require(!Port_row && !Port_mode,"serial original memory diagnostic");fprintf(Port_stream,"MEMORY %ld %s\n",Port_size,Port_name); }
  __real_port_PrintMemory(Port_name,Port_size,Port_mode);
}
#else
void __real_dtime(double *);
void __wrap_dtime(double *Port_t) { Port_clock_observe();__real_dtime(Port_t); }
void __real_PrintMemory(char *,long,char *);
void __wrap_PrintMemory(char *Port_name,long Port_size,char *Port_mode) {
  if(Port_active) { Port_require(!Port_row && !Port_mode,"serial original memory diagnostic");fprintf(Port_stream,"MEMORY %ld %s\n",Port_size,Port_name); }
  __real_PrintMemory(Port_name,Port_size,Port_mode);
}
#endif

void *__wrap_malloc(size_t Port_size) {
  void *Port_pointer=__real_malloc(Port_size);
  if(Port_row) {
    Port_require(Port_pointer!=NULL,"worker original allocation");
    struct Port_allocation *Port_node=Port_allocate(sizeof(*Port_node));
    *Port_node=(struct Port_allocation){Port_pointer,Port_size,++Port_row->Port_allocs,Port_live};Port_live=Port_node;
    Port_row->Port_bytes+=Port_size;Port_row->Port_alloc_hash=(Port_row->Port_alloc_hash^(uint64_t)Port_size)*UINT64_C(1099511628211);
  } else if(Port_active && Port_regions==2) {
    if(Port_force3_allocs==0)Port_Vpot_grid=Port_pointer;
    if(Port_force3_allocs==2)Port_dChi0=Port_pointer;
    Port_force3_allocs++;
  } else if(Port_active && Port_fold_pending) {
    if(Port_fold_allocs<3) {
      Port_require(Port_size==sizeof(double)*(size_t)Port_workers,"original per-worker force accumulator extent");
      if(Port_fold_allocs==0)Port_dEx=Port_pointer;
      if(Port_fold_allocs==1)Port_dEy=Port_pointer;
      if(Port_fold_allocs==2)Port_dEz=Port_pointer;
    } else {
      int Port_fan=FNAN[M2G[Port_fold_mc]];
      Port_require(Port_size==sizeof(int)*(size_t)(Port_fan+1)*(size_t)(Port_fan+2),"original flattened pair allocation extent");
      if(Port_fold_allocs==3)Port_h_AN=Port_pointer;
      else { Port_require(Port_fold_allocs==4,"five original fold allocations");Port_q_AN=Port_pointer; }
    }
    Port_fold_allocs++;
  }
  return Port_pointer;
}
void __wrap_free(void *Port_pointer) {
  if(Port_active && !Port_row && Port_fold_check && Port_pointer==Port_q_AN) {
    Port_require(memcmp(Port_fold_expected,Gxyz[M2G[Port_fold_mc]]+41,sizeof(Port_fold_expected))==0,"original ascending-worker force fold and atom update");
    fprintf(Port_stream,"FOLDED_ATOM %d\n",Port_fold_mc);
    Port_double("folded_Gxyz41",Gxyz[M2G[Port_fold_mc]]+41,3);Port_fold_check=0;
  }
  if(Port_row && Port_pointer) {
    struct Port_allocation **Port_at=&Port_live;
    while(*Port_at && (*Port_at)->Port_pointer!=Port_pointer)Port_at=&(*Port_at)->Port_next;
    Port_require(*Port_at!=NULL,"free belongs to this worker and this parallel scope");
    struct Port_allocation *Port_node=*Port_at;*Port_at=Port_node->Port_next;
    Port_row->Port_frees++;Port_row->Port_free_hash=(Port_row->Port_free_hash^Port_node->Port_order)*UINT64_C(1099511628211);
    __real_free(Port_node);
  }
  __real_free(Port_pointer);
}
void *__wrap_port_malloc(size_t Port_size) { return __wrap_malloc(Port_size); }
void __wrap_port_free(void *Port_pointer) { __wrap_free(Port_pointer); }
void __real_Get_Grid_XYZ(int,double[4]);
void __wrap_Get_Grid_XYZ(int Port_gn,double Port_xyz[4]) {
  if(Port_row) {
    Port_require(Port_context->Port_line==717 || Port_context->Port_line==2230,"original Force grid caller");
    Port_require(Port_grid_next<Port_grid_last && Port_gn==GridListAtom[Port_mc][Port_grid_next],"actual worker grid-point order");
    Port_grid_next++;Port_row->Port_grid++;
  }
  __real_Get_Grid_XYZ(Port_gn,Port_xyz);
}
void __real_Get_dOrbitals_init(struct WORK_DORBITAL *);
void __wrap_Get_dOrbitals_init(struct WORK_DORBITAL *Port_buffer) {
  __real_Get_dOrbitals_init(Port_buffer);
  if(Port_active) {
    Port_require(Port_row && Port_context->Port_line==2230 && Port_row->Port_init++==0,"one private work_dObs initialization");
    void *Port_roots[5]={Port_buffer->RF,Port_buffer->dRF,Port_buffer->AF,Port_buffer->dAFQ,Port_buffer->dAFP};
    memcpy(Port_row->Port_roots,Port_roots,sizeof(Port_roots));
  }
}
void __real_Get_dOrbitals_free(struct WORK_DORBITAL);
void __wrap_Get_dOrbitals_free(struct WORK_DORBITAL Port_buffer) {
  if(Port_active) {
    Port_require(Port_row && Port_context->Port_line==2230 && Port_row->Port_release++==0,"one private work_dObs release");
    void *Port_roots[5]={Port_buffer.RF,Port_buffer.dRF,Port_buffer.AF,Port_buffer.dAFQ,Port_buffer.dAFP};
    Port_require(memcmp(Port_row->Port_roots,Port_roots,sizeof(Port_roots))==0,"same-worker five work_dObs roots");
  }
  __real_Get_dOrbitals_free(Port_buffer);
}
static void Port_printf_observe(const char *Port_format) {
  if(Port_row && Port_context->Port_line==2230 && strstr(Port_format,"force(3)")) {
    Port_require(Port_worker==0,"Force3 original master worker");Port_row->Port_master++;
  }
}
int __wrap_printf(const char *Port_format,...) {
  Port_printf_observe(Port_format);
  va_list Port_args;va_start(Port_args,Port_format);int Port_result=vprintf(Port_format,Port_args);va_end(Port_args);return Port_result;
}
/* The original optimized C uses glibc's fortified variadic entry. Preserve
 * its checking flag and forward the arguments to the matching real v-entry. */
int __vprintf_chk(int,const char *,va_list);
int __wrap___printf_chk(int Port_flag,const char *Port_format,...) {
  Port_printf_observe(Port_format);
  va_list Port_args;va_start(Port_args,Port_format);int Port_result=__vprintf_chk(Port_flag,Port_format,Port_args);va_end(Port_args);return Port_result;
}
void __real_GOMP_barrier(void);
void __wrap_GOMP_barrier(void) {
  if(Port_row) {
    Port_require(Port_context->Port_line==2230,"Force3 is the sole explicit barrier region");
    if(Port_row->Port_ticks%3==0)Port_row->Port_explicit++;
    else { Port_require(Port_row->Port_ticks%3==1,"original omp-for barrier before master");Port_row->Port_implicit++; }
  }
  __real_GOMP_barrier();
}
void __real_GOMP_loop_end(void);
void __wrap_GOMP_loop_end(void) {
  if(Port_row) { Port_require(Port_context->Port_line==2230 && Port_row->Port_ticks%3==1,"original omp-for implicit barrier");Port_row->Port_implicit++; }
  __real_GOMP_loop_end();
}
bool __real_GOMP_loop_static_start(long,long,long,long,long *,long *);
bool __wrap_GOMP_loop_static_start(long Port_start,long Port_end,long Port_increment,long Port_chunk,long *Port_first,long *Port_last) {
  bool Port_result=__real_GOMP_loop_static_start(Port_start,Port_end,Port_increment,Port_chunk,Port_first,Port_last);
  if(Port_row) {
    int Port_a,Port_b;Port_static_bounds(GridN_Atom[M2G[Port_mc]],Port_worker,&Port_a,&Port_b);
    Port_require(Port_context->Port_line==2230 && Port_start==0 && Port_end==GridN_Atom[M2G[Port_mc]] && Port_increment==1 && Port_chunk==0,"Force3 default static request");
    Port_require(Port_result==(Port_a<Port_b) && (!Port_result || (*Port_first==Port_a && *Port_last==Port_b)),"actual default static quotient/remainder range");Port_static_calls++;
  }
  return Port_result;
}
static void Port_callback(void *Port_raw) {
  Port_require(Port_context==NULL,"no added nested parallel region");Port_context=Port_raw;Port_worker=omp_get_thread_num();
  Port_require(omp_get_num_threads()==Port_workers && Port_worker>=0 && Port_worker<Port_workers,"actual requested OpenMP team");
  Port_row=&Port_context->Port_rows[Port_worker];Port_live=NULL;Port_static_calls=0;
  Port_row->Port_level=omp_get_level();Port_row->Port_active_level=omp_get_active_level();
  Port_context->Port_function(Port_context->Port_data);
  Port_require(!Port_live && Port_row->Port_allocs==Port_row->Port_frees,"all private allocations freed by their owner before join");
  int Port_line=Port_context->Port_line;
  if(Port_line==2230) {
    Port_require(Port_row->Port_ticks==3*(uint64_t)Matomnum && Port_row->Port_explicit==(uint64_t)Matomnum && Port_row->Port_implicit==(uint64_t)Matomnum,"Force3 atom barriers and three real clocks");
    Port_require(Port_row->Port_init==1 && Port_row->Port_release==1,"private Get_dOrbitals lifecycle");
    Port_require(Port_row->Port_master==(uint64_t)(Port_worker==0 && level_stdout>=2?Matomnum:0),"original Force3 master diagnostic count");
#ifdef PORT_RUST
    Port_require(Port_static_calls==Matomnum,"one actual static work-sharing call per atom");
#endif
  } else {
    int Port_atoms=(Port_worker+1)*Matomnum/Port_workers-Port_worker*Matomnum/Port_workers;
    uint64_t Port_expected=(Port_line==717 || Port_line==924 || Port_line==5233 || Port_line==5440 || Port_line==1517 || Port_line==4018)?2*(uint64_t)Port_atoms:0;
    Port_require(Port_row->Port_ticks==Port_expected,"original manual atom distribution and clocks");
  }
  Port_row=NULL;Port_context=NULL;Port_worker=-1;
}
void __real_GOMP_parallel(void (*)(void *),void *,unsigned,unsigned);
void __wrap_GOMP_parallel(void (*Port_function)(void *),void *Port_data,unsigned Port_threads,unsigned Port_flags) {
  if(!Port_active) { __real_GOMP_parallel(Port_function,Port_data,Port_threads,Port_flags);return; }
  int Port_id=Port_regions++,Port_line=Port_line_at(Port_id),Port_index=0;
  while(Port_index<12 && Port_source_lines[Port_index]!=Port_line)Port_index++;
  Port_require(Port_index<12 && Port_threads==0 && Port_flags==0,"original default Force team request");
  if(Port_functions[Port_index])Port_require(Port_functions[Port_index]==Port_function,"same original parallel site");
  else Port_functions[Port_index]=Port_function;
  struct Port_context Port_call={.Port_function=Port_function,.Port_data=Port_data,.Port_id=Port_id,.Port_line=Port_line};
  if(Port_line==2230)Port_force3_prepare();
  if(Port_line==5847 || Port_line==4588) {
    Port_require(Port_fold_pending && Port_fold_allocs==5,"original probe then five fold allocations");Port_fold_pending=0;Port_fold_count=0;
    int Port_fan=FNAN[M2G[Port_fold_mc]];
    for(int Port_h=0;Port_h<=Port_fan;Port_h++)for(int Port_q=(Solver==5 || Solver==8 || Solver==11)?0:Port_h;Port_q<=Port_fan;Port_q++)if(RMI1[Port_fold_mc][Port_h][Port_q]>=0) {
      Port_require(Port_h_AN[Port_fold_count]==Port_h && Port_q_AN[Port_fold_count]==Port_q,"original h_AN/q_AN flattening order");Port_fold_count++;
    }
    memcpy(Port_fold_expected,Gxyz[M2G[Port_fold_mc]]+41,sizeof(Port_fold_expected));
  }
  __real_GOMP_parallel(Port_callback,&Port_call,Port_threads,Port_flags);
  fprintf(Port_stream,"TEAM %d %d %u %u %d\n",Port_id,Port_line,Port_threads,Port_flags,Port_workers);
  for(int Port_w=0;Port_w<Port_workers;Port_w++) {
    struct Port_worker_row *Port_r=&Port_call.Port_rows[Port_w];
    Port_require(Port_r->Port_level==1 && Port_r->Port_active_level==(Port_workers>1),"original parallel nesting levels");
    fprintf(Port_stream,"WORKER %d %d %d %d %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 "\n",Port_id,Port_w,Port_r->Port_level,Port_r->Port_active_level,Port_r->Port_ticks,Port_r->Port_allocs,Port_r->Port_frees,Port_r->Port_bytes,Port_r->Port_alloc_hash,Port_r->Port_free_hash,Port_r->Port_explicit,Port_r->Port_implicit,Port_r->Port_grid,Port_r->Port_init,Port_r->Port_release,Port_r->Port_master);
    Port_alloc_total+=Port_r->Port_allocs;Port_free_total+=Port_r->Port_frees;
    if(Port_line==2230)for(int Port_i=0;Port_i<5;Port_i++)for(int Port_v=0;Port_v<Port_w;Port_v++)for(int Port_j=0;Port_j<5;Port_j++)
      Port_require(Port_r->Port_roots[Port_i]!=Port_call.Port_rows[Port_v].Port_roots[Port_j],"simultaneously live work_dObs roots are private");
  }
  if(Port_line==717)Port_grid_state();
  if(Port_line==2230)Port_force3_emit();
  if(Port_line==5806 || Port_line==4545) {
    Port_require(!Port_fold_pending && !Port_fold_check,"previous atom fold completed before next probe");
    Port_fold_mc=Port_line==5806?++Port_vna_mc:++Port_hnl_mc;Port_fold_pending=1;Port_fold_allocs=0;
  }
  if(Port_line==5847 || Port_line==4588) {
    fprintf(Port_stream,"FOLD %d %d %d\n",Port_line,Port_fold_mc,Port_fold_count);
    Port_integer("OneD2h_AN",Port_h_AN,(size_t)Port_fold_count);Port_integer("OneD2q_AN",Port_q_AN,(size_t)Port_fold_count);
    Port_double("dEx_threads",Port_dEx,(size_t)Port_workers);Port_double("dEy_threads",Port_dEy,(size_t)Port_workers);Port_double("dEz_threads",Port_dEz,(size_t)Port_workers);
    double Port_sums[3]={0.0,0.0,0.0};
    for(int Port_w=0;Port_w<Port_workers;Port_w++) {
      fprintf(Port_stream,"FOLD_RANGE %d %d %d %d\n",Port_fold_mc,Port_w,Port_w*Port_fold_count/Port_workers,(Port_w+1)*Port_fold_count/Port_workers);
      Port_sums[0]+=Port_dEx[Port_w];Port_sums[1]+=Port_dEy[Port_w];Port_sums[2]+=Port_dEz[Port_w];
    }
    if(Port_line==5847 || F_NL_flag==1)for(int Port_i=0;Port_i<3;Port_i++)Port_fold_expected[Port_i]+=Port_sums[Port_i];
    Port_fold_check=1;
  }
  Port_forces(Port_line==5018 || Port_id>3);
}
static int Port_type_id(MPI_Datatype Port_type) {
  if(Port_type==MPI_DOUBLE)return 0;
  if(Port_type==MPI_FLOAT)return 1;
  if(Port_type==MPI_INT)return 2;
  Port_require(0,"defined Force communication datatype");return -1;
}
static void Port_payload(const char *Port_name,const void *Port_buffer,int Port_count,MPI_Datatype Port_type) {
  int Port_kind=Port_type_id(Port_type);Port_require(!Port_row && Port_count>=0,"original serial MPI payload");
  if(Port_kind==0)Port_double(Port_name,Port_buffer,(size_t)Port_count);
  else if(Port_kind==1)Port_float(Port_name,Port_buffer,(size_t)Port_count);
  else Port_integer(Port_name,Port_buffer,(size_t)Port_count);
}
int __real_MPI_Isend(const void *,int,MPI_Datatype,int,int,MPI_Comm,MPI_Request *);
int __wrap_MPI_Isend(const void *Port_buffer,int Port_count,MPI_Datatype Port_type,int Port_peer,int Port_tag,MPI_Comm Port_comm,MPI_Request *Port_request) {
  if(Port_active) { fprintf(Port_stream,"SEND %d %d %d %d\n",Port_peer,Port_tag,Port_count,Port_type_id(Port_type));Port_payload("send",Port_buffer,Port_count,Port_type);Port_sends++; }
  return __real_MPI_Isend(Port_buffer,Port_count,Port_type,Port_peer,Port_tag,Port_comm,Port_request);
}
int __real_MPI_Recv(void *,int,MPI_Datatype,int,int,MPI_Comm,MPI_Status *);
int __wrap_MPI_Recv(void *Port_buffer,int Port_count,MPI_Datatype Port_type,int Port_peer,int Port_tag,MPI_Comm Port_comm,MPI_Status *Port_status) {
  int Port_result=__real_MPI_Recv(Port_buffer,Port_count,Port_type,Port_peer,Port_tag,Port_comm,Port_status);
  if(Port_active) { fprintf(Port_stream,"RECEIVE %d %d %d %d\n",Port_peer,Port_tag,Port_count,Port_type_id(Port_type));Port_payload("receive",Port_buffer,Port_count,Port_type);Port_receives++; }
  return Port_result;
}
int __real_MPI_Irecv(void *,int,MPI_Datatype,int,int,MPI_Comm,MPI_Request *);
int __wrap_MPI_Irecv(void *Port_buffer,int Port_count,MPI_Datatype Port_type,int Port_peer,int Port_tag,MPI_Comm Port_comm,MPI_Request *Port_request) {
  if(Port_active) { Port_require(!Port_row,"serial B-to-C grid receive request");fprintf(Port_stream,"IRECEIVE %d %d %d %d\n",Port_peer,Port_tag,Port_count,Port_type_id(Port_type));Port_ireceives++; }
  return __real_MPI_Irecv(Port_buffer,Port_count,Port_type,Port_peer,Port_tag,Port_comm,Port_request);
}
double __real_Force(double *****,double ******,double *****,double *****,double *****);
double __wrap_Force(double *****Port_h,double ******Port_ds,double *****Port_olp,double *****Port_dm,double *****Port_edm) {
  const char *Port_path=getenv("OPENMX_FORCE_ENERGY_SNAPSHOT"),*Port_threads=getenv("OPENMX_FORCE_ENERGY_WORKERS");
  MPI_Comm_rank(MPI_COMM_WORLD,&Port_rank);MPI_Comm_size(MPI_COMM_WORLD,&Port_ranks);
  Port_require(Port_path && Port_threads && omp_get_max_threads()==1,"unchanged one-worker input prefix");Port_workers=atoi(Port_threads);
  Port_require((Port_workers==1 || Port_workers==2 || Port_workers==4) && Matomnum>0 && (Port_ranks==1 || Port_ranks==2),"finite Force worker/rank scope");
  Port_require(Port_h==H0 && Port_ds==DS_NL && Port_olp==OLP && Port_dm==DM[0] && Port_edm==EDM,"original Force argument identity");
  Port_require(Cnt_switch==0 && ProExpn_VNA==1 && F_VNA_flag==1 && core_hole_state_flag==0 && Hub_U_switch==0,"selected unchanged-input Force branches");
  for(int Port_r=0;Port_r<Port_ranks;Port_r++)Port_remote+=F_Rcv_Num[Port_r];
  char Port_name[4096];int Port_length=snprintf(Port_name,sizeof(Port_name),"%s.rank%d",Port_path,Port_rank);
  Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_name),"snapshot path");Port_stream=fopen(Port_name,"w");Port_require(Port_stream!=NULL,"snapshot open");
  fprintf(Port_stream,"PROFILE %d %d %d %d %d %d %d\n",Port_ranks,Port_rank,Port_workers,atomnum,Matomnum,SpinP_switch,SO_switch);
  fprintf(Port_stream,"FLAGS %d %d %d %d %d %d %d %d %d\n",Cnt_switch,ProExpn_VNA,F_VNA_flag,Hub_U_switch,Hub_U_occupation,Constraint_NCS_switch,core_hole_state_flag,Solver,level_stdout);
  Port_input();double *Port_times=Port_allocate(sizeof(double)*(size_t)Matomnum);
  for(int Port_m=1;Port_m<=Matomnum;Port_m++)Port_times[Port_m-1]=time_per_atom[M2G[Port_m]];
  omp_set_num_threads(Port_workers);Port_active=1;
  double Port_elapsed=__real_Force(Port_h,Port_ds,Port_olp,Port_dm,Port_edm);
  Port_active=0;Port_require(isfinite(Port_elapsed) && Port_elapsed>=0.0,"original elapsed clock is finite");
  Port_require(Port_regions==7+Port_remote+4*Matomnum,"all original selected Force regions returned");
  Port_require(!Port_fold_pending && !Port_fold_check && Port_vna_mc==Matomnum && Port_hnl_mc==Matomnum,"all original force folds completed");
  fprintf(Port_stream,"RETURNED_FORCE\n");Port_forces(1);Port_projectors();
  Port_integer("FNAN0",FNAN,1);Port_integer("F_Snd_Num_WK",F_Snd_Num_WK,(size_t)Port_ranks);Port_integer("F_Rcv_Num_WK",F_Rcv_Num_WK,(size_t)Port_ranks);
  for(int Port_r=0;Port_r<Port_ranks;Port_r++)Port_require(F_Snd_Num_WK[Port_r]==F_Snd_Num[Port_r] && F_Rcv_Num_WK[Port_r]==F_Rcv_Num[Port_r],"all original projector communication blocks consumed");
  for(int Port_m=1;Port_m<=Matomnum;Port_m++)Port_require(isfinite(time_per_atom[M2G[Port_m]]) && time_per_atom[M2G[Port_m]]>=Port_times[Port_m-1],"real per-atom clocks remain finite and accumulate");
  __real_free(Port_times);
  fprintf(Port_stream,"COVERAGE %d %d %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 "\n",Port_regions,Port_remote,Port_sends,Port_receives,Port_ireceives,Port_alloc_total,Port_free_total);
  fprintf(Port_stream,"END %" PRIu64 " %" PRIu64 " %" PRIu64 "\n",Port_double_values,Port_float_values,Port_integer_values);
  Port_require(fclose(Port_stream)==0,"snapshot close");
  if(Port_rank==0)puts("PORT_FORCE_RETURNED: finite prefix");
  MPI_Finalize();exit(0);
}
