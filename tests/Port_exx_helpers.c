/* Function-level observer for the exact_exchange units (exx*.c,
 * Calc_OLPexp.c, Expand_ReCoulomb_Kernel.c). The original makefile builds
 * none of them, so they are compared function by function.
 *
 * The same file is linked unchanged against
 *   C: the original translation units compiled with the reference-2423 flags
 *      plus the reference openmx objects (archive, openmx.o excluded), and
 *   R: the Rust program crate staticlib (libopenmx_source.a).
 * Without LIBERI the recording doubles below replace EXX_Step1/EXX_Step2
 * in both links (the Rust definitions are weak boundaries). The LIBERI
 * build uses the original and Rust steps and observes calls into the same
 * external library. -DPORT_EXX_REC_COULOMB supplies the names
 * that Expand_ReCoulomb_Kernel.c uses but the reference never declares.
 *
 * Usage: Port_exx_helpers <case> <DFT_DATA19 directory> <openmx input>
 * Every observation is printed exactly (%a, %d, written file bytes); no
 * tolerance is applied. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#ifdef PORT_EXX_LIBERI
#include <limits.h>
#include "eri.h"
#include "eri_def.h"
#include "eri_gtbl.h"
#ifndef PORT_EXX_NO_STEP_DOUBLES
#error "LIBERI runs require the real EXX steps"
#endif
#endif
#include "openmx_common.h"
#include "exx.h"
#include "exx_log.h"
#include "exx_vector.h"
#include "exx_index.h"
#include "exx_file_eri.h"
#include "exx_file_overlap.h"
#include "exx_rhox.h"
#include "exx_debug.h"
#include "exx_xc.h"
#include "exx_step1.h"
#include "exx_step2.h"
#include "Port_observer.h"

/* Defined in exx_interface_openmx.c; no header declares it (the header
 * declares EXX_Cluster, which no source defines). */
void EXX_Fock_Cluster(double **H, double *Ux, EXX_t *exx, dcomplex ***exx_CDM, const int *MP);
void Calc_OLPexp(FILE *fp);
void Exnapnd_ReCoulomb_Kernel();
void Init_List_YOUSO(void);
void init_alloc_first(void);
double readfile(char *argv[]);
double Set_Orbitals_Grid(int Cnt_kind);

static const char *Port_data;

#ifdef PORT_EXX_REC_COULOMB
double Yukawa_Exponent_Rec_Coulomb;
double *SVals_Rec_Coulomb;
double **SVecs_Rec_Coulomb;
double *xg;
int Port_rec_qmin_int;
#endif

/* ---- real geometries (bohr) ---------------------------------------- */

typedef struct {
  const char *name;
  int natom, nspec;
  double pvec[9];      /* a1, a2, a3 rows (bohr) */
  double xyz[8][3];    /* Cartesian (bohr) */
  int sp[8];
  double spec_rc[2];
  int spec_nb[2];
  int system_type;
  double rc_cut, w_scr;
} Port_geometry;

static Port_geometry Port_geometries[4];

static void Port_set_geometries(void)
{
  const double a = 1.0/BohrR;
  Port_geometry *g;
  int i, k;
  /* work/Methane.dat (cluster): species H (H5.0-s1) and C (C5.0-s1p1), 10 A box. */
  static const double methane[5][3] = {{0.0,0.0,0.0},{-0.889981,-0.629312,0.0},
    {0.0,0.629312,-0.889981},{0.0,0.629312,0.889981},{0.889981,-0.629312,0.0}};
  /* work/input_example/Ndia2.dat (band): C5.0-s1p1 */
  static const double ndia[2][3] = {{0.100,-0.020,0.010},{0.890,0.890,0.890}};
  /* work/input_example/GaAs.dat (band): Ga7.0-s2p2d1, As7.0-s2p2d1 */
  static const double gaas[2][3] = {{0.0,0.0,0.0},{1.4125,1.4125,1.4125}};
  memset(Port_geometries, 0, sizeof(Port_geometries));
  g = &Port_geometries[0];
  g->name = "Methane"; g->natom = 5; g->nspec = 2; g->system_type = EXX_SYSTEM_CLUSTER;
  for (k=0; k<9; k++) g->pvec[k] = (k%4==0) ? 10.0*a : 0.0;
  for (i=0; i<5; i++) { for (k=0; k<3; k++) g->xyz[i][k] = methane[i][k]*a; g->sp[i] = (i==0) ? 1 : 0; }
  g->spec_rc[0] = 5.0; g->spec_rc[1] = 5.0; g->spec_nb[0] = 1; g->spec_nb[1] = 4;
  g->rc_cut = 0.0; g->w_scr = 0.0;
  g = &Port_geometries[1];
  g->name = "Ndia2"; g->natom = 2; g->nspec = 1; g->system_type = EXX_SYSTEM_PERIODIC;
  {
    static const double tv[9] = {1.78,1.78,0.0, 1.78,0.0,1.78, 0.0,1.78,1.78};
    for (k=0; k<9; k++) g->pvec[k] = tv[k]*a;
  }
  for (i=0; i<2; i++) { for (k=0; k<3; k++) g->xyz[i][k] = ndia[i][k]*a; g->sp[i] = 0; }
  g->spec_rc[0] = 5.0; g->spec_nb[0] = 4; g->rc_cut = 2.0; g->w_scr = 0.0;
  g = &Port_geometries[2];
  g->name = "GaAs"; g->natom = 2; g->nspec = 2; g->system_type = EXX_SYSTEM_PERIODIC;
  {
    static const double tv[9] = {2.825,2.825,0.0, 2.825,0.0,2.825, 0.0,2.825,2.825};
    for (k=0; k<9; k++) g->pvec[k] = tv[k]*a;
  }
  for (i=0; i<2; i++) { for (k=0; k<3; k++) g->xyz[i][k] = gaas[i][k]*a; g->sp[i] = i; }
  g->spec_rc[0] = 7.0; g->spec_rc[1] = 7.0; g->spec_nb[0] = 18; g->spec_nb[1] = 18;
  g->rc_cut = 1.0; g->w_scr = 0.25;
  /* Methane with the last H moved 20 A along x in a 40 A box, as a screened
   * cluster (rc_cut 1 bohr): the far H forms no exchange pair with the others. */
  g = &Port_geometries[3];
  *g = Port_geometries[0];
  g->name = "Methane-far"; g->rc_cut = 1.0;
  for (k=0; k<9; k++) g->pvec[k] = (k%4==0) ? 40.0*a : 0.0;
  g->xyz[4][0] += 20.0*a;
}

static void Port_fractional(const Port_geometry *g, double *atom_v)
{
  int i;
  for (i=0; i<g->natom; i++) EXX_Vector_C2F(&atom_v[3*i], g->xyz[i], g->pvec);
}

static EXX_t *Port_new(const Port_geometry *g, const char *cachedir)
{
  double atom_v[24];
  Port_fractional(g, atom_v);
  return EXX_New(g->natom, atom_v, g->sp, g->nspec, g->spec_rc, g->spec_nb,
                 g->pvec, g->w_scr, g->rc_cut, g->system_type, cachedir);
}

static void Port_dump_exx(const EXX_t *x)
{
  int natom = EXX_natom(x);
  printf("natom %d nbmax %d nshell_op %d nop %d nshell_ep %d nep %d cachedir %s\n",
         natom, EXX_nbmax(x), EXX_Number_of_OP_Shells(x), EXX_Number_of_OP(x),
         EXX_Number_of_EP_Shells(x), EXX_Number_of_EP(x), EXX_CacheDir(x));
  Port_d("atom_rc", EXX_atom_rc(x), natom);
  Port_d("atom_v", EXX_atom_v(x), 3*natom);
  Port_i("atom_nb", EXX_atom_nb(x), natom);
  Port_d("pvec", EXX_pvec(x), 9);
  printf("w_scr %a rc_cut %a\n", EXX_w_scr(x), EXX_rc_cut(x));
  Port_i("op_atom1", EXX_Array_OP_Atom1(x), EXX_Number_of_OP(x));
  Port_i("op_atom2", EXX_Array_OP_Atom2(x), EXX_Number_of_OP(x));
  Port_i("op_cell", EXX_Array_OP_Cell(x), EXX_Number_of_OP(x));
  Port_i("ep_atom1", EXX_Array_EP_Atom1(x), EXX_Number_of_EP(x));
  Port_i("ep_atom2", EXX_Array_EP_Atom2(x), EXX_Number_of_EP(x));
  Port_i("ep_cell", EXX_Array_EP_Cell(x), EXX_Number_of_EP(x));
}

/* ---- cases ----------------------------------------------------------- */

static void Port_case_vector(void)
{
  int g, a, b, s, ic, nshell, ncd;
  double v[3], w[3], r, t, p, prc, pcx;
  static const double special[6][3] = {{0,0,0},{0,0,1},{1e-300,0,0},{-1,-1e-17,0},
                                       {0,-2,0},{3,-4,12}};
  static const double rc[5][2] = {{5,5},{5,7},{7,5},{7,7},{5.0,4.5}};
  static const double dd[9] = {0.0, 1e-11, 1e-10, 0.5, 2.0, 9.99, 10.0, 12.0, 14.0};
  for (g=0; g<3; g++) {
    const Port_geometry *G = &Port_geometries[g];
    printf("geometry %s\n", G->name);
    for (a=0; a<G->natom; a++) {
      EXX_Vector_C2F(v, G->xyz[a], G->pvec); Port_d("C2F", v, 3);
      EXX_Vector_F2C(w, v, G->pvec); Port_d("F2C", w, 3);
      for (nshell=0; nshell<3; nshell++) {
        ncd = 2*nshell+1;
        for (ic=0; ic<ncd*ncd*ncd; ic++) { EXX_Vector_F2C_Offsite(w, v, G->pvec, ic, nshell); Port_d("Off", w, 3); }
      }
      EXX_Vector_C2S(G->xyz[a], &r, &t, &p); printf("C2S %a %a %a\n", r, t, p);
      for (b=0; b<G->natom; b++) printf("dist %a\n", EXX_Vector_Distance(G->xyz[a], G->xyz[b]));
    }
    for (s=0; s<6; s++) {
      EXX_Vector_C2F(v, special[s], G->pvec); Port_d("C2Fs", v, 3);
      EXX_Vector_F2C(w, special[s], G->pvec); Port_d("F2Cs", w, 3);
    }
  }
  for (s=0; s<6; s++) {
    EXX_Vector_C2S(special[s], &r, &t, &p); printf("C2Ss %a %a %a\n", r, t, p);
    for (a=0; a<6; a++) printf("dists %a\n", EXX_Vector_Distance(special[s], special[a]));
  }
  for (s=0; s<5; s++) for (a=0; a<9; a++) {
    prc = -7.0; pcx = -7.0;
    EXX_Vector_PAO_Overlap(rc[s][0], rc[s][1], dd[a], &prc, &pcx);
    printf("PAO %a %a %a -> %a %a\n", rc[s][0], rc[s][1], dd[a], prc, pcx);
  }
}

