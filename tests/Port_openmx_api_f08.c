/* Compare only the original Fortran filename/communicator conversion.
 * The API observation function below is a test fixture, never a provider
 * in the production Rust library or the real SCF integration comparisons. */
#include <stdint.h>
#include <stdio.h>
#include <string.h>

struct Port_MPI_Comm { int MPI_VAL; };
extern int __openmx_api_f08_MOD_openmx_run(const struct Port_MPI_Comm *,
                                         const char *, const int *, size_t);
#ifdef PORT_API_FORTRAN_CALLER
extern void Port_f08_call(int, const char *, int, size_t, int *);
#endif
static const unsigned char *Port_expected;
static size_t Port_length;
static int Port_fcomm, Port_nt, Port_result, Port_calls;

int openmx_api_f(int fcomm, const char *input_file, int nt) {
  if (fcomm != Port_fcomm || nt != Port_nt ||
      memcmp(input_file, Port_expected, Port_length) || input_file[Port_length] != 0)
    return 99;
  Port_calls++;
  printf("CALL %d %d %zu", fcomm, nt, Port_length);
  for (size_t i=0; i<=Port_length; i++) printf(" %02x", (unsigned char)input_file[i]);
  puts("");
  return Port_result;
}

int main(void) {
  static const unsigned char Port_long[499] = {[0 ... 498] = 'x'};
  static const unsigned char Port_high[] = {0xc3, 0xa9, '.', 'd', 'a', 't', ' ', ' '};
  static const unsigned char Port_embedded[] = {'a', 0, 'b', ' ', ' '};
  struct Port_case { const unsigned char *bytes; size_t size, trimmed; };
  const struct Port_case Port_cases[] = {
    {(const unsigned char *)"",0,0}, {(const unsigned char *)"   ",3,0},
    {(const unsigned char *)"a",1,1}, {(const unsigned char *)"abc   ",6,3},
    {(const unsigned char *)"  a b  ",7,5}, {(const unsigned char *)"\t \t  ",5,3},
    {Port_high,sizeof Port_high,6}, {Port_embedded,sizeof Port_embedded,3},
    {Port_long,sizeof Port_long,sizeof Port_long}
  };
  const int Port_communicators[] = {0,17,INT32_MIN,INT32_MAX};
  for (size_t j=0; j<sizeof Port_communicators/sizeof *Port_communicators; j++) {
    for (size_t i=0; i<sizeof Port_cases/sizeof *Port_cases; i++) {
      struct Port_MPI_Comm comm = {Port_communicators[j]};
      int nt = (int)i-4;
      Port_expected=Port_cases[i].bytes;
      Port_length=Port_cases[i].trimmed;
      Port_fcomm=comm.MPI_VAL; Port_nt=nt;
      Port_result=i==0 ? 0 : (i%2 ? -1 : 1)*(1000+(int)(j*100+i)); Port_calls=0;
      int ierr;
#ifdef PORT_API_FORTRAN_CALLER
      Port_f08_call(comm.MPI_VAL,(const char *)Port_cases[i].bytes,nt,Port_cases[i].size,&ierr);
#else
      ierr=__openmx_api_f08_MOD_openmx_run(&comm,(const char *)Port_cases[i].bytes,
                                        &nt,Port_cases[i].size);
#endif
      if (ierr!=Port_result || Port_calls!=1) return 98;
      printf("RETURN %d\n",ierr);
    }
  }
  return 0;
}
