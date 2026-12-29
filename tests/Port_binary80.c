/* Prints tests/Port_binary80.txt, the expected values of the unit test of
 * runtime/source/port_binary80.rs: what the x87 computes for the two uses of
 * `long double` in the original and at the edges of the format. x86-64 only.
 * The output is the same at every optimization level:
 *   gcc -O2 -Wall -Wextra -Werror tests/Port_binary80.c -o Port_binary80
 *   ./Port_binary80 > tests/Port_binary80.txt
 *
 * One line per result, the operands first. A long double is written as its 80
 * bits, <sign and exponent>:<significand>, a double as its 64 bits, an integer
 * in decimal.
 *   ComplexSH l m fact0 fact1 argument-of-sqrt
 *   PrintMemory size0 sumsize (double)sumsize     sumsize continues from line to line
 *   double a (long double)a
 *   to_double a (double)a
 *   * a b a*b    / a b a/b    + a b a+b
 */
#include <float.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define PI              3.1415926535897932384626  /* openmx_common.h */

_Static_assert(LDBL_MANT_DIG==64 && LDBL_MAX_EXP==16384,"long double is not the x87 format");

static void Port_print80(long double Port_value) {
  uint64_t Port_significand;
  uint16_t Port_head;
  memcpy(&Port_significand,&Port_value,8);
  memcpy(&Port_head,(char*)&Port_value+8,2);
  printf(" %04x:%016llx",(unsigned)Port_head,(unsigned long long)Port_significand);
}

static void Port_print64(double Port_value) {
  uint64_t Port_bits;
  memcpy(&Port_bits,&Port_value,8);
  printf(" %016llx",(unsigned long long)Port_bits);
}

/* openmx_common.c:645-667, up to the call of sqrt, which takes a double. */
__attribute__((noipa)) static void ComplexSH(int l,int m) {
  int i;
  long double fact0,fact1;

  printf("ComplexSH %d %d",l,m);
  fact0 = 1.0;
  for (i=1; i<=(l-abs(m)); i++){
    fact0 *= i;
  }
  Port_print80(fact0);
  fact1 = 1.0;
  for (i=1; i<=(l+abs(m)); i++){
    fact1 *= i;
  }
  Port_print80(fact1);
  Port_print64((2.0*(double)l+1.0)/(4.0*PI)*fact0/fact1);
  printf("\n");
}

/* PrintMemory.c:28-68, the summation. */
__attribute__((noipa)) static void PrintMemory_Output(long int size0) {
  double size;
  static long double sumsize;

  size = (double)size0/(1024*1024);
  sumsize += size;
  printf("PrintMemory %ld",size0);
  Port_print80(sumsize);
  Port_print64((double)sumsize);
  printf("\n");
}

struct Port_binary80 { unsigned Port_head; uint64_t Port_significand; };

/* Keeps the compiler from folding the operations on the operand. */
#define Port_OPAQUE(Port_value) __asm__ volatile("" : "+m"(Port_value))

static long double Port_load(struct Port_binary80 Port_bits) {
  long double Port_value=0;
  uint16_t Port_head=(uint16_t)Port_bits.Port_head;
  memcpy(&Port_value,&Port_bits.Port_significand,8);
  memcpy((char*)&Port_value+8,&Port_head,2);
  Port_OPAQUE(Port_value);
  return Port_value;
}

#define Port_ONE  0x3fff,0x8000000000000000   /* 1 */
#define Port_ZERO 0x0000,0x0000000000000000
#define Port_INF  0x7fff,0x8000000000000000
#define Port_MAX  0x7ffe,0xffffffffffffffff   /* the largest finite value */
#define Port_MIN  0x0001,0x8000000000000000   /* the smallest normal value */
#define Port_SUB  0x0000,0x0000000000000001   /* the smallest subnormal value */

static const uint64_t Port_doubles[]={
  0x0000000000000000,0x8000000000000000,0x3ff0000000000000,0xc000000000000000,
  0x400921fb54442d18,0x3fb999999999999a,0x7fefffffffffffff,0x0010000000000000,
  0x000fffffffffffff,0x0008000000000001,0x8000000000000001,0x7ff0000000000000,
  0xfff0000000000000,0x7ff8000000000000,0xfff8000000000001,0x7ff0000000000001,
  0xfff7ffffffffffff
};

