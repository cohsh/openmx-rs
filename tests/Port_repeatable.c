/* The same clock and the same new memory for the original and the Rust program.
 *
 * OpenMX prints run times and the date, distributes atoms over the ranks by measured times, and writes some array
 * elements that it never sets. If PORT_REPEATABLE is set, every reading of the clock advances a counter, the date is
 * fixed, new memory holds zeros, and so do the written character arrays behind the end of their text. Two runs of one
 * input then write the same files. The steps of the counter grow, so an interval also tells which readings it was taken
 * from. Without the variable the real functions run. */
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

void *__real_malloc(size_t Port_size);
void *__real_realloc(void *Port_old, size_t Port_size);
double __real_omp_get_wtime(void);
double __real_MPI_Wtime(void);
/* Only the Fortran units of OpenMX call this one, so the Rust program may have none. */
double __real_mpi_wtime_(void) __attribute__((weak));
time_t __real_time(time_t *Port_result);
size_t __real_fwrite(const void *Port_data, size_t Port_size, size_t Port_count, FILE *Port_file);

static int Port_repeatable;

__attribute__((constructor)) static void Port_read_setting(void)
{
  Port_repeatable = getenv("PORT_REPEATABLE")!=NULL;
}

static double Port_clock(void)
{
  static long Port_readings;
  double Port_k = __atomic_add_fetch(&Port_readings, 1, __ATOMIC_RELAXED);
  return Port_k*0x1p-10 + Port_k*Port_k*0x1p-20;
}

double __wrap_omp_get_wtime(void) { return Port_repeatable ? Port_clock() : __real_omp_get_wtime(); }
double __wrap_MPI_Wtime(void) { return Port_repeatable ? Port_clock() : __real_MPI_Wtime(); }
double __wrap_mpi_wtime_(void) { return Port_repeatable ? Port_clock() : __real_mpi_wtime_(); }

time_t __wrap_time(time_t *Port_result)
{
  time_t Port_now = 1000000000;
  if (!Port_repeatable) return __real_time(Port_result);
  if (Port_result) *Port_result = Port_now;
  return Port_now;
}

void *__wrap_malloc(size_t Port_size)
{
  return Port_repeatable ? calloc(1, Port_size) : __real_malloc(Port_size);
}

void *__wrap_realloc(void *Port_old, size_t Port_size)
{
  size_t Port_held = malloc_usable_size(Port_old), Port_usable;
  char *Port_new = __real_realloc(Port_old, Port_size);
  if (Port_repeatable && Port_new && (Port_usable = malloc_usable_size(Port_new)) > Port_held)
    memset(Port_new + Port_held, 0, Port_usable - Port_held);
  return Port_new;
}

/* The titles of the binary grid files are whole character arrays, of which only the text is set. All other data that
 * OpenMX writes with this function has a larger element. */
size_t __wrap_fwrite(const void *Port_data, size_t Port_size, size_t Port_count, FILE *Port_file)
{
  size_t Port_written;
  char *Port_text;
  if (!Port_repeatable || Port_size!=1) return __real_fwrite(Port_data, Port_size, Port_count, Port_file);
  Port_text = calloc(Port_count, 1);
  strncpy(Port_text, Port_data, Port_count);
  Port_written = __real_fwrite(Port_text, 1, Port_count, Port_file);
  free(Port_text);
  return Port_written;
}
