/* Finite real-input observation: stop after the real truncation(1,1) returns.
 * Both executables use this object. No OpenMX numerical routine is replaced.
 * The six region IDs are their first encounter order on the MD_iter=1 path:
 * Estimate_Trn_System, Trn_System, Set_RMI, and UCell_Box's three regions. */
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <omp.h>
#include <mpi.h>

extern int atomnum, Matomnum, MatomnumF, MatomnumS, CpyCell, TCpyCell;
extern int Max_FSNAN, Max_NumOLG, TFNAN, TSNAN, Ngrid1, Ngrid2, Ngrid3;
extern int My_NumGridB_AB, My_NumGridC, My_NumGridD;
extern int *M2G, *F_M2G, *G2ID, *FNAN, *SNAN, *GridN_Atom;
extern int **natn, **ncn, ***RMI1, ***RMI2, **NumOLG;
extern int ***GListTAtoms1, ***GListTAtoms2;
extern int **GridListAtom, **CellListAtom, **MGridListAtom;
extern int Min_Grid_Index[4], Max_Grid_Index[4];
extern int *Num_Snd_Grid_A2B, *Num_Rcv_Grid_A2B;
extern int *Num_Snd_Grid_B2C, *Num_Rcv_Grid_B2C;
extern int *Num_Snd_Grid_B2D, *Num_Rcv_Grid_B2D;
extern int **Index_Snd_Grid_A2B, **Index_Rcv_Grid_A2B;
extern int **Index_Snd_Grid_B2C, **Index_Rcv_Grid_B2C;
extern int **Index_Snd_Grid_B2D, **Index_Rcv_Grid_B2D;
extern double **Dis, **Cell_Gxyz, ScaleSize;

enum { PORT_REGIONS=6, PORT_WORKERS=4, PORT_SCRATCH=6 };
static FILE *Port_stream;
static int Port_active, Port_regions, Port_workers, Port_rank, Port_ranks;
static void (*Port_functions[PORT_REGIONS])(void *);
static uint64_t Port_calls[PORT_REGIONS];
static uint64_t Port_entries[PORT_REGIONS][PORT_WORKERS];
static uint64_t Port_barriers[PORT_REGIONS][PORT_WORKERS];
static uint64_t Port_scratch_allocated[PORT_REGIONS][PORT_WORKERS];
static uint64_t Port_scratch_freed[PORT_REGIONS][PORT_WORKERS];
static uint64_t Port_ratv[PORT_REGIONS][PORT_WORKERS];
static uint64_t Port_gn2n[PORT_REGIONS][PORT_WORKERS];
static uint64_t Port_integer_values, Port_double_values, Port_overlaps, Port_remote_neighbors;
static _Thread_local int Port_region=-1, Port_worker=-1;
static _Thread_local void *Port_scratch[PORT_SCRATCH];
static _Thread_local int Port_allocations, Port_frees;
static _Thread_local uint64_t Port_grid_calls;