static void Port_case_vector_singular(void)
{
  static const double singular[9] = {1,2,3, 2,4,6, 0,0,1};
  double v[3] = {1,1,1}, f[3];
  EXX_Vector_C2F(f, v, singular);
  Port_d("unreachable", f, 3);
}

/* Nonconvergent shell searches for one atom return -1 after 99 shells.
 * The OP case uses a 0.05-bohr cubic cell with overlaps up to 10 bohr (200 shells).
 * The EP case uses a bare 20-bohr cubic cell with rc_cut set to zero. Each cell adds
 * an exchange pair. With nshell_op set to zero, the tests require little computation. */
static void Port_case_index_noconv(void)
{
  static const double v[3] = {0.0, 0.0, 0.0}, rc[1] = {5.0};
  static const double tiny[9] = {0.05,0.0,0.0, 0.0,0.05,0.0, 0.0,0.0,0.05};
  static const double big[9] = {20.0,0.0,0.0, 0.0,20.0,0.0, 0.0,0.0,20.0};
  printf("OP_NShell tiny %d\n", EXX_Index_OP_NShell(1, rc, v, tiny));
  printf("OP_NShell big %d\n", EXX_Index_OP_NShell(1, rc, v, big));
  printf("EP_NShell big bare %d\n", EXX_Index_EP_NShell(1, rc, v, big, 0.0));
}

static void Port_index(const Port_geometry *G)
{
  double atom_v[24], atom_rc[8], c[3];
  int i, n, nop, nep, nshell_op, nshell_ep, ncd, ic, xyz[3], k, nshell;
  int *a1, *a2, *a3, *a4, *c1, *c2, *c3;
  /* EP_NShell converges only with screening (rc_cut > 1e-10); without it
   * every cell is an EP and the shell search runs to its 99-shell limit. */
  static const double rcuts[4] = {2.0, 4.0, 0.0, 1e-11};
  Port_fractional(G, atom_v);
  for (i=0; i<G->natom; i++) atom_rc[i] = G->spec_rc[G->sp[i]];
  printf("geometry %s\n", G->name);
  nshell_op = EXX_Index_OP_NShell(G->natom, atom_rc, atom_v, G->pvec);
  printf("OP_NShell %d\n", nshell_op);
  for (nshell=0; nshell<=nshell_op+1; nshell++) {
    nop = EXX_Index_OP(G->natom, nshell, atom_rc, atom_v, G->pvec, NULL, NULL, NULL);
    a1 = malloc(sizeof(int)*(nop+1)); a2 = malloc(sizeof(int)*(nop+1)); c1 = malloc(sizeof(int)*(nop+1));
    printf("OP nshell %d n %d again %d\n", nshell, nop,
           EXX_Index_OP(G->natom, nshell, atom_rc, atom_v, G->pvec, a1, a2, c1));
    Port_i("a1", a1, nop); Port_i("a2", a2, nop); Port_i("c", c1, nop);
    free(a1); free(a2); free(c1);
  }
  for (k=0; k<4; k++) {
    if (G->system_type==EXX_SYSTEM_PERIODIC && rcuts[k] > 2.5) continue;
    if (k < 2) {
      nshell_ep = EXX_Index_EP_NShell(G->natom, atom_rc, atom_v, G->pvec, rcuts[k]);
      printf("EP_NShell rc_cut %a -> %d\n", rcuts[k], nshell_ep);
      if (nshell_ep < 0) continue;
    } else {
      nshell_ep = 1;
    }
    nep = EXX_Index_EP(G->natom, nshell_ep, atom_rc, atom_v, G->pvec, rcuts[k], NULL, NULL, NULL);
    a1 = malloc(sizeof(int)*(nep+1)); a2 = malloc(sizeof(int)*(nep+1)); c1 = malloc(sizeof(int)*(nep+1));
    printf("EP n %d again %d\n", nep,
           EXX_Index_EP(G->natom, nshell_ep, atom_rc, atom_v, G->pvec, rcuts[k], a1, a2, c1));
    Port_i("e1", a1, nep); Port_i("e2", a2, nep); Port_i("ec", c1, nep);
    free(a1); free(a2); free(c1);
    for (nshell=0; nshell<=1; nshell++) {
      n = EXX_Index_EQ(G->natom, nshell, atom_rc, atom_v, G->pvec, rcuts[k],
                       NULL, NULL, NULL, NULL, NULL, NULL, NULL);
      a1 = malloc(sizeof(int)*(n+1)); a2 = malloc(sizeof(int)*(n+1)); a3 = malloc(sizeof(int)*(n+1));
      a4 = malloc(sizeof(int)*(n+1)); c1 = malloc(sizeof(int)*(n+1)); c2 = malloc(sizeof(int)*(n+1));
      c3 = malloc(sizeof(int)*(n+1));
      printf("EQ nshell %d n %d again %d\n", nshell, n,
             EXX_Index_EQ(G->natom, nshell, atom_rc, atom_v, G->pvec, rcuts[k], a1, a2, a3, a4, c1, c2, c3));
      Port_i("q1", a1, n); Port_i("q2", a2, n); Port_i("q3", a3, n); Port_i("q4", a4, n);
      Port_i("qc1", c1, n); Port_i("qc2", c2, n); Port_i("qc3", c3, n);
      free(a1); free(a2); free(a3); free(a4); free(c1); free(c2); free(c3);
      printf("NQ nshell %d full %d reduced %d\n", nshell,
             EXX_Index_NQ_Full(G->natom, nshell, atom_rc, atom_v, G->pvec, rcuts[k]),
             EXX_Index_NQ_Reduced(G->natom, nshell, atom_rc, atom_v, G->pvec, rcuts[k]));
    }
  }
  for (nshell=0; nshell<3; nshell++) {
    ncd = 2*nshell+1;
    for (ic=-1; ic<=ncd*ncd*ncd; ic++) {
      EXX_Index_Cell2XYZ(ic, nshell, xyz);
      EXX_Index_Cell2Cartesian(ic, nshell, G->pvec, c);
      printf("cell %d %d: %d %d %d -> %d | %a %a %a\n", nshell, ic, xyz[0], xyz[1], xyz[2],
             EXX_Index_XYZ2Cell(xyz, nshell), c[0], c[1], c[2]);
    }
    for (xyz[0]=-nshell-1; xyz[0]<=nshell+1; xyz[0]++)
      for (xyz[1]=-nshell-1; xyz[1]<=nshell+1; xyz[1]+=nshell+1)
        for (xyz[2]=-nshell-1; xyz[2]<=nshell+1; xyz[2]+=nshell+1)
          printf("xyz2cell %d %d %d %d -> %d\n", nshell, xyz[0], xyz[1], xyz[2], EXX_Index_XYZ2Cell(xyz, nshell));
    for (ic=0; ic<ncd*ncd*ncd; ic++) for (i=0; i<3; i++) for (k=0; k<3; k++)
      printf("sites %d %d %d %d -> %d\n", nshell, i, k, ic, EXX_Index_Cmp_Sites(i, k, ic, nshell));
  }
  for (n=0; n<3*3*3*3*2*2*3; n++) {
    int i1 = n%3, i2 = (n/3)%3, i3 = (n/9)%3, i4 = (n/27)%3, ic1 = (n/81)%2, ic2 = (n/162)%2, ic3 = (n/324)%3;
    printf("cmpop %d -> %d %d\n", n, EXX_Index_Cmp_OP(i1, i2, i3, i4, 13+ic1, 13+ic2, 13+ic3, 1, 1),
           EXX_Index_Cmp_OP(i1, i2, i3, i4, ic1, ic2, ic3, 0, 1));
  }
}

static void Port_case_exx(void)
{
  int g, a1, a2, x, y, z, ns;
  EXX_t *X;
  for (g=0; g<3; g++) {
    printf("geometry %s\n", Port_geometries[g].name);
    X = Port_new(&Port_geometries[g], "cache-dir");
    Port_dump_exx(X);
    ns = EXX_Number_of_EP_Shells(X) + 1;
    for (a1=-1; a1<=EXX_natom(X); a1++) for (a2=-1; a2<=EXX_natom(X); a2++)
      for (x=-ns; x<=ns; x++) for (y=-ns; y<=ns; y++) for (z=-ns; z<=ns; z++)
        printf("find %d %d %d %d %d -> %d %d\n", a1, a2, x, y, z,
               EXX_Find_OP(X, a1, a2, x, y, z), EXX_Find_EP(X, a1, a2, x, y, z));
    EXX_Free(X);
  }
  EXX_Free(NULL);
  printf("freed\n");
}

static void Port_case_exx_undefined(void)
{
  Port_geometry G = Port_geometries[0];
  G.system_type = 0;
  Port_new(&G, ".");
  printf("returned\n");
}

static void Port_case_log(int Port_open_twice)
{
  double vec[3] = {1.25, -2.5e-7, 3.0e12};
  EXX_Log_Open();
  if (Port_open_twice) { EXX_Log_Open(); }
  EXX_Log_Print("plain\n");
  EXX_Log_Print("%d %s %.17g %c %ld %u %x %e\n", -7, "str", 0.1, 'q', 1234567890123L, 42u, 255, 6.02e23);
  EXX_Log_Print("%d %d %d %d %d %d %d %d %d %d | %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g\n",
                1,2,3,4,5,6,7,8,9,10, 1.5,2.5,3.5,4.5,5.5,6.5,7.5,8.5,9.5,10.5,11.5);
  EXX_Log_Message("message line");
  EXX_Log_Trace_Integer("int", -2147483647);
  EXX_Log_Trace_Double("double", 3.14159265358979);
  EXX_Log_Trace_String("string", "value");
  EXX_Log_Trace_Vector("vector", vec);
  EXX_Log_StdOut("stdout %d %s %.3f %d %d %d %d %d %d %.1f %.1f %.1f %.1f %.1f %.1f %.1f %.1f %.1f\n",
                 1, "two", 3.0, 4, 5, 6, 7, 8, 9, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0);
  EXX_Log_StdErr("stderr %d %e\n", 11, -1e-300);
  EXX_Warn("warning message", "file_of_warning.c", 123);
  EXX_Log_Close();
  printf("closed\n");
}

