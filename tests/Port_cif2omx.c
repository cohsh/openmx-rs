/* Test-only callers of the original cif2omx API and complete embedded tables.
 * The same API caller is linked to the independent C reference and receives
 * Rust function pointers. No parser, symmetry or lattice work is repeated here.
 */
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void Port_double(double Port_value) {
  uint64_t Port_word;
  memcpy(&Port_word, &Port_value, sizeof(Port_word));
  printf(" %016" PRIx64, Port_word);
}

#ifdef PORT_CIF_DATABASE
#include "cif2omx.c"

static void Port_matrix(const char *Port_label, const double Port_tv[3][3]) {
  printf("MATRIX %s", Port_label);
  for (int Port_i = 0; Port_i < 3; Port_i++)
    for (int Port_j = 0; Port_j < 3; Port_j++) Port_double(Port_tv[Port_i][Port_j]);
  putchar('\n');
}

static void Port_bravais_type(const char *Port_label, const BravaisType *Port_b) {
  printf("BRAVAIS %s %d|%s|%s|", Port_label, Port_b->id, Port_b->name, Port_b->name2);
  const double Port_values[] = {Port_b->a, Port_b->b, Port_b->c, Port_b->alpha,
                               Port_b->beta, Port_b->gamma, Port_b->sina, Port_b->cosa};
  for (int Port_i = 0; Port_i < 8; Port_i++) Port_double(Port_values[Port_i]);
  putchar('\n');
}

static void Port_path(const char *Port_label, const BravaisType *Port_b,
                      const double Port_exch[3][3], const double Port_orig[3][3]) {
  BandPath Port_result;
  int Port_rc = make_brillouin_path(Port_b, Port_exch, Port_orig, &Port_result);
  printf("PATH %s %d %d\n", Port_label, Port_rc, Port_result.nseg);
  for (int Port_i = 0; Port_i < Port_result.nseg; Port_i++) {
    const BandSeg *Port_seg = &Port_result.seg[Port_i];
    printf("SEG %d %s|%s|", Port_i, Port_seg->labelS, Port_seg->labelE);
    for (int Port_j = 0; Port_j < 3; Port_j++) Port_double(Port_seg->ks[Port_j]);
    for (int Port_j = 0; Port_j < 3; Port_j++) Port_double(Port_seg->ke[Port_j]);
    putchar('\n');
  }
}

static int Port_bravais(const char *Port_filename) {
  /* Test lattice changes of basis; all lattice/reciprocal/classification/path
   * calculations themselves are the unchanged original functions. */
  const double Port_transforms[5][3][3] = {
    {{1,0,0},{0,1,0},{0,0,1}},
    {{0,.5,.5},{.5,0,.5},{.5,.5,0}},
    {{-.5,.5,.5},{.5,-.5,.5},{.5,.5,-.5}},
    {{.5,-.5,0},{.5,.5,0},{0,0,1}},
    {{.5,.5,0},{-.5,.5,0},{0,0,1}}
  };
  FILE *Port_input = fopen(Port_filename, "rb");
  if (!Port_input) return 96;
  for (;;) {
    char Port_case[32], Port_mode[2];
    Cell Port_cell = {0};
    int Port_count = fscanf(Port_input, "%31s %1s %lf %lf %lf %lf %lf %lf",
        Port_case, Port_mode, &Port_cell.a, &Port_cell.b, &Port_cell.c,
        &Port_cell.alpha, &Port_cell.beta, &Port_cell.gamma);
    if (Port_count == EOF) break;
    if (Port_count != 8) { fclose(Port_input); return 97; }
    printf("LATTICE %s %s", Port_case, Port_mode);
    const double Port_values[] = {Port_cell.a, Port_cell.b, Port_cell.c,
                                 Port_cell.alpha, Port_cell.beta, Port_cell.gamma};
    for (int Port_i = 0; Port_i < 6; Port_i++) Port_double(Port_values[Port_i]);
    putchar('\n');
    Port_cell.has_lengths = Port_cell.has_angles = 1;
    if (!build_tv_from_lengths_angles(&Port_cell)) { fclose(Port_input); return 98; }
    Port_matrix("conventional", Port_cell.tv);
    double Port_tv[3][3];
    if (Port_mode[0] == 'R') compute_reciprocal_no2pi(Port_cell.tv, Port_tv);
    else {
      const char *Port_modes = "PFICM";
      const char *Port_found = strchr(Port_modes, Port_mode[0]);
      if (!Port_found) { fclose(Port_input); return 99; }
      const double (*Port_coeff)[3] = Port_transforms[Port_found-Port_modes];
      for (int Port_i = 0; Port_i < 3; Port_i++)
        for (int Port_j = 0; Port_j < 3; Port_j++)
          Port_tv[Port_i][Port_j] = Port_coeff[Port_i][0]*Port_cell.tv[0][Port_j]
                                  +Port_coeff[Port_i][1]*Port_cell.tv[1][Port_j]
                                  +Port_coeff[Port_i][2]*Port_cell.tv[2][Port_j];
    }
    Port_matrix("primitive", Port_tv);
    BravaisType Port_direct = find_bravais(Port_tv, 1.0e-4);
    Port_bravais_type("direct", &Port_direct);
    Port_path("direct", &Port_direct, Port_tv, Port_tv);
    BravaisType Port_best;
    double Port_selected[3][3];
    int Port_rc = find_best_bravais_for_tv(Port_tv, &Port_best, Port_selected);
    printf("BEST %d\n", Port_rc);
    if (Port_rc) {
      Port_bravais_type("best", &Port_best);
      Port_matrix("selected", Port_selected);
      Port_path("best", &Port_best, Port_selected, Port_tv);
    }
    puts("DONE");
  }
  return fclose(Port_input) ? 95 : 0;
}

