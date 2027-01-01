/* Generating_MP_Special_Kpt.c in the function-level driver: the Bravais type of
 * a lattice, the symmetry operations and the primitive cell of a crystal, and
 * the points of a regular k mesh that the operations leave distinct.
 *   kpt-lattice with a crystal system, kpt-crystals, kpt-spins, kpt-cells and kpt-criteria:
 *     Generating_MP_Special_Kpt for whole crystals, with the messages that the
 *     unit prints and the lists that it leaves in the globals;
 *   kpt-steps with lattices or crystals: the functions behind it one by one, with
 *     everything that they return;
 *   kpt-bravais, kpt-operators, kpt-atoms, kpt-mesh, kpt-special: single
 *     functions with inputs of their own. */
#include "Port_unit_cases.h"

/* Defined in Generating_MP_Special_Kpt.c, and declared there alone. */
extern double pi, smallvalue;
void MP_Special_Kpt(int atom_num, int atom_type, double **Read_in_Lattice, double **Read_in_Atom_Pos,
                    int inversion_flag, int knum_i, int knum_j, int knum_k, int *Read_in_Species);
double Cal_Cell_Volume(double **lattice_vector);
void Cal_Reciprocal_Vectors(double **latt_vec, double **rec_latt_vec);
void Symmetry_Operation_Transform(int ***InputSymop, int ***OutputSymop, int op_num, double **In_Lattice,
                                  double **Out_Lattice);
void Chk_Shorter_Lattice_Vector(double **rlatt);
int Bravais_Type(double **lattice_vector, double *cell_parameters);
int Finding_Bravais_Lattice_Type(double **lattice_vector, double *cell_parameters);
void Matrix_Copy23(int **source, int n_source, int ***symop, int k_symop);
void Matrix_Copy32(int **target, int n_target, int ***symop, int k_symop);
void Matrix_Copy22(int **source, int **target, int dim);
int Matrix_Equal(int **m1, int **m2, int dim);
void Matrix_Productor(int dim, int **m1, int **m2, int **pro);
int Symmtry_Operator_Generation(int ***symgen, int gen_num, int ***symop);
int Bravais_Lattice_Symmetry(int bravais_type, int ***symop);
void Ascend_Ordering(double *xyz_value, int *ordering, int tot_atom);
void Ordering_Atomic_Position(double **atomic_position, int start_atom_indx, int end_atom_indx);
int Chk_Pure_Point_Group_Op(int **exop, double **atomic_position, int *atom_species, int atom_num,
                            int atom_type, double *trans_vec);
void Get_Symmetry_Operation(int ***symop, int *opnum, double **atomic_position, int *atom_species,
                            int atom_num, int atom_type, int *num_pnt_op, double **trans_op_vec);
int Chk_Primitive_Cell(int bravais_type, double *cell_parameters, double **lattice_vector,
                       double **atomic_position, int *atom_species, int atom_num, int atom_type,
                       double **platt, double **ptran_vec, double *pcell_parameters, int *npcell);
int Generate_MP_Special_Kpt(int knum_i, int knum_j, int knum_k, int ***sym_op, int op_num,
                            int ***pureGsym, int pureG_num, double *shift,
                            double *KGrids1, double *KGrids2, double *KGrids3, int *T_k_op);
void Atomic_Coordinates_Transform(double **Read_in_Atom_Pos, double **atomic_position, int atom_num,
                                  double **Read_in_Lattice, double **lattice_vector);

/* ---- crystals --------------------------------------------------------------- */

#define PORT_SITES 9

typedef struct {
  const char *Port_name;
  double Port_cell[3][3];                /* the rows are the lattice vectors in Bohr */
  int Port_kinds, Port_sites;            /* the numbers of species and of atoms */
  struct {
    int Port_kind;                       /* its species */
    double Port_at[3];                   /* its coordinates along the lattice vectors */
    double Port_up, Port_down;           /* its numbers of electrons for each spin */
  } Port_site[PORT_SITES];
} Port_crystal;

/* Shapes of cells, in the setting that Bravais_Type accepts */
#define PORT_SIN60 0.86602540378443864676
#define PORT_BOX(Port_a, Port_b, Port_c) {{Port_a, 0.0, 0.0}, {0.0, Port_b, 0.0}, {0.0, 0.0, Port_c}}
#define PORT_BODY(Port_a, Port_b, Port_c) \
  {{-Port_a, Port_b, Port_c}, {Port_a, -Port_b, Port_c}, {Port_a, Port_b, -Port_c}}
#define PORT_FACES(Port_a, Port_b, Port_c) \
  {{0.0, Port_b, Port_c}, {Port_a, 0.0, Port_c}, {Port_a, Port_b, 0.0}}
#define PORT_BASE(Port_a, Port_b, Port_c) \
  {{Port_a, -Port_b, 0.0}, {Port_a, Port_b, 0.0}, {0.0, 0.0, Port_c}}
#define PORT_PRISM(Port_a, Port_c) \
  {{Port_a, 0.0, 0.0}, {-0.5*Port_a, PORT_SIN60*Port_a, 0.0}, {0.0, 0.0, Port_c}}
#define PORT_TILTED(Port_a, Port_c) \
  {{Port_a, 0.0, Port_c}, {-0.5*Port_a, PORT_SIN60*Port_a, Port_c}, {-0.5*Port_a, -PORT_SIN60*Port_a, Port_c}}
#define PORT_MONOCLINIC {{7.5, 0.0, 0.0}, {-2.0, 5.6, 0.0}, {0.0, 0.0, 6.2}}
#define PORT_BASE_MONOCLINIC {{4.1, 3.2, 0.0}, {4.1, -3.2, 0.0}, {-2.3, 0.0, 6.9}}

/* One atom at the origin */
#define PORT_ORIGIN 1, 1, {{0, {0.0, 0.0, 0.0}, 1.0, 1.0}}

/* The lattices, and the type that Finding_Bravais_Lattice_Type has to return */
enum {
  PORT_SC, PORT_BCC, PORT_FCC, PORT_ST, PORT_BCT, PORT_BCT_FLAT, PORT_SO, PORT_BCO, PORT_FCO, PORT_BASE_O,
  PORT_HEX, PORT_RHOMB, PORT_RHOMB_WIDE, PORT_SM, PORT_BASE_M, PORT_TRI, PORT_TRI_WIDE, PORT_LATTICES
};
static const int Port_types[PORT_LATTICES] = {
  [PORT_SC] = 1, [PORT_BCC] = 2, [PORT_FCC] = 3, [PORT_HEX] = 4, [PORT_ST] = 5, [PORT_BCT] = 6,
  [PORT_BCT_FLAT] = 6, [PORT_RHOMB] = 7, [PORT_RHOMB_WIDE] = 7, [PORT_SO] = 8, [PORT_BCO] = 9,
  [PORT_FCO] = 10, [PORT_BASE_O] = 11, [PORT_SM] = 12, [PORT_BASE_M] = 13, [PORT_TRI] = 14,
  [PORT_TRI_WIDE] = 14
};

/* Primitive cells with several atoms, larger cells, and others */
enum {
  PORT_DIAMOND = PORT_LATTICES, PORT_ZINCBLENDE, PORT_HCP, PORT_WURTZITE, PORT_RUTILE, PORT_POLAR,
  PORT_QUARTZ, PORT_ARSENIC, PORT_ANATASE, PORT_PHOSPHORUS, PORT_GLIDE, PORT_BASE_M_PAIR, PORT_FCO_PAIR,
  PORT_BCO_PAIR, PORT_LAYER, PORT_MOLECULE, PORT_GENERAL, PORT_OFF_CENTRE, PORT_PRIMITIVE_CELLS
};
enum {
  PORT_ROCKSALT = PORT_PRIMITIVE_CELLS, PORT_FCC_CELL, PORT_BCC_CELL, PORT_SC_DOUBLE, PORT_SC_OCTUPLE,
  PORT_HEX_TRIPLE, PORT_ST_TRIPLE, PORT_SM_DOUBLE, PORT_NOISY_CELL, PORT_BOUNDARY, PORT_CRYSTALS
};
enum { PORT_NEARLY_CUBIC = PORT_CRYSTALS, PORT_FEW_ATOMS };

