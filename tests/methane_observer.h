/* Shared snapshot format for the input and SCF observers. */
#ifndef METHANE_OBSERVER_H
#define METHANE_OBSERVER_H
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static FILE *port_stream;
static size_t port_values;

static void port_binary64(double value) {
  uint64_t bits;
  _Static_assert(sizeof(value)==sizeof(bits), "Expected a binary64 double");
  memcpy(&bits, &value, sizeof(bits));
  fprintf(port_stream, "%0*" PRIx64 "\n", 16, bits);
  port_values++;
}

static FILE *port_open_stream(const char *path, int rank, int size) {
  if (size==1) return fopen(path,"w");
  int length=snprintf(NULL,0,"%s.rank%d",path,rank);
  if (length<0) exit(91);
  char *name=malloc((size_t)length+1);
  if (!name) exit(91);
  snprintf(name,(size_t)length+1,"%s.rank%d",path,rank);
  FILE *stream=fopen(name,"w");
  free(name);
  return stream;
}
#endif