static const struct Port_binary80 Port_to_double[]={
  {Port_ZERO},{0x8000,0},{Port_ONE},{0xc000,0xa000000000000000},
  /* A tie to even below and above, and its neighbours. */
  {0x3fff,0x8000000000000400},{0x3fff,0x8000000000000401},{0x3fff,0x80000000000003ff},
  {0x3fff,0x8000000000000c00},{0xbfff,0x8000000000000bff},
  /* Up to the next power of two. */
  {0x3fff,0xffffffffffffffff},{0x3fff,0xfffffffffffffc00},{0x3fff,0xfffffffffffffbff},
  /* The largest double and the infinity. */
  {0x43fe,0xfffffffffffff800},{0x43fe,0xfffffffffffffbff},{0x43fe,0xfffffffffffffc00},
  {0xc3ff,0x8000000000000000},{Port_MAX},{Port_INF},{0xffff,0x8000000000000000},
  /* Subnormal doubles: up to the smallest normal one, ties, the smallest one, zero. */
  {0x3c01,0x8000000000000000},{0x3c00,0xffffffffffffffff},{0x3c00,0xfffffffffffff000},
  {0x3c00,0xffffffffffffefff},{0x3c00,0x8000000000000800},{0x3c00,0x8000000000001800},
  {0xbbd0,0xd000000000000000},{0x3bcd,0xc000000000000000},{0x3bcd,0xbfffffffffffffff},
  {0x3bcd,0x8000000000000000},{0x3bcc,0x8000000000000001},{0x3bcc,0x8000000000000000},
  {0xbbcb,0xffffffffffffffff},{Port_MIN},{0x8000,0x0000000000000001},
  /* NaNs keep the leading bits of the payload. */
  {0x7fff,0xc000000000000000},{0xffff,0xc000000000000000},{0x7fff,0xffffffffffffffff},
  {0xffff,0xc0000000000007ff},{0x7fff,0xd555555555555555}
};

static const struct { struct Port_binary80 Port_a,Port_b; } Port_products[]={
  {{0x3fff,0xc000000000000000},{0xc000,0xa000000000000000}},
  /* Ties to even up and down, just below and above a tie. */
  {{0x3fff,0x8000000000000001},{0x3fff,0xc000000000000000}},
  {{0x3fff,0x8000000000000003},{0x3fff,0xc000000000000000}},
  {{0x3fff,0xffffffffffffffff},{0x3fff,0x8000000000000001}},
  {{0x3fff,0xffffffffffffffff},{0x3fff,0x8000000000000003}},
  {{0x3fff,0xffffffffffffffff},{0x3fff,0xffffffffffffffff}},
  /* Up to the next power of two, and there to the infinity. */
  {{0x3fff,0x8000000000000001},{0x3fff,0xfffffffffffffffe}},
  {{0x7ffe,0x8000000000000001},{0xbfff,0xfffffffffffffffe}},
  {{Port_MAX},{Port_ONE}},{{Port_MAX},{0x3fff,0x8000000000000001}},{{Port_MAX},{Port_MAX}},
  /* Subnormal results: exact, up to the smallest normal value, ties, zero. */
  {{Port_MIN},{0x3ffe,0x8000000000000000}},{{Port_MIN},{0x3ffe,0xffffffffffffffff}},
  {{0x0001,0x8000000000000001},{0xbffe,0x8000000000000000}},
  {{0x0001,0x8000000000000003},{0x3ffe,0x8000000000000000}},
  {{0x0000,0x0000000000000003},{0x3ffe,0x8000000000000000}},
  {{Port_SUB},{0x3ffe,0x8000000000000000}},{{Port_SUB},{0x3ffe,0x8000000000000001}},
  {{0x0001,0xffffffffffffffff},{0x3fbe,0xffffffffffffffff}},
  {{0x0001,0xffffffffffffffff},{0x3fbd,0xffffffffffffffff}},{{Port_SUB},{0x8000,1}},
  /* Subnormal operands. */
  {{0x0000,0x0000000000012345},{0x4030,0xfedcba9876543210}},{{Port_SUB},{Port_MAX}},
  /* Zeros, infinities, NaNs. */
  {{0x8000,0},{Port_MAX}},{{0x8000,0},{0x8000,1}},{{Port_INF},{0xc000,0x8000000000000000}},
  {{Port_INF},{Port_ZERO}},{{0x8000,0},{0xffff,0x8000000000000000}},
  {{0x7fff,0xc000000000000001},{0xbfff,0x8000000000000000}},
  {{Port_INF},{0xffff,0xc000000000000000}},
  {{0x7fff,0xc000000000000001},{0xffff,0xc000000000000002}},
  {{0xffff,0xd000000000000000},{0x7fff,0xc000000000000002}},
  {{0xffff,0xc000000000000000},{0x7fff,0xc000000000000000}}
};