static const Port_crystal Port_crystals[] = {
  [PORT_SC] = {"simple cubic", PORT_BOX(5.0, 5.0, 5.0), PORT_ORIGIN},
  [PORT_BCC] = {"body-centered cubic", PORT_BODY(2.7, 2.7, 2.7), PORT_ORIGIN},
  [PORT_FCC] = {"face-centered cubic", PORT_FACES(3.8, 3.8, 3.8), PORT_ORIGIN},
  [PORT_ST] = {"simple tetragonal", PORT_BOX(6.0, 6.0, 8.4), PORT_ORIGIN},
  [PORT_BCT] = {"long body-centered tetragonal", PORT_BODY(3.0, 3.0, 4.2), PORT_ORIGIN},
  [PORT_BCT_FLAT] = {"flat body-centered tetragonal", PORT_BODY(3.0, 3.0, 2.0), PORT_ORIGIN},
  [PORT_SO] = {"simple orthorhombic", PORT_BOX(5.0, 6.5, 8.0), PORT_ORIGIN},
  [PORT_BCO] = {"body-centered orthorhombic", PORT_BODY(2.5, 3.25, 4.0), PORT_ORIGIN},
  [PORT_FCO] = {"face-centered orthorhombic", PORT_FACES(3.25, 4.0, 5.0), PORT_ORIGIN},
  [PORT_BASE_O] = {"base-centered orthorhombic", PORT_BASE(3.0, 4.2, 7.1), PORT_ORIGIN},
  [PORT_HEX] = {"hexagonal", PORT_PRISM(4.6, 7.5), PORT_ORIGIN},
  [PORT_RHOMB] = {"acute rhombohedral", PORT_TILTED(3.0, 5.0), PORT_ORIGIN},
  [PORT_RHOMB_WIDE] = {"obtuse rhombohedral", PORT_TILTED(4.2, 1.8), PORT_ORIGIN},
  [PORT_SM] = {"simple monoclinic", PORT_MONOCLINIC, PORT_ORIGIN},
  [PORT_BASE_M] = {"base-centered monoclinic", PORT_BASE_MONOCLINIC, PORT_ORIGIN},
  [PORT_TRI] = {"acute triclinic", {{5.0, 0.0, 0.0}, {2.4, 5.5, 0.0}, {1.9, 0.4, 6.6}}, PORT_ORIGIN},
  [PORT_TRI_WIDE] = {"obtuse triclinic", {{5.0, 0.0, 0.0}, {-1.6, 5.7, 0.0}, {-1.1, -1.4, 6.3}}, PORT_ORIGIN},

  /* Primitive cells with several atoms. Many operations of their lattices need
   * a translation, or are none of the crystal. */
  [PORT_DIAMOND] = {"diamond", PORT_FACES(5.1, 5.1, 5.1), 1, 2,
    {{0, {0.0, 0.0, 0.0}, 2.0, 2.0}, {0, {0.25, 0.25, 0.25}, 2.0, 2.0}}},
  [PORT_ZINCBLENDE] = {"zinc blende", PORT_FACES(5.1, 5.1, 5.1), 2, 2,
    {{0, {0.0, 0.0, 0.0}, 1.5, 1.5}, {1, {0.25, 0.25, 0.25}, 2.5, 2.5}}},
  [PORT_HCP] = {"hexagonal close packing", PORT_PRISM(4.6, 7.5), 1, 2,
    {{0, {1.0/3.0, 2.0/3.0, 0.25}, 1.0, 1.0}, {0, {2.0/3.0, 1.0/3.0, 0.75}, 1.0, 1.0}}},
  [PORT_WURTZITE] = {"wurtzite", PORT_PRISM(6.1, 9.9), 2, 4,
    {{0, {1.0/3.0, 2.0/3.0, 0.0}, 6.0, 6.0}, {1, {1.0/3.0, 2.0/3.0, 0.38}, 3.0, 3.0},
     {0, {2.0/3.0, 1.0/3.0, 0.5}, 6.0, 6.0}, {1, {2.0/3.0, 1.0/3.0, 0.88}, 3.0, 3.0}}},
  /* The species with the fewest atoms is the last one. */
  [PORT_RUTILE] = {"rutile", PORT_BOX(8.7, 8.7, 5.6), 2, 6,
    {{0, {0.305, 0.305, 0.0}, 3.0, 3.0}, {0, {-0.305, -0.305, 0.0}, 3.0, 3.0},
     {0, {0.805, 0.195, 0.5}, 3.0, 3.0}, {0, {0.195, 0.805, 0.5}, 3.0, 3.0},
     {1, {0.0, 0.0, 0.0}, 6.0, 6.0}, {1, {0.5, 0.5, 0.5}, 6.0, 6.0}}},
  [PORT_POLAR] = {"polar perovskite", PORT_BOX(7.4, 7.4, 7.9), 3, 5,
    {{2, {0.5, 0.0, 0.61}, 3.0, 3.0}, {0, {0.0, 0.0, 0.0}, 7.0, 7.0}, {2, {0.0, 0.5, 0.61}, 3.0, 3.0},
     {1, {0.5, 0.5, 0.54}, 6.0, 6.0}, {2, {0.5, 0.5, 0.1}, 3.0, 3.0}}},
  [PORT_QUARTZ] = {"quartz", PORT_PRISM(9.3, 10.2), 2, 9,
    {{0, {0.47, 0.0, 0.0}, 2.0, 2.0}, {0, {0.0, 0.47, 1.0/3.0}, 2.0, 2.0},
     {0, {-0.47, -0.47, 2.0/3.0}, 2.0, 2.0},
     {1, {0.41, 0.27, 0.12}, 3.0, 3.0}, {1, {-0.27, 0.14, 0.12 + 1.0/3.0}, 3.0, 3.0},
     {1, {-0.14, -0.41, 0.12 + 2.0/3.0}, 3.0, 3.0}, {1, {0.27, 0.41, -0.12 + 1.0/3.0}, 3.0, 3.0},
     {1, {-0.41, -0.14, -0.12 + 2.0/3.0}, 3.0, 3.0}, {1, {0.14, -0.27, -0.12}, 3.0, 3.0}}},
  [PORT_ARSENIC] = {"arsenic", PORT_TILTED(4.1, 6.6), 1, 2,
    {{0, {0.227, 0.227, 0.227}, 2.5, 2.5}, {0, {-0.227, -0.227, -0.227}, 2.5, 2.5}}},
  [PORT_ANATASE] = {"anatase", PORT_BODY(3.6, 3.6, 9.0), 2, 6,
    {{0, {0.0, 0.0, 0.0}, 6.0, 6.0}, {0, {0.75, 0.25, 0.5}, 6.0, 6.0},
     {1, {0.21, 0.21, 0.0}, 3.0, 3.0}, {1, {-0.21, -0.21, 0.0}, 3.0, 3.0},
     {1, {0.96, 0.46, 0.5}, 3.0, 3.0}, {1, {0.54, 0.04, 0.5}, 3.0, 3.0}}},
  [PORT_PHOSPHORUS] = {"black phosphorus", PORT_BASE(3.1, 9.9, 8.3), 1, 4,
    {{0, {-0.1, 0.1, 0.08}, 2.5, 2.5}, {0, {0.1, -0.1, -0.08}, 2.5, 2.5},
     {0, {0.4, 0.6, 0.42}, 2.5, 2.5}, {0, {-0.4, -0.6, -0.42}, 2.5, 2.5}}},
  [PORT_GLIDE] = {"screw axis and glide plane", PORT_MONOCLINIC, 1, 4,
    {{0, {0.13, 0.31, 0.17}, 2.0, 2.0}, {0, {-0.13, -0.31, -0.17}, 2.0, 2.0},
     {0, {0.37, -0.31, 0.67}, 2.0, 2.0}, {0, {0.63, 0.31, 0.33}, 2.0, 2.0}}},
  [PORT_BASE_M_PAIR] = {"base-centered monoclinic pair", PORT_BASE_MONOCLINIC, 1, 2,
    {{0, {0.21, 0.21, 0.34}, 1.0, 1.0}, {0, {-0.21, -0.21, -0.34}, 1.0, 1.0}}},
  [PORT_FCO_PAIR] = {"face-centered orthorhombic pair", PORT_FACES(3.25, 4.0, 5.0), 1, 2,
    {{0, {0.0, 0.0, 0.0}, 1.0, 1.0}, {0, {0.25, 0.25, 0.25}, 1.0, 1.0}}},
  [PORT_BCO_PAIR] = {"body-centered orthorhombic pair", PORT_BODY(2.5, 3.25, 4.0), 1, 2,
    {{0, {0.0, 0.0, 0.0}, 1.0, 1.0}, {0, {0.3, 0.3, 0.0}, 1.0, 1.0}}},
  [PORT_LAYER] = {"honeycomb layer", PORT_PRISM(4.6, 12.0), 1, 2,
    {{0, {1.0/3.0, 2.0/3.0, 0.5}, 2.5, 1.5}, {0, {2.0/3.0, 1.0/3.0, 0.5}, 1.5, 2.5}}},
  [PORT_MOLECULE] = {"bent molecule in a cube", PORT_BOX(15.0, 15.0, 15.0), 2, 3,
    {{0, {0.0, 0.0, 0.0}, 3.0, 3.0}, {1, {0.095, 0.0, 0.074}, 0.5, 0.5},
     {1, {-0.095, 0.0, 0.074}, 0.5, 0.5}}},
  /* No operation but the identity, and coordinates outside the cell */
  [PORT_GENERAL] = {"atoms at general positions", PORT_BOX(8.0, 8.0, 8.0), 2, 4,
    {{1, {0.03, 0.11, 0.17}, 1.0, 1.0}, {0, {0.29, 0.53, 0.41}, 2.0, 2.0},
     {0, {-0.38, 1.27, 0.71}, 2.0, 2.0}, {1, {2.44, -0.09, -1.36}, 1.0, 1.0}}},
  /* Most operations need a translation, as the atom is not at the origin. */
  [PORT_OFF_CENTRE] = {"cubic lattice off the origin", PORT_BOX(5.0, 5.0, 5.0), 1, 1,
    {{0, {0.1, 0.1, -0.7}, 1.0, 1.0}}},

  /* Cells that hold several primitive cells. The spins divide the atoms of
   * PORT_FCC_CELL and PORT_BCC_CELL into two kinds. */
  [PORT_ROCKSALT] = {"rock salt cube", PORT_BOX(10.0, 10.0, 10.0), 2, 8,
    {{0, {0.0, 0.0, 0.0}, 5.0, 5.0}, {0, {0.0, 0.5, 0.5}, 5.0, 5.0}, {0, {0.5, 0.0, 0.5}, 5.0, 5.0},
     {0, {0.5, 0.5, 0.0}, 5.0, 5.0}, {1, {0.5, 0.5, 0.5}, 3.0, 3.0}, {1, {0.5, 0.0, 0.0}, 3.0, 3.0},
     {1, {0.0, 0.5, 0.0}, 3.0, 3.0}, {1, {0.0, 0.0, 0.5}, 3.0, 3.0}}},
  [PORT_FCC_CELL] = {"face-centered cube", PORT_BOX(7.6, 7.6, 7.6), 1, 4,
    {{0, {0.0, 0.0, 0.0}, 2.0, 1.0}, {0, {0.0, 0.5, 0.5}, 1.0, 2.0}, {0, {0.5, 0.0, 0.5}, 1.0, 2.0},
     {0, {0.5, 0.5, 0.0}, 2.0, 1.0}}},
  [PORT_BCC_CELL] = {"body-centered cube", PORT_BOX(5.4, 5.4, 5.4), 1, 2,
    {{0, {0.0, 0.0, 0.0}, 5.0, 3.0}, {0, {0.5, 0.5, 0.5}, 5.0, 3.004}}},
  [PORT_SC_DOUBLE] = {"two cubes", PORT_BOX(5.0, 5.0, 10.0), 1, 2,
    {{0, {0.0, 0.0, 0.1}, 1.0, 1.0}, {0, {0.0, 0.0, 0.6}, 1.0, 1.0}}},
  [PORT_SC_OCTUPLE] = {"eight cubes", PORT_BOX(10.0, 10.0, 10.0), 1, 8,
    {{0, {0.0, 0.0, 0.0}, 1.0, 1.0}, {0, {0.0, 0.0, 0.5}, 1.0, 1.0}, {0, {0.0, 0.5, 0.0}, 1.0, 1.0},
     {0, {0.0, 0.5, 0.5}, 1.0, 1.0}, {0, {0.5, 0.0, 0.0}, 1.0, 1.0}, {0, {0.5, 0.0, 0.5}, 1.0, 1.0},
     {0, {0.5, 0.5, 0.0}, 1.0, 1.0}, {0, {0.5, 0.5, 0.5}, 1.0, 1.0}}},
  [PORT_HEX_TRIPLE] = {"three hexagonal cells",
    {{6.9, -4.6*PORT_SIN60, 0.0}, {0.0, 9.2*PORT_SIN60, 0.0}, {0.0, 0.0, 7.5}}, 1, 3,
    {{0, {0.0, 0.0, 0.0}, 1.0, 1.0}, {0, {1.0/3.0, 2.0/3.0, 0.0}, 1.0, 1.0},
     {0, {2.0/3.0, 1.0/3.0, 0.0}, 1.0, 1.0}}},
  [PORT_ST_TRIPLE] = {"three tetragonal cells", PORT_BOX(18.0, 6.0, 8.4), 2, 6,
    {{0, {0.0, 0.0, 0.0}, 1.0, 1.0}, {1, {0.0, 0.5, 0.5}, 2.0, 2.0}, {0, {1.0/3.0, 0.0, 0.0}, 1.0, 1.0},
     {1, {1.0/3.0, 0.5, 0.5}, 2.0, 2.0}, {0, {2.0/3.0, 0.0, 0.0}, 1.0, 1.0},
     {1, {2.0/3.0, 0.5, 0.5}, 2.0, 2.0}}},
  [PORT_SM_DOUBLE] = {"two monoclinic cells", {{7.5, 0.0, 0.0}, {-4.0, 11.2, 0.0}, {0.0, 0.0, 6.2}}, 1, 2,
    {{0, {0.2, 0.1, 0.0}, 1.0, 1.0}, {0, {0.2, 0.6, 0.0}, 1.0, 1.0}}},
  /* Half of the third vector joins the atoms within 1e-5 alone, and the ratio
   * of the volumes is not whole. */
  [PORT_NOISY_CELL] = {"two cells within the criterion", PORT_BOX(5.0, 5.0, 10.0), 1, 2,
    {{0, {0.0, 0.0, 0.1}, 1.0, 1.0}, {0, {0.0, 0.0, 0.599996}, 1.0, 1.0}}},
  /* The images of the atoms agree with them within the criterion alone, also
   * across the boundary of the cell. */
  [PORT_BOUNDARY] = {"pair at the boundary of the cell", PORT_BOX(15.0, 15.0, 15.0), 1, 2,
    {{0, {0.095, 0.5000001, 0.074}, 1.0, 1.0}, {0, {-0.095, 0.4999999, 0.0739999}, 1.0, 1.0}}},

  [PORT_NEARLY_CUBIC] = {"nearly cubic", {{5.0, 0.0002, 0.0}, {0.0, 5.0001, 0.0003}, {-0.0001, 0.0, 4.9998}},
    PORT_ORIGIN},
  [PORT_FEW_ATOMS] = {"fewer atoms than species", PORT_BOX(5.0, 6.0, 7.0), 3, 2,
    {{0, {0.0, 0.0, 0.0}, 1.0, 1.0}, {2, {0.5, 0.5, 0.5}, 1.0, 1.0}}}
};

