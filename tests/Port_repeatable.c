/* The same clock and the same new memory for the original and the Rust program.
 *
 * OpenMX prints run times and the date, distributes atoms over the ranks by measured times, and writes some array
 * elements that it never sets. If PORT_REPEATABLE is set, every reading of the clock advances a counter, the date is
 * fixed, every byte of new memory has the value of the variable, and the written character arrays hold zeros behind the
 * end of their text. Two runs of one input then write the same files. The steps of the counter grow, so an interval also
 * tells which readings it was taken from. With another value than 0, a loop that sets new memory to zero cannot be
 * missing in one program without effect. Without the variable the real functions run. */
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

static int Port_repeatable, Port_byte;

__attribute__((constructor)) static void Port_read_setting(void)
{
  const char *Port_setting = getenv("PORT_REPEATABLE");
  Port_repeatable = Port_setting!=NULL;
  if (Port_repeatable) Port_byte = atoi(Port_setting);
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
  void *Port_new = Port_repeatable && !Port_byte ? calloc(1, Port_size) : __real_malloc(Port_size);
  if (Port_byte && Port_new) memset(Port_new, Port_byte, Port_size);
  return Port_new;
}

void *__wrap_realloc(void *Port_old, size_t Port_size)
{
  size_t Port_held = malloc_usable_size(Port_old), Port_usable;
  char *Port_new = __real_realloc(Port_old, Port_size);
  if (Port_repeatable && Port_new && (Port_usable = malloc_usable_size(Port_new)) > Port_held)
    memset(Port_new + Port_held, Port_byte, Port_usable - Port_held);
  return Port_new;
}

/* Zeros in the stack below the caller. A function that is called next then starts with zeros in all its variables. Some
 * functions of OpenMX have buffers of 6 MiB. */
void Port_clear_stack(void)
{
  volatile char Port_space[7*1024*1024];
  size_t Port_k;
  for (Port_k = 0; Port_k < sizeof(Port_space); Port_k++) Port_space[Port_k] = 0;
}

/* Several solvers do not return the band energies, which DFT prints nevertheless. */
double __real_DFT(int MD_iter, int Cnt_Now);
/* What another observer does before and after it. */
void Port_enters_DFT(void) __attribute__((weak));
void Port_leaves_DFT(void) __attribute__((weak));
double __wrap_DFT(int MD_iter, int Cnt_Now)
{
  double Port_time;
  if (Port_enters_DFT) Port_enters_DFT();
  if (Port_repeatable) Port_clear_stack();
  Port_time = __real_DFT(MD_iter, Cnt_Now);
  if (Port_leaves_DFT) Port_leaves_DFT();
  return Port_time;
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