static void Port_require(int Port_condition, const char *Port_message) {
  if (!Port_condition) {
    fprintf(stderr,"Port_truncation: %s (rank=%d region=%d worker=%d)\n",
            Port_message,Port_rank,Port_region,Port_worker);
    MPI_Abort(MPI_COMM_WORLD,93);
    abort();
  }
}
static void Port_integers(const char *Port_name, const int *Port_values, int Port_count) {
  Port_require(Port_count>=0,"negative observed extent");
  fprintf(Port_stream,"I %s %d",Port_name,Port_count);
  for(int Port_i=0;Port_i<Port_count;Port_i++) fprintf(Port_stream," %d",Port_values[Port_i]);
  fputc('\n',Port_stream);
  Port_integer_values+=(uint64_t)Port_count;
}
static void Port_doubles(const char *Port_name, const double *Port_values, int Port_count) {
  fprintf(Port_stream,"D %s %d",Port_name,Port_count);
  for(int Port_i=0;Port_i<Port_count;Port_i++) {
    uint64_t Port_bits;
    memcpy(&Port_bits,&Port_values[Port_i],sizeof(Port_bits));
    fprintf(Port_stream," %016" PRIx64,Port_bits);
  }
  fputc('\n',Port_stream);
  Port_double_values+=(uint64_t)Port_count;
}
static void Port_neighbors(int Port_global) {
  int Port_count=FNAN[Port_global]+SNAN[Port_global]+1;
  fprintf(Port_stream,"ATOM %d %d %d\n",Port_global,FNAN[Port_global],SNAN[Port_global]);
  Port_integers("natn",natn[Port_global],Port_count);
  Port_integers("ncn",ncn[Port_global],Port_count);
  Port_doubles("Dis",Dis[Port_global],Port_count);
}
static void Port_relative_indices(void) {
  /* Mc_AN=0 is allocated but never assigned by Set_RMI. */
  for(int Port_local=1;Port_local<=Matomnum;Port_local++) {
    int Port_global=M2G[Port_local],Port_count=FNAN[Port_global]+SNAN[Port_global]+1;
    fprintf(Port_stream,"RMI %d %d\n",Port_local,Port_count);
    for(int Port_i=0;Port_i<Port_count;Port_i++) {
      Port_integers("RMI1",RMI1[Port_local][Port_i],Port_count);
      Port_integers("RMI2",RMI2[Port_local][Port_i],Port_count);
    }
  }
}
static void Port_overlap(int Port_local, int Port_constructed) {
  int Port_global=M2G[Port_local];
  fprintf(Port_stream,"OVERLAP %d %d\n",Port_local,Port_constructed);
  Port_integers("NumOLG",NumOLG[Port_local],FNAN[Port_global]+1);
  if (Port_constructed) {
    for(int Port_h=0;Port_h<=FNAN[Port_global];Port_h++) {
      int Port_count=NumOLG[Port_local][Port_h];
      Port_integers("GListTAtoms1",GListTAtoms1[Port_local][Port_h],Port_count);
      Port_integers("GListTAtoms2",GListTAtoms2[Port_local][Port_h],Port_count);
    }
  }
}
static void Port_region_snapshot(int Port_id) {
  fprintf(Port_stream,"FRAME %d %" PRIu64 "\n",Port_id,Port_calls[Port_id]);
  if(Port_id==0 || Port_id==1 || Port_id==3) {
    for(int Port_local=1;Port_local<=Matomnum;Port_local++) {
      int Port_global=M2G[Port_local];
      if(Port_id==0) fprintf(Port_stream,"ESTIMATE %d %d %d\n",Port_global,FNAN[Port_global],SNAN[Port_global]);
      if(Port_id==1) Port_neighbors(Port_global);
      /* Allocate_Arrays allocates index zero without assigning it. The
       * parallel block only defines Cell_Gxyz[global][1..3]. */
      if(Port_id==3) Port_doubles("Cell_Gxyz",Cell_Gxyz[Port_global]+1,3);
    }
  } else if(Port_id==2) Port_relative_indices();
  else if(Port_id==4) {
    int Port_local=(int)((Port_calls[4]-1)%(uint64_t)Matomnum)+1;
    int Port_phase=(int)((Port_calls[4]-1)/(uint64_t)Matomnum);
    Port_require(Port_phase<=1,"unexpected overlap phase");
    Port_overlap(Port_local,Port_phase==1);
    for(int Port_h=0;Port_h<=FNAN[M2G[Port_local]];Port_h++)
      Port_overlaps+=(uint64_t)NumOLG[Port_local][Port_h];
  } else if(Port_id==5) {
    int Port_local=(int)Port_calls[5];
    Port_require(Port_local<=Matomnum,"unexpected grid-map call");
    Port_integers("MGridListAtom",MGridListAtom[Port_local],GridN_Atom[M2G[Port_local]]);
  }
}
struct Port_parallel_context { void (*Port_function)(void *); void *Port_data; int Port_id; };
static void Port_callback(void *Port_raw) {
  struct Port_parallel_context *Port_context=Port_raw;
  Port_require(Port_region==-1,"unexpected nested region");
  Port_region=Port_context->Port_id;
  Port_worker=omp_get_thread_num();
  Port_require(omp_get_num_threads()==Port_workers && Port_worker>=0 && Port_worker<Port_workers,
               "real OpenMP team size differs from requested workers");
  Port_allocations=0;Port_frees=0;Port_grid_calls=0;
  memset(Port_scratch,0,sizeof(Port_scratch));
  Port_entries[Port_region][Port_worker]++;
  Port_context->Port_function(Port_context->Port_data);
  if(Port_region==1 || Port_region==4) {
    int Port_expected=Port_region==1?6:4;
    Port_require(Port_allocations>=Port_expected && Port_frees==Port_expected,
                 "worker scratch was not allocated/freed by its owning worker");
  }
  Port_region=-1;Port_worker=-1;
}
void __real_GOMP_parallel(void (*)(void *),void *,unsigned,unsigned);
void __wrap_GOMP_parallel(void (*Port_function)(void *),void *Port_data,unsigned Port_threads,unsigned Port_flags) {
  if(!Port_active) { __real_GOMP_parallel(Port_function,Port_data,Port_threads,Port_flags); return; }
  int Port_id=0;
  while(Port_id<Port_regions && Port_functions[Port_id]!=Port_function) Port_id++;
  if(Port_id==Port_regions) {
    Port_require(Port_regions<PORT_REGIONS,"unexpected parallel region");
    Port_functions[Port_regions++]=Port_function;
  }
  Port_calls[Port_id]++;
  struct Port_parallel_context Port_context={Port_function,Port_data,Port_id};
  __real_GOMP_parallel(Port_callback,&Port_context,Port_threads,Port_flags);
  Port_region_snapshot(Port_id);
}
void __real_GOMP_barrier(void);
void __wrap_GOMP_barrier(void) {
  if(Port_region>=0) {
    Port_require(Port_region==4,"explicit barrier outside overlap region");
    Port_barriers[Port_region][Port_worker]++;
  }
  __real_GOMP_barrier();
}
void *__real_malloc(size_t);
void *__wrap_malloc(size_t Port_size) {
  void *Port_pointer=__real_malloc(Port_size);
  if(Port_region==1 || Port_region==4) {
    int Port_limit=Port_region==1?6:4;
    if(Port_allocations<Port_limit) {
      int Port_extent=(int)(((Port_region==1?Max_FSNAN:Max_NumOLG)+2)*ScaleSize);
      size_t Port_element=Port_region==1 && Port_allocations<2?sizeof(double):sizeof(int);
      Port_require(Port_size==Port_element*(size_t)Port_extent && Port_pointer!=NULL,"scratch allocation size");
      Port_scratch[Port_allocations]=Port_pointer;
      Port_scratch_allocated[Port_region][Port_worker]++;
    }
    Port_allocations++;
  }
  return Port_pointer;
}
void __real_free(void *);
void __wrap_free(void *Port_pointer) {
  if(Port_region==1 || Port_region==4) {
    for(int Port_i=0;Port_i<PORT_SCRATCH;Port_i++) {
      if(Port_pointer!=NULL && Port_pointer==Port_scratch[Port_i]) {
        Port_scratch[Port_i]=NULL;Port_frees++;
        Port_scratch_freed[Port_region][Port_worker]++;
      }
    }
  }
  __real_free(Port_pointer);
}
void *__wrap_port_malloc(size_t Port_size) { return __wrap_malloc(Port_size); }
void __wrap_port_free(void *Port_pointer) { __wrap_free(Port_pointer); }
int __real_R_atv(int,int,int,int);
int __wrap_R_atv(int Port_copy,int Port_i,int Port_j,int Port_k) {
  if(Port_region>=0) Port_ratv[Port_region][Port_worker]++;
  return __real_R_atv(Port_copy,Port_i,Port_j,Port_k);
}
void __real_GN2N(int,int *);
void __wrap_GN2N(int Port_grid,int *Port_n3) {
  if(Port_region==5) {
    int Port_local=(int)Port_calls[5];
    uint64_t Port_index=(uint64_t)Port_worker+Port_grid_calls*(uint64_t)Port_workers;
    Port_require(Port_index<(uint64_t)GridN_Atom[M2G[Port_local]] &&
                 Port_grid==GridListAtom[Port_local][Port_index],"original Nc worker assignment");
    Port_grid_calls++;Port_gn2n[5][Port_worker]++;
  }
  __real_GN2N(Port_grid,Port_n3);
}
static void Port_communication(const char *Port_name,int *Port_send,int *Port_receive,
                               int **Port_send_index,int **Port_receive_index,int Port_width) {
  fprintf(Port_stream,"COMM %s\n",Port_name);
  Port_integers("send",Port_send,Port_ranks);Port_integers("receive",Port_receive,Port_ranks);
  for(int Port_rank0=0;Port_rank0<Port_ranks;Port_rank0++) {
    Port_integers("send-index",Port_send_index[Port_rank0],Port_width*Port_send[Port_rank0]);
    Port_integers("receive-index",Port_receive_index[Port_rank0],Port_width*Port_receive[Port_rank0]);
  }
}
double __real_truncation(int,int);
double __wrap_truncation(int Port_MD_iter,int Port_UCell_flag) {
  const char *Port_path=getenv("OPENMX_TRUNCATION_SNAPSHOT");
  Port_require(Port_path!=NULL && Port_MD_iter==1 && Port_UCell_flag==1,"finite initial truncation entry");
  MPI_Comm_rank(MPI_COMM_WORLD,&Port_rank);MPI_Comm_size(MPI_COMM_WORLD,&Port_ranks);
  Port_workers=omp_get_max_threads();
  Port_require((Port_workers==1 || Port_workers==2 || Port_workers==4) && Matomnum>0,"defined fixture ownership");
  char Port_name[4096];
  int Port_length=snprintf(Port_name,sizeof(Port_name),"%s.rank%d",Port_path,Port_rank);
  Port_require(Port_length>0 && (size_t)Port_length<sizeof(Port_name),"snapshot path");
  Port_stream=fopen(Port_name,"w");Port_require(Port_stream!=NULL,"snapshot open");
  fprintf(Port_stream,"PROFILE %d %d %d %d %d\n",Port_ranks,Port_rank,Port_workers,atomnum,Matomnum);
  Port_integers("M2G",M2G+1,Matomnum);
  Port_active=1;
  (void)__real_truncation(Port_MD_iter,Port_UCell_flag);
  Port_active=0;
  Port_require(Port_regions==PORT_REGIONS && Port_calls[2]==1 && Port_calls[3]==2 &&
               Port_calls[4]==2*(uint64_t)Matomnum && Port_calls[5]==(uint64_t)Matomnum,"six region/estimate path");
  fprintf(Port_stream,"RETURNED_TRUNCATION %d %d %d %d %d %d %d\n",CpyCell,TCpyCell,TFNAN,TSNAN,Ngrid1,Ngrid2,Ngrid3);
  for(int Port_global=1;Port_global<=atomnum;Port_global++) {
    Port_neighbors(Port_global);
    Port_doubles("Cell_Gxyz",Cell_Gxyz[Port_global]+1,3);
  }
  Port_relative_indices();
  Port_integers("GridN_Atom",GridN_Atom+1,atomnum);
  for(int Port_local=1;Port_local<=Matomnum;Port_local++) {
    int Port_global=M2G[Port_local];
    Port_overlap(Port_local,1);
    Port_integers("GridListAtom",GridListAtom[Port_local],GridN_Atom[Port_global]);
    Port_integers("CellListAtom",CellListAtom[Port_local],GridN_Atom[Port_global]);
    Port_integers("MGridListAtom",MGridListAtom[Port_local],GridN_Atom[Port_global]);
    for(int Port_h=1;Port_h<=FNAN[Port_global];Port_h++)
      if(G2ID[natn[Port_global][Port_h]]!=Port_rank) Port_remote_neighbors++;
  }
  Port_integers("Min_Grid_Index",Min_Grid_Index+1,3);Port_integers("Max_Grid_Index",Max_Grid_Index+1,3);
  fprintf(Port_stream,"GRID_PARTITIONS %d %d %d %d %d\n",My_NumGridB_AB,My_NumGridC,My_NumGridD,MatomnumF,MatomnumS);
  Port_communication("A2B",Num_Snd_Grid_A2B,Num_Rcv_Grid_A2B,Index_Snd_Grid_A2B,Index_Rcv_Grid_A2B,3);
  Port_communication("B2C",Num_Snd_Grid_B2C,Num_Rcv_Grid_B2C,Index_Snd_Grid_B2C,Index_Rcv_Grid_B2C,1);
  Port_communication("B2D",Num_Snd_Grid_B2D,Num_Rcv_Grid_B2D,Index_Snd_Grid_B2D,Index_Rcv_Grid_B2D,1);
  for(int Port_id=0;Port_id<PORT_REGIONS;Port_id++) {
    for(int Port_worker0=0;Port_worker0<Port_workers;Port_worker0++) {
      Port_require(Port_entries[Port_id][Port_worker0]==Port_calls[Port_id],"worker did not enter every region call");
      fprintf(Port_stream,"WORKER %d %d %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 " %" PRIu64 "\n",
              Port_id,Port_worker0,Port_entries[Port_id][Port_worker0],Port_barriers[Port_id][Port_worker0],
              Port_scratch_allocated[Port_id][Port_worker0],Port_scratch_freed[Port_id][Port_worker0],
              Port_ratv[Port_id][Port_worker0],Port_gn2n[Port_id][Port_worker0]);
    }
  }
  fprintf(Port_stream,"COVERAGE %" PRIu64 " %" PRIu64 "\n",Port_overlaps,Port_remote_neighbors);
  fprintf(Port_stream,"END %" PRIu64 " %" PRIu64 "\n",Port_integer_values,Port_double_values);
  Port_require(fclose(Port_stream)==0,"snapshot close");
  if(Port_rank==0) puts("PORT_TRUNCATION_RETURNED: finite entry fixture; SCF not executed");
  MPI_Finalize();
  exit(0);
}