/* The basis of a run as combinations of the lattice vectors, and whether it is
 * turned in space */
typedef struct { int Port_basis[3][3], Port_turned; } Port_setting;

#define PORT_USUAL_SETTINGS 5

static const Port_setting Port_settings[] = {
  {{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}, 0},
  {{{1, 0, 0}, {1, 1, 0}, {0, 1, 1}}, 0},
  {{{0, 1, 0}, {1, 0, 0}, {0, 0, 1}}, 1},          /* left-handed */
  {{{1, 1, 0}, {0, 1, -1}, {1, 0, 2}}, 1},
  {{{-1, 0, 1}, {0, 1, 1}, {0, 0, 1}}, 0},         /* left-handed */
  /* So oblique that the operations have large elements */
  {{{1, 0, 0}, {7, 1, 0}, {0, 7, 1}}, 0},
  {{{1, 0, 0}, {100, 1, 0}, {0, 100, 1}}, 0}
};

/* ---- arrays ----------------------------------------------------------------- */

/* An integer before a call, as Port_fill sets the other numbers: the unit does
 * not compute it, so that the elements that it leaves untouched show. */
#define PORT_KEPT (-7171)

#define PORT_OPERATIONS 48

static double **Port_table(int Port_m, int Port_n)
{
  double **Port_a;
  int Port_k;
  PORT_ROWS(Port_a, Port_m, Port_n);
  for (Port_k=0; Port_k<Port_m; Port_k++) Port_fill(Port_a[Port_k], Port_n);
  return Port_a;
}

static void Port_copy(double **Port_to, double **Port_from, int Port_m)
{
  int Port_k;
  for (Port_k=0; Port_k<Port_m; Port_k++) memcpy(Port_to[Port_k], Port_from[Port_k], sizeof(double)*3);
}

static double **Port_rows(const double Port_from[][3], int Port_m)
{
  double **Port_a = Port_table(Port_m, 3);
  int Port_k;
  for (Port_k=0; Port_k<Port_m; Port_k++) memcpy(Port_a[Port_k], Port_from[Port_k], sizeof(double)*3);
  return Port_a;
}

static void Port_show(const char *Port_label, double **Port_a, int Port_m, int Port_n)
{
  int Port_k;
  for (Port_k=0; Port_k<Port_m; Port_k++) {
    printf("%s %d", Port_label, Port_k);
    Port_d("", Port_a[Port_k], Port_n);
  }
}

static void Port_drop(double **Port_a, int Port_m)
{
  while (--Port_m >= 0) free(Port_a[Port_m]);
  free(Port_a);
}

/* A list of 3x3 integer matrices */
static int ***Port_matrices(int Port_count)
{
  int ***Port_a = malloc(sizeof(*Port_a)*Port_count), Port_k, Port_e;
  for (Port_k=0; Port_k<Port_count; Port_k++) {
    PORT_ROWS(Port_a[Port_k], 3, 3);
    for (Port_e=0; Port_e<9; Port_e++) Port_a[Port_k][Port_e/3][Port_e%3] = PORT_KEPT;
  }
  return Port_a;
}

static void Port_show_matrices(const char *Port_label, int ***Port_a, int Port_count)
{
  int *Port_flat = malloc(sizeof(int)*9*Port_count), Port_e;
  for (Port_e=0; Port_e<9*Port_count; Port_e++) Port_flat[Port_e] = Port_a[Port_e/9][Port_e/3%3][Port_e%3];
  Port_i(Port_label, Port_flat, 9*Port_count);
  free(Port_flat);
}

static void Port_drop_matrices(int ***Port_a, int Port_count)
{
  int Port_v;
  while (--Port_count >= 0) {
    for (Port_v=0; Port_v<3; Port_v++) free(Port_a[Port_count][Port_v]);
    free(Port_a[Port_count]);
  }
  free(Port_a);
}

/* ---- whole crystals --------------------------------------------------------- */

