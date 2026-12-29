#ifndef PORT_COMPLEX_EIGEN_H
#define PORT_COMPLEX_EIGEN_H

#include <stddef.h>
#include <mpi.h>

/* The including observer supplies its Port_complex type and the observation to perform
 * before the call. Only observations that need the result return a completion function. */
typedef struct {
  const MPI_Comm *comm;  /* present only for Eigen_PHH */
  Port_complex **matrix;
  double *values;
  int dimension, maximum, flag;
} Port_complex_call;

typedef void (*Port_complex_result)(const Port_complex_call *);
static Port_complex_result Port_observe_complex(const Port_complex_call *);

void __real_Eigen_PHH(MPI_Comm, Port_complex **, double *, int, int, int);
void __real_EigenBand_lapack(Port_complex **, double *, int, int, int);

static void Port_call_complex(const Port_complex_call *call)
{
  Port_complex_result finish = Port_observe_complex(call);
  if (call->comm)
    __real_Eigen_PHH(*call->comm, call->matrix, call->values, call->dimension, call->maximum, call->flag);
  else
    __real_EigenBand_lapack(call->matrix, call->values, call->dimension, call->maximum, call->flag);
  if (finish) finish(call);
}

void __wrap_Eigen_PHH(MPI_Comm comm, Port_complex **ac, double *ko, int n, int EVmax, int bcast_flag)
{
  Port_call_complex(&(Port_complex_call){&comm, ac, ko, n, EVmax, bcast_flag});
}

void __wrap_EigenBand_lapack(Port_complex **A, double *W, int N0, int MaxN, int ev_flag)
{
  Port_call_complex(&(Port_complex_call){NULL, A, W, N0, MaxN, ev_flag});
}

#endif