static void Port_case_error(void)
{
  EXX_Error("error message", "file_of_error.c", 77);
  printf("returned\n");
}

static void Port_fill(double *eri, int n, int seed)
{
  int i;
  for (i=0; i<n; i++) eri[i] = Port_value(seed+i);
}

static void Port_case_file_eri(int Port_mode)
{
  EXX_t *X = Port_new(&Port_geometries[0], ".");
  int r, nr, iop1, iop2, nb1, nb2, nb3, nb4, nrn, n;
  int iRd1[1] = {0}, iRd2[3] = {5, 13, 26}, iRd3[2] = {-1, 7}, iRd[8];
  double eri1[1*4*1*4*1], eri2[4*4*4*4*3], eri3[1*1*1*1*2], out[4*4*4*4*3];
  Port_fill(eri1, 16, 1); Port_fill(eri2, 768, 100); Port_fill(eri3, 2, 1000);
  EXX_File_ERI_Create(X);
  printf("records %d\n", EXX_File_ERI_Read_NRecord(X));
  EXX_File_ERI_Write(X, eri1, 0, 3, 1, 4, 1, 4, 1, iRd1);
  EXX_File_ERI_Write(X, eri2, 2, 2, 4, 4, 4, 4, 3, iRd2);
  EXX_File_ERI_Write(X, eri3, 4, 1, 1, 1, 1, 1, 2, iRd3);
  nr = EXX_File_ERI_Read_NRecord(X);
  printf("records %d\n", nr);
  if (Port_mode==1) { EXX_File_ERI_Read_Data_Head(X, nr+2, &iop1, &iop2, &nb1, &nb2, &nb3, &nb4, &nrn); }
  if (Port_mode==3) { EXX_File_ERI_Read(X, nr+1, out, iRd, 0, 3, 1, 16); }
  for (r=0; r<nr; r++) {
    EXX_File_ERI_Read_Data_Head(X, r, &iop1, &iop2, &nb1, &nb2, &nb3, &nb4, &nrn);
    printf("head %d: %d %d %d %d %d %d %d\n", r, iop1, iop2, nb1, nb2, nb3, nb4, nrn);
    n = nb1*nb2*nb3*nb4*nrn;
    if (Port_mode==2 && r==1) n++;
    /* same element count, other nrn: the second consistency test */
    if (Port_mode==4 && r==1) EXX_File_ERI_Read(X, r, out, iRd, iop1, iop2, nrn+1, n);
    memset(out, 0, sizeof(out)); memset(iRd, 0, sizeof(iRd));
    EXX_File_ERI_Read(X, r, out, iRd, iop1, iop2, nrn, n);
    Port_d("eri", out, n); Port_i("iRd", iRd, nrn);
    memset(out, 0, sizeof(out));
    EXX_File_ERI_Read(X, r, out, NULL, iop1, iop2, nrn, n);
    Port_d("eri-noR", out, n);
    memset(iRd, 0, sizeof(iRd));
    EXX_File_ERI_Read(X, r, NULL, iRd, iop1, iop2, nrn, n);
    Port_i("iRd-noE", iRd, nrn);
  }
  EXX_Free(X);
}

/* Modes: 0 write/read, 1 read of an absent file, 2 unopenable path, 3 read
 * past the end, 4 failed write of the master's own data and 5 of a slave's
 * data (/dev/full; nbmax 9 makes one GLF block larger than the stdio buffer,
 * so fwrite reports the short count at once; in mode 5 the master owns no
 * pair). */
static void Port_case_file_overlap(int Port_mode)
{
  int ndglf = 7, nbmax = Port_mode>=4 ? 9 : 3, nd = ndglf*nbmax*nbmax, iop, ntot, p;
  int nop_local = Port_mode==5 ? Port_rank : Port_rank+2;
  const char *path = Port_mode==2 ? "missing-dir/ovlp.dat" : Port_mode>=4 ? "/dev/full" : "ovlp.dat";
  double **buf = malloc(sizeof(double*)*(nop_local+1)), *one = malloc(sizeof(double)*nd);
  for (iop=0; iop<nop_local; iop++) {
    buf[iop] = malloc(sizeof(double)*nd);
    Port_fill(buf[iop], nd, 1000*Port_rank + 10*iop);
  }
  EXX_File_Overlap_Write(ndglf, nop_local, nbmax, 4, buf, path);
  MPI_Barrier(MPI_COMM_WORLD);
  if (Port_rank==0) {
    ntot = 0;
    for (p=0; p<Port_nproc; p++) ntot += p+2;
    if (Port_mode==1) EXX_File_Overlap_Read(ndglf, nbmax, 4, 0, one, "absent-ovlp.dat");
    if (Port_mode==3) EXX_File_Overlap_Read(ndglf, nbmax, 4, ntot, one, "ovlp.dat");
    for (iop=0; iop<ntot; iop++) {
      EXX_File_Overlap_Read(ndglf, nbmax, 4, iop, one, "ovlp.dat");
      Port_d("ovlp", one, nd);
    }
  }
  for (iop=0; iop<nop_local; iop++) free(buf[iop]);
  free(buf); free(one);
}

/* The band cases reuse the cluster allocations with the Ndia2 species.
 * Both layouts use one-based OpenMX atom indices. */
static const Port_geometry *Port_select_species(int Port_solver)
{
  const Port_geometry *G = &Port_geometries[Port_solver==3 ? 1 : 0];
  int i;
  atomnum = G->natom; SpeciesNum = G->nspec; Solver = Port_solver;
  for (i=1; i<=atomnum; i++) WhatSpecies[i] = G->sp[i-1];
  for (i=0; i<SpeciesNum; i++) Spe_Total_CNO[i] = Spe_Total_NO[i] = G->spec_nb[i];
  return G;
}

static void Port_set_methane_globals(int Port_spin)
{
  int i, j, n;
  SpinP_switch = Port_spin;
  WhatSpecies = calloc(8, sizeof(int));
  Spe_Total_CNO = calloc(2, sizeof(int)); Spe_Total_NO = calloc(2, sizeof(int));
  Port_select_species(2);
  InitN_USpin = calloc(8, sizeof(double)); InitN_DSpin = calloc(8, sizeof(double));
  for (i=1; i<=atomnum; i++) {
    InitN_USpin[i] = (i==1) ? 2.5 : 0.75; InitN_DSpin[i] = (i==1) ? 1.5 : 0.25;
  }
  /* Rank-distributed atoms: rank r owns global atoms with (G-1)%nproc == r. */
  M2G = calloc(8, sizeof(int)); G2ID = calloc(8, sizeof(int)); F_G2M = calloc(8, sizeof(int));
  Matomnum = 0;
  for (i=1; i<=5; i++) {
    G2ID[i] = (i-1)%Port_nproc;
    if (G2ID[i]==Port_rank) { Matomnum++; M2G[Matomnum] = i; F_G2M[i] = Matomnum; }
  }
  FNAN = calloc(8, sizeof(int)); natn = malloc(sizeof(int*)*8); ncn = malloc(sizeof(int*)*8);
  for (i=0; i<=5; i++) {
    natn[i] = calloc(8, sizeof(int)); ncn[i] = calloc(8, sizeof(int));
    if (i==0) continue;
    natn[i][0] = i; n = 1;
    for (j=1; j<=5; j++) if (j!=i) { natn[i][n] = j; n++; }
    FNAN[i] = n-1;
  }
  atv_ijk = malloc(sizeof(int*)*2);
  atv_ijk[0] = calloc(4, sizeof(int)); atv_ijk[1] = calloc(4, sizeof(int));
  atv_ijk[1][1] = 1;
}

static dcomplex ****Port_new_exx_dm(EXX_t *X, int nspin, int seed)
{
  int s, iep, i, j, nb1, nb2, nep = EXX_Number_of_EP(X);
  const int *e1 = EXX_Array_EP_Atom1(X), *e2 = EXX_Array_EP_Atom2(X), *nb = EXX_atom_nb(X);
  dcomplex ****dm = malloc(sizeof(dcomplex***)*nspin);
  for (s=0; s<nspin; s++) {
    dm[s] = malloc(sizeof(dcomplex**)*nep);
    for (iep=0; iep<nep; iep++) {
      nb1 = nb[e1[iep]]; nb2 = nb[e2[iep]];
      dm[s][iep] = malloc(sizeof(dcomplex*)*nb1);
      for (i=0; i<nb1; i++) {
        dm[s][iep][i] = malloc(sizeof(dcomplex)*nb2);
        for (j=0; j<nb2; j++) {
          dm[s][iep][i][j].r = Port_value(seed + 1000*s + 100*iep + 10*i + j);
          dm[s][iep][i][j].i = Port_value(seed + 7 + 1000*s + 100*iep + 10*i + j);
        }
      }
    }
  }
  return dm;
}

static void Port_dump_exx_dm(const char *label, EXX_t *X, dcomplex ****dm, int nspin)
{
  int s, iep, i, j, nep = EXX_Number_of_EP(X);
  const int *e1 = EXX_Array_EP_Atom1(X), *e2 = EXX_Array_EP_Atom2(X), *nb = EXX_atom_nb(X);
  for (s=0; s<nspin; s++) for (iep=0; iep<nep; iep++) {
    printf("%s %d %d:", label, s, iep);
    for (i=0; i<nb[e1[iep]]; i++) for (j=0; j<nb[e2[iep]]; j++) printf(" %a %a", dm[s][iep][i][j].r, dm[s][iep][i][j].i);
    printf("\n");
  }
}

