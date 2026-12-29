/* Test-only interposition for an unchanged, single-worker executable.
 * Observe each initialized contiguous MPI buffer without changing its bytes or
 * its reduction. OpenSSL supplies SHA256; PMPI executes the original MPI call.
 * Noncontiguous types are recorded without inspecting their holes.
 */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <inttypes.h>
#include <limits.h>
#include <mpi.h>
#include <openssl/sha.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unwind.h>

static FILE *Port_stream;
static uint64_t Port_sequence;
typedef int (*Port_allreduce_type)(const void *,void *,int,MPI_Datatype,MPI_Op,MPI_Comm);
static Port_allreduce_type Port_actual;

struct Port_stack {
  const char *Port_target;
  Dl_info Port_info;
  uintptr_t Port_address;
  int Port_found;
};

static _Unwind_Reason_Code Port_frame(struct _Unwind_Context *Port_context, void *Port_argument) {
  struct Port_stack *Port_stack=Port_argument;
  uintptr_t Port_address=(uintptr_t)_Unwind_GetIP(Port_context);
  Dl_info Port_info={0};
  if (Port_address && dladdr((void *)Port_address,&Port_info) && Port_info.dli_fname
      && !strcmp(Port_info.dli_fname,Port_stack->Port_target)) {
    Port_stack->Port_info=Port_info;
    Port_stack->Port_address=Port_address-1;
    Port_stack->Port_found=1;
    return _URC_END_OF_STACK;
  }
  return _URC_NO_REASON;
}

static void Port_hex(FILE *Port_file, const unsigned char *Port_bytes, size_t Port_size) {
  for (size_t Port_i=0;Port_i<Port_size;Port_i++) fprintf(Port_file,"%02x",Port_bytes[Port_i]);
}

__attribute__((destructor)) static void Port_close(void) {
  if (Port_stream && fclose(Port_stream)) abort();
}

static int Port_record(const void *Port_send, void *Port_receive, int Port_count,
                       MPI_Datatype Port_type, MPI_Op Port_operation, MPI_Comm Port_comm,
                       void *Port_return, const char *Port_entry) {
  if (!Port_actual) {
    Port_actual=(Port_allreduce_type)dlsym(RTLD_NEXT,"PMPI_Allreduce");
    if (!Port_actual) { fputs("PMPI implementation unavailable\n",stderr); abort(); }
  }
  const char *Port_path=getenv("PORT_MPI_ALLREDUCE_TRACE");
  if (!Port_path) return Port_actual(Port_send,Port_receive,Port_count,Port_type,Port_operation,Port_comm);
  if (!Port_stream) {
    Port_stream=fopen(Port_path,"wx");
    if (!Port_stream) { perror("MPI observation stream"); abort(); }
    fprintf(Port_stream,"PROFILE single-worker MPI-PMPI_Allreduce SHA256 v2\n");
  }
  int Port_size,Port_name_length,Port_rank,Port_ranks;
  MPI_Aint Port_lower,Port_extent;
  char Port_name[MPI_MAX_OBJECT_NAME];
  if (PMPI_Type_size(Port_type,&Port_size)!=MPI_SUCCESS
      || PMPI_Type_get_extent(Port_type,&Port_lower,&Port_extent)!=MPI_SUCCESS
      || PMPI_Type_get_name(Port_type,Port_name,&Port_name_length)!=MPI_SUCCESS
      || PMPI_Comm_rank(Port_comm,&Port_rank)!=MPI_SUCCESS
      || PMPI_Comm_size(Port_comm,&Port_ranks)!=MPI_SUCCESS) abort();
  if (Port_count<0 || Port_size<0 || (Port_size && (size_t)Port_count>SIZE_MAX/(size_t)Port_size)) abort();
  size_t Port_bytes=(size_t)Port_count*(size_t)Port_size;
  int Port_contiguous=Port_lower==0 && Port_extent==Port_size;
  const unsigned char *Port_input=Port_send==MPI_IN_PLACE?Port_receive:Port_send;
  unsigned char Port_before[SHA256_DIGEST_LENGTH],Port_after[SHA256_DIGEST_LENGTH];
  if (Port_contiguous && !SHA256(Port_input,Port_bytes,Port_before)) abort();
  Dl_info Port_caller={0};
  void *Port_address=Port_return;
  dladdr(Port_address,&Port_caller);
  struct Port_stack Port_stack={0};
  Port_stack.Port_target=getenv("PORT_MPI_TRACE_EXECUTABLE");
  if (Port_stack.Port_target) {
    _Unwind_Backtrace(Port_frame,&Port_stack);
    if (Port_stack.Port_found) {
      Port_caller=Port_stack.Port_info;
      Port_address=(void *)Port_stack.Port_address;
    }
  }
  fprintf(Port_stream,"CALL %" PRIu64 " %d %s %d %d %d %zu %s %" PRIxPTR " ",
          ++Port_sequence,Port_count,Port_name,Port_rank,Port_ranks,Port_send==MPI_IN_PLACE,Port_bytes,
          Port_caller.dli_fname?Port_caller.dli_fname:"?",
          (uintptr_t)Port_address-(uintptr_t)Port_caller.dli_fbase);
  if (Port_contiguous) Port_hex(Port_stream,Port_before,sizeof(Port_before));
  else fprintf(Port_stream,"noncontiguous");
  fprintf(Port_stream," ");
  if (Port_contiguous && !Port_bytes) fprintf(Port_stream,"empty");
  else if (Port_contiguous && Port_bytes<=64) Port_hex(Port_stream,Port_input,Port_bytes);
  else fprintf(Port_stream,"omitted");
  int Port_result=Port_actual(Port_send,Port_receive,Port_count,Port_type,Port_operation,Port_comm);
  fprintf(Port_stream," %d ",Port_result);
  if (Port_contiguous && Port_result==MPI_SUCCESS) {
    if (!SHA256(Port_receive,Port_bytes,Port_after)) abort();
    Port_hex(Port_stream,Port_after,sizeof(Port_after));
  } else fprintf(Port_stream,"unobserved");
  fprintf(Port_stream," %d %d %s %s\n",PMPI_Op_c2f(Port_operation),PMPI_Comm_c2f(Port_comm),
          Port_stack.Port_found?"main":Port_stack.Port_target?"unresolved":"direct",Port_entry);
  if (ferror(Port_stream)) abort();
  return Port_result;
}

int MPI_Allreduce(const void *Port_send, void *Port_receive, int Port_count,
                  MPI_Datatype Port_type, MPI_Op Port_operation, MPI_Comm Port_comm) {
  return Port_record(Port_send,Port_receive,Port_count,Port_type,Port_operation,Port_comm,
                     __builtin_return_address(0),"MPI");
}

int PMPI_Allreduce(const void *Port_send, void *Port_receive, int Port_count,
                   MPI_Datatype Port_type, MPI_Op Port_operation, MPI_Comm Port_comm) {
  return Port_record(Port_send,Port_receive,Port_count,Port_type,Port_operation,Port_comm,
                     __builtin_return_address(0),"PMPI");
}
