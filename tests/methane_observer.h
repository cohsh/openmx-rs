/* Shared snapshot format for the input, SCF and geometry observers. */
#ifndef METHANE_OBSERVER_H
#define METHANE_OBSERVER_H
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "mpi.h"

static FILE *port_stream;
static size_t port_values;

static void port_binary64(double value) {
  uint64_t bits;
  _Static_assert(sizeof(value)==sizeof(bits), "Expected a binary64 double");
  memcpy(&bits, &value, sizeof(bits));
  fprintf(port_stream, "%0*" PRIx64 "\n", 16, bits);
  port_values++;
}

static inline void port_double(const char *quantity, int index, double value) {
  fprintf(port_stream,"F %s %d ",quantity,index);
  port_binary64(value);
}

/* Each rank of the whole run has a stream of its own, also if the run splits its ranks into groups. The later
 * calculations of a run and the processes that it starts add to the stream. */
static FILE *port_open_stream(const char *path) {
  int rank,size;
  MPI_Comm_rank(MPI_COMM_WORLD,&rank);
  MPI_Comm_size(MPI_COMM_WORLD,&size);
  if (size==1) return fopen(path,"a");
  int length=snprintf(NULL,0,"%s.rank%d",path,rank);
  if (length<0) exit(91);
  char *name=malloc((size_t)length+1);
  if (!name) exit(91);
  snprintf(name,(size_t)length+1,"%s.rank%d",path,rank);
  FILE *stream=fopen(name,"a");
  free(name);
  return stream;
}
#endif
