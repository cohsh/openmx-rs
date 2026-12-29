/* First real Total_Energy entry after an unchanged one-worker SCF/Force.
 * Only this entry selects the requested team. Real kernels, clocks, MPI and
 * original folds run; no numerical array is initialized by this observer. */
#include <stdint.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <omp.h>
#include <mpi.h>

extern int atomnum,Matomnum,SpeciesNum,SpinP_switch,SO_switch,Cnt_switch,ProExpn_VNA;
extern int F_Kin_flag,F_VNA_flag,F_NL_flag,F_CH_flag,core_hole_state_flag;
extern int Exc0_correction_flag,Polarization_ABC_flag,scf_stress_flag,XC_switch;
extern int My_NumGridB_AB,Num_Leb_Grid,Max_Nd;
extern int *M2G,*FNAN,**natn,*G2ID,*TGN_EH0,*Spe_Spe2Ban;
extern double **Gxyz,**GridX_EH0,**GridY_EH0,**GridZ_EH0,**Arho_EH0,**Wt_EH0;
extern double *dv_EH0,**EH0_scaling,*Spe_Atom_Cut1;
extern double **Density_Grid_B,**Vxc_Grid_B,*RefVxc_Grid_B,*dVHart_Grid_B;
extern double Stress_Tensor[9],dipole_moment[4][4];

/* Frozen openmx_common.h: the full original coarse quadrature is retained. */
enum { Port_CoarseGL_Mesh=150, Port_max_calls=1024 };
enum { Port_size,Port_atoms,Port_pairs,Port_species,Port_cutoff,Port_fine };
struct Port_team {
  int Port_line,Port_kind,Port_count,Port_atom,Port_species;
  uint64_t Port_ticks[4],Port_kernel[4],Port_allocs[4],Port_frees[4];
  int Port_level[4],Port_active_level[4];
};
static struct Port_team Port_plan[Port_max_calls];
static int Port_plan_count,Port_next,Port_active,Port_child,Port_rank,Port_ranks,Port_workers,Port_pair_count;
static int Port_pending,Port_partial_line,Port_partial_mpi,Port_fine_atom,Port_fine_allocs,Port_fine_frees;
static double *Port_partial,*Port_fine_r,**Port_fine_xyz[3];
static void *Port_fine_allocations[16];
static FILE *Port_stream;
static uint64_t Port_values,Port_mpi,Port_folds,Port_child_teams;
static _Thread_local struct Port_team *Port_team;
static _Thread_local int Port_worker=-1;
static _Thread_local void *Port_scratch[6];

