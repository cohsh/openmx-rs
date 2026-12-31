/* The eight sorting functions that QuickSort.c and jx_quicksort.c both define,
 * for the observers of either file. The arguments of three of them start at
 * element 1. The companions tell equal keys apart. */
#ifndef PORT_SORT_CASES_H
#define PORT_SORT_CASES_H

#include <stdio.h>

#define PORT_SORT_DIM 10

static void Port_sort_cases(void)
{
  const int Port_sizes[] = {0, 1, 8};
  const int Port_ints[PORT_SORT_DIM] = {2, -1, 7, 0, -1, 3, 7, 1, 8, -9};
  const double Port_doubles[PORT_SORT_DIM] = {-2.0, 4.0, 0.0, -0.0, 4.0, -3.5, 1.25, -2.0, 8.0, -9.0};
  for (int Port_size=0; Port_size<3; Port_size++) for (int Port_kind=0; Port_kind<8; Port_kind++) {
    int a[PORT_SORT_DIM], b[PORT_SORT_DIM], c[PORT_SORT_DIM];
    double x[PORT_SORT_DIM], y[PORT_SORT_DIM];
    long n = Port_sizes[Port_size];
    for (int i=0; i<PORT_SORT_DIM; i++) {
      a[i] = Port_ints[i]; b[i] = 100 + i; c[i] = 200 + i;
      x[i] = Port_doubles[i]; y[i] = 300.0 + i;
    }
    switch (Port_kind) {
      case 0: qsort_int1(n, a); break;
      case 1: qsort_int(n, a, b); break;
      case 2: qsort_int3(n, a, b, c); break;
      case 3: qsort_double(n, x, y); break;
      case 4: qsort_double_int(n, x, b); break;
      case 5: qsort_double_int2(n, x, b); break;
      case 6: qsort_double3(n, x, b, c); break;
      case 7: qsort_double3B(n, x, b, c); break;
    }
    printf("sort %d n=%ld\n", Port_kind, n);
    for (int i=0; i<PORT_SORT_DIM; i++) printf(" %d %d %d %d %a %a\n", i, a[i], b[i], c[i], x[i], y[i]);
  }
}

#endif
