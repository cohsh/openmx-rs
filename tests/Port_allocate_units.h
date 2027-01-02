/* Include after Port_hubbard_units.h and Port_orbital_units.h in the
 * ordinary unit driver. Register Port_allocate_units() as "allocate-arrays".
 * The allocator record compares the actual sizes and release order on
 * both links. Only entries assigned by the CPU routine are inspected.
 * All selector arms and the fall-through are intended to run in this
 * single case. Check the original counters for partial lines as well. */
#ifndef PORT_ALLOCATE_UNITS_H
#define PORT_ALLOCATE_UNITS_H

static void Port_allocate_call(int selector)
{
  printf("Allocate_Arrays(%d)\n", selector);
  Allocate_Arrays(selector);
}

static void Port_allocate_begin(int selector)
{
  PORT_REQUIRE(!Port_recording && !Port_clean_memory && Port_queue_len<0);
  Port_record_start();
  Port_allocate_call(selector);
  PORT_REQUIRE(Port_taken>0 && Port_held==Port_taken);
}

/* Replaced blocks must already have been released by Allocate_Arrays.
 * Check the recorded slots because malloc may recycle addresses.
 * Release the remaining allocations without entering the SCF teardown. */
static void Port_allocate_finish(int replaced)
{
  PORT_REQUIRE(Port_taken>replaced && Port_held==Port_taken-replaced);
  for (int k=0; k<replaced; k++) PORT_REQUIRE(Port_blocks[k]==NULL);
  for (int k=Port_taken-1; k>=replaced; k--) {
    PORT_REQUIRE(Port_blocks[k]!=NULL);
    free(Port_blocks[k]);
  }
  Port_record_stop();
}

static void Port_allocate_ints(const int *row, int n, int value)
{
  for (int i=0; i<n; i++) PORT_REQUIRE(row[i]==value);
}

static void Port_allocate_zeros(const double *row, int n)
{
  for (int i=0; i<n; i++) PORT_REQUIRE(row[i]==0.0 && !signbit(row[i]));
}

static void Port_allocate_species(void)
{
  /* Keep the fixture's live s and s,p rows across the independent check
   * of selector 0. Later selectors require the parsed basis counts. */
  static int highest[PORT_ATOMS];
  Port_orbital_basis(2, Port_rank, Port_nproc, 0);
  int **basis = Spe_Num_Basis;
  char **names = SpeName;
  PORT_REQUIRE(SpeciesNum==2 && atomnum==2);
  List_YOUSO[18] = SpeciesNum;
  Port_allocate_begin(0);
  for (int s=0; s<SpeciesNum; s++) {
    PORT_REQUIRE(Spe_AtomicMass[s]==-1.0 && Spe_OpenCore_flag[s]==0);
    Port_allocate_ints(Spe_Num_Basis[s], Supported_MaxL+1, 0);
    Port_allocate_ints(Spe_Num_CBasis[s], Supported_MaxL+1, 0);
  }
  Port_allocate_finish(0);
  SpeName = names;
  Spe_Num_Basis = Spe_Num_CBasis = basis;
  Spe_MaxL_Basis = highest;
  for (int s=0; s<SpeciesNum; s++) {
    PORT_REQUIRE(basis[s][0]==1 && basis[s][1]==s);
    highest[s] = basis[s][1];
  }
}

static void Port_allocate_coordinates(void)
{
  for (int i=0; i<atomnum+4; i++) {
    Port_allocate_zeros(Gxyz[i], YOUSO26);
    for (int t=0; t<=M_GDIIS_HISTORY; t++) {
      Port_allocate_zeros(GxyzHistoryIn[t][i], 4);
      Port_allocate_zeros(GxyzHistoryR[t][i], 4);
    }
  }
  for (int i=0; i<=atomnum; i++) Port_allocate_ints(atom_Fixed_XYZ[i]+1, 3, 0);
  Port_allocate_zeros(InitN_USpin, atomnum+1);
  Port_allocate_zeros(InitN_DSpin, atomnum+1);
  Port_allocate_ints(F_G2M, atomnum+1, -1);
  Port_allocate_ints(S_G2M, atomnum+1, -1);
  Port_allocate_zeros(time_per_atom+1, atomnum);
  if (SpinP_switch==3) {
    double *angles[] = {Angle0_Spin, Angle1_Spin, InitAngle0_Spin, InitAngle1_Spin,
                        Angle0_Orbital, Angle1_Orbital, InitAngle0_Orbital, InitAngle1_Orbital, OrbitalMoment};
    for (int j=0; j<PORT_RUNS(angles); j++) Port_allocate_zeros(angles[j], atomnum+1);
    Port_allocate_ints(Constraint_SpinAngle+1, atomnum, 0);
    Port_allocate_ints(Constraint_OrbitalAngle+1, atomnum, 0);
  }
}