void *__real_malloc(size_t);
void __real_free(void *);
static void Port_require(int Port_ok,const char *Port_message) {
  if(!Port_ok) {
    fprintf(stderr,"Port_Total_Energy: %s rank=%d call=%d worker=%d\n",Port_message,Port_rank,Port_next,Port_worker);
    MPI_Abort(MPI_COMM_WORLD,94);abort();
  }
}
static uint64_t Port_bits(double Port_value) {
  uint64_t Port_result;memcpy(&Port_result,&Port_value,sizeof(Port_result));return Port_result;
}
static void Port_vector(const char *Port_name,const double *Port_array,size_t Port_count) {
  fprintf(Port_stream,"D %s %zu",Port_name,Port_count);
  for(size_t Port_i=0;Port_i<Port_count;Port_i++)fprintf(Port_stream," %016" PRIx64,Port_bits(Port_array[Port_i]));
  fputc('\n',Port_stream);Port_values+=Port_count;
}
static void Port_forces(const char *Port_phase,int Port_fine_values) {
  fprintf(Port_stream,"FORCES %s\n",Port_phase);
  for(int Port_g=1;Port_g<=atomnum;Port_g++) {
    Port_vector("Gxyz17",Gxyz[Port_g]+17,3);
    if(Port_fine_values)Port_vector("Gxyz41",Gxyz[Port_g]+41,3);
  }
}
static void Port_add(int Port_line,int Port_kind,int Port_count,int Port_atom,int Port_species_index) {
  Port_require(Port_plan_count<Port_max_calls,"finite input team inventory");
  Port_plan[Port_plan_count++]=(struct Port_team){.Port_line=Port_line,.Port_kind=Port_kind,
      .Port_count=Port_count,.Port_atom=Port_atom,.Port_species=Port_species_index};
}
static void Port_pair_teams(int Port_size_line,int Port_collinear,int Port_nc) {
  Port_add(Port_size_line,Port_size,0,0,0);
  int Port_repeats=SpinP_switch==3?1:SpinP_switch+1;
  for(int Port_s=0;Port_s<Port_repeats;Port_s++)Port_add(SpinP_switch==3?Port_nc:Port_collinear,Port_pairs,Port_pair_count,0,0);
}
static void Port_make_plan(int Port_md) {
  Port_add(1002,Port_size,0,0,0);Port_add(1011,Port_atoms,Matomnum,0,0);
  if(Port_md==1) {
    Port_add(1189,Port_species,SpeciesNum,0,0);
    for(int Port_a=0;Port_a<SpeciesNum;Port_a++)for(int Port_b=0;Port_b<SpeciesNum;Port_b++) {
      Port_add(2423,Port_size,0,0,Port_a);Port_add(2435,Port_cutoff,0,Port_b,Port_a);
    }
  }
  Port_add(1314,Port_size,0,0,0);Port_add(1323,Port_atoms,Matomnum,0,0);
  if(F_Kin_flag==1)Port_pair_teams(339,352,411);
  if(F_VNA_flag==1 && ProExpn_VNA==1)Port_pair_teams(501,519,578);
  if(F_NL_flag==1)Port_pair_teams(669,687,746);
  if(core_hole_state_flag==1 && F_CH_flag==1)Port_pair_teams(841,854,903);
  if(Exc0_correction_flag==1) {
    Port_add(1834,Port_size,0,0,0);
    for(int Port_m=1;Port_m<=Matomnum;Port_m++)Port_add(1891,Port_fine,Port_CoarseGL_Mesh,Port_m,0);
  }
}
static double Port_sum(const double *Port_array) {
  double Port_sum=0.0;
  for(int Port_w=0;Port_w<Port_workers;Port_w++)Port_sum+=Port_array[Port_w];
  return Port_sum;
}
static void Port_partial_dump(int Port_line) {
  fprintf(Port_stream,"PARTIAL %d\n",Port_line);
  Port_vector("thread_energy",Port_partial,(size_t)Port_workers);
}
static void Port_fine_dump(void) {
  int Port_n=FNAN[M2G[Port_fine_atom]]+1;
  fprintf(Port_stream,"FINE %d %d\n",Port_fine_atom,Port_n);
  Port_vector("My_sumr",Port_fine_r,(size_t)Port_workers);
  double Port_sumr=Port_sum(Port_fine_r);Port_vector("ascending_sumr",&Port_sumr,1);
  for(int Port_axis=0;Port_axis<3;Port_axis++)for(int Port_w=0;Port_w<Port_workers;Port_w++)
    Port_vector("My_sumr_xyz",Port_fine_xyz[Port_axis][Port_w],(size_t)Port_n);
  Port_folds++;
}
static void Port_grid_dump(void) {
  for(int Port_s=0;Port_s<SpeciesNum;Port_s++) {
    fprintf(Port_stream,"EH0_GRID %d %d\n",Port_s,TGN_EH0[Port_s]);
    Port_vector("dv_EH0",dv_EH0+Port_s,1);
    Port_vector("GridX_EH0",GridX_EH0[Port_s],(size_t)TGN_EH0[Port_s]);
    Port_vector("GridY_EH0",GridY_EH0[Port_s],(size_t)TGN_EH0[Port_s]);
    Port_vector("GridZ_EH0",GridZ_EH0[Port_s],(size_t)TGN_EH0[Port_s]);
    Port_vector("Arho_EH0",Arho_EH0[Port_s],(size_t)TGN_EH0[Port_s]);
    Port_vector("Wt_EH0",Wt_EH0[Port_s],(size_t)TGN_EH0[Port_s]);
  }
}
struct Port_context { void (*Port_function)(void *);void *Port_data;struct Port_team *Port_plan_row; };
static void Port_callback(void *Port_raw) {
  struct Port_context *Port_context=Port_raw;
  Port_require(Port_team==NULL,"unexpected nested Total_Energy team");
  Port_team=Port_context->Port_plan_row;Port_worker=omp_get_thread_num();
  Port_require(omp_get_num_threads()==Port_workers && Port_worker>=0 && Port_worker<Port_workers,"actual requested team");
  Port_team->Port_level[Port_worker]=omp_get_level();Port_team->Port_active_level[Port_worker]=omp_get_active_level();
  memset(Port_scratch,0,sizeof(Port_scratch));
  Port_context->Port_function(Port_context->Port_data);
  int Port_first=Port_worker*Port_team->Port_count/Port_workers;
  int Port_last=(Port_worker+1)*Port_team->Port_count/Port_workers;
  uint64_t Port_iterations=(uint64_t)(Port_last-Port_first);
  if(Port_team->Port_kind==Port_atoms || Port_team->Port_kind==Port_pairs)
    Port_require(Port_team->Port_ticks[Port_worker]==2*Port_iterations,"real clock pair for each original atom/pair");
  else Port_require(Port_team->Port_ticks[Port_worker]==0,"no additional clock in original team");
  if(Port_team->Port_kind==Port_cutoff)Port_require(Port_team->Port_kernel[Port_worker]==Port_iterations,"VH_AtomF grid assignment");
  if(Port_team->Port_kind==Port_fine)Port_require(Port_team->Port_kernel[Port_worker]==2*Port_iterations*(uint64_t)Num_Leb_Grid,"full radial and Lebedev quadrature");
  if(Port_team->Port_kind==Port_species) {
    uint64_t Port_expected=0;
    for(int Port_s=Port_first;Port_s<Port_last;Port_s++)Port_expected+=(uint64_t)TGN_EH0[Port_s];
    Port_require(Port_team->Port_kernel[Port_worker]==Port_expected,"KumoF species/grid assignment");
  }
  uint64_t Port_roots=Port_team->Port_kind==Port_species?1:(Port_team->Port_kind==Port_fine?6:0);
  Port_require(Port_team->Port_allocs[Port_worker]==Port_roots && Port_team->Port_frees[Port_worker]==Port_roots,"same-worker scratch allocation/free");
  Port_team=NULL;Port_worker=-1;
}
void __real_GOMP_parallel(void (*)(void *),void *,unsigned,unsigned);
void __wrap_GOMP_parallel(void (*Port_function)(void *),void *Port_data,unsigned Port_threads,unsigned Port_flags) {
  if(!Port_active || Port_child) {
    if(Port_active)Port_child_teams++;
    __real_GOMP_parallel(Port_function,Port_data,Port_threads,Port_flags);return;
  }
  Port_require(Port_next<Port_plan_count,"original Total_Energy region count");
  struct Port_team *Port_current=&Port_plan[Port_next++];
  if(Port_current->Port_kind==Port_cutoff)Port_current->Port_count=TGN_EH0[Spe_Spe2Ban[Port_current->Port_species]];
  if(Port_current->Port_kind==Port_fine)Port_require(Port_fine_allocs==4+3*Port_workers && Port_fine_atom==Port_current->Port_atom,"original worker-array allocations before fine team");
  struct Port_context Port_context={Port_function,Port_data,Port_current};
  __real_GOMP_parallel(Port_callback,&Port_context,Port_threads,Port_flags);
  fprintf(Port_stream,"JOIN %d %d %d %d %d\n",Port_next-1,Port_current->Port_line,Port_current->Port_kind,Port_current->Port_count,Port_current->Port_atom);
  for(int Port_w=0;Port_w<Port_workers;Port_w++)
    fprintf(Port_stream,"WORKER %d %d %d %d %d %d %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 "\n",
        Port_next-1,Port_w,Port_w*Port_current->Port_count/Port_workers,(Port_w+1)*Port_current->Port_count/Port_workers,
        Port_current->Port_level[Port_w],Port_current->Port_active_level[Port_w],Port_current->Port_ticks[Port_w],
        Port_current->Port_kernel[Port_w],Port_current->Port_allocs[Port_w],Port_current->Port_frees[Port_w]);
  if(Port_current->Port_kind==Port_size) {
    Port_pending=Port_current->Port_line;
    if(Port_pending==1834)Port_fine_atom=1;
  } else if(Port_current->Port_kind==Port_fine)Port_fine_dump();
  else if(Port_current->Port_kind==Port_species)Port_grid_dump();
  else { Port_require(Port_partial!=NULL,"original thread energy array");Port_partial_dump(Port_current->Port_line); }
}

