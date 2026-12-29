/* Test-only driver: the original build of tests/complex_lowering_fixture.c
 * (C99 complex, GCC) against its lowered copy (Port_ helpers of
 * runtime/source/port_complex.rs) on ordinary, signed-zero, subnormal,
 * overflowing, infinite and NaN operands. Every result must have the same
 * bits; NaNs need only agree in being NaNs (their sign and payload follow the
 * instruction operand order, which neither C nor Rust fixes). */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef struct {double r,i;} port_pair;
#define PORT_FORMS 42
#define PORT_REALS 8
void port_complex_forms_C99(const port_pair*,const port_pair*,double,int,port_pair*,double*);
void port_complex_forms_lowered(const port_pair*,const port_pair*,double,int,port_pair*,double*);
static int port_same(double x,double y) {
  uint64_t a,b;
  if (isnan(x)||isnan(y)) return isnan(x)&&isnan(y);
  memcpy(&a,&x,8);memcpy(&b,&y,8);
  return a==b;
}
int main(void) {
  const double v[]={0.0,-0.0,1.0,-1.0,0.75,-2.5,1.0/3.0,-7.25e-5,12345.678,1e-310,-3e-320,
                    1.7e308,-1.7e308,INFINITY,-INFINITY,NAN};
  const int ns[]={0,1,-3,7};
  const int nv=sizeof(v)/sizeof(v[0]);
  long cases=0,mismatches=0;
  for(int i0=0;i0<nv;i0++)for(int i1=0;i1<nv;i1++)for(int i2=0;i2<nv;i2++)for(int i3=0;i3<nv;i3++)
  for(int i4=0;i4<nv;i4++)for(int i5=0;i5<4;i5++) {
    port_pair a={v[i0],v[i1]},b={v[i2],v[i3]},x[PORT_FORMS],y[PORT_FORMS];
    double xr[PORT_REALS],yr[PORT_REALS];
    port_complex_forms_C99(&a,&b,v[i4],ns[i5],x,xr);
    port_complex_forms_lowered(&a,&b,v[i4],ns[i5],y,yr);
    cases++;
    for(int k=0;k<PORT_FORMS+PORT_REALS;k++) {
      int same=k<PORT_FORMS?port_same(x[k].r,y[k].r)&&port_same(x[k].i,y[k].i)
                           :port_same(xr[k-PORT_FORMS],yr[k-PORT_FORMS]);
      if(!same&&mismatches++<20) {
        if(k<PORT_FORMS) printf("MISMATCH form %d a=(%a,%a) b=(%a,%a) r=%a n=%d: C99 (%a,%a) lowered (%a,%a)\n",
                                k,a.r,a.i,b.r,b.i,v[i4],ns[i5],x[k].r,x[k].i,y[k].r,y[k].i);
        else printf("MISMATCH real %d a=(%a,%a) b=(%a,%a) r=%a n=%d: C99 %a lowered %a\n",
                    k-PORT_FORMS,a.r,a.i,b.r,b.i,v[i4],ns[i5],xr[k-PORT_FORMS],yr[k-PORT_FORMS]);
      }
    }
  }
  printf("CASES %ld FORMS %d REALS %d MISMATCHES %ld\n",cases,PORT_FORMS,PORT_REALS,mismatches);
  return mismatches!=0;
}