static void Port_case_rhox(int Port_mode)
{
  EXX_t *X, *Y;
  dcomplex ****dm, ****dm2;
  Port_set_methane_globals(1);
  X = Port_new(&Port_geometries[0], ".");
  dm = Port_new_exx_dm(X, 2, 5);
  dm2 = Port_new_exx_dm(X, 2, 9000);
  EXX_Output_DM(X, dm);
  if (Port_mode>=5 && Port_mode<=8) {
    /* exxdm.dat ints: nspin, natom, atom_nb[natom], nep, ep_atom1[nep],
     * ep_atom2[nep], ep_cell[nep]; one of nep, ep_atom1[0], ep_atom2[0],
     * ep_cell[0] is incremented. */
    int nep = EXX_Number_of_EP(X), off, v;
    FILE *fp = fopen("exxdm.dat", "r+b");
    off = Port_mode==5 ? 2+atomnum : Port_mode==6 ? 3+atomnum : Port_mode==7 ? 3+atomnum+nep : 3+atomnum+2*nep;
    fseek(fp, (long)sizeof(int)*off, SEEK_SET);
    if (fread(&v, sizeof(int), 1, fp)!=1) exit(5);
    v += 1;
    fseek(fp, (long)sizeof(int)*off, SEEK_SET);
    fwrite(&v, sizeof(int), 1, fp);
    fclose(fp);
    printf("exxdm.dat int %d -> %d\n", off, v);
  }
  if (Port_mode==1) SpinP_switch = 0;
  if (Port_mode==2) atomnum = 4;
  if (Port_mode==3) {
    Port_geometry G = Port_geometries[0];
    G.spec_nb[1] = 9;
    Y = Port_new(&G, ".");
    EXX_Input_DM(Y, dm2);
  }
  if (Port_mode==4) {
    Port_geometry G = Port_geometries[0];
    G.xyz[1][0] += 4.0;
    Y = Port_new(&G, ".");
    printf("nep %d %d\n", EXX_Number_of_EP(X), EXX_Number_of_EP(Y));
    EXX_Input_DM(Y, dm2);
  }
  EXX_Input_DM(X, dm2);
  Port_dump_exx_dm("in", X, dm2, 2);
}

static void Port_case_xc(void)
{
  static const double den[6] = {0.0, 1e-16, 1e-15, 0.1, 1.0, 10.0};
  double XC[2];
  int a, b, p;
  for (a=0; a<6; a++) for (p=0; p<3; p++) printf("xc %a %d -> %a\n", den[a], p, EXX_XC_CA_withoutX(den[a], p));
  for (a=0; a<6; a++) for (b=0; b<6; b++) for (p=0; p<3; p++) {
    XC[0] = 7.0; XC[1] = -7.0;
    EXX_XC_CA_LSDA(den[a], den[b], XC, p);
    printf("lsda %a %a %d -> %a %a\n", den[a], den[b], p, XC[0], XC[1]);
  }
}

/* CDM[spin][MA_AN][LB_AN][i][j] for the Methane neighbour lists. */
static double *****Port_new_cdm(int nspin, int seed)
{
  int s, MA, LB, GA, GB, i, j;
  double *****cdm = malloc(sizeof(double****)*nspin);
  for (s=0; s<nspin; s++) {
    cdm[s] = malloc(sizeof(double***)*(Matomnum+1));
    for (MA=1; MA<=Matomnum; MA++) {
      GA = M2G[MA];
      cdm[s][MA] = malloc(sizeof(double**)*(FNAN[GA]+1));
      for (LB=0; LB<=FNAN[GA]; LB++) {
        GB = natn[GA][LB];
        cdm[s][MA][LB] = malloc(sizeof(double*)*Spe_Total_CNO[WhatSpecies[GA]]);
        for (i=0; i<Spe_Total_CNO[WhatSpecies[GA]]; i++) {
          cdm[s][MA][LB][i] = malloc(sizeof(double)*Spe_Total_CNO[WhatSpecies[GB]]);
          for (j=0; j<Spe_Total_CNO[WhatSpecies[GB]]; j++)
            cdm[s][MA][LB][i][j] = Port_value(seed + 1000*s + 100*GA + 10*GB + 3*i + j);
        }
      }
    }
  }
  return cdm;
}

/* Modes: 0 complete neighbour lists, 1 a wrong cell index, 2 atom 1 without
 * atom 5 as neighbour (natn[1][4] cleared, so the search ends on a 0 entry). */
static void Port_case_debug(int Port_mode)
{
  int spin, symbrk;
  EXX_t *X;
  dcomplex ****xdm;
  double *****cdm;
  for (spin=0; spin<=1; spin++) for (symbrk=0; symbrk<=1; symbrk++) {
    Port_set_methane_globals(spin);
    if (Port_mode==2) { FNAN[1] = 3; natn[1][4] = 0; }
    X = Port_new(&Port_geometries[0], ".");
    xdm = Port_new_exx_dm(X, spin+1, 77);
    cdm = Port_new_cdm(spin+1, 3);
    EXX_Debug_Copy_DM(1, cdm, X, xdm, symbrk);
    printf("copy spin %d symbrk %d\n", spin, symbrk);
    Port_dump_exx_dm("copy", X, xdm, spin+1);
    fflush(stdout);
    EXX_Debug_Check_DM(X, xdm, cdm);
    fflush(stderr);
    if (Port_mode==0 && Matomnum > 0 && FNAN[M2G[1]] > 1) {
      xdm[spin][1][0][0].r += 1e-7;
      EXX_Debug_Check_DM(X, xdm, cdm);
      fflush(stderr);
    }
    if (Port_mode==1) {
      ncn[M2G[1]][1] = 1;
      EXX_Debug_Check_DM(X, xdm, cdm);
    }
  }
}

/* EXX_Initial_DM indexes with its uninitialised local int spin at every
 * on-site pair (each atom has one). Mode 0: an object without atoms (the loop
 * is not entered); modes 1-3 (Methane SpinP 1 and 0, Ndia2 band SpinP 1) read
 * the indeterminate value, which the comparison takes from the original built
 * with -ftrivial-auto-var-init=zero (the Rust local is 0). */
static void Port_case_initial_dm(int Port_mode)
{
  Port_geometry G;
  EXX_t *X;
  dcomplex ****dm;
  Port_set_methane_globals(Port_mode==2 ? 0 : 1);
  G = Port_mode==3 ? *Port_select_species(3) : Port_geometries[0];
  if (Port_mode==0) G.natom = 0;
  X = Port_new(&G, ".");
  printf("natom %d nop %d nep %d\n", EXX_natom(X), EXX_Number_of_OP(X), EXX_Number_of_EP(X));
  if (Port_mode==0) {
    EXX_Initial_DM(X, NULL);
  } else {
    dm = Port_new_exx_dm(X, 2, 71);
    EXX_Initial_DM(X, dm);
    Port_dump_exx_dm("initial", X, dm, 2);
  }
  printf("returned\n");
  EXX_Free(X);
}

/* ---- interface ------------------------------------------------------ */

static void Port_read_pao(int s, const char *name, int maxl, const int *num_basis)
{
  char path[1024], line[100000];
  FILE *fp;
  int l, m, i, lmax = -1, mul = -1, mesh = -1;
  snprintf(path, sizeof(path), "%s/PAO/%s.pao", Port_data, name);
  fp = fopen(path, "r");
  if (fp==NULL) { fprintf(stderr, "cannot read %s\n", path); exit(3); }
  while (fgets(line, sizeof(line), fp)) {
    if (sscanf(line, "PAO.Lmax %d", &lmax)==1) continue;
    if (sscanf(line, "PAO.Mul %d", &mul)==1) continue;
    if (sscanf(line, "grid.num.output %d", &mesh)==1) continue;
    if (sscanf(line, "<pseudo.atomic.orbitals.L=%d", &l)==1) {
      if (Spe_PAO_RWF[s]==NULL) {
        Spe_PAO_LMAX[s] = lmax; Spe_PAO_Mul[s] = mul; Spe_Num_Mesh_PAO[s] = mesh;
        Spe_PAO_RV[s] = malloc(sizeof(double)*mesh);
        Spe_PAO_RWF[s] = malloc(sizeof(double**)*(lmax+1));
        for (i=0; i<=lmax; i++) {
          Spe_PAO_RWF[s][i] = malloc(sizeof(double*)*mul);
          for (m=0; m<mul; m++) Spe_PAO_RWF[s][i][m] = malloc(sizeof(double)*mesh);
        }
      }
      for (i=0; i<mesh; i++) {
        char *p = fgets(line, sizeof(line), fp), *e;
        double x;
        if (p==NULL) exit(4);
        x = strtod(p, &e); p = e;
        Spe_PAO_RV[s][i] = strtod(p, &e); p = e;
        for (m=0; m<mul; m++) { Spe_PAO_RWF[s][l][m][i] = strtod(p, &e); p = e; }
        (void)x;
      }
    }
  }
  fclose(fp);
  Spe_MaxL_Basis[s] = maxl;
  for (l=0; l<=maxl; l++) Spe_Num_Basis[s][l] = num_basis[l];
}

#ifndef PORT_EXX_NO_STEP_DOUBLES
/* Recording doubles for the no-library interface cases only. */
int EXX_Step1(EXX_t *exx, int natom, int *atom_sp, int nspec, int *spec_nb, double *spec_rc,
              int **spec_l, int **spec_m, int **spec_mul, double ****spec_fr, double **spec_xr,
              int *spec_nmesh)
{
  int s, b, l, m, lmax;
  printf("EXX_Step1 natom %d nspec %d nop %d\n", natom, nspec, EXX_Number_of_OP(exx));
  Port_i("atom_sp", atom_sp, natom); Port_i("spec_nb", spec_nb, nspec);
  Port_d("spec_rc", spec_rc, nspec); Port_i("spec_nmesh", spec_nmesh, nspec);
  for (s=0; s<nspec; s++) {
    Port_i("spec_l", spec_l[s], spec_nb[s]); Port_i("spec_m", spec_m[s], spec_nb[s]);
    Port_i("spec_mul", spec_mul[s], spec_nb[s]);
    Port_d("spec_xr", spec_xr[s], spec_nmesh[s]);
    lmax = Spe_PAO_LMAX[s]+1;
    for (l=0; l<lmax; l++) for (m=0; m<Spe_PAO_Mul[s]; m++) Port_d("spec_fr", spec_fr[s][l][m], spec_nmesh[s]);
    (void)b;
  }
  return 0;
}

int EXX_Step2(const EXX_t *exx)
{
  printf("EXX_Step2 nep %d cachedir %s\n", EXX_Number_of_EP(exx), EXX_CacheDir(exx));
  return 0;
}
#endif

static void Port_case_step2(void)
{
  EXX_t *X = Port_new(&Port_geometries[1], ".");
  printf("EXX_Step2 returned %d\n", EXX_Step2(X));
}

static int Port_df_basis;