void *__wrap_malloc(size_t Port_size_bytes) {
  void *Port_pointer=__real_malloc(Port_size_bytes);
  if(Port_team) {
    uint64_t Port_at=Port_team->Port_allocs[Port_worker]++;
    int Port_n=Port_team->Port_kind==Port_species?Max_Nd:FNAN[M2G[Port_team->Port_atom]]+1;
    Port_require(Port_at<6 && Port_size_bytes==sizeof(double)*(size_t)Port_n && Port_pointer,"original private scratch extent");
    Port_scratch[Port_at]=Port_pointer;
  } else if(Port_active && !Port_child && Port_pending) {
    if(Port_pending==1834) {
      int Port_at=Port_fine_allocs++;
      Port_require(Port_at<4+3*Port_workers && Port_pointer,"fine worker allocation count");
      Port_fine_allocations[Port_at]=Port_pointer;
      if(Port_at==0) {
        Port_require(Port_size_bytes==sizeof(double)*(size_t)Port_workers,"My_sumr extent");Port_fine_r=Port_pointer;
      } else {
        int Port_group=(Port_at-1)/(Port_workers+1),Port_in=(Port_at-1)%(Port_workers+1);
        if(Port_in==0) {
          Port_require(Port_size_bytes==sizeof(double *)*(size_t)Port_workers,"My_sumr_xyz root extent");Port_fine_xyz[Port_group]=Port_pointer;
        } else Port_require(Port_size_bytes==sizeof(double)*(size_t)(FNAN[M2G[Port_fine_atom]]+1),"My_sumr_xyz row extent");
      }
      if(Port_fine_allocs==4+3*Port_workers)Port_pending=0;
    } else {
      Port_require(!Port_partial && Port_size_bytes==sizeof(double)*(size_t)Port_workers && Port_pointer,"original thread-energy allocation");
      Port_partial=Port_pointer;Port_partial_line=Port_pending;Port_partial_mpi=0;Port_pending=0;
    }
  }
  return Port_pointer;
}
void __wrap_free(void *Port_pointer) {
  if(Port_team) {
    int Port_found=-1;
    for(int Port_i=0;Port_i<6;Port_i++)if(Port_pointer && Port_scratch[Port_i]==Port_pointer)Port_found=Port_i;
    Port_require(Port_found>=0,"private scratch freed by its allocating worker");Port_scratch[Port_found]=NULL;
    Port_team->Port_frees[Port_worker]++;
  } else if(Port_active && !Port_child) {
    if(Port_pointer && Port_pointer==Port_partial) {
      double Port_sum_value=Port_sum(Port_partial);
      fprintf(Port_stream,"FOLD %d %d\n",Port_partial_line,Port_partial_mpi);Port_vector("ascending_thread_sum",&Port_sum_value,1);Port_folds++;
      Port_require(Port_partial_line==2423 || Port_partial_mpi==1,"ascending fold reached actual MPI send");Port_partial=NULL;
    } else if(Port_fine_allocs && Port_pointer==Port_fine_r) {
      Port_require(Port_fine_frees==0,"fine free order");Port_fine_frees++;
      Port_forces("fine_fold",1);
    } else if(Port_fine_frees) {
      /* Original free order is vector, x rows/root, y rows/root, z rows/root. */
      int Port_offset=Port_fine_frees-1,Port_group=Port_offset/(Port_workers+1),Port_in=Port_offset%(Port_workers+1);
      int Port_at=1+Port_group*(Port_workers+1)+(Port_in<Port_workers?Port_in+1:0);
      Port_require(Port_pointer==Port_fine_allocations[Port_at],"original fine worker-array free order");
      if(++Port_fine_frees==4+3*Port_workers) {
        Port_fine_allocs=Port_fine_frees=0;Port_fine_r=NULL;
        if(Port_fine_atom<Matomnum) {Port_fine_atom++;Port_pending=1834;}
      }
    }
  }
  __real_free(Port_pointer);
}
void *__wrap_port_malloc(size_t Port_size_bytes) {return __wrap_malloc(Port_size_bytes);}
void __wrap_port_free(void *Port_pointer) {__wrap_free(Port_pointer);}
#ifdef PORT_RUST
void __real_port_dtime(double *);
void __wrap_port_dtime(double *Port_value) {if(Port_team)Port_team->Port_ticks[Port_worker]++;__real_port_dtime(Port_value);}
#else
void __real_dtime(double *);
void __wrap_dtime(double *Port_value) {if(Port_team)Port_team->Port_ticks[Port_worker]++;__real_dtime(Port_value);}
#endif
double __real_KumoF(int,double,double *,double *,double *);
double __wrap_KumoF(int Port_n,double Port_x,double *Port_xv,double *Port_rv,double *Port_yv) {
  if(Port_team && Port_team->Port_kind==Port_species)Port_team->Port_kernel[Port_worker]++;
  return __real_KumoF(Port_n,Port_x,Port_xv,Port_rv,Port_yv);
}
double __real_VH_AtomF(int,int,double,double,double *,double *,double *);
double __wrap_VH_AtomF(int Port_s,int Port_n,double Port_x,double Port_r,double *Port_xv,double *Port_rv,double *Port_yv) {
  if(Port_team && Port_team->Port_kind==Port_cutoff)Port_team->Port_kernel[Port_worker]++;
  return __real_VH_AtomF(Port_s,Port_n,Port_x,Port_r,Port_xv,Port_rv,Port_yv);
}
double __real_XC_Ceperly_Alder(double,int);
double __wrap_XC_Ceperly_Alder(double Port_density,int Port_mode) {
  if(Port_team && Port_team->Port_kind==Port_fine)Port_team->Port_kernel[Port_worker]++;
  return __real_XC_Ceperly_Alder(Port_density,Port_mode);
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
    Port_require(Port_team==NULL,"serial MPI after original join");
    fprintf(Port_stream,"ALLREDUCE %d\n",Port_count);
    Port_vector("mpi_send",Port_send==MPI_IN_PLACE?Port_receive:Port_send,(size_t)Port_count);
    if(Port_partial && Port_partial_line!=2423) {
      Port_require(Port_count==1 && Port_send!=MPI_IN_PLACE && Port_op==MPI_SUM,"original energy reduction");
      Port_require(Port_bits(*(const double *)Port_send)==Port_bits(Port_sum(Port_partial)),"ascending worker fold equals actual MPI input");Port_partial_mpi++;
    }
  }
  int Port_result=__real_MPI_Allreduce(Port_send,Port_receive,Port_count,Port_type,Port_op,Port_comm);
  if(Port_active && !Port_child && Port_type==MPI_DOUBLE) {Port_vector("mpi_receive",Port_receive,(size_t)Port_count);Port_mpi++;}
  return Port_result;
}
int __real_MPI_Bcast(void *,int,MPI_Datatype,int,MPI_Comm);
int __wrap_MPI_Bcast(void *Port_buffer,int Port_count,MPI_Datatype Port_type,int Port_root,MPI_Comm Port_comm) {
  int Port_result=__real_MPI_Bcast(Port_buffer,Port_count,Port_type,Port_root,Port_comm);
  if(Port_active && !Port_child && Port_type==MPI_DOUBLE) {
    Port_require(Port_team==NULL,"serial broadcast after original join");fprintf(Port_stream,"BCAST %d %d\n",Port_root,Port_count);
    Port_vector("mpi_broadcast",Port_buffer,(size_t)Port_count);Port_mpi++;
  }
  return Port_result;
}
double __real_Total_Energy(int,double *);
double __wrap_Total_Energy(int Port_md,double *Port_ece) {
  const char *Port_path=getenv("OPENMX_FORCE_ENERGY_SNAPSHOT"),*Port_requested=getenv("OPENMX_FORCE_ENERGY_WORKERS");
  MPI_Comm_rank(MPI_COMM_WORLD,&Port_rank);MPI_Comm_size(MPI_COMM_WORLD,&Port_ranks);
  Port_workers=Port_requested?atoi(Port_requested):0;
  Port_require(Port_path && (Port_workers==1 || Port_workers==2 || Port_workers==4) && Matomnum>0 && Port_md==1,"finite original-input profile");
  Port_require(omp_get_max_threads()==1,"all preceding real SCF and Force used one worker");
  char Port_name[4096];int Port_length=snprintf(Port_name,sizeof(Port_name),"%s.rank%d",Port_path,Port_rank);
  Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_name),"snapshot path");Port_stream=fopen(Port_name,"w");Port_require(Port_stream!=NULL,"snapshot open");
  fprintf(Port_stream,"PROFILE %d %d %d %d %d %d %d %d %d\n",Port_ranks,Port_rank,Port_workers,atomnum,Matomnum,SpinP_switch,SO_switch,SpeciesNum,Port_md);
  fprintf(Port_stream,"FLAGS %d %d %d %d %d %d %d %d %d %d %d %d\n",Cnt_switch,ProExpn_VNA,F_Kin_flag,F_VNA_flag,F_NL_flag,core_hole_state_flag,F_CH_flag,Exc0_correction_flag,Polarization_ABC_flag,scf_stress_flag,XC_switch,Num_Leb_Grid);
  for(int Port_m=1;Port_m<=Matomnum;Port_m++) {
    int Port_g=M2G[Port_m];fprintf(Port_stream,"ATOM %d %d %d\n",Port_m,Port_g,FNAN[Port_g]);
    for(int Port_h=0;Port_h<=FNAN[Port_g];Port_h++) {
      fprintf(Port_stream,"PAIR %d %d %d\n",Port_m,Port_h,G2ID[natn[Port_g][Port_h]]!=Port_rank);Port_pair_count++;
    }
  }
  Port_vector("ECE_before",Port_ece,20);Port_forces("before",0);
  Port_vector("Stress_before",Stress_Tensor,9);
  for(int Port_s=0;Port_s<2;Port_s++)Port_vector("Density_Grid_B",Density_Grid_B[Port_s],(size_t)My_NumGridB_AB);
  Port_vector("dVHart_Grid_B",dVHart_Grid_B,(size_t)My_NumGridB_AB);
  Port_make_plan(Port_md);omp_set_dynamic(0);omp_set_num_threads(Port_workers);Port_active=1;
  (void)__real_Total_Energy(Port_md,Port_ece);Port_active=0;
  Port_require(Port_next==Port_plan_count && !Port_partial && !Port_fine_allocs && !Port_pending,"all original teams and shared arrays completed");
  Port_vector("ECE_after",Port_ece,20);Port_forces("after",Exc0_correction_flag==1);
  Port_vector("Stress_after",Stress_Tensor,9);
  if(!Polarization_ABC_flag)for(int Port_row=0;Port_row<4;Port_row++)Port_vector("dipole_moment",dipole_moment[Port_row]+1,3);
  for(int Port_s=0;Port_s<SpeciesNum;Port_s++)Port_vector("EH0_scaling",EH0_scaling[Port_s],(size_t)SpeciesNum);
  for(int Port_s=0;Port_s<(SpinP_switch==0?1:2);Port_s++)Port_vector("Vxc_Grid_B",Vxc_Grid_B[Port_s],(size_t)My_NumGridB_AB);
  Port_vector("RefVxc_Grid_B",RefVxc_Grid_B,(size_t)My_NumGridB_AB);
  fprintf(Port_stream,"END %" PRIu64 " %d %" PRIu64 " %" PRIu64 " %" PRIu64 "\n",Port_values,Port_next,Port_mpi,Port_folds,Port_child_teams);
  Port_require(fclose(Port_stream)==0,"snapshot close");
  if(Port_rank==0)puts("PORT_TOTAL_ENERGY_RETURNED: finite prefix");
  MPI_Finalize();exit(0);
}
