/* Test-only process boundary. Both external C callers initialize MPI, call
 * the API and finalize MPI on the same 256 MiB-stack thread as the Rust CLI.
 * No OpenMX calculation or global state is implemented here. */
#include <pthread.h>
#include <stdint.h>
#include <stdlib.h>

extern int Port_api_example_main(int, char **);
struct Port_arguments { int argc; char **argv; };

static void *Port_entry(void *Port_pointer) {
  struct Port_arguments *Port_arguments = Port_pointer;
  int Port_code = Port_api_example_main(Port_arguments->argc, Port_arguments->argv);
  return (void *)(intptr_t)Port_code;
}

int main(int argc, char **argv) {
  struct Port_arguments Port_arguments = {argc, argv};
  pthread_attr_t Port_attributes;
  pthread_t Port_thread;
  void *Port_result;
  if (pthread_attr_init(&Port_attributes) ||
      pthread_attr_setstacksize(&Port_attributes, (size_t)256 << 20) ||
      pthread_create(&Port_thread, &Port_attributes, Port_entry, &Port_arguments))
    return 94;
  if (pthread_attr_destroy(&Port_attributes) || pthread_join(Port_thread, &Port_result))
    return 95;
  return (int)(intptr_t)Port_result;
}
