/* Test entry for the same objects as the CLI. The original main disables
 * Dos_Histgram, and its projections read an element that nothing sets. The ATM
 * routines decrement their input pointers, so give each of them a live element
 * before the first tetrahedron vertex. */
#include <stdio.h>
#include <stdlib.h>

void OrderE0(double *, int);
void OrderE(double *, double *, int);
void ATM_Dos(double *, double *, double *);
void ATM_Spectrum(double *, double *, double *, double *);
char *Delete_path_extension(char *, char *);
void Dos_Histgram(char *, int, int, int, int, int, double *****, int,
                  double, double, int, int);
void input_file_eg(char *, int *, int *, int *, double *, double *, int *, int *,
                   int *, int [3], int *, int **, int *, int **, int *, int *,
                   int ***, int ***, double *, double **, double **, double ******);
void input_file_ev(char *, int, int, int, int [3], int, int, int, int, int *, int *,
                   double ********, double);
void input_main(int, int [3], int, int *, int *, double *, int *, int **);
void DosDC_Gaussian(char *, int, int, double, int, double, double, int, int, int *, int *);

/* The arguments that every projection takes after its mesh, listed once: types
 * for the declarations and values for the calls. */
#define PROJECTED(ARG) \
    ARG(int, SpinP_switch), ARG(double *****, ko), ARG(double *******, ev), ARG(int, neg), \
    ARG(double, emin), ARG(double, emax), ARG(int, iemin), ARG(int, iemax), ARG(int, atomnum), \
    ARG(int *, WhatSpecies), ARG(int *, Spe_Total_CNO), ARG(int, MaxL), \
    ARG(int **, Spe_Num_CBasis), ARG(int **, Spe_Num_Relation)
#define TYPE(type, name) type
#define VALUE(type, name) name
typedef void Gaussian_projection(int, int *, char *, int, double, int, int, int, PROJECTED(TYPE));
Gaussian_projection Spectra_Gaussian, SpectraDC_Gaussian;
void Spectra_Tetrahedron(int, int *, char *, int, int, int, int, PROJECTED(TYPE));
void Spectra_NEGF(int, int *, char *, char *, int, PROJECTED(TYPE));

/* Every projection adds Doss[spin][0] of its own stack to the integral without
 * setting it. Leave zeros below the caller, the initial value in the Rust port.
 * The area covers the 1 MiB buffer and the arrays in the frame of a projection.
 * The next call after this one must be the projection itself. */
static __attribute__((noinline)) void clear_stack(void)
{
    volatile char area[2 << 20];
    for (size_t i = 0; i < sizeof area; ++i) area[i] = 0;
}

/* Read the files and the answers like main and use the comparison's mesh size.
 * The mode-5 readers fill EigenE, Msize1 and PDOS, leaving the band arguments
 * untouched, so supply those arguments here. A base name for the output selects
 * every mode with the histogram and the projections. Without it, accept only
 * the mode-5 calls that write no projection file. */
