/* Test-only original-ABI inputs, exhaustive long-double distance model and
 * observations. No OpenMX function implementation is supplied here. */
#include <float.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "tran_variables.h"

typedef int (*Port_entry)(int, int *, double *, double **);
static int Port_regions[8], Port_species[8];
static double Port_coordinates[8][4], *Port_rows[8], Port_radii[3];
static uint64_t Port_seed = UINT64_C(0x5452414e5f53434f);

static int Port_dense(int Port_n) {
  /* Opposite enumeration order; squared long-double distances, no sqrt or
   * early-exit/diagnostic implementation from the original source. Dyadic
   * inputs keep ordinary cases far from a rounded threshold ambiguity. */
  int Port_overlap = 0;
  for (int Port_a=Port_n; Port_a>=1; --Port_a) {
    if (Port_regions[Port_a]%10!=1) continue;
    for (int Port_b=Port_n; Port_b>=1; --Port_b) {
      int Port_region=Port_regions[Port_b]%10;
      if (Port_region!=2 && Port_region!=3) continue;
      int Port_side=Port_region-2;
      long double Port_cut=(long double)Port_radii[Port_species[Port_a]]+Port_radii[Port_species[Port_b]];
      for (int Port_copy=8; Port_copy>=0; --Port_copy) {
        int Port_shift[4]={0,Port_side?1:-1,Port_copy/3-1,Port_copy%3-1};
        long double Port_distance=0;
        for (int Port_axis=3; Port_axis>=1; --Port_axis) {
          long double Port_position=Port_coordinates[Port_b][Port_axis];
          for (int Port_dir=3; Port_dir>=1; --Port_dir)
            Port_position+=(long double)tv_e[Port_side][Port_dir][Port_axis]*Port_shift[Port_dir];
          long double Port_delta=Port_coordinates[Port_a][Port_axis]-Port_position;
          Port_distance+=Port_delta*Port_delta;
        }
        Port_overlap |= Port_distance<=Port_cut*Port_cut;
      }
    }
  }
  return !Port_overlap;
}

static void Port_reset(void) {
  memset(Port_regions,0,sizeof Port_regions);memset(Port_species,0,sizeof Port_species);
  memset(Port_coordinates,0,sizeof Port_coordinates);memset(tv_e,0,sizeof tv_e);
  for (int Port_i=0; Port_i<8; ++Port_i) {
    Port_rows[Port_i]=Port_coordinates[Port_i];
    Port_coordinates[Port_i][0]=1024.+Port_i;
  }
  for (int Port_i=0; Port_i<2; ++Port_i)for (int Port_j=1; Port_j<=3; ++Port_j)
    tv_e[Port_i][Port_j][Port_j]=4.;
  TRAN_region=Port_regions;
}

static int Port_case(Port_entry Port_fn,int Port_id,int Port_n) {
  int Port_regions_before[8],Port_species_before[8];
  double Port_xyz_before[8][4],Port_tv_before[2][4][4],Port_cut_before[3];
  double *Port_rows_before[8];
  memcpy(Port_regions_before,Port_regions,sizeof Port_regions);
  memcpy(Port_species_before,Port_species,sizeof Port_species);
  memcpy(Port_xyz_before,Port_coordinates,sizeof Port_coordinates);
  memcpy(Port_tv_before,tv_e,sizeof tv_e);memcpy(Port_cut_before,Port_radii,sizeof Port_radii);
  memcpy(Port_rows_before,Port_rows,sizeof Port_rows);
  int Port_expected=Port_dense(Port_n);
  printf("CASE %d N %d EXPECTED %d\n",Port_id,Port_n,Port_expected);
  int Port_actual=Port_fn(Port_n,Port_n?Port_species:NULL,Port_n?Port_radii:NULL,Port_n?Port_rows:NULL);
  if (Port_actual!=Port_expected || TRAN_region!=Port_regions
      || memcmp(Port_regions_before,Port_regions,sizeof Port_regions)
      || memcmp(Port_species_before,Port_species,sizeof Port_species)
      || memcmp(Port_xyz_before,Port_coordinates,sizeof Port_coordinates)
      || memcmp(Port_tv_before,tv_e,sizeof tv_e)
      || memcmp(Port_cut_before,Port_radii,sizeof Port_radii)
      || memcmp(Port_rows_before,Port_rows,sizeof Port_rows)) {
    fprintf(stderr,"case %d mismatch: return %d expected %d or input changed\n",Port_id,Port_actual,Port_expected);
    return 1;
  }
  printf("RETURN %d INPUTS_UNCHANGED\n",Port_actual);
  return 0;
}

int Port_TRAN_Check_Region_fixture(Port_entry Port_fn,int **Port_global_regions,
                                  double (*Port_global_lattice)[2][4][4]) {
  if (Port_global_regions!=&TRAN_region || Port_global_lattice!=&tv_e) {
    fprintf(stderr,"fixture and original body do not share the same global storage\n");
    return 1;
  }
  int Port_id=0;
  Port_reset();Port_radii[0]=.5;Port_radii[1]=.25;Port_radii[2]=0;
  if (Port_case(Port_fn,Port_id++,0)) return 1;
  Port_regions[1]=1;
  if (Port_case(Port_fn,Port_id++,1)) return 1;
  for (int Port_side=0; Port_side<2; ++Port_side)
    for (int Port_sign=-1; Port_sign<=1; Port_sign+=2)
      for (int Port_edge=-1; Port_edge<=1; ++Port_edge) {
        Port_reset();Port_regions[1]=1;Port_regions[2]=Port_side+2;
        Port_coordinates[2][1]=Port_side?-4.:4.;
        Port_coordinates[1][1]=Port_sign*(Port_edge==0?1.:nextafter(1.,Port_edge<0?0.:2.));
        Port_radii[0]=.5;
        if (Port_case(Port_fn,Port_id++,2)) return 1;
      }
  for (int Port_sample=0; Port_sample<512; ++Port_sample) {
    static const int Port_classes[7]={1,2,3,0,11,12,13};
    static const double Port_cuts[6]={0,.125,.25,.5,.75,1.};
    Port_reset();int Port_n=3+Port_sample%5;
    for (int Port_side=0; Port_side<2; ++Port_side) {
      tv_e[Port_side][1][1]=1.5+.5*Port_side;
      tv_e[Port_side][1][2]=.125*(Port_side+1);
      tv_e[Port_side][2][1]=.25;tv_e[Port_side][2][2]=2.;
      tv_e[Port_side][3][2]=.125;tv_e[Port_side][3][3]=1.5;
    }
    for (int Port_s=0; Port_s<3; ++Port_s)Port_radii[Port_s]=Port_cuts[(Port_sample+2*Port_s)%6];
    for (int Port_a=1; Port_a<=Port_n; ++Port_a) {
      Port_regions[Port_a]=Port_classes[(Port_a+Port_sample)%7];
      Port_species[Port_a]=(Port_a+Port_sample)%3;
      for (int Port_axis=1; Port_axis<=3; ++Port_axis) {
        Port_seed=Port_seed*UINT64_C(6364136223846793005)+1;
        Port_coordinates[Port_a][Port_axis]=((int)((Port_seed>>32)%65)-32)/8.;
      }
    }
    if (Port_case(Port_fn,Port_id++,Port_n)) return 1;
  }
  printf("END %d\n",Port_id);return 0;
}

#ifdef PORT_C_MAIN
int TRAN_Check_Region(int,int *,double *,double **);
int main(void) { return Port_TRAN_Check_Region_fixture(TRAN_Check_Region,&TRAN_region,&tv_e); }
#endif