static void Port_set_interface_globals(int Port_solver)
{
  static const int c_basis[2] = {1, 1}, h_basis[1] = {1};
  static const int h_basis_df[4] = {2, 1, 1, 1}, c_basis_df[3] = {1, 1, 1};
  const Port_geometry *G;
  int i, s, k;
  Port_set_methane_globals(1);
  Spe_Atom_Cut1 = calloc(2, sizeof(double));
  Spe_MaxL_Basis = calloc(2, sizeof(int));
  Spe_Num_Basis = malloc(sizeof(int*)*2);
  for (s=0; s<2; s++) Spe_Num_Basis[s] = calloc(8, sizeof(int));
  Spe_PAO_LMAX = calloc(2, sizeof(int)); Spe_PAO_Mul = calloc(2, sizeof(int));
  Spe_Num_Mesh_PAO = calloc(2, sizeof(int));
  Spe_PAO_RWF = calloc(2, sizeof(double***)); Spe_PAO_RV = calloc(2, sizeof(double*));
  Gxyz = malloc(sizeof(double*)*6);
  for (i=0; i<6; i++) Gxyz[i] = calloc(4, sizeof(double));
  G = Port_solver==2 ? &Port_geometries[0] : Port_select_species(Port_solver);
  for (i=1; i<=G->natom; i++) for (k=0; k<3; k++) Gxyz[i][k+1] = G->xyz[i-1][k];
  for (s=0; s<G->nspec; s++) Spe_Atom_Cut1[s] = G->spec_rc[s];
  if (Port_solver==3) {
    Port_read_pao(0, "C5.0", 1, c_basis);
    g_exx_rc_cut = G->rc_cut;
  } else {
    if (Port_df_basis) {
      /* H5.0-s2p1d1f1 (17) and C5.0-s1p1d1 (9): l==2 and l>=3 orbitals for
       * the m mapping, and a second species smaller than the first. */
      Spe_Total_CNO[0] = Spe_Total_NO[0] = 17; Spe_Total_CNO[1] = Spe_Total_NO[1] = 9;
      Port_read_pao(0, "H5.0", 3, h_basis_df);
      Port_read_pao(1, "C5.0", 2, c_basis_df);
    } else {
      Port_read_pao(0, "H5.0", 0, h_basis);
      Port_read_pao(1, "C5.0", 1, c_basis);
    }
  }
  for (i=1; i<=3; i++) for (k=1; k<=3; k++) tv[i][k] = G->pvec[3*(i-1)+k-1];
  List_YOUSO[16] = 3;
  g_exx_switch_output_DM = 1;
}

static dcomplex ****Port_fock_cluster(EXX_t *X);
static void Port_fock_band(EXX_t *X);

static void Port_run_interface(int Port_fock)
{
  int m, k, iep, i, j;
  strcpy(g_exx_cachedir, ".");
  EXX_on_OpenMX_Init(MPI_COMM_WORLD);
#ifdef PORT_EXX_LIBERI
  Port_dump_exx(g_exx);
  printf("LIBERI records %d\n", EXX_File_ERI_Read_NRecord(g_exx));
#endif
  printf("g_exx natom %d nep %d\n", EXX_natom(g_exx), EXX_Number_of_EP(g_exx));
  for (m=0; m<List_YOUSO[16]; m++) for (k=0; k<=SpinP_switch; k++)
    for (iep=0; iep<EXX_Number_of_EP(g_exx); iep++) {
      int tno0 = Spe_Total_NO[WhatSpecies[EXX_Array_EP_Atom1(g_exx)[iep]+1]];
      int tno1 = Spe_Total_NO[WhatSpecies[EXX_Array_EP_Atom2(g_exx)[iep]+1]];
      printf("g_exx_DM %d %d %d:", m, k, iep);
      for (i=0; i<tno0; i++) for (j=0; j<tno1; j++) printf(" %a %a", g_exx_DM[m][k][iep][i][j].r, g_exx_DM[m][k][iep][i][j].i);
      printf("\n");
    }
  /* Consume the records just written by Step2, after observing the initial DM. */
  if (Port_fock) {
    if (Solver==2) Port_fock_cluster(g_exx);
    else Port_fock_band(g_exx);
  }
  EXX_Time_Report();
  EXX_on_OpenMX_Free();
  printf("g_exx %s\n", g_exx==NULL ? "NULL" : "set");
}

static void Port_case_interface_init(int Port_solver)
{
  Port_set_interface_globals(Port_solver);
  Port_run_interface(0);
}

/* Independent input for the file-consumer tests without LIBERI. The real
 * step cases only consume files produced by their own Step1/Step2. */
static double Port_overlap_center(const EXX_t *X, int a, int b, int cell, double center[3])
{
  const double *rc = EXX_atom_rc(X), *v = EXX_atom_v(X), *pvec = EXX_pvec(X);
  double c1[3], c2[3], rc12, cx12;
  int k;
  EXX_Vector_F2C(c1, &v[3*a], pvec);
  EXX_Vector_F2C_Offsite(c2, &v[3*b], pvec, cell, EXX_Number_of_OP_Shells(X));
  EXX_Vector_PAO_Overlap(rc[a], rc[b], EXX_Vector_Distance(c1, c2), &rc12, &cx12);
  for (k=0; k<3; k++) center[k] = cx12*c1[k] + (1.0-cx12)*c2[k];
  return rc12;
}

static void Port_write_eri_records(EXX_t *X, int Port_band, int Port_broken)
{
  int iop1, iop2, nop = EXX_Number_of_OP(X), nshop = EXX_Number_of_OP_Shells(X);
  int nshep = EXX_Number_of_EP_Shells(X), ncd_ep = 2*nshep+1, ncell_ep = ncd_ep*ncd_ep*ncd_ep;
  int ic0_ep = (ncell_ep-1)/2, icell3, f, nrn, n, iRd[1024];
  const int *a1 = EXX_Array_OP_Atom1(X), *a2 = EXX_Array_OP_Atom2(X), *cl = EXX_Array_OP_Cell(X);
  const int *nb = EXX_atom_nb(X);
  const double *pvec = EXX_pvec(X);
  double c12[3], c34[3], cc[3], off[3], rc12, rc34, *eri;
  int k;
  EXX_File_ERI_Create(X);
  for (iop1=0; iop1<nop; iop1++) for (iop2=0; iop2<nop; iop2++) {
    rc12 = Port_overlap_center(X, a1[iop1], a2[iop1], cl[iop1], c12);
    rc34 = Port_overlap_center(X, a1[iop2], a2[iop2], cl[iop2], c34);
    nrn = 0;
    for (icell3=ic0_ep; icell3<ncell_ep; icell3++) {
      f = EXX_Index_Cmp_OP(a1[iop1], a2[iop1], a1[iop2], a2[iop2], cl[iop1], cl[iop2], icell3, nshop, nshep);
      if (f>0) continue;
      EXX_Index_Cell2Cartesian(icell3, nshep, pvec, cc);
      for (k=0; k<3; k++) off[k] = c34[k] + cc[k];
      if (EXX_rc_cut(X) > 1e-10 && EXX_Vector_Distance(c12, off) - rc12 - rc34 > EXX_rc_cut(X)) continue;
      iRd[nrn++] = icell3;
    }
    if (nrn==0) continue;
    if (!Port_band && Port_broken && iop1==nop-1 && iop2==nop-1) { iRd[1] = 0; nrn = 2; }
    n = nb[a1[iop1]]*nb[a2[iop1]]*nb[a1[iop2]]*nb[a2[iop2]]*nrn;
    eri = malloc(sizeof(double)*n);
    Port_fill(eri, n, 10000*iop1 + 100*iop2);
    EXX_File_ERI_Write(X, eri, iop1, iop2, nb[a1[iop1]], nb[a2[iop1]], nb[a1[iop2]], nb[a2[iop2]], nrn, iRd);
    free(eri);
  }
  printf("eri records %d\n", EXX_File_ERI_Read_NRecord(X));
}

static int *Port_MP(int *H_n)
{
  int *MP = calloc(atomnum+2, sizeof(int)), i, n = 1;
  for (i=1; i<=atomnum; i++) { MP[i] = n; n += Spe_Total_CNO[WhatSpecies[i]]; }
  *H_n = n-1;
  return MP;
}

static double Port_cluster_H(int i, int j)
{
  return Port_value(i*31+j);
}

static dcomplex Port_band_H(int i, int j)
{
  dcomplex h = {Port_value(i*17+j), Port_value(i*19+j+5)};
  return h;
}

#if defined(PORT_EXX_LIBERI) || defined(PORT_EXX_REC_COULOMB)
static void Port_exx_require(int ok, const char *what)
{
  if (ok) return;
#ifdef PORT_EXX_LIBERI
  fprintf(stderr, "LIBERI observer: %s\n", what);
#else
  fprintf(stderr, "REC observer: %s\n", what);
#endif
  MPI_Abort(g_exx_mpicomm, 3);
}
#endif

#ifdef PORT_EXX_LIBERI
static void Port_check_Ux(double Ux, double initial)
{
  Port_exx_require(isfinite(Ux) && Ux!=0.0 && Ux!=initial, "invalid or unchanged exchange energy");
}
#endif

static dcomplex ****Port_fock_cluster(EXX_t *X)
{
  int nspin = SpinP_switch+1;
  dcomplex ****cdm = Port_new_exx_dm(X, nspin, 41);
  const double initial = -77.0;
  double **H, Ux;
  int H_n, i, j, step;
  int *MP = Port_MP(&H_n);
  H = malloc(sizeof(double*)*(H_n+1));
  for (i=0; i<=H_n; i++) { H[i] = malloc(sizeof(double)*(H_n+1)); for (j=0; j<=H_n; j++) H[i][j] = Port_cluster_H(i, j); }
  for (step=0; step<nspin; step++) {
    Ux = initial;
    EXX_Fock_Cluster(H, &Ux, X, cdm[step], MP);
    printf("Fock_Cluster %d Ux %a\n", step, Ux);
    for (i=0; i<=H_n; i++) Port_d("H", H[i], H_n+1);
#ifdef PORT_EXX_LIBERI
    int changed = 0;
    for (i=0; i<=H_n; i++) for (j=0; j<=H_n; j++) changed += H[i][j]!=Port_cluster_H(i, j);
    printf("EXX Cluster H_changed %d\n", changed);
    Port_exx_require(changed==0, "unexpected cluster H update");
    Port_check_Ux(Ux, initial);
#endif
  }
  return cdm;
}