/* The cell, the atoms and the species of a crystal in the globals of the input */
static void Port_set_crystal(int Port_c, int Port_s)
{
  static const double Port_turn[3][3] = {
    {2.0/7.0, 3.0/7.0, 6.0/7.0}, {3.0/7.0, -6.0/7.0, 2.0/7.0}, {6.0/7.0, 2.0/7.0, -3.0/7.0}
  };
  const Port_crystal *Port_from = &Port_crystals[Port_c];
  const Port_setting *Port_to = &Port_settings[Port_s];
  double Port_cell[3][3];
  int Port_v, Port_x, Port_n;
  for (Port_v=0; Port_v<3; Port_v++)
    for (Port_x=0; Port_x<3; Port_x++) {
      const double *Port_a = Port_from->Port_cell[Port_v];
      Port_cell[Port_v][Port_x] = !Port_to->Port_turned ? Port_a[Port_x] :
        Port_a[0]*Port_turn[0][Port_x] + Port_a[1]*Port_turn[1][Port_x] + Port_a[2]*Port_turn[2][Port_x];
    }
  for (Port_v=0; Port_v<4; Port_v++) Port_fill(tv[Port_v], 4);
  for (Port_v=0; Port_v<3; Port_v++)
    for (Port_x=0; Port_x<3; Port_x++) {
      const int *Port_b = Port_to->Port_basis[Port_v];
      tv[Port_v+1][Port_x+1] = Port_b[0]*Port_cell[0][Port_x] + Port_b[1]*Port_cell[1][Port_x]
        + Port_b[2]*Port_cell[2][Port_x];
    }
  atomnum = Port_from->Port_sites;
  SpeciesNum = Port_from->Port_kinds;
  Gxyz = Port_table(atomnum+1, 4);
  WhatSpecies = malloc(sizeof(int)*(atomnum+1));
  InitN_USpin = malloc(sizeof(double)*(atomnum+1));
  InitN_DSpin = malloc(sizeof(double)*(atomnum+1));
  WhatSpecies[0] = PORT_KEPT;
  Port_fill(InitN_USpin, atomnum+1);
  Port_fill(InitN_DSpin, atomnum+1);
  for (Port_n=1; Port_n<=atomnum; Port_n++) {
    const double *Port_at = Port_from->Port_site[Port_n-1].Port_at;
    for (Port_x=0; Port_x<3; Port_x++)
      Gxyz[Port_n][Port_x+1] = Port_at[0]*Port_cell[0][Port_x] + Port_at[1]*Port_cell[1][Port_x]
        + Port_at[2]*Port_cell[2][Port_x];
    WhatSpecies[Port_n] = Port_from->Port_site[Port_n-1].Port_kind;
    InitN_USpin[Port_n] = Port_from->Port_site[Port_n-1].Port_up;
    InitN_DSpin[Port_n] = Port_from->Port_site[Port_n-1].Port_down;
  }
}

static void Port_drop_crystal(void)
{
  Port_drop(Gxyz, atomnum+1);
  free(WhatSpecies);
  free(InitN_USpin);
  free(InitN_DSpin);
}

/* The globals that hold the k points, before and after a call */
static void Port_clear_points(void)
{
  int Port_n;
  num_non_eq_kpt = PORT_KEPT;
  NE_KGrids1 = NE_KGrids2 = NE_KGrids3 = NULL;
  NE_T_k_op = NULL;
  for (Port_n=0; Port_n<PORT_RUNS(alloc_first); Port_n++) alloc_first[Port_n] = 1;
}

static void Port_show_points(void)
{
  Port_i("num_non_eq_kpt", &num_non_eq_kpt, 1);
  if (num_non_eq_kpt!=PORT_KEPT) {
    Port_d("NE_KGrids1", NE_KGrids1, num_non_eq_kpt);
    Port_d("NE_KGrids2", NE_KGrids2, num_non_eq_kpt);
    Port_d("NE_KGrids3", NE_KGrids3, num_non_eq_kpt);
    Port_i("NE_T_k_op", NE_T_k_op, num_non_eq_kpt);
    free(NE_KGrids1); free(NE_KGrids2); free(NE_KGrids3); free(NE_T_k_op);
  }
  else PORT_REQUIRE(NE_KGrids1==NULL && NE_KGrids2==NULL && NE_KGrids3==NULL && NE_T_k_op==NULL);
  Port_i("alloc_first", alloc_first, PORT_RUNS(alloc_first));
  printf("pi %a smallvalue %a\n", pi, smallvalue);
}

typedef struct { int Port_crystal, Port_setting, SpinP_switch, Port_knum[3]; double criterion_geo; } Port_run;

static void Port_generate(const Port_run *Port_runs, int Port_count)
{
  int Port_v;
  for ( ; Port_count>0; Port_count--, Port_runs++) {
    Port_set_crystal(Port_runs->Port_crystal, Port_runs->Port_setting);
    SpinP_switch = Port_runs->SpinP_switch;
    Criterion_MP_Special_Kpt = Port_runs->criterion_geo;
    Kspace_grid1 = Port_runs->Port_knum[0];
    Kspace_grid2 = Port_runs->Port_knum[1];
    Kspace_grid3 = Port_runs->Port_knum[2];
    Port_fill(&pi, 1);
    Port_fill(&smallvalue, 1);
    Port_clear_points();
    printf("\n==== %s, setting %d, SpinP_switch %d, mesh %d %d %d, criterion %a\n",
           Port_crystals[Port_runs->Port_crystal].Port_name, Port_runs->Port_setting, SpinP_switch,
           Kspace_grid1, Kspace_grid2, Kspace_grid3, Criterion_MP_Special_Kpt);
    Generating_MP_Special_Kpt(atomnum, SpeciesNum, tv, Gxyz, InitN_USpin, InitN_DSpin,
                              Criterion_MP_Special_Kpt, SpinP_switch, WhatSpecies,
                              Kspace_grid1, Kspace_grid2, Kspace_grid3);
    Port_show_points();
    for (Port_v=0; Port_v<4; Port_v++) Port_d("tv", tv[Port_v], 4);
    Port_show("Gxyz", Gxyz, atomnum+1, 4);
    Port_i("WhatSpecies", WhatSpecies, atomnum+1);
    Port_d("InitN_USpin", InitN_USpin, atomnum+1);
    Port_d("InitN_DSpin", InitN_DSpin, atomnum+1);
    Port_drop_crystal();
  }
}

static const int Port_meshes[][3] = {
  {4, 4, 4}, {2, 3, 4}, {3, 3, 3}, {2, 2, 2}, {2, 1, 3}, {1, 1, 1}, {3, 2, 2}
};

/* The first five settings of every lattice of one crystal system, with even,
 * odd and mixed meshes */
static const struct { const char *Port_name; int Port_first, Port_last; } Port_systems[] = {
  {"cubic", PORT_SC, PORT_FCC}, {"tetragonal", PORT_ST, PORT_BCT_FLAT},
  {"orthorhombic", PORT_SO, PORT_BASE_O}, {"hexagonal", PORT_HEX, PORT_RHOMB_WIDE},
  {"monoclinic", PORT_SM, PORT_BASE_M}, {"triclinic", PORT_TRI, PORT_TRI_WIDE}
};

static int Port_case_lattice(const char *Port_system)
{
  Port_run Port_r = {.criterion_geo = 1e-5};
  int Port_k = 0, Port_c, Port_s;
  while (strcmp(Port_systems[Port_k].Port_name, Port_system))
    if (++Port_k == PORT_RUNS(Port_systems)) return 0;
  for (Port_c=Port_systems[Port_k].Port_first; Port_c<=Port_systems[Port_k].Port_last; Port_c++)
    for (Port_s=0; Port_s<PORT_USUAL_SETTINGS; Port_s++) {
      Port_r.Port_crystal = Port_c;
      Port_r.Port_setting = Port_s;
      memcpy(Port_r.Port_knum, Port_meshes[(Port_c + Port_s)%PORT_RUNS(Port_meshes)],
             sizeof(Port_r.Port_knum));
      Port_generate(&Port_r, 1);
    }
  return 1;
}

/* Each lattice with the eight meshes of one or two points in each direction.
 * The parities decide the shift of the mesh, which the routine keeps or drops
 * by conditions of its own for each type of lattice. */
static void Port_case_parities(void)
{
  Port_run Port_r = {.criterion_geo = 1e-5};
  int Port_p;
  for (Port_r.Port_crystal=PORT_SC; Port_r.Port_crystal<PORT_LATTICES; Port_r.Port_crystal++)
    for (Port_p=0; Port_p<8; Port_p++) {
      Port_r.Port_knum[0] = 1 + (Port_p & 1);
      Port_r.Port_knum[1] = 1 + (Port_p>>1 & 1);
      Port_r.Port_knum[2] = 1 + (Port_p>>2 & 1);
      Port_generate(&Port_r, 1);
    }
}

static const Port_run Port_crystal_runs[] = {
  {PORT_DIAMOND, 0, 0, {4, 4, 4}, 1e-5}, {PORT_DIAMOND, 3, 0, {3, 3, 3}, 1e-5},
  {PORT_ZINCBLENDE, 0, 0, {4, 4, 4}, 1e-5}, {PORT_ZINCBLENDE, 2, 0, {2, 3, 2}, 1e-5},
  {PORT_HCP, 0, 0, {4, 4, 3}, 1e-5}, {PORT_WURTZITE, 4, 0, {3, 3, 2}, 1e-5},
  {PORT_RUTILE, 0, 0, {2, 2, 3}, 1e-5}, {PORT_POLAR, 0, 0, {3, 3, 3}, 1e-5},
  {PORT_QUARTZ, 0, 0, {3, 3, 3}, 1e-5}, {PORT_QUARTZ, 2, 0, {2, 2, 2}, 1e-5},
  {PORT_ARSENIC, 1, 0, {3, 3, 3}, 1e-5}, {PORT_ANATASE, 0, 0, {2, 2, 2}, 1e-5},
  {PORT_PHOSPHORUS, 2, 0, {3, 3, 2}, 1e-5}, {PORT_GLIDE, 0, 0, {2, 3, 3}, 1e-5},
  {PORT_BASE_M_PAIR, 3, 0, {2, 2, 2}, 1e-5}, {PORT_FCO_PAIR, 0, 0, {2, 2, 2}, 1e-5},
  {PORT_BCO_PAIR, 1, 0, {3, 3, 1}, 1e-5}, {PORT_LAYER, 0, 0, {6, 6, 1}, 1e-5},
  {PORT_MOLECULE, 0, 0, {1, 1, 1}, 1e-5}, {PORT_GENERAL, 0, 0, {3, 2, 2}, 1e-5},
  {PORT_OFF_CENTRE, 0, 0, {4, 4, 4}, 1e-5}
};

