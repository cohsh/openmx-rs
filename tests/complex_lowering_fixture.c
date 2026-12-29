/* Test-only C99 complex operation forms of the original units, written in
 * their dialect. The comparison procedure lowers this
 * file like an original unit and compares the original build of both. */
typedef struct { double r,i; } dcomplex;
#include <math.h>
#include <complex.h>

/* a, b: complex operands; r: a real and n: an integer operand. */
void port_complex_forms(const double complex *a, const double complex *b, double r, int n,
                        double complex *out, double *real_out)
{
  double complex p = *a, q = *b, s;
  out[0] = p + q;
  out[1] = p - q;
  out[2] = p * q;
  out[3] = r + p;
  out[4] = p + r;
  out[5] = r - p;
  out[6] = p - r;
  out[7] = r * p;
  out[8] = p * r;
  out[9] = p / r;
  out[10] = n + p;
  out[11] = p + n;
  out[12] = n - p;
  out[13] = p - n;
  out[14] = n * p;
  out[15] = p * n;
  out[16] = -p;
  out[17] = conj(p);
  out[18] = r;
  out[19] = n;
  out[20] = I;
  out[21] = r + I*creal(q);
  out[22] = creal(q)*I;
  out[23] = r - I*cimag(q);
  out[24] = r + 0.0*I;
  out[25] = (r + I*0.0)*p;
  out[26] = 0.0 + I*0.0;
  out[27] = r + 0.01/27.2113845*I;
  out[28] = creal(p) - I*cimag(p);
  out[29] = cos(2.0*3.1415926535897932384626*r) + I*sin(2.0*3.1415926535897932384626*r);
  out[30] = r + I*(cimag(q)/r);
  out[31] = (creal(q) + I*cimag(q))*p;
  s = p; s += q; out[32] = s;
  s = p; s -= q; out[33] = s;
  s = p; s *= q; out[34] = s;
  s = p; s += r; out[35] = s;
  s = p; s -= r; out[36] = s;
  s = p; s *= r; out[37] = s;
  s = p; s /= r; out[38] = s;
  s = p; s += q*(r+0.0*I); out[39] = s;
  s = p; s += (r+I*0.0)*q; out[40] = s;
  s = p; s += q*p*q; out[41] = s;
  real_out[0] = creal(p*q);
  real_out[1] = cimag(p*q);
  real_out[2] = creal(p) - cimag(q);
  real_out[3] = r;
  real_out[3] -= creal(q);
  real_out[4] = r;
  real_out[4] += p;
  real_out[5] = r;
  real_out[5] += p*r;
  real_out[6] = r;
  real_out[6] -= p;
  real_out[7] = r;
  real_out[7] *= p;
}