static void Port_case_interface_cluster(int Port_broken)
{
  EXX_t *X;
  dcomplex ****cdm, ****pdm, ****p2dm;
  Port_set_methane_globals(1);
  X = Port_new(&Port_geometries[0], ".");
  Port_write_eri_records(X, 0, Port_broken);
  cdm = Port_fock_cluster(X);
  pdm = Port_new_exx_dm(X, 2, 4100); p2dm = Port_new_exx_dm(X, 2, 410000);
  EXX_Simple_Mixing_DM(X, 0.3, cdm[0], pdm[0], p2dm[0]);
  Port_dump_exx_dm("mixC", X, cdm, 1); Port_dump_exx_dm("mixP", X, pdm, 1); Port_dump_exx_dm("mixP2", X, p2dm, 1);
  EXX_Reduce_DM(X, cdm[1]);
  Port_dump_exx_dm("reduced", X, cdm, 2);
}

static void Port_fock_band(EXX_t *X)
{
  int nspin = SpinP_switch+1;
  dcomplex ****cdm = Port_new_exx_dm(X, nspin, 51), **H;
  const double initial = -5.0;
  double Ux[2];
  int H_n, i, j, spin, kp;
  int *MP = Port_MP(&H_n);
  static const double kpts[3][3] = {{0.0,0.0,0.0},{0.25,-0.125,0.5},{1.0/3.0,0.2,-0.4}};
#ifdef PORT_EXX_LIBERI
  int all_changed = 1;
#endif
  H = malloc(sizeof(dcomplex*)*(H_n+1));
  for (i=0; i<=H_n; i++) H[i] = calloc(H_n+1, sizeof(dcomplex));
  for (kp=0; kp<3; kp++) for (spin=0; spin<nspin; spin++) {
    const double k1 = kpts[kp][0] + 0.01*Port_rank, k2 = kpts[kp][1], k3 = kpts[kp][2];
    const int spin_arg = (spin+Port_rank)%nspin;
    for (i=0; i<=H_n; i++) for (j=0; j<=H_n; j++) H[i][j] = Port_band_H(i, j);
    EXX_Fock_Band(H, X, cdm, MP, k1, k2, k3, spin_arg);
    printf("Fock_Band k %d spin %d:", kp, spin);
    for (i=0; i<=H_n; i++) for (j=0; j<=H_n; j++) printf(" %a %a", H[i][j].r, H[i][j].i);
    printf("\n");
#ifdef PORT_EXX_LIBERI
    /* Only the last ERI record contributes to the returned matrix. */
    int changed = 0;
    for (i=1; i<=H_n; i++) for (j=1; j<=H_n; j++) {
      dcomplex h = Port_band_H(i, j);
      Port_exx_require(isfinite(H[i][j].r) && isfinite(H[i][j].i), "non-finite band H");
      changed += H[i][j].r!=h.r || H[i][j].i!=h.i;
    }
    printf("EXX Band k %d %a %a %a spin %d H_changed %d\n", kp, k1, k2, k3, spin_arg, changed);
    all_changed &= changed>0;
#endif
  }
  Ux[0] = Ux[1] = initial;
  EXX_Energy_Band(Ux, X, cdm, MP);
  printf("Energy_Band %a %a\n", Ux[0], Ux[1]);
#ifdef PORT_EXX_LIBERI
  Port_check_Ux(Ux[0], initial);
  Port_exx_require(Ux[1]==0.0, "nonzero second spin energy");
  Port_exx_require(all_changed, "band H unchanged at one or more k points");
#endif
}

static void Port_case_interface_band(void)
{
  EXX_t *X;
  Port_set_methane_globals(1);
  X = Port_new(Port_select_species(3), ".");
  Port_dump_exx(X);
  Port_write_eri_records(X, 1, 0);
  Port_fock_band(X);
}

/* One ERI record that the object's own screening never writes (as left by a
 * run with another EXX setting): its exchange pair is absent, so find_EP
 * (band: an on-site pair at an EP-shell cell outside the list) or
 * find_EP_cluster (screened cluster: the far H of Methane-far) reports it
 * and aborts. */
static void Port_case_interface_stale(int Port_band)
{
  EXX_t *X;
  const Port_geometry *G;
  dcomplex ****cdm;
  int *MP, H_n, i, j, iop, iep, A = -1, B = -1, iop1 = -1, iop2 = -1, cell = -1, n, iRd[1];
  int nop, nep, ncd, ncell, ic0_op;
  const int *a1, *a2, *cl, *e1, *e2, *ec, *nb;
  double *eri;
  Port_set_methane_globals(1);
  G = Port_band ? Port_select_species(3) : &Port_geometries[3];
  X = Port_new(G, ".");
  Port_dump_exx(X);
  nop = EXX_Number_of_OP(X); nep = EXX_Number_of_EP(X);
  a1 = EXX_Array_OP_Atom1(X); a2 = EXX_Array_OP_Atom2(X); cl = EXX_Array_OP_Cell(X);
  e1 = EXX_Array_EP_Atom1(X); e2 = EXX_Array_EP_Atom2(X); ec = EXX_Array_EP_Cell(X);
  nb = EXX_atom_nb(X);
  ncd = 2*EXX_Number_of_OP_Shells(X)+1; ic0_op = (ncd*ncd*ncd-1)/2;
  ncd = 2*EXX_Number_of_EP_Shells(X)+1; ncell = ncd*ncd*ncd;
  /* first atom pair (A,B) and EP-shell cell without an exchange pair */
  for (i=0; i<G->natom && cell<0; i++) for (j=Port_band ? i : 0; j<(Port_band ? i+1 : G->natom) && cell<0; j++)
    for (n=0; n<ncell && cell<0; n++) {
      for (iep=0; iep<nep; iep++) if (e1[iep]==i && e2[iep]==j && ec[iep]==n) break;
      if (iep==nep) { A = i; B = j; cell = n; }
    }
  for (iop=0; iop<nop; iop++) {
    if (a1[iop]==A && a2[iop]==A && cl[iop]==ic0_op) iop1 = iop;
    if (a1[iop]==B && a2[iop]==B && cl[iop]==ic0_op) iop2 = iop;
  }
  printf("stale pair %d %d cell %d ops %d %d\n", A, B, cell, iop1, iop2);
  if (cell<0 || iop1<0 || iop2<0) return;
  iRd[0] = cell;
  n = nb[A]*nb[A]*nb[B]*nb[B];
  eri = malloc(sizeof(double)*n);
  Port_fill(eri, n, 321);
  EXX_File_ERI_Create(X);
  EXX_File_ERI_Write(X, eri, iop1, iop2, nb[A], nb[A], nb[B], nb[B], 1, iRd);
  printf("eri records %d\n", EXX_File_ERI_Read_NRecord(X));
  cdm = Port_new_exx_dm(X, 2, 61);
  MP = Port_MP(&H_n);
  if (Port_band) {
    dcomplex **H = malloc(sizeof(dcomplex*)*(H_n+1));
    for (i=0; i<=H_n; i++) H[i] = calloc(H_n+1, sizeof(dcomplex));
    EXX_Fock_Band(H, X, cdm, MP, 0.0, 0.0, 0.0, 0);
  } else {
    double **H = malloc(sizeof(double*)*(H_n+1)), Ux = 0.0;
    for (i=0; i<=H_n; i++) H[i] = calloc(H_n+1, sizeof(double));
    EXX_Fock_Cluster(H, &Ux, X, cdm[0], MP);
  }
  printf("returned\n");
}

/* openmx main through readfile, including SetPara_DFT's PAO/VPS reader. */
static void Port_read_input(char *input)
{
  char *argv[3];
  argv[0] = "openmx"; argv[1] = input; argv[2] = NULL;
  openmp_threads_num = 1;
  Init_List_YOUSO();
  remake_headfile = 0;
  ScaleSize = 1.2;
  init_alloc_first();
  readfile(argv);
}

static void Port_case_olpexp(char *input)
{
  FILE *fp;
  Port_read_input(input);
  /* openmx main: init(), then truncation(MD_iter=1, UCell_flag=1) before DFT */
  init();
  truncation(1, 1);
  Set_Orbitals_Grid(0);
  /* Calc_OLPexp writes on Host_ID (rank 0) only; the other ranks send. */
  fp = Port_rank==0 ? fopen("olpexp.bin", "wb") : NULL;
  Calc_OLPexp(fp);
  if (fp!=NULL) fclose(fp);
  printf("Calc_OLPexp done Kgrid %d %d %d GridVol %a\n", Kspace_grid1, Kspace_grid2, Kspace_grid3, GridVol);
}

#ifdef PORT_EXX_LIBERI
/* Observe the actual external calls, including the arguments of each
 * surviving group of translations. Check each wrapper against its header. */
#define PORT_OBSERVE(name) extern __typeof__(name) __real_##name, __wrap_##name
PORT_OBSERVE(ERI_Init);
PORT_OBSERVE(ERI_Size_of_GLF);
PORT_OBSERVE(ERI_GL_Interpolate);
PORT_OBSERVE(ERI_Integral_GL_PrejY);
PORT_OBSERVE(ERI_Integral_GL_Post);
PORT_OBSERVE(ERI_Free);
PORT_OBSERVE(MPI_Iprobe);
PORT_OBSERVE(MPI_Send);
PORT_OBSERVE(MPI_Recv);
PORT_OBSERVE(EXX_File_Overlap_Read);
#undef PORT_OBSERVE

static int Port_step, Port_polls, Port_glf, Port_tasks, Port_groups, Port_post, Port_values, Port_nonzero;
static int Port_init_countdown, Port_free_mpi;
static int Port_nop, Port_nopop, Port_ids, Port_task_id, Port_pending;
static size_t Port_block;