/* Collinear spins divide a species where they differ by more than the
 * criterion. For noncollinear ones every atom is a species of its own, and the
 * reversal of k is no symmetry. */
static const Port_run Port_spin_runs[] = {
  {PORT_FCC_CELL, 0, 1, {3, 3, 3}, 1e-5}, {PORT_BCC_CELL, 0, 1, {2, 2, 2}, 1e-5},
  {PORT_BCC_CELL, 0, 1, {2, 2, 2}, 1e-2}, {PORT_LAYER, 0, 1, {3, 3, 1}, 1e-5},
  {PORT_RUTILE, 0, 1, {2, 2, 2}, 1e-5}, {PORT_POLAR, 0, 1, {2, 2, 3}, 1e-5},
  {PORT_GENERAL, 2, 1, {2, 2, 1}, 1e-5}, {PORT_SC, 0, 3, {4, 4, 4}, 1e-5},
  {PORT_DIAMOND, 0, 3, {3, 3, 3}, 1e-5}, {PORT_ZINCBLENDE, 0, 3, {4, 4, 4}, 1e-5},
  {PORT_WURTZITE, 0, 3, {3, 3, 2}, 1e-5}, {PORT_POLAR, 0, 3, {2, 2, 2}, 1e-5},
  {PORT_QUARTZ, 0, 3, {2, 2, 2}, 1e-5}, {PORT_FCC_CELL, 0, 3, {2, 2, 2}, 1e-5},
  {PORT_GENERAL, 0, 3, {3, 3, 2}, 1e-5}, {PORT_BASE_M_PAIR, 0, 3, {2, 2, 2}, 1e-5}
};

static const Port_run Port_cell_runs[] = {
  {PORT_ROCKSALT, 0, 0, {2, 2, 2}, 1e-5}, {PORT_ROCKSALT, 3, 0, {1, 1, 1}, 1e-5},
  {PORT_FCC_CELL, 0, 0, {3, 3, 3}, 1e-5}, {PORT_BCC_CELL, 0, 0, {4, 4, 4}, 1e-5},
  {PORT_BCC_CELL, 2, 0, {2, 1, 2}, 1e-5}, {PORT_SC_DOUBLE, 0, 0, {4, 4, 2}, 1e-5},
  {PORT_SC_DOUBLE, 4, 0, {3, 3, 3}, 1e-5}, {PORT_SC_OCTUPLE, 0, 0, {2, 2, 2}, 1e-5},
  {PORT_HEX_TRIPLE, 0, 0, {2, 2, 3}, 1e-5}, {PORT_HEX_TRIPLE, 1, 0, {3, 3, 3}, 1e-5},
  {PORT_ST_TRIPLE, 0, 0, {1, 3, 2}, 1e-5}, {PORT_SM_DOUBLE, 0, 0, {2, 2, 2}, 1e-5},
  {PORT_SM_DOUBLE, 2, 0, {3, 1, 2}, 1e-5}, {PORT_NOISY_CELL, 0, 0, {2, 2, 2}, 1e-5}
};

/* With 0 no two numbers are equal and no operation is found. In the oblique
 * cells the rounding errors exceed 1e-13: the shift of the mesh is neither 0
 * nor 1/2, and more points stay distinct than the lists hold. */
static const Port_run Port_criterion_runs[] = {
  {PORT_NEARLY_CUBIC, 0, 0, {2, 2, 2}, 1e-5}, {PORT_NEARLY_CUBIC, 0, 0, {2, 2, 2}, 1e-4},
  {PORT_NEARLY_CUBIC, 0, 0, {2, 2, 2}, 1e-3}, {PORT_NOISY_CELL, 0, 0, {2, 2, 2}, 1e-6},
  {PORT_BOUNDARY, 0, 0, {2, 2, 2}, 1e-5}, {PORT_BOUNDARY, 2, 0, {3, 1, 1}, 1e-5},
  {PORT_SC, 5, 0, {3, 3, 3}, 1e-5}, {PORT_SO, 6, 0, {2, 2, 2}, 1e-5},
  {PORT_SC, 5, 0, {2, 2, 2}, 1e-13}, {PORT_SO, 6, 0, {2, 2, 2}, 1e-13},
  {PORT_TRI, 6, 0, {2, 1, 2}, 1e-13}, {PORT_SC, 0, 0, {2, 2, 2}, 1e-13},
  {PORT_SC, 0, 0, {2, 2, 2}, 0.0}, {PORT_DIAMOND, 0, 3, {2, 1, 2}, 0.0}
};

/* ---- one function after the other ------------------------------------------- */

static void Port_reciprocal(double **latt_vec, double **rec_latt_vec)
{
  int Port_e;
  Cal_Reciprocal_Vectors(latt_vec, rec_latt_vec);
  for (Port_e=0; Port_e<9; Port_e++)
    rec_latt_vec[Port_e/3][Port_e%3] = rec_latt_vec[Port_e/3][Port_e%3]/2.0/pi;
}

/* tv without its row 0 and its column 0 */
static void Port_take_cell(double **latt_vec)
{
  int Port_v;
  for (Port_v=0; Port_v<3; Port_v++) memcpy(latt_vec[Port_v], &tv[Port_v+1][1], sizeof(double)*3);
}

/* The cell and the atoms of the globals as MP_Special_Kpt takes them */
static void Port_read_in(double **Read_in_Lattice, double **Read_in_Atom_Pos, int *Read_in_Species)
{
  double **rlatt = Port_table(3, 3);
  int Port_kind, Port_n, Port_x, Port_k = 0;
  Port_take_cell(Read_in_Lattice);
  Port_reciprocal(Read_in_Lattice, rlatt);
  for (Port_kind=0; Port_kind<SpeciesNum; Port_kind++) {
    for (Port_n=1; Port_n<=atomnum; Port_n++) {
      if (WhatSpecies[Port_n]!=Port_kind) continue;
      for (Port_x=0; Port_x<3; Port_x++)
        Read_in_Atom_Pos[Port_k][Port_x] = Gxyz[Port_n][1]*rlatt[Port_x][0]
          + Gxyz[Port_n][2]*rlatt[Port_x][1] + Gxyz[Port_n][3]*rlatt[Port_x][2];
      Port_k++;
    }
    Read_in_Species[Port_kind] = Port_k;
  }
  Port_drop(rlatt, 3);
}

/* Bravais_Type or Finding_Bravais_Lattice_Type */
static int Port_find_type(const char *Port_name, int (*Port_routine)(double **, double *),
                          double **lattice_vector, double *cell_parameters)
{
  int bravais_type;
  Port_fill(cell_parameters, 6);
  bravais_type = Port_routine(lattice_vector, cell_parameters);
  printf("%s %d", Port_name, bravais_type);
  Port_d("", cell_parameters, 6);
  Port_show("lattice_vector", lattice_vector, 3, 3);
  return bravais_type;
}

/* Generate_MP_Special_Kpt with lists that are longer than the longest result by
 * one element */
static void Port_reduce(const int Port_knum[3], int ***sym_op, int op_num, int ***pureGsym, int pureG_num,
                        const double Port_shift[3])
{
  int Port_size = 8*Port_knum[0]*Port_knum[1]*Port_knum[2] + 1, kpt_num, Port_k;
  double **KGrids = Port_table(3, Port_size), shift[3];
  int *T_k_op = malloc(sizeof(int)*Port_size);
  for (Port_k=0; Port_k<Port_size; Port_k++) T_k_op[Port_k] = PORT_KEPT;
  memcpy(shift, Port_shift, sizeof(shift));
  kpt_num = Generate_MP_Special_Kpt(Port_knum[0], Port_knum[1], Port_knum[2], sym_op, op_num, pureGsym,
                                    pureG_num, shift, KGrids[0], KGrids[1], KGrids[2], T_k_op);
  printf("Generate_MP_Special_Kpt mesh %d %d %d op_num %d pureG_num %d returns %d\n",
         Port_knum[0], Port_knum[1], Port_knum[2], op_num, pureG_num, kpt_num);
  Port_d("shift", shift, 3);
  Port_show("KGrids", KGrids, 3, Port_size);
  Port_i("T_k_op", T_k_op, Port_size);
  Port_drop(KGrids, 3);
  free(T_k_op);
}

/* The way through MP_Special_Kpt. The mesh is reduced with all operations of
 * its lattice, whatever its shift is. */