static void Port_allocate_atoms(void)
{
  /* The first two solver codes reach the allocation predicates at C185
   * only by direct call. Input_std rejects them before any solver runs.
   * Isolate each cause of the interaction storage at C227. */
  static const struct {
    int solver, order_n, md, hub_type, cwf, interaction;
    Port_hub_case fields;
  } profiles[] = {
    {.solver=1, .order_n=1},
    {.solver=6, .order_n=1},
    {.solver=5, .order_n=1, .md=4},
    {.solver=8, .order_n=1, .md=5},
    {.solver=11, .order_n=1, .md=6},
    {.solver=2, .md=18, .cwf=1},
    {.solver=2, .fields={.spin=3}},
    {.solver=2, .interaction=1, .hub_type=1, .fields={.spin=1, .hub=1}},
    {.solver=2, .interaction=1, .hub_type=2, .fields={.spin=3, .hub=1}},
    {.solver=2, .interaction=1, .fields={.spin=3, .occupation=2, .constraint=2}},
    {.solver=2, .interaction=1, .fields={.spin=3, .occupation=2, .zs=1}},
    {.solver=2, .interaction=1, .fields={.spin=3, .occupation=2, .zo=1, .so=1}}
  };
  M_GDIIS_HISTORY = 2;
  Extrapolated_Charge_History = 3;
  for (int p=0; p<PORT_RUNS(profiles); p++) {
    Port_hub_select(profiles[p].fields);
    Solver = profiles[p].solver;
    MD_switch = profiles[p].md;
    Hub_Type = profiles[p].hub_type;
    LNO_flag = LNOs_Num_predefined_flag = Solver==11;
    CWF_Calc = profiles[p].cwf;
    orderN_FNAN = orderN_SNAN = NULL;
    Hessian = InvHessian = NULL;
    Hub_U_Basis = Hund_J_Basis = NULL;
    Nonzero_UJ = NULL;
    OrbPol_flag = NULL;
    InitMagneticMoment = NULL;
    LNO_Num = LNOs_Num_predefined = NULL;
    printf("atom profile %d solver %d\n", p, Solver);
    Port_allocate_begin(1);
    Port_allocate_coordinates();
    PORT_REQUIRE((orderN_FNAN!=NULL)==profiles[p].order_n && (orderN_SNAN!=NULL)==profiles[p].order_n);
    if (profiles[p].order_n) {
      int k = 0;
      while (k<Port_taken && Port_blocks[k]!=time_per_atom) k++;
      PORT_REQUIRE(k+2<Port_taken && orderN_FNAN==Port_blocks[k+1] && orderN_SNAN==Port_blocks[k+2]);
    }
    PORT_REQUIRE((Hub_U_Basis!=NULL)==profiles[p].interaction && (OrbPol_flag!=NULL)==profiles[p].interaction);
    PORT_REQUIRE((Hund_J_Basis!=NULL)==(Hub_Type==2) && (Nonzero_UJ!=NULL)==(Hub_Type==2));
    PORT_REQUIRE((InitMagneticMoment!=NULL)==(Constraint_NCS_switch==2));
    PORT_REQUIRE((LNO_Num!=NULL)==LNO_flag && (LNOs_Num_predefined!=NULL)==LNO_flag);
    if (MD_switch) {
      int n = 3*atomnum + (MD_switch==18 ? 11 : 2);
      double **rows = MD_switch==5 ? InvHessian : Hessian;
      PORT_REQUIRE(rows && !(InvHessian && Hessian));
      for (int i=0; i<n; i++) Port_allocate_zeros(rows[i], n);
    }
    if (CWF_Calc) {
      Port_allocate_ints(CWF_Num_predefined, SpeciesNum, 1);
      for (int s=0; s<SpeciesNum; s++)
        for (int l=0; l<=Spe_MaxL_Basis[s]; l++)
          Port_allocate_ints(CWF_Guiding_AO[s][l], Spe_Num_Basis[s][l], 0);
    }
    Port_allocate_finish(0);
  }
  Port_hub_select((Port_hub_case){0});
}