ERI_t *__wrap_ERI_Init(int lmax, int lmax_gl, int ngrid, int ngl, int sh, const ERI_Init_Misc *info)
{
  /* Only the selected call fails. The caller emits the actual EXX_ERROR. */
  if (Port_init_countdown>0 && --Port_init_countdown==0) {
    printf("LIBERI injected ERI_Init %d NULL\n", Port_step+1);
    fflush(stdout);
    return NULL;
  }
  ERI_t *solver = __real_ERI_Init(lmax, lmax_gl, ngrid, ngl, sh, info);
  if (solver==NULL) return solver; /* original EXX_ERROR */
  Port_step++;
  printf("LIBERI init %d %d %d %d %d %d %d %a\n", Port_step, lmax, lmax_gl, ngrid, ngl,
         sh, info->sbttype, info->rmax);
  if (Port_step==2 && Port_nproc>=4) {
    Port_nop = EXX_Number_of_OP(g_exx);
    Port_exx_require(Port_nop>0 && Port_nop<=INT_MAX/Port_nop, "invalid MPI task count");
    Port_nopop = Port_nop*Port_nop;
    if (!Port_free_mpi) {
      Port_exx_require(Port_nopop % (Port_nproc-1)==0, "ordered MPI case needs full sweeps");
      if (Port_rank!=0) MPI_Barrier(g_exx_mpicomm);
    }
  }
  return solver;
}

size_t __wrap_ERI_Size_of_GLF(const ERI_t *solver)
{
  size_t bytes = __real_ERI_Size_of_GLF(solver);
  if (Port_step==1) Port_block = bytes;
  else {
    Port_exx_require(bytes==Port_block, "overlap layout changed");
    Port_tasks++; /* once per step2_core, even when no Rn survives */
  }
  return bytes;
}

/* For the ordered master/slave comparison, give both programs the same message
 * arrival order. The first sweep sees no requests. Thereafter wait for
 * each actual request in the master's scan order before probing it. All
 * flags, sends, receives, task IDs and quit commands come from MPI/EXX. */
int __wrap_MPI_Iprobe(int source, int tag, MPI_Comm comm, int *flag, MPI_Status *status)
{
  int rc;
  if (Port_free_mpi || Port_step!=2 || Port_nproc<4) return __real_MPI_Iprobe(source, tag, comm, flag, status);
  Port_exx_require(Port_rank==0 && source==1+Port_polls%(Port_nproc-1) && tag==11 && comm==g_exx_mpicomm,
                   "unexpected worker status poll");
  if (Port_polls>=Port_nproc-1) MPI_Probe(source, tag, comm, MPI_STATUS_IGNORE);
  rc = __real_MPI_Iprobe(source, tag, comm, flag, status);
  Port_exx_require(rc==MPI_SUCCESS && (*flag!=0)==(Port_polls>=Port_nproc-1), "unexpected MPI probe result");
  printf("LIBERI poll %d %d\n", source, *flag);
  if (++Port_polls==Port_nproc-1) MPI_Barrier(comm);
  return rc;
}

static int Port_task_message(int tag, MPI_Comm comm)
{
  /* exx_step2.c keeps MS_TAG_TASKID (13) local. */
  return Port_free_mpi && Port_step==2 && tag==13 && comm==g_exx_mpicomm;
}

int __wrap_MPI_Send(const void *buf, int count, MPI_Datatype datatype, int dest, int tag, MPI_Comm comm)
{
  int rc = __real_MPI_Send(buf, count, datatype, dest, tag, comm);
  if (Port_task_message(tag, comm)) {
    Port_exx_require(Port_rank==0 && dest>0 && dest<Port_nproc && rc==MPI_SUCCESS &&
                     count==1 && datatype==MPI_INT && Port_ids<Port_nopop && *(const int *)buf==Port_ids,
                     "unexpected MPI task dispatch");
    Port_ids++;
  }
  return rc;
}

static void Port_check_worker_task(void)
{
  Port_exx_require(Port_ids==Port_tasks && Port_pending==0, "incomplete MPI worker task");
}

int __wrap_MPI_Recv(void *buf, int count, MPI_Datatype datatype, int source, int tag,
                    MPI_Comm comm, MPI_Status *status)
{
  int rc = __real_MPI_Recv(buf, count, datatype, source, tag, comm, status);
  if (Port_task_message(tag, comm)) {
    int received;
    Port_check_worker_task();
    Port_exx_require(Port_rank!=0 && source==0 && rc==MPI_SUCCESS && count==1 && datatype==MPI_INT &&
                     status!=MPI_STATUS_IGNORE && MPI_Get_count(status, datatype, &received)==MPI_SUCCESS && received==1,
                     "invalid MPI task ID");
    Port_task_id = *(const int *)buf;
    Port_exx_require(Port_ids<Port_nopop && Port_task_id>=0 && Port_task_id<Port_nopop, "MPI task ID out of range");
    Port_ids++;
    Port_pending = 2;
    printf("LIBERI task %d\n", Port_task_id);
  }
  return rc;
}

void __wrap_EXX_File_Overlap_Read(int ndglf, int nbmax, int jmax, int iop, double *buf, const char *path)
{
  /* Both reads precede Rn screening, even for a task with no ERI record. */
  if (Port_free_mpi && Port_step==2) {
    Port_exx_require(Port_ids==Port_tasks && Port_pending>0 &&
                     iop==(Port_pending==2 ? Port_task_id/Port_nop : Port_task_id%Port_nop),
                     "unexpected MPI task overlap read");
    Port_pending--;
  }
  __real_EXX_File_Overlap_Read(ndglf, nbmax, jmax, iop, buf, path);
}

void __wrap_ERI_GL_Interpolate(ERI_t *solver, double *glf, const double *ovlF)
{
  Port_exx_require(Port_step==1, "interpolation outside Step1");
  __real_ERI_GL_Interpolate(solver, glf, ovlF);
  Port_glf++;
}

void __wrap_ERI_Integral_GL_PrejY(ERI_t *solver, double *R, double *Rt, double *Rp, int nrn, double scr,
                                  double *prej, double *preY, int *mul_j2, double *mul_gc, int *mul_n,
                                  int *minimalR, int *num_minimalR)
{
  Port_exx_require(Port_step==2, "integral preparation outside Step2");
  printf("LIBERI PrejY %d %a\n", nrn, scr);
  Port_d("R", R, nrn); Port_d("Rt", Rt, nrn); Port_d("Rp", Rp, nrn);
  __real_ERI_Integral_GL_PrejY(solver, R, Rt, Rp, nrn, scr, prej, preY, mul_j2, mul_gc, mul_n, minimalR, num_minimalR);
  Port_groups++;
}

void __wrap_ERI_Integral_GL_Post(ERI_t *solver, double *eri, const double *glf1, const double *glf2, int nrn,
                                 double *prej, double *preY, int *mul_j2, double *mul_gc, int *mul_n,
                                 int *minimalR, int num_minimalR)
{
  int i;
  Port_exx_require(Port_step==2, "integral evaluation outside Step2");
  __real_ERI_Integral_GL_Post(solver, eri, glf1, glf2, nrn, prej, preY, mul_j2, mul_gc, mul_n, minimalR, num_minimalR);
  Port_post++;
  Port_values += nrn;
  for (i=0; i<nrn; i++) {
    Port_exx_require(isfinite(eri[i]), "non-finite integral");
    if (eri[i]!=0.0) Port_nonzero++;
  }
}

void __wrap_ERI_Free(ERI_t *solver)
{
  if (Port_free_mpi && Port_step==2) {
    if (Port_rank==0) Port_exx_require(Port_ids==Port_nopop, "incomplete MPI task dispatch");
    else Port_check_worker_task();
    Port_free_mpi = 0;
  }
  __real_ERI_Free(solver);
  if (Port_step==1) printf("LIBERI free 1 %d %zu\n", Port_glf, Port_block);
  else printf("LIBERI free %d %d %d %d %d %d\n", Port_step, Port_tasks, Port_groups, Port_post, Port_values, Port_nonzero);
}

static int Port_exx_mode(const char *name)
{
  const char *value = getenv(name);
  if (!value) return 0;
  Port_exx_require(!strcmp(value, "1"), name);
  return 1;
}

static void Port_case_liberi(int argc, char **argv)
{
  double rc_cut = atof(argv[4]), w_scr = atof(argv[5]);
  int fock = Port_exx_mode("PORT_EXX_FOCK");
  Port_free_mpi = Port_exx_mode("PORT_EXX_FREE_MPI");
  if (Port_free_mpi) Port_exx_require(Port_nproc>=4, "free MPI requires at least four ranks");
  if (argc==7) {
    Port_exx_require(Port_nproc==1 && (!strcmp(argv[6], "1") || !strcmp(argv[6], "2")),
                     "expected a single-rank ERI_Init failure on call 1 or 2");
    Port_init_countdown = atoi(argv[6]);
  }
  Port_read_input(argv[3]);
  MPI_Barrier(MPI_COMM_WORLD1);
  if (fock) Port_exx_require(Port_nproc==1 && (Solver==2 || Solver==3) && SpinP_switch==0 && argc==9,
                             "Fock requires one rank, cluster or band, spin off and explicit grid");
  if (rc_cut!=0.0) g_exx_rc_cut = rc_cut;
  if (w_scr!=0.0) g_exx_w_scr = w_scr;
  if (argc==9) {
    g_exx_liberi_lmax = atoi(argv[6]);
    g_exx_liberi_ngrid = atoi(argv[7]);
    g_exx_liberi_ngl = atoi(argv[8]);
  }
  printf("LIBERI input %d %d %d %d\n", Port_rank, Port_nproc, Solver, SpinP_switch);
  Port_run_interface(fock);
  Port_exx_require(!Port_free_mpi, "missing free MPI Step2 observations");
  printf("LIBERI done\n");
}
#endif

#ifdef PORT_EXX_REC_COULOMB
typedef struct {
  int Ng1, Nrank;
  double xmin, xmax, c;
} Port_rec_settings;

/* Input_std defaults of scf.Ng1/Nrank/xmin/xmax.Rec.Coulomb; the reference
 * has no Yukawa_Exponent_Rec_Coulomb, so the test supplies 0.1. */
static const Port_rec_settings Port_rec_default = {11, 900, -14.0, 14.0, 0.1};

static void Port_rec_setup(Port_rec_settings s)
{
  Ng1_Rec_Coulomb = s.Ng1;
  Nrank_Rec_Coulomb = s.Nrank;
  xmin_Rec_Coulomb = s.xmin;
  xmax_Rec_Coulomb = s.xmax;
  Yukawa_Exponent_Rec_Coulomb = s.c;
}

static int Port_rec_dim(void)
{
  return Ng1_Rec_Coulomb*Ng1_Rec_Coulomb*Ng1_Rec_Coulomb;
}

/* The Rust test library references these symbols even in the expansion-only link. */
static int Port_rec_probe;
static const double *Port_rec_input;