static void Port_steps(int Port_c, int Port_s, const int Port_knum[3])
{
  double cell_parameters[6], pcell_parameters[6], shift[3];
  double **Read_in_Lattice = Port_table(3, 3), **lattice_vector = Port_table(3, 3);
  double **platt = Port_table(3, 3), **klatt = Port_table(3, 3), **rlatt = Port_table(3, 3);
  double **trans_op_vec = Port_table(PORT_OPERATIONS, 3), **Read_in_Atom_Pos, **atomic_position, **ptran_vec;
  int ***sym_op = Port_matrices(PORT_OPERATIONS), ***rsym_op = Port_matrices(PORT_OPERATIONS);
  int ***Gsym_op = Port_matrices(PORT_OPERATIONS), ***pureGsym = Port_matrices(PORT_OPERATIONS);
  int *Read_in_Species, bravais_type, pcell_brav, npcell = PORT_KEPT;
  int op_num, num_pure_pnt_op = PORT_KEPT, pureG_num, Port_e;
  printf("\n==== %s, setting %d, mesh %d %d %d\n", Port_crystals[Port_c].Port_name, Port_s,
         Port_knum[0], Port_knum[1], Port_knum[2]);
  pi = PI;
  smallvalue = 1e-5;
  Port_set_crystal(Port_c, Port_s);
  Read_in_Atom_Pos = Port_table(atomnum, 3);
  atomic_position = Port_table(atomnum+2, 3);
  ptran_vec = Port_table(atomnum+2, 3);
  Read_in_Species = malloc(sizeof(int)*SpeciesNum);
  Port_read_in(Read_in_Lattice, Read_in_Atom_Pos, Read_in_Species);
  Port_copy(lattice_vector, Read_in_Lattice, 3);
  Port_copy(atomic_position, Read_in_Atom_Pos, atomnum);

  bravais_type = Port_find_type("Finding_Bravais_Lattice_Type", Finding_Bravais_Lattice_Type, lattice_vector,
                                cell_parameters);
  Port_fill(pcell_parameters, 6);
  pcell_brav = Chk_Primitive_Cell(bravais_type, cell_parameters, Read_in_Lattice, atomic_position,
                                  Read_in_Species, atomnum, SpeciesNum, platt, ptran_vec,
                                  pcell_parameters, &npcell);
  printf("Chk_Primitive_Cell %d npcell %d", pcell_brav, npcell);
  Port_d("", pcell_parameters, 6);
  Port_d("cell_parameters", cell_parameters, 6);
  Port_show("platt", platt, 3, 3);
  Port_show("ptran_vec", ptran_vec, atomnum+2, 3);
  Port_show("atomic_position", atomic_position, atomnum+2, 3);
  Atomic_Coordinates_Transform(Read_in_Atom_Pos, atomic_position, atomnum, Read_in_Lattice, lattice_vector);
  Port_show("Atomic_Coordinates_Transform", atomic_position, atomnum+2, 3);

  op_num = Bravais_Lattice_Symmetry(bravais_type, sym_op);
  Get_Symmetry_Operation(sym_op, &op_num, atomic_position, Read_in_Species, atomnum, SpeciesNum,
                         &num_pure_pnt_op, trans_op_vec);
  printf("Get_Symmetry_Operation %d %d\n", op_num, num_pure_pnt_op);
  Port_show_matrices("sym_op", sym_op, PORT_OPERATIONS);
  Port_show("trans_op_vec", trans_op_vec, PORT_OPERATIONS, 3);
  Port_show("atomic_position", atomic_position, atomnum+2, 3);
  Symmetry_Operation_Transform(sym_op, rsym_op, op_num, lattice_vector, Read_in_Lattice);
  Port_show_matrices("rsym_op", rsym_op, PORT_OPERATIONS);
  Port_reciprocal(Read_in_Lattice, klatt);
  Port_show("klatt", klatt, 3, 3);
  Symmetry_Operation_Transform(rsym_op, Gsym_op, op_num, Read_in_Lattice, klatt);
  Port_show_matrices("Gsym_op", Gsym_op, PORT_OPERATIONS);

  for (Port_e=0; Port_e<9; Port_e++)
    rlatt[Port_e/3][Port_e%3] = klatt[Port_e/3][Port_e%3]/Port_knum[Port_e%3];
  bravais_type = Port_find_type("Finding_Bravais_Lattice_Type", Finding_Bravais_Lattice_Type, rlatt,
                                cell_parameters);
  pureG_num = Bravais_Lattice_Symmetry(bravais_type, sym_op);
  Symmetry_Operation_Transform(sym_op, pureGsym, pureG_num, rlatt, klatt);
  Port_show_matrices("pureGsym", pureGsym, PORT_OPERATIONS);
  for (Port_e=0; Port_e<3; Port_e++) shift[Port_e] = Port_knum[Port_e]%2==0 ? 0.5 : 0.0;
  Port_reduce(Port_knum, Gsym_op, op_num, pureGsym, pureG_num, shift);

  Port_show("Read_in_Lattice", Read_in_Lattice, 3, 3);
  Port_show("Read_in_Atom_Pos", Read_in_Atom_Pos, atomnum, 3);
  Port_i("Read_in_Species", Read_in_Species, SpeciesNum);
  Port_drop(Read_in_Lattice, 3); Port_drop(lattice_vector, 3); Port_drop(platt, 3); Port_drop(klatt, 3);
  Port_drop(rlatt, 3); Port_drop(trans_op_vec, PORT_OPERATIONS); Port_drop(Read_in_Atom_Pos, atomnum);
  Port_drop(atomic_position, atomnum+2); Port_drop(ptran_vec, atomnum+2);
  Port_drop_matrices(sym_op, PORT_OPERATIONS); Port_drop_matrices(rsym_op, PORT_OPERATIONS);
  Port_drop_matrices(Gsym_op, PORT_OPERATIONS); Port_drop_matrices(pureGsym, PORT_OPERATIONS);
  free(Read_in_Species);
  Port_drop_crystal();
}

static int Port_case_steps(const char *Port_part)
{
  int Port_c, Port_last;
  if (!strcmp(Port_part, "lattices")) { Port_c = 0; Port_last = PORT_LATTICES; }
  else if (!strcmp(Port_part, "crystals")) { Port_c = PORT_LATTICES; Port_last = PORT_CRYSTALS; }
  else return 0;
  for ( ; Port_c<Port_last; Port_c++)
    Port_steps(Port_c, Port_c%PORT_USUAL_SETTINGS, Port_meshes[Port_c%PORT_RUNS(Port_meshes)]);
  return 1;
}

/* ---- single functions ------------------------------------------------------- */

/* Bravais_Type, Chk_Shorter_Lattice_Vector and Finding_Bravais_Lattice_Type:
 * every lattice in every setting, cells that meet no description, and cells
 * whose volume is below the cube of the criterion */
static void Port_case_bravais(void)
{
  static const struct { int Port_type; double smallvalue, Port_cell[3][3]; } Port_cells[] = {
    /* right angles, with the lengths out of order */
    {15, 1e-5, PORT_BOX(8.0, 5.0, 6.5)}, {15, 1e-5, PORT_BOX(8.4, 6.0, 6.0)},
    /* three equal angles, and two equal ones in the wrong place */
    {15, 1e-5, {{3.0, 0.0, 5.0}, {-3.0, 6.0*PORT_SIN60, 10.0}, {-4.5, -9.0*PORT_SIN60, 15.0}}},
    {15, 1e-5, {{5.0, 0.0, 0.0}, {0.0, 6.0, 0.0}, {0.0, 2.0, 7.0}}},
    /* two right angles */
    {15, 1e-5, PORT_BASE(4.2, 3.0, 7.1)}, {15, 1e-5, {{7.5, 0.0, 0.0}, {2.0, 5.6, 0.0}, {0.0, 0.0, 6.2}}},
    {15, 1e-5, {{5.0, 0.0, 0.0}, {-2.0, 5.6, 0.0}, {0.0, 0.0, 6.2}}},
    /* two equal oblique angles, with three, two and no equal lengths */
    {15, 1e-5, {{3.0, 2.0, 4.0}, {-3.0, 2.0, 4.0}, {0.0, -2.0, 5.0}}},
    {15, 1e-5, {{4.1, 3.2, 0.0}, {4.1, -3.2, 0.0}, {2.3, 0.0, 6.9}}},
    {15, 1e-5, {{3.0, 0.0, 4.0}, {0.0, 6.0, 8.0}, {0.0, 0.0, 7.0}}},
    /* three different angles, with equal lengths and out of order */
    {15, 1e-5, {{5.0, 0.0, 0.0}, {3.0, 4.0, 0.0}, {1.4, 0.0, 4.8}}},
    {15, 1e-5, {{5.0, 0.0, 0.0}, {1.9, 0.4, 6.6}, {2.4, 5.5, 0.0}}},
    /* small cells, the second one left-handed */
    {1, 0.1, PORT_BOX(0.0625, 0.0625, 0.0625)},
    {1, 0.1, {{0.0, 0.0625, 0.0}, {0.0625, 0.0, 0.0}, {0.0, 0.0, 0.0625}}}
  };
  double **lattice_vector, **rlatt = Port_table(3, 3), cell_parameters[6];
  int Port_c, Port_s, bravais_type;
  pi = PI;
  smallvalue = 1e-5;
  for (Port_c=0; Port_c<PORT_LATTICES; Port_c++)
    for (Port_s=0; Port_s<PORT_RUNS(Port_settings); Port_s++) {
      printf("\n==== %s, setting %d\n", Port_crystals[Port_c].Port_name, Port_s);
      lattice_vector = Port_table(3, 3);
      Port_set_crystal(Port_c, Port_s);
      Port_take_cell(lattice_vector);
      Port_drop_crystal();
      Port_copy(rlatt, lattice_vector, 3);
      bravais_type = Port_find_type("Bravais_Type", Bravais_Type, rlatt, cell_parameters);
      /* In the first setting the obtuse triclinic cell alone meets no description. */
      PORT_REQUIRE(Port_s>0 || bravais_type==(Port_c==PORT_TRI_WIDE ? 15 : Port_types[Port_c]));
      Port_copy(rlatt, lattice_vector, 3);
      Chk_Shorter_Lattice_Vector(rlatt);
      Port_show("Chk_Shorter_Lattice_Vector", rlatt, 3, 3);
      if (Port_s==0 || Port_s==3) {
        bravais_type = Port_find_type("Finding_Bravais_Lattice_Type", Finding_Bravais_Lattice_Type,
                                      lattice_vector, cell_parameters);
        PORT_REQUIRE(bravais_type==Port_types[Port_c]);
      }
      printf("Cal_Cell_Volume %a\n", Cal_Cell_Volume(lattice_vector));
      Cal_Reciprocal_Vectors(lattice_vector, rlatt);
      Port_show("Cal_Reciprocal_Vectors", rlatt, 3, 3);
      Port_drop(lattice_vector, 3);
    }
  for (Port_c=0; Port_c<PORT_RUNS(Port_cells); Port_c++) {
    smallvalue = Port_cells[Port_c].smallvalue;
    lattice_vector = Port_rows(Port_cells[Port_c].Port_cell, 3);
    printf("\n==== cell %d, smallvalue %a\n", Port_c, smallvalue);
    bravais_type = Port_find_type("Bravais_Type", Bravais_Type, lattice_vector, cell_parameters);
    PORT_REQUIRE(bravais_type==Port_cells[Port_c].Port_type);
    Port_drop(lattice_vector, 3);
  }
  Port_drop(rlatt, 3);
}