static int port_files(char *file_eg, char *file_ev, int Dos_N, char *basename)
{
    int mode, NonCol, n = 0, SpinP_switch, atomnum, SpeciesNum, Max_tnoA, MaxL;
    int iemin = 1, iemax = 1, Kgrid[3] = {1, 1, 1};
    int *WhatSpecies, *Spe_Total_CNO, **Spe_Num_CBasis, **Spe_Num_Relation;
    double emin, emax, ChemP, *Angle0_Spin = NULL, *Angle1_Spin = NULL;
    double *****ko = NULL, *******ev = NULL;
    int method, todo = 0, pdos_n = -1, *pdos_atoms = NULL;
    double gaussian = 0;
    char derived[500];
    const int every = basename != NULL;

    input_file_eg(file_eg, &mode, &NonCol, &n, &emin, &emax, &iemin, &iemax,
                  &SpinP_switch, Kgrid, &atomnum, &WhatSpecies, &SpeciesNum, &Spe_Total_CNO,
                  &Max_tnoA, &MaxL, &Spe_Num_CBasis, &Spe_Num_Relation, &ChemP,
                  &Angle0_Spin, &Angle1_Spin, &ko);
    if (!every && (mode != 5 || NonCol != 0)) return 4;
    if (Dos_N < 2 || SpinP_switch < 0 || SpinP_switch > 1) return 4;
    input_file_ev(file_ev, mode, NonCol, Max_tnoA, Kgrid, SpinP_switch, iemin, iemax,
                  atomnum, WhatSpecies, Spe_Total_CNO, &ev, ChemP);
    if (!every && !(basename = Delete_path_extension(file_eg, derived))) return 5;
    input_main(mode, Kgrid, atomnum, &method, &todo, &gaussian, &pdos_n, &pdos_atoms);
    if (method == 2 && !(gaussian > 0)) return 6;
    const int neg = iemax - iemin + 1;
    if (todo == 1 && mode == 5) {
        DosDC_Gaussian(basename, atomnum, Dos_N, gaussian, SpinP_switch, emin, emax,
                       iemin, iemax, WhatSpecies, Spe_Total_CNO);
    } else if (todo == 1 && method == 3) {
        Dos_Histgram(basename, Dos_N, Kgrid[0], Kgrid[1], Kgrid[2], SpinP_switch, ko, neg,
                     emin, emax, iemin, iemax);
    } else if (todo == 2 && (every || pdos_n == 0)) {
        clear_stack();
        if (method == 1)
            Spectra_Tetrahedron(pdos_n, pdos_atoms, basename, Dos_N,
                                Kgrid[0], Kgrid[1], Kgrid[2], PROJECTED(VALUE));
        else if (method == 2)
            (mode == 5 ? SpectraDC_Gaussian : Spectra_Gaussian)(
                pdos_n, pdos_atoms, basename, Dos_N, gaussian,
                Kgrid[0], Kgrid[1], Kgrid[2], PROJECTED(VALUE));
        else if (method == 4) /* The file holds the energy mesh, as in main. */
            Spectra_NEGF(pdos_n, pdos_atoms, basename, mode == 6 ? "NEGF" : "Gaussian", neg,
                         PROJECTED(VALUE));
        else
            return 7;
    } else {
        return 7;
    }
    return 0;
}

int __wrap_main(int argc, char **argv)
{
    if (argc == 4 || argc == 5)
        return port_files(argv[1], argv[2], atoi(argv[3]), argc == 5 ? argv[4] : NULL);
    if (argc == 1) {
        double energies[] = {3, 1, 0, 2};
        double vertices[] = {-10, 3, 1, 0, 2};
        double weights[] = {-20, 7, 3, 1, 5};
        OrderE0(energies, 4);
        OrderE(vertices + 1, weights + 1, 4);
        for (int i = 0; i < 4; ++i)
            printf("vertex %a %a %a\n", energies[i], vertices[i+1], weights[i+1]);
        for (int i = -1; i <= 7; ++i) {
            /* Equality at any vertex leaves both destinations untouched. */
            double e = 0.5 * i, dos = -11, spectrum = -22;
            ATM_Dos(vertices + 1, &e, &dos);
            ATM_Spectrum(vertices + 1, weights + 1, &e, &spectrum);
            printf("at %a %a %a\n", e, dos, spectrum);
        }
        return 0;
    }
    if (argc != 3) return 2;
    char path[] = "directory/", base[500];
    if (Delete_path_extension(path, base) != NULL || base[0]) return 3;
    double bands[] = {-2, -0.5, 0, 0.5, 2};
    double *k = bands, **j = &k, ***i = &j, ****spin = &i;
    double ****EIGEN[] = {spin, spin};
    Dos_Histgram(argv[2], 5, 1, 1, 1, atoi(argv[1]), EIGEN, 5, -1, 1, 1, 5);
    return 0;
}