int main(int Port_argc, char **Port_argv) {
  if (Port_argc == 3 && strcmp(Port_argv[1], "--bravais") == 0) return Port_bravais(Port_argv[2]);
  if (Port_argc != 1) return 90;
  size_t Port_count = sizeof(DB_spacegroup) / sizeof(DB_spacegroup[0]);
  printf("SPACEGROUPS %zu\n", Port_count);
  for (size_t Port_i = 0; Port_i < Port_count; Port_i++) {
    const SpaceGroup *Port_s = &DB_spacegroup[Port_i];
    printf("SG %zu %d|%s|%s|%s|%s|%d\n", Port_i, Port_s->number,
           Port_s->HM, Port_s->Hall, Port_s->shape, Port_s->center, Port_s->uniq);
  }
  Port_count = sizeof(DB_voperation_xyz) / sizeof(DB_voperation_xyz[0]);
  printf("OPERATIONS %zu\n", Port_count);
  for (size_t Port_i = 0; Port_i < Port_count; Port_i++) {
    const VOperation *Port_op = &DB_voperation_xyz[Port_i];
    printf("OP %zu %s|%d\n", Port_i, Port_op->Hall, Port_op->nops);
    for (int Port_j = 0; Port_j < Port_op->nops; Port_j++)
      printf("XYZ %zu %d %s\n", Port_i, Port_j, Port_op->ops[Port_j]);
  }
  Port_count = sizeof(PTABLE) / sizeof(PTABLE[0]);
  printf("ELEMENTS %zu\n", Port_count);
  for (size_t Port_i = 0; Port_i < Port_count; Port_i++)
    printf("ELEMENT %zu %s\n", Port_i, PTABLE[Port_i]);
  Port_count = sizeof(g_basis_db) / sizeof(g_basis_db[0]);
  printf("BASES %zu\n", Port_count);
  for (size_t Port_i = 0; Port_i < Port_count; Port_i++) {
    const BasisEntry *Port_basis = &g_basis_db[Port_i];
    printf("BASIS %zu %s", Port_i, Port_basis->vps);
    Port_double(Port_basis->valence);
    printf("|%s|%s|%s\n", Port_basis->quick, Port_basis->standard, Port_basis->precise);
  }
  return 0;
}

#else
#include "cif2omx.h"
typedef void (*Port_Init)(CIF2OMX_Options *);
typedef int (*Port_Convert)(FILE *, FILE *, CIF_Result *, const CIF2OMX_Options *);
typedef void (*Port_Free)(CIF_Result *);