static void Port_allocate_poles(int n, dcomplex *z, dcomplex *r, int *method)
{
  Port_allocate_ints(method, n, 0);
  for (int i=0; i<n; i++)
    PORT_REQUIRE(z[i].r==0 && z[i].i==0 && r[i].r==0 && r[i].i==0);
}

static void Port_allocate_solvers(void)
{
  static const int solvers[] = {2,9,10,11};
  POLES = ON2_Npoles = EGAC_Npoles = 2;
  Ngrid_NormK = List_YOUSO[15] = 4;
  for (int k=0; k<PORT_RUNS(solvers); k++) {
    Solver = solvers[k];
    FNAN_DCLNO = SNAN_DCLNO = NULL;
    Port_i("solver", &Solver, 1);
    Port_allocate_begin(2);
    PORT_REQUIRE((FNAN_DCLNO!=NULL)==(Solver==11) && (SNAN_DCLNO!=NULL)==(Solver==11));
    /* zp, Ep and Rp are only allocated. The final 200 EGAC slots are
     * also outside the initialization loop at C429. */
    if (Solver==9) {
      Port_allocate_poles(ON2_Npoles+2, ON2_zp, ON2_Rp, ON2_method);
      Port_allocate_poles(ON2_Npoles+2, ON2_zp_f, ON2_Rp_f, ON2_method_f);
    }
    if (Solver==10) {
      Port_allocate_poles(EGAC_Npoles+2, EGAC_zp, EGAC_Rp, EGAC_method);
      Port_allocate_poles(EGAC_Npoles+2, EGAC_zp_f, EGAC_Rp_f, EGAC_method_f);
    }
    Port_allocate_finish(0);
  }
}

static void Port_allocate_twice(int selector, int flag)
{
  /* Keep every dimension and the decomposition flag fixed across the
   * pair. The original frees the first tree using the current shape. */
  init_alloc_first();
  PORT_REQUIRE(alloc_first[flag]==1);
  printf("replacement flag %d decomposition %d\n", flag, Energy_Decomposition_flag);
  Port_allocate_begin(selector);
  const int first = Port_taken;
  PORT_REQUIRE(alloc_first[flag]==0);
  Port_allocate_call(selector);
  PORT_REQUIRE(alloc_first[flag]==0 && Port_taken==2*first);
  Port_allocate_finish(first);
}

static void Port_allocate_radial(void)
{
  List_YOUSO[21] = List_YOUSO[22] = 4;
  List_YOUSO[19] = 3;
  List_YOUSO[24] = List_YOUSO[25] = List_YOUSO[34] = List_YOUSO[35] = 1;
  Port_allocate_begin(6);
  for (int s=0; s<SpeciesNum; s++) {
    Port_allocate_zeros(Spe_PAO_XV[s], List_YOUSO[21]);
    Port_allocate_zeros(Spe_PAO_RV[s], List_YOUSO[21]);
    Port_allocate_zeros(Spe_Atomic_Den[s], List_YOUSO[21]+2);
    Port_allocate_zeros(Spe_Atomic_Den2[s], List_YOUSO[21]+2);
  }
  Port_allocate_finish(0);
  for (int mode=0; mode<4; mode++) {
    SO_switch = mode&1;
    ProExpn_VNA = mode>>1;
    printf("SO %d ProExpn_VNA %d\n", SO_switch, ProExpn_VNA);
    Port_allocate_begin(7);
    for (int s=0; s<SpeciesNum; s++) {
      Port_allocate_zeros(Spe_VPS_XV[s], List_YOUSO[22]);
      Port_allocate_zeros(Spe_VPS_RV[s], List_YOUSO[22]);
      Port_allocate_zeros(Spe_Vna[s], List_YOUSO[22]);
      Port_allocate_zeros(Spe_VH_Atom[s], List_YOUSO[22]+2);
      Port_allocate_zeros(Spe_Atomic_PCC[s], List_YOUSO[22]+2);
      Port_allocate_ints(Spe_VPS_List[s], List_YOUSO[19], 0);
      for (int so=0; so<=SO_switch; so++) {
        Port_allocate_zeros(Spe_VNLE[so][s], List_YOUSO[19]);
        for (int j=0; j<List_YOUSO[19]; j++)
          Port_allocate_zeros(Spe_VNL[so][s][j], List_YOUSO[22]);
      }
      if (ProExpn_VNA) {
        for (int l=0; l<=List_YOUSO[35]; l++)
          for (int j=0; j<List_YOUSO[34]; j++)
            Port_allocate_zeros(Projector_VNA[s][l][j], List_YOUSO[22]);
        /* Both angular orders at C754. Only check the row pointers. */
        for (int j=0; j<=Spe_MaxL_Basis[s]; j++)
          for (int l=0; l<=Spe_MaxL_Basis[s]; l++)
            PORT_REQUIRE(Spe_ProductRF_Bessel[s][j][0][l][0][0]!=NULL);
      }
    }
    Port_allocate_finish(0);
  }
}