#define PORT_IDENTITY {{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
#define PORT_INVERSION {{-1, 0, 0}, {0, -1, 0}, {0, 0, -1}}
#define PORT_ROTATION2 {{-1, 0, 0}, {0, -1, 0}, {0, 0, 1}}
#define PORT_ROTATION3 {{0, 1, 0}, {0, 0, 1}, {1, 0, 0}}
#define PORT_ROTATION4 {{0, 1, 0}, {-1, 0, 0}, {0, 0, 1}}
#define PORT_ROTATION6 {{1, 1, 0}, {-1, 0, 0}, {0, 0, 1}}
#define PORT_MIRROR {{-1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
#define PORT_OBLIQUE_MIRROR {{-1, 1, 0}, {0, 1, 0}, {0, 0, 1}}
#define PORT_EXCHANGE {{0, 1, 0}, {1, 0, 0}, {0, 0, 1}}

/* The operations of every type of lattice, of other sets of generators and in
 * other bases, and the matrix functions */
static void Port_case_operators(void)
{
  /* The last two sets generate infinite groups. The first of them exceeds 48
   * operations in the products with the powers of a generator, the second one
   * in the products that follow. The operation that exceeds 48 is stored before
   * the check. */
  enum { PORT_ROOM = PORT_OPERATIONS+2, PORT_GENERATORS = 5 };
  static const struct { int gen_num, Port_from[PORT_GENERATORS][3][3]; } Port_sets[] = {
    {0}, {1, {PORT_ROTATION6}}, {2, {PORT_ROTATION2, PORT_ROTATION3}},
    {5, {PORT_INVERSION, PORT_INVERSION, PORT_IDENTITY, PORT_ROTATION2, PORT_INVERSION}},
    {2, {PORT_MIRROR, PORT_EXCHANGE}}, {2, {PORT_EXCHANGE, PORT_OBLIQUE_MIRROR}},
    {4, {PORT_INVERSION, PORT_ROTATION3, PORT_ROTATION4, PORT_ROTATION6}},
    {2, {PORT_MIRROR, PORT_OBLIQUE_MIRROR}}
  };
  /* Crystals whose cells are the first and the second basis, and the type of
   * the lattice whose operations are taken in the first one */
  static const int Port_bases[][3] = {
    {PORT_FCC_CELL, PORT_FCC, 1}, {PORT_FCC, PORT_FCC_CELL, 3}, {PORT_BCC, PORT_BCC_CELL, 2},
    {PORT_BCC_CELL, PORT_BCC, 1}, {PORT_ST, PORT_TRI, 5}, {PORT_HEX, PORT_SO, 4}, {PORT_SO, PORT_SO, 16}
  };
  int ***symgen, ***symop, ***OutputSymop, Port_k, Port_e, gen_num, op_num, dim;
  double **In_Lattice, **Out_Lattice;
  for (Port_k=-1; Port_k<=16; Port_k++) {
    symop = Port_matrices(PORT_OPERATIONS);
    op_num = Bravais_Lattice_Symmetry(Port_k, symop);
    printf("Bravais_Lattice_Symmetry %d returns %d\n", Port_k, op_num);
    Port_show_matrices("symop", symop, PORT_OPERATIONS);
    Port_drop_matrices(symop, PORT_OPERATIONS);
  }
  for (Port_k=0; Port_k<PORT_RUNS(Port_sets); Port_k++) {
    gen_num = Port_sets[Port_k].gen_num;
    symgen = Port_matrices(PORT_GENERATORS);
    symop = Port_matrices(PORT_ROOM);
    for (Port_e=0; Port_e<9*gen_num; Port_e++)
      symgen[Port_e/9][Port_e/3%3][Port_e%3] = Port_sets[Port_k].Port_from[Port_e/9][Port_e/3%3][Port_e%3];
    op_num = Symmtry_Operator_Generation(symgen, gen_num, symop);
    printf("Symmtry_Operator_Generation set %d gen_num %d returns %d\n", Port_k, gen_num, op_num);
    Port_show_matrices("symgen", symgen, PORT_GENERATORS);
    Port_show_matrices("symop", symop, PORT_ROOM);
    Port_drop_matrices(symgen, PORT_GENERATORS);
    Port_drop_matrices(symop, PORT_ROOM);
  }

  pi = PI;
  smallvalue = 1e-5;
  for (Port_k=0; Port_k<PORT_RUNS(Port_bases); Port_k++) {
    const Port_crystal *Port_in = &Port_crystals[Port_bases[Port_k][0]];
    const Port_crystal *Port_out = &Port_crystals[Port_bases[Port_k][1]];
    symop = Port_matrices(PORT_OPERATIONS);
    OutputSymop = Port_matrices(PORT_OPERATIONS);
    In_Lattice = Port_rows(Port_in->Port_cell, 3);
    Out_Lattice = Port_rows(Port_out->Port_cell, 3);
    op_num = Bravais_Lattice_Symmetry(Port_bases[Port_k][2], symop);
    Symmetry_Operation_Transform(symop, OutputSymop, op_num, In_Lattice, Out_Lattice);
    printf("Symmetry_Operation_Transform of %d operations, from %s to %s\n", op_num, Port_in->Port_name,
           Port_out->Port_name);
    Port_show_matrices("OutputSymop", OutputSymop, PORT_OPERATIONS);
    Port_drop(In_Lattice, 3);
    Port_drop(Out_Lattice, 3);
    Port_drop_matrices(symop, PORT_OPERATIONS);
    Port_drop_matrices(OutputSymop, PORT_OPERATIONS);
  }

  symgen = Port_matrices(2);
  for (Port_e=0; Port_e<9; Port_e++) {
    symgen[0][Port_e/3][Port_e%3] = 3*Port_e - 11;
    symgen[1][Port_e/3][Port_e%3] = 7 - Port_e*Port_e;
  }
  for (dim=0; dim<=3; dim++) {
    symop = Port_matrices(5);
    Matrix_Copy22(symgen[0], symop[0], dim);
    Matrix_Copy23(symgen[1], dim, symop, 1);
    Matrix_Copy32(symop[2], dim, symgen, 1);
    Matrix_Productor(dim, symgen[0], symgen[1], symop[3]);
    printf("dim %d", dim);
    Port_show_matrices(" copies and product", symop, 5);
    printf("Matrix_Equal %d", Matrix_Equal(symgen[0], symop[0], dim));
    printf(" %d", Matrix_Equal(symop[1], symop[2], 3));
    printf(" %d\n", Matrix_Equal(symgen[0], symgen[1], dim));
    Port_drop_matrices(symop, 5);
  }
  for (Port_e=0; Port_e<9; Port_e++) {
    symop = Port_matrices(1);
    Matrix_Copy22(symgen[0], symop[0], 3);
    symop[0][Port_e/3][Port_e%3]++;
    printf("Matrix_Equal %d with a different element %d\n", Matrix_Equal(symgen[0], symop[0], 3), Port_e);
    Port_drop_matrices(symop, 1);
  }
  Port_drop_matrices(symgen, 2);
}

/* The order of the atoms, and every operation of a lattice applied to the atoms
 * of a crystal */