static const struct { struct Port_binary80 Port_a,Port_b; } Port_quotients[]={
  {{0x4001,0xc000000000000000},{0xc000,0xc000000000000000}},
  {{Port_ONE},{0x4000,0xc000000000000000}},{{0x4000,0x8000000000000000},{0x4000,0xc000000000000000}},
  {{Port_ONE},{0x4002,0xa000000000000000}},
  /* Quotients near a power of two and near a tie. */
  {{Port_ONE},{0x3ffe,0xffffffffffffffff}},{{0x3ffe,0xffffffffffffffff},{Port_ONE}},
  {{Port_ONE},{0x3fff,0x8000000000000001}},
  {{0x3fff,0xfffffffffffffffe},{0x3fff,0xffffffffffffffff}},
  {{0x3fff,0xffffffffffffffff},{0x3fff,0x8000000000000001}},
  {{0x3fff,0xc000000000000001},{0x3fff,0x8000000000000001}},
  {{0x3fff,0xb504f333f9de6485},{0x3fff,0xb504f333f9de6484}},
  {{0x3fff,0xfedcba9876543210},{0xbfff,0x8123456789abcdef}},
  /* Overflow and subnormal results: up to the smallest normal value, ties, zero. */
  {{Port_MAX},{0x3ffe,0xffffffffffffffff}},{{Port_MAX},{Port_MIN}},
  {{0x0001,0xffffffffffffffff},{0x4000,0x8000000000000000}},
  {{0x0001,0xfffffffffffffffd},{0xc000,0x8000000000000000}},
  {{Port_MIN},{0x3fff,0x8000000000000001}},{{Port_MIN},{0x4000,0xc000000000000000}},
  {{0x0000,0x0000000000000003},{0x4000,0x8000000000000000}},
  {{Port_SUB},{0x4000,0x8000000000000000}},{{Port_SUB},{0x3fff,0xffffffffffffffff}},
  {{Port_MIN},{0x7ffe,0x8000000000000000}},
  /* Subnormal operands. */
  {{Port_SUB},{0x0000,0x0000000000000003}},{{0x0000,0x7fffffffffffffff},{0x8000,0x0000000000000007}},
  {{Port_ONE},{0x0000,0x4000000000000001}},{{Port_ONE},{Port_SUB}},
  {{0x0000,0x0000000000012345},{0x3fb0,0xfedcba9876543210}},
  /* Zeros, infinities, NaNs. */
  {{Port_ZERO},{0xc001,0xa000000000000000}},{{Port_ONE},{0x8000,0}},{{Port_ZERO},{Port_ZERO}},
  {{0x8000,0},{Port_INF}},{{0xffff,0x8000000000000000},{Port_ZERO}},{{Port_INF},{0xc000,0xc000000000000000}},
  {{Port_INF},{0xffff,0x8000000000000000}},{{Port_MAX},{0xffff,0x8000000000000000}},
  {{Port_ZERO},{0x7fff,0xc000000000000005}},{{0xffff,0xc000000000000001},{0x7fff,0xe000000000000000}}
};