static void Port_allocate_wannier(void)
{
  Wannier_Num_Kinds_Projectors = 2;
  Wannier_Func_Num = 3;
  PORT_REQUIRE(alloc_first[24]==1 && alloc_first[25]==1);
  Port_allocate_begin(8);
  PORT_REQUIRE(alloc_first[24]==0);
  for (int i=0; i<Wannier_Num_Kinds_Projectors; i++) {
    Port_allocate_zeros(Wannier_Euler_Rotation_Angle[i], 3);
    /* The reader supplies these counts between selectors 8 and 9. */
    Wannier_Num_Pro[i] = i+1;
  }
  Port_allocate_call(9);
  PORT_REQUIRE(alloc_first[25]==0);
  for (int i=0; i<Wannier_Num_Kinds_Projectors; i++)
    Port_allocate_ints(Wannier_Select_Matrix[i], Wannier_Num_Pro[i], -1);
  Port_allocate_finish(0);
}

static void Port_allocate_units(void)
{
  Init_List_YOUSO();
  init_alloc_first();
  Num_Procs = Port_nproc;
  Port_allocate_species();
  Port_allocate_atoms();
  Port_allocate_solvers();
  Max_FSNAN = Max_TGN_EH0 = 2;
  ScaleSize = 1.5;
  Port_allocate_twice(3, 8);
  for (int flag=0; flag<=1; flag++) {
    Energy_Decomposition_flag = flag;
    Port_allocate_twice(4, 32);
  }
  MO_Nkpoint = 1;
  Port_allocate_begin(5);
  PORT_REQUIRE(Port_taken==3 && MO_kpoint[1]==Port_blocks[2]);
  Port_allocate_finish(0);
  Port_allocate_radial();
  Port_allocate_wannier();
  num_AtGr = Num_NBO_FCenter = NAO_Nkpoint = COHP_num_pairs = LNAO_num = LNBO_num = 1;
  for (int selector=10; selector<=14; selector++) {
    Port_allocate_begin(selector);
    if (selector==10) PORT_REQUIRE(Port_taken==3 && Temp_AtGr==Port_blocks[2]);
    if (selector==11) {
      Port_allocate_ints(rlmax_EC_NAO, atomnum+1, 0);
      Port_allocate_ints(rlmax_EC2_NAO, atomnum+1, 0);
      Port_allocate_ints(EKC_core_size_NAO, atomnum+1, 0);
    }
    if (selector==12) PORT_REQUIRE(Port_taken==5 && COHP_CellB3==Port_blocks[4]);
    if (selector==13) PORT_REQUIRE(Port_taken==1 && LNAO_Atoms==Port_blocks[0]);
    if (selector==14) PORT_REQUIRE(Port_taken==2 && LNBO_Atoms[0]==Port_blocks[1]);
    Port_allocate_finish(0);
  }
  /* With Ng1=3, compare the recorded requests for 27, 729, 729 and 3
   * doubles. The unmatched selector must leave all four owners intact. */
  Ng1_Rec_Coulomb = 3;
  Port_allocate_begin(15);
  for (int pass=0; pass<2; pass++) {
    if (pass) Port_allocate_call(16);
    PORT_REQUIRE(Port_taken==4 && SVals_Coulomb==Port_blocks[0] && SVecs_U_Coulomb==Port_blocks[1]);
    PORT_REQUIRE(SVecs_V_Coulomb==Port_blocks[2] && qgrid_Rec_Coulomb==Port_blocks[3]);
  }
  Port_allocate_finish(0);
}

#endif