static void Port_case_atoms(void)
{
  static const double Port_numbers[] = {0.5, -0.25, 0.5, 0.0, -0.0, 3.0, -0.25, 0.125};
  /* Equal first coordinates, and equal second ones also where the first ones
   * differ, inside and at both ends of the ranges */
  static const double Port_positions[][3] = {
    {9.0, 8.0, 7.0}, {0.25, 0.5, 0.75}, {0.25, 0.5, 0.25}, {0.25, -0.5, 0.0}, {0.0, 0.5, 0.5},
    {0.0, 0.5, -0.5}, {0.5, 0.25, 0.0}, {0.25, 0.5, 0.5}, {0.5, 0.25, -0.125}, {-9.0, -8.0, -7.0}
  };
  static const int Port_ranges[][2] = {{0, 10}, {1, 9}, {1, 2}, {1, 4}, {4, 6}, {3, 9}, {6, 9}, {4, 8}};
  /* A crystal, and the type of its lattice */
  static const int Port_checks[][2] = {
    {PORT_OFF_CENTRE, 1}, {PORT_MOLECULE, 1}, {PORT_GENERAL, 1}, {PORT_ROCKSALT, 1}, {PORT_DIAMOND, 3},
    {PORT_WURTZITE, 4}, {PORT_QUARTZ, 4}, {PORT_RUTILE, 5}, {PORT_POLAR, 5}, {PORT_ANATASE, 6},
    {PORT_ARSENIC, 7}, {PORT_PHOSPHORUS, 11}
  };
  double xyz_value[PORT_RUNS(Port_numbers)], trans_vec[3];
  double **atomic_position, **Read_in_Lattice, **Read_in_Atom_Pos;
  int ordering[PORT_RUNS(Port_numbers)], tot_atom, Port_k, Port_e, op_num, *atom_species, ***sym_op;
  for (tot_atom=0; tot_atom<=PORT_RUNS(Port_numbers); tot_atom++) {
    memcpy(xyz_value, Port_numbers, sizeof(xyz_value));
    for (Port_k=0; Port_k<PORT_RUNS(ordering); Port_k++) ordering[Port_k] = 10 + Port_k;
    Ascend_Ordering(xyz_value, ordering, tot_atom);
    printf("Ascend_Ordering tot_atom %d\n", tot_atom);
    Port_d("xyz_value", xyz_value, PORT_RUNS(xyz_value));
    Port_i("ordering", ordering, PORT_RUNS(ordering));
  }
  for (Port_k=0; Port_k<PORT_RUNS(Port_ranges); Port_k++) {
    atomic_position = Port_rows(Port_positions, PORT_RUNS(Port_positions));
    Ordering_Atomic_Position(atomic_position, Port_ranges[Port_k][0], Port_ranges[Port_k][1]);
    printf("Ordering_Atomic_Position from %d to %d\n", Port_ranges[Port_k][0], Port_ranges[Port_k][1]);
    Port_show("atomic_position", atomic_position, PORT_RUNS(Port_positions), 3);
    Port_drop(atomic_position, PORT_RUNS(Port_positions));
  }

  pi = PI;
  smallvalue = 1e-5;
  for (Port_k=0; Port_k<PORT_RUNS(Port_checks); Port_k++) {
    printf("\n==== %s\n", Port_crystals[Port_checks[Port_k][0]].Port_name);
    Port_set_crystal(Port_checks[Port_k][0], 0);
    Read_in_Lattice = Port_table(3, 3);
    Read_in_Atom_Pos = Port_table(atomnum, 3);
    atomic_position = Port_table(atomnum+1, 3);
    atom_species = malloc(sizeof(int)*SpeciesNum);
    sym_op = Port_matrices(PORT_OPERATIONS);
    Port_read_in(Read_in_Lattice, Read_in_Atom_Pos, atom_species);
    op_num = Bravais_Lattice_Symmetry(Port_checks[Port_k][1], sym_op);
    for (Port_e=0; Port_e<op_num; Port_e++) {
      Port_copy(atomic_position, Read_in_Atom_Pos, atomnum);
      Port_fill(trans_vec, 3);
      printf("operation %d Chk_Pure_Point_Group_Op %d", Port_e,
             Chk_Pure_Point_Group_Op(sym_op[Port_e], atomic_position, atom_species, atomnum, SpeciesNum,
                                     trans_vec));
      Port_d(" trans_vec", trans_vec, 3);
      Port_show("atomic_position", atomic_position, atomnum+1, 3);
    }
    Port_drop(Read_in_Lattice, 3);
    Port_drop(Read_in_Atom_Pos, atomnum);
    Port_drop(atomic_position, atomnum+1);
    Port_drop_matrices(sym_op, PORT_OPERATIONS);
    free(atom_species);
    Port_drop_crystal();
  }
}

/* Generate_MP_Special_Kpt with the operations of two types of lattices in one
 * basis. 0 stands for no operation: without the first ones the images of the
 * points fill the lists to the last element or exceed them, and without the
 * second ones there is no point. */
static void Port_case_mesh(void)
{
  static const int Port_pairs[][2] = {
    {1, 1}, {3, 3}, {5, 14}, {8, 1}, {1, 8}, {14, 14}, {0, 14}, {0, 8}, {0, 5}, {0, 1}, {1, 0}
  };
  static const int Port_sizes[][3] = {{1, 1, 1}, {2, 1, 1}, {1, 3, 2}, {2, 2, 2}};
  static const double Port_shifts[][3] = {
    {0.0, 0.0, 0.0}, {0.5, 0.5, 0.5}, {0.1, 0.25, 0.4}, {1.75, -0.5, 0.0}
  };
  int Port_p, Port_m, Port_s, ***sym_op, ***pureGsym, op_num, pureG_num;
  smallvalue = 1e-5;
  for (Port_p=0; Port_p<PORT_RUNS(Port_pairs); Port_p++) {
    const int *Port_pair = Port_pairs[Port_p];
    sym_op = Port_matrices(PORT_OPERATIONS);
    pureGsym = Port_matrices(PORT_OPERATIONS);
    op_num = Port_pair[0]>0 ? Bravais_Lattice_Symmetry(Port_pair[0], sym_op) : 0;
    pureG_num = Port_pair[1]>0 ? Bravais_Lattice_Symmetry(Port_pair[1], pureGsym) : 0;
    for (Port_m=0; Port_m<PORT_RUNS(Port_sizes); Port_m++)
      for (Port_s=0; Port_s<PORT_RUNS(Port_shifts); Port_s++)
        Port_reduce(Port_sizes[Port_m], sym_op, op_num, pureGsym, pureG_num, Port_shifts[Port_s]);
    Port_drop_matrices(sym_op, PORT_OPERATIONS);
    Port_drop_matrices(pureGsym, PORT_OPERATIONS);
  }
}

/* MP_Special_Kpt with both values of inversion_flag. With fewer atoms than
 * species it returns after a message. */
static void Port_case_special(void)
{
  static const int Port_given[] = {PORT_ZINCBLENDE, PORT_DIAMOND, PORT_QUARTZ, PORT_FEW_ATOMS};
  static const Port_run Port_few = {PORT_FEW_ATOMS, 0, 0, {2, 2, 2}, 1e-5};
  double **Read_in_Lattice, **Read_in_Atom_Pos;
  int Port_k, inversion_flag, *Read_in_Species;
  for (Port_k=0; Port_k<PORT_RUNS(Port_given); Port_k++)
    for (inversion_flag=0; inversion_flag<=1; inversion_flag++) {
      printf("\n==== %s, inversion_flag %d\n", Port_crystals[Port_given[Port_k]].Port_name, inversion_flag);
      pi = PI;
      smallvalue = 1e-5;
      Port_set_crystal(Port_given[Port_k], 0);
      Read_in_Lattice = Port_table(3, 3);
      Read_in_Atom_Pos = Port_table(atomnum, 3);
      Read_in_Species = malloc(sizeof(int)*SpeciesNum);
      Port_read_in(Read_in_Lattice, Read_in_Atom_Pos, Read_in_Species);
      Port_clear_points();
      MP_Special_Kpt(atomnum, SpeciesNum, Read_in_Lattice, Read_in_Atom_Pos, inversion_flag, 3, 4, 2,
                     Read_in_Species);
      Port_show_points();
      Port_show("Read_in_Lattice", Read_in_Lattice, 3, 3);
      Port_show("Read_in_Atom_Pos", Read_in_Atom_Pos, atomnum, 3);
      Port_i("Read_in_Species", Read_in_Species, SpeciesNum);
      Port_drop(Read_in_Lattice, 3);
      Port_drop(Read_in_Atom_Pos, atomnum);
      free(Read_in_Species);
      Port_drop_crystal();
    }
  Port_generate(&Port_few, 1);
}

int Port_kpoints_case(const char *Port_name, int argc, char **argv)
{
  if (!strcmp(Port_name, "kpt-lattice") && argc > 3) return Port_case_lattice(argv[3]);
  if (!strcmp(Port_name, "kpt-steps") && argc > 3) return Port_case_steps(argv[3]);
  if (!strcmp(Port_name, "kpt-crystals")) Port_generate(Port_crystal_runs, PORT_RUNS(Port_crystal_runs));
  else if (!strcmp(Port_name, "kpt-spins")) Port_generate(Port_spin_runs, PORT_RUNS(Port_spin_runs));
  else if (!strcmp(Port_name, "kpt-cells")) Port_generate(Port_cell_runs, PORT_RUNS(Port_cell_runs));
  else if (!strcmp(Port_name, "kpt-criteria"))
    Port_generate(Port_criterion_runs, PORT_RUNS(Port_criterion_runs));
  else if (!strcmp(Port_name, "kpt-bravais")) Port_case_bravais();
  else if (!strcmp(Port_name, "kpt-operators")) Port_case_operators();
  else if (!strcmp(Port_name, "kpt-atoms")) Port_case_atoms();
  else if (!strcmp(Port_name, "kpt-mesh")) Port_case_mesh();
  else if (!strcmp(Port_name, "kpt-special")) Port_case_special();
  else if (!strcmp(Port_name, "kpt-parities")) Port_case_parities();
  else return 0;
  return 1;
}