static const struct { struct Port_binary80 Port_a,Port_b; } Port_sums[]={
  {{0x4000,0xc000000000000000},{0xbffd,0xa000000000000000}},
  /* Ties to even below and above 1, just below and above a tie. */
  {{Port_ONE},{0x3fbf,0x8000000000000000}},{{0x3fff,0x8000000000000001},{0x3fbf,0x8000000000000000}},
  {{Port_ONE},{0x3fbf,0x8000000000000001}},{{Port_ONE},{0x3fbe,0xffffffffffffffff}},
  {{Port_ONE},{0xbfbe,0x8000000000000000}},{{Port_ONE},{0xbfbe,0x8000000000000001}},
  {{Port_ONE},{0xbfbd,0xffffffffffffffff}},{{0x3fff,0x8000000000000001},{0xbfbf,0x8000000000000000}},
  {{0x3fff,0x8000000000000001},{0xbfbf,0x8000000000000001}},
  {{0xbfbf,0xffffffffffffffff},{0x3fff,0xffffffffffffffff}},
  /* Exponents 63, 64, 126, 127, 128 and more apart. */
  {{Port_ONE},{0x3fc0,0xc000000000000000}},{{Port_ONE},{0xbfc0,0xc000000000000000}},
  {{Port_ONE},{0x3f81,0x8000000000000001}},{{Port_ONE},{0xbf81,0x8000000000000001}},
  {{Port_ONE},{0x3f80,0x8000000000000000}},{{Port_ONE},{0xbf80,0x8000000000000000}},
  {{Port_ONE},{0x3f7f,0x8000000000000000}},{{Port_ONE},{0xbf7f,0xffffffffffffffff}},
  {{Port_MAX},{Port_SUB}},{{Port_MAX},{0x8000,1}},
  /* Up to the next power of two. */
  {{0x3fff,0xffffffffffffffff},{0x3fc0,0x8000000000000000}},
  {{0x3fff,0xffffffffffffffff},{0x3fbf,0x8000000000000000}},
  {{0x3fff,0xffffffffffffffff},{0x3fff,0xfffffffffffffffd}},
  /* Cancellation. */
  {{0x3fff,0xc000000000000001},{0xbfff,0xc000000000000001}},
  {{0xbfff,0xc000000000000001},{0x3fff,0xc000000000000001}},
  {{0x3fff,0x8000000000000001},{0xbfff,0x8000000000000000}},
  {{0xc000,0x8000000000000000},{0x3fff,0xffffffffffffffff}},
  {{0x0001,0x8000000000000001},{0x8001,0x8000000000000000}},
  /* Overflow. */
  {{Port_MAX},{0x7fbe,0x8000000000000000}},{{Port_MAX},{0x7fbd,0xffffffffffffffff}},
  {{0xfffe,0xc000000000000000},{0xfffe,0xc000000000000000}},
  /* Subnormal operands and results. */
  {{0x0000,0x7fffffffffffffff},{Port_SUB}},{{Port_MIN},{0x8000,1}},{{Port_SUB},{0x8000,3}},
  {{0x0040,0x8000000000000000},{Port_SUB}},{{0x0041,0x8000000000000000},{Port_SUB}},
  /* Zeros, infinities, NaNs. */
  {{Port_ZERO},{0x8000,0}},{{0x8000,0},{Port_ZERO}},{{0x8000,0},{0x8000,0}},{{0x8000,0},{0x8000,1}},
  {{Port_INF},{0xffff,0x8000000000000000}},{{0xffff,0x8000000000000000},{Port_MAX}},
  {{0xffff,0x8000000000000000},{0xffff,0x8000000000000000}},
  {{0xffff,0xc000000000000001},{Port_INF}},{{Port_ONE},{0x7fff,0xe000000000000001}},
  {{0x7fff,0xc000000000000000},{0xffff,0xc000000000000000}}
};

#define Port_LENGTH(Port_list) (sizeof(Port_list)/sizeof(*(Port_list)))
#define Port_OPERATION(Port_list,Port_operator) \
  for (Port_i=0; Port_i<Port_LENGTH(Port_list); Port_i++){ \
    long double Port_a=Port_load(Port_list[Port_i].Port_a),Port_b=Port_load(Port_list[Port_i].Port_b); \
    printf(#Port_operator); \
    Port_print80(Port_a);Port_print80(Port_b);Port_print80(Port_a Port_operator Port_b); \
    printf("\n"); \
  }

int main(void) {
  /* The first sizes of a run of work/Methane.dat with memory.usage.fileout on. Their sum is exact: then sizes
   * after which it rounds, and sizes that cancel. */
  static const long int size0[]={
    8032,8032,8032,602400,1082400,8032,8032,8032,8032,8032,112448,224,224,230912,384,384,864,504,504,104,
    0,1,-1,3,1048576,-2097153,123456789,1099511627777,9223372036854775807,1,1023,1024,1025,3072,-1024,-3072,
    9007199254740993,-4503599627370497,9223372036854775807,9223372036854775807,2049,2047,-9223372036854775807-1,5,
    -9223372036854775807-1,-9223372036854775807,-9223372036854775807,-1,-3,-1048576,7
  };
  size_t Port_i;
  int l,m;

  /* 2*List_YOUSO[35] of Set_ProExpn_VNA.c is at most 2*(4+6) with the default scf.BufferL.VNA. */
  for (l=0; l<=20; l++){
    for (m=0; m<=l; m++) ComplexSH(l,m);
  }
  /* 1754! is the largest finite factorial. */
  ComplexSH(877,-877);ComplexSH(878,877);ComplexSH(1755,0);
  for (Port_i=0; Port_i<Port_LENGTH(size0); Port_i++) PrintMemory_Output(size0[Port_i]);
  for (Port_i=0; Port_i<Port_LENGTH(Port_doubles); Port_i++){
    double Port_a;
    memcpy(&Port_a,&Port_doubles[Port_i],8);
    Port_OPAQUE(Port_a);
    printf("double %016llx",(unsigned long long)Port_doubles[Port_i]);
    Port_print80(Port_a);
    printf("\n");
  }
  for (Port_i=0; Port_i<Port_LENGTH(Port_to_double); Port_i++){
    long double Port_a=Port_load(Port_to_double[Port_i]);
    printf("to_double");
    Port_print80(Port_a);
    Port_print64((double)Port_a);
    printf("\n");
  }
  Port_OPERATION(Port_products,*)
  Port_OPERATION(Port_quotients,/)
  Port_OPERATION(Port_sums,+)
  return 0;
}
