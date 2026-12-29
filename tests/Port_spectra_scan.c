/* Test-only capacity boundary for spectra.c's six-conversion format and five
 * actual pointers. The original C/R caller, format, return test and numerical
 * body remain unchanged. This is not a successful unmodified-libc profile.
 */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef int (*Port_scan_function)(const char *, const char *, ...);
typedef int (*Port_vscan_function)(const char *, const char *, va_list);
static unsigned Port_rows, Port_return_five, Port_vectors, Port_widths, Port_other;

static void *Port_address(const char *Port_name) {
  void *Port_result = dlsym(RTLD_NEXT, Port_name);
  if (!Port_result) {
    fprintf(stderr, "PORT_SPECTRA_SCAN unresolved %s\n", Port_name);
    _Exit(96);
  }
  return Port_result;
}

static int Port_scan(int Port_isoc99, const char *Port_text,
                     const char *Port_format, va_list Port_arguments) {
  if (strcmp(Port_format, "%d %lf %lf %lf %lf %lf") == 0) {
    int *Port_idx = va_arg(Port_arguments, int *);
    double *Port_e = va_arg(Port_arguments, double *);
    double *Port_px = va_arg(Port_arguments, double *);
    double *Port_py = va_arg(Port_arguments, double *);
    double *Port_pz = va_arg(Port_arguments, double *);
    double Port_sink;
    Port_scan_function Port_function;
    void *Port_raw = Port_address(Port_isoc99 ? "__isoc99_sscanf" : "sscanf");
    _Static_assert(sizeof(Port_function) == sizeof(Port_raw), "POSIX function pointer ABI");
    memcpy(&Port_function, &Port_raw, sizeof(Port_function));
    Port_rows++;
    int Port_rc = Port_function(Port_text, Port_format, Port_idx, Port_e,
                               Port_px, Port_py, Port_pz, &Port_sink);
    Port_return_five += Port_rc == 5;
    /* Port_sink is capacity only. A five-column row does not assign it. */
    return Port_rc;
  }
  if (strcmp(Port_format, "%lf %lf %lf") == 0) Port_vectors++;
  else if (strcmp(Port_format, "%lf") == 0) Port_widths++;
  else Port_other++;
  Port_vscan_function Port_function;
  void *Port_raw = Port_address(Port_isoc99 ? "__isoc99_vsscanf" : "vsscanf");
  _Static_assert(sizeof(Port_function) == sizeof(Port_raw), "POSIX function pointer ABI");
  memcpy(&Port_function, &Port_raw, sizeof(Port_function));
  return Port_function(Port_text, Port_format, Port_arguments);
}

/* Explicit assembler names avoid the C header's own ISO-C99 redirect. */
int Port_sscanf(const char *, const char *, ...) __asm__("sscanf");
int Port_isoc99_sscanf(const char *, const char *, ...) __asm__("__isoc99_sscanf");

int Port_sscanf(const char *Port_text, const char *Port_format, ...) {
  va_list Port_arguments;
  va_start(Port_arguments, Port_format);
  int Port_rc = Port_scan(0, Port_text, Port_format, Port_arguments);
  va_end(Port_arguments);
  return Port_rc;
}

int Port_isoc99_sscanf(const char *Port_text, const char *Port_format, ...) {
  va_list Port_arguments;
  va_start(Port_arguments, Port_format);
  int Port_rc = Port_scan(1, Port_text, Port_format, Port_arguments);
  va_end(Port_arguments);
  return Port_rc;
}

__attribute__((destructor)) static void Port_save(void) {
  const char *Port_path = getenv("OPENMX_PORT_SPECTRA_SCAN");
  if (!Port_path) return;
  FILE *Port_file = fopen(Port_path, "wb");
  if (!Port_file) _Exit(95);
  if (fprintf(Port_file, "CAPACITY %u RETURN_FIVE %u VECTOR_FORMAT %u WIDTH_FORMAT %u OTHER_FORMAT %u\n",
              Port_rows, Port_return_five, Port_vectors, Port_widths, Port_other) < 0) _Exit(95);
  if (fclose(Port_file)) _Exit(95);
}