static void Port_options(const char *Port_label, const CIF2OMX_Options *Port_opt) {
  printf("OPTIONS %s %s %d %d %d %d", Port_label,
         Port_opt->system_name ? Port_opt->system_name : "NULL",
         (int)Port_opt->coord_mode, (int)Port_opt->basis_mode,
         Port_opt->has_kspacing, Port_opt->has_energycutoff);
  Port_double(Port_opt->kspacing);
  Port_double(Port_opt->energycutoff);
  putchar('\n');
}

static void Port_result(const char *Port_label, const CIF_Result *Port_res) {
  printf("RESULT %s %d %d %d %d\n", Port_label, Port_res->n, Port_res->cap,
         Port_res->has_tv, Port_res->v != NULL);
  printf("CELL %s", Port_label);
  for (int Port_i = 0; Port_i < 3; Port_i++)
    for (int Port_j = 0; Port_j < 3; Port_j++) Port_double(Port_res->tv[Port_i][Port_j]);
  putchar('\n');
  for (int Port_i = 0; Port_i < Port_res->n; Port_i++) {
    const AtomOut *Port_atom = &Port_res->v[Port_i];
    printf("ATOM %d %s", Port_i, Port_atom->symbol);
    for (int Port_j = 0; Port_j < 3; Port_j++) Port_double(Port_atom->f[Port_j]);
    for (int Port_j = 0; Port_j < 3; Port_j++) Port_double(Port_atom->r[Port_j]);
    putchar('\n');
  }
}

int Port_cif2omx(int Port_argc, char **Port_argv, Port_Init Port_init,
                Port_Convert Port_convert, Port_Free Port_free) {
  if (Port_argc != 3) return 91;
  int Port_mode = atoi(Port_argv[2]);
  if (Port_mode < 0 || Port_mode > 4) return 92;
  CIF2OMX_Options Port_opt;
  Port_init(NULL);
  Port_init(&Port_opt);
  Port_options("initialized", &Port_opt);
  if (Port_mode == 2) {
    /* Values behind absent flags must be ignored by the original resolver. */
    Port_opt.kspacing = -17.0;
    Port_opt.energycutoff = -31.0;
  } else if (Port_mode == 3 || Port_mode == 4) {
    Port_opt.system_name = "API_structure";
    Port_opt.coord_mode = Port_mode == 3 ? COORD_FRAC : COORD_XYZ;
    Port_opt.basis_mode = Port_mode == 3 ? BASIS_QUICK : BASIS_PRECISE;
    Port_opt.has_kspacing = Port_opt.has_energycutoff = 1;
    Port_opt.kspacing = 0.25;
    Port_opt.energycutoff = 320.5;
  }
  Port_options("selected", &Port_opt);
  const CIF2OMX_Options *Port_argument = Port_mode ? &Port_opt : NULL;
  for (int Port_call = 0; Port_call < 3; Port_call++) {
    FILE *Port_input = fopen(Port_argv[1], "rb");
    if (!Port_input) return 93;
    FILE *Port_output = Port_call == 1 ? NULL : fopen(Port_call ? "discard.dat" : "result.dat", "wb");
    if (Port_call != 1 && !Port_output) { fclose(Port_input); return 94; }
    CIF_Result Port_res = {0};
    int Port_rc = Port_convert(Port_input, Port_output, Port_call == 2 ? NULL : &Port_res, Port_argument);
    if (fclose(Port_input) || (Port_output && fclose(Port_output))) return 95;
    printf("CALL %d %d\n", Port_call, Port_rc);
    if (Port_call != 2) {
      /* On a defined failure, res_out is untouched and remains initialized. */
      Port_result("returned", &Port_res);
      Port_free(&Port_res);
      Port_result("freed", &Port_res);
      Port_free(&Port_res);
      Port_result("freed_again", &Port_res);
    }
  }
  return 0;
}

#ifdef PORT_CIF_ORIGINAL
int main(int Port_argc, char **Port_argv) {
  printf("LAYOUT %zu %zu %zu %zu %zu %zu\n", sizeof(AtomOut), _Alignof(AtomOut),
         sizeof(CIF_Result), _Alignof(CIF_Result),
         sizeof(CIF2OMX_Options), _Alignof(CIF2OMX_Options));
  return Port_cif2omx(Port_argc, Port_argv, cif2omx_options_init,
                     cif_fp_to_openmx_opt, cif_result_free);
}
#endif
#endif