void Port_rec_observe(int Ng1, int Nrank, int Ndim, double qmin, double qmax, double dq, double c,
                      int i, int i1, int j1, int k1, int i2, int j2, int k2)
{
  const int indices[] = {i1, j1, k1, i2, j2, k2};
  int n;
  Port_exx_require(Port_rec_input && xg, "unexpected or repeated grid observation");
  Port_exx_require(Ng1==Ng1_Rec_Coulomb && Nrank==Nrank_Rec_Coulomb && Ndim==Port_rec_dim() &&
                   i==Ng1 && isfinite(qmin) && qmax==xmax_Rec_Coulomb && isfinite(dq) && dq>0.0 &&
                   c==Yukawa_Exponent_Rec_Coulomb, "invalid grid parameters");
  for (n=0; n<Ng1; n++)
    Port_exx_require(isfinite(xg[n]) && xg[n]==n*dq, "invalid grid point");
  for (n=0; n<6; n++) {
    int k = indices[n];
    Port_exx_require(k>=0 && k<Ng1 && xg[k]<=Port_rec_input[n] && Port_rec_input[n]<(k+1)*dq,
                     "grid index does not contain its coordinate");
  }
  printf("REC grid %d", Port_rec_probe);
  for (n=0; n<6; n++) printf(" %a", Port_rec_input[n]);
  printf(" %d %d %a %a %a", Ng1_Rec_Coulomb, Nrank_Rec_Coulomb, xmin_Rec_Coulomb,
         xmax_Rec_Coulomb, Yukawa_Exponent_Rec_Coulomb);
  printf(" %d %d %d %a %a %a %a %d", Ng1, Nrank, Ndim, qmin, qmax, dq, c, i);
  for (n=0; n<6; n++) printf(" %d", indices[n]);
  for (n=0; n<Ng1; n++) printf(" %a", xg[n]);
  printf("\n");
  Port_rec_input = NULL;
}

#ifdef PORT_EXX_REC_GRID
/* The original declares double but has no return or caller, declares qmin
 * as both int and double, and lacks xg. Both test variants observe the
 * final locals through the same void ABI. Only Rust reads Port_rec_qmin_int. */
void Approximate_ReCoulomb_Kernel(double x1, double y1, double z1, double x2, double y2, double z2);

static void Port_case_rec_grid(int qmin_int)
{
  const struct { Port_rec_settings settings; double input[6]; } probes[] = {
    {Port_rec_default, {0.0, 14.0, nextafter(14.0, 0.0), 28.0, 2.8, 21.0}},
    /* dq = 17/16 or 1. All six indices differ between the two variants. */
    {{9, 125, -3.5, 5.0, 0.25}, {1.0, 3.0, 5.0, 7.0, 2.0, 8.0}},
    /* Just below six distinct boundaries, including the excluded upper end. */
    {{8, 64, -2.0, 12.0, 0.5}, {nextafter(16.0, 0.0), nextafter(2.0, 0.0), nextafter(8.0, 0.0),
                                 nextafter(6.0, 0.0), nextafter(14.0, 0.0), nextafter(10.0, 0.0)}}
  };
  Port_exx_require(Port_nproc==1, "grid probes require one rank");
  Port_rec_qmin_int = qmin_int;
  for (Port_rec_probe=0; Port_rec_probe<(int)(sizeof(probes)/sizeof(probes[0])); Port_rec_probe++) {
    const double *p = probes[Port_rec_probe].input;
    Port_rec_setup(probes[Port_rec_probe].settings);
    double grid[Ng1_Rec_Coulomb];
    for (int n=0; n<Ng1_Rec_Coulomb; n++) grid[n] = NAN;
    xg = grid;
    Port_rec_input = p;
    Approximate_ReCoulomb_Kernel(p[0], p[1], p[2], p[3], p[4], p[5]);
    Port_exx_require(!Port_rec_input, "missing grid observation");
    xg = NULL;
  }
}
#else
static void Port_rec_coulomb_dump(void)
{
  int i, Ndim = Port_rec_dim();
  FILE *fp = fopen("rec-coulomb.bin", "wb");
  fwrite(SVals_Rec_Coulomb, sizeof(double), Ndim, fp);
  for (i=0; i<Nrank_Rec_Coulomb; i++) fwrite(SVecs_Rec_Coulomb[i], sizeof(double), Ndim, fp);
  fclose(fp);
  fflush(stdout);
}

static void Port_case_rec_coulomb(void)
{
  int i, Ndim;
  Port_rec_setup(Port_rec_default);
  Ndim = Port_rec_dim();
  SVals_Rec_Coulomb = calloc(Ndim, sizeof(double));
  SVecs_Rec_Coulomb = malloc(sizeof(double*)*Nrank_Rec_Coulomb);
  for (i=0; i<Nrank_Rec_Coulomb; i++) SVecs_Rec_Coulomb[i] = calloc(Ndim, sizeof(double));
  atexit(Port_rec_coulomb_dump);
  Exnapnd_ReCoulomb_Kernel();
  printf("returned\n");
}
#endif
#endif

int main(int argc, char *argv[])
{
  const char *c;
  if (argc < 3) { fprintf(stderr, "usage: %s case data [input]\n", argv[0]); return 2; }
  Port_start(&argc, &argv);
  g_exx_mpicomm = MPI_COMM_WORLD;
  c = argv[1];
  setvbuf(stdout, NULL, _IOLBF, 0);
#ifdef PORT_EXX_LIBERI
  if (!strcmp(c, "liberi") && (argc==6 || argc==7 || argc==9)) Port_case_liberi(argc, argv);
#else
  Port_data = argv[2];
  Port_set_geometries();
  if (!strcmp(c, "vector")) Port_case_vector();
  else if (!strcmp(c, "vector-singular")) Port_case_vector_singular();
  else if (!strcmp(c, "index-cluster")) Port_index(&Port_geometries[0]);
  else if (!strcmp(c, "index-ndia2")) Port_index(&Port_geometries[1]);
  else if (!strcmp(c, "index-gaas")) Port_index(&Port_geometries[2]);
  else if (!strcmp(c, "index-noconv")) Port_case_index_noconv();
  else if (!strcmp(c, "exx")) Port_case_exx();
  else if (!strcmp(c, "exx-undefined")) Port_case_exx_undefined();
  else if (!strcmp(c, "log")) Port_case_log(0);
  else if (!strcmp(c, "log-assert")) Port_case_log(1);
  else if (!strcmp(c, "error")) Port_case_error();
  else if (!strcmp(c, "file-eri")) Port_case_file_eri(0);
  else if (!strcmp(c, "file-eri-record")) Port_case_file_eri(1);
  else if (!strcmp(c, "file-eri-broken")) Port_case_file_eri(2);
  else if (!strcmp(c, "file-eri-read-record")) Port_case_file_eri(3);
  else if (!strcmp(c, "file-eri-broken-nrn")) Port_case_file_eri(4);
  else if (!strcmp(c, "file-overlap")) Port_case_file_overlap(0);
  else if (!strcmp(c, "file-overlap-missing")) Port_case_file_overlap(1);
  else if (!strcmp(c, "file-overlap-badpath")) Port_case_file_overlap(2);
  else if (!strcmp(c, "file-overlap-eof")) Port_case_file_overlap(3);
  else if (!strcmp(c, "file-overlap-full")) Port_case_file_overlap(4);
  else if (!strcmp(c, "file-overlap-full-slave")) Port_case_file_overlap(5);
  else if (!strcmp(c, "rhox")) Port_case_rhox(0);
  else if (!strcmp(c, "rhox-spin")) Port_case_rhox(1);
  else if (!strcmp(c, "rhox-natom")) Port_case_rhox(2);
  else if (!strcmp(c, "rhox-nb")) Port_case_rhox(3);
  else if (!strcmp(c, "rhox-nep")) Port_case_rhox(4);
  else if (!strcmp(c, "rhox-file-nep")) Port_case_rhox(5);
  else if (!strcmp(c, "rhox-file-ep-atom1")) Port_case_rhox(6);
  else if (!strcmp(c, "rhox-file-ep-atom2")) Port_case_rhox(7);
  else if (!strcmp(c, "rhox-file-ep-cell")) Port_case_rhox(8);
  else if (!strcmp(c, "xc")) Port_case_xc();
  else if (!strcmp(c, "debug")) Port_case_debug(0);
  else if (!strcmp(c, "debug-missing")) Port_case_debug(1);
  else if (!strcmp(c, "debug-sparse")) Port_case_debug(2);
  else if (!strcmp(c, "initial-dm-empty")) Port_case_initial_dm(0);
  else if (!strcmp(c, "initial-dm")) Port_case_initial_dm(1);
  else if (!strcmp(c, "initial-dm-spin0")) Port_case_initial_dm(2);
  else if (!strcmp(c, "initial-dm-band")) Port_case_initial_dm(3);
  else if (!strcmp(c, "interface-init-cluster")) Port_case_interface_init(2);
  else if (!strcmp(c, "interface-init-band")) Port_case_interface_init(3);
  else if (!strcmp(c, "interface-init-solver")) Port_case_interface_init(1);
  else if (!strcmp(c, "interface-init-df")) { Port_df_basis = 1; Port_case_interface_init(2); }
  else if (!strcmp(c, "interface-init-wscr")) { g_exx_w_scr = 0.25; Port_case_interface_init(3); }
  else if (!strcmp(c, "interface-cluster")) Port_case_interface_cluster(0);
  else if (!strcmp(c, "interface-cluster-broken")) Port_case_interface_cluster(1);
  else if (!strcmp(c, "interface-band")) Port_case_interface_band();
  else if (!strcmp(c, "interface-band-stale")) Port_case_interface_stale(1);
  else if (!strcmp(c, "interface-cluster-stale")) Port_case_interface_stale(0);
  else if (!strcmp(c, "step2")) Port_case_step2();
  else if (!strcmp(c, "olpexp") && argc > 3) Port_case_olpexp(argv[3]);
#ifdef PORT_EXX_REC_COULOMB
#ifdef PORT_EXX_REC_GRID
  else if (argc==3 && !strcmp(c, "rec-grid-double")) Port_case_rec_grid(0);
  else if (argc==3 && !strcmp(c, "rec-grid-int")) Port_case_rec_grid(1);
#else
  else if (!strcmp(c, "rec-coulomb")) Port_case_rec_coulomb();
#endif
#endif
#endif
  else { fprintf(stderr, "unknown case %s\n", c); MPI_Finalize(); return 2; }
  fflush(stdout);
  MPI_Finalize();
  return 0;
}
