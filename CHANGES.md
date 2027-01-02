# Changes from upstream

## 2027-01-02

The collinear and noncollinear transport solvers now share the transmission calculation and the MPI gather. The noncollinear entry supplies its spinor matrices as a single channel. An unused slot in the energy distribution carries index -1. Both solvers keep its MPI barrier and skip the array access. The original broadcast order and the local value at energy index zero are unchanged.

The collinear and noncollinear occupation writers share file setup and orbital labels. A failed open on the host now skips formatting and closing the missing stream. All ranks still complete the occupation transfers and release their storage. Each writer keeps its output buffer alive through the close.

The symmetric eigensolver backs up and restores the active one-based square on each retry. It leaves the unused row and column zero untouched. This also covers callers that do not initialize padding and replaces the earlier initialization specific to restart files.

The two Householder routines share the symmetric rank-two update and retain their separate summation orders. They initialize the saved vector entries for skipped reflections. The private QR routine sets the two missing neighbors of the initial tridiagonal matrix to zero instead of copying uninitialized storage. Subsequent shifted solves restore just the three active diagonals.

The default Hubbard occupation path and the two optional versions share the projection, spin rotation, mixing, effective potential and MPI transfer code. The default path clears the potential before dispatch. The older versions retain their own initialization and selection rules, including the two diagnostic exits of the second variant. The generator checks the three original sets of operations before connecting them to the shared routines. In the optional noncollinear diagnostic path, ranks with no atoms now join MPI finalization without printing an extra diagnostic. Previously these ranks could enter a reduction after the other ranks had already begun finalizing.

The CPU force and stress paths share density buffers, orbital derivatives and the potential on each atom's grid. The generator checks the inlined derivative in `Force.c` against `Get_dOrbitals_work` before using that entry. The two paths keep their own constraint tests, accumulations and OpenMP synchronization. The stress code calls the existing spin-orbit, overlap and two-center routines. Potential mixing uses the same inverse as the exchange-correlation grid.

The XC callers fetch the transverse density and potential pointers only for the noncollinear modes that use them. This avoids reading beyond a two-plane table. The two interpolation passes share the 27-point stencil and keep separate first-use flags. The CWF energy decomposition bounds the two unused sums by the allocated row length and retains the original output loops.

The cube writers share the grid selection, filename construction and partial density calculation. Text orbital writers keep the buffering of the caller's stream across fields. The original installs a local buffer after the title and leaves it attached beyond its lifetime. This could overwrite earlier fields in noncollinear CWF files.

The two optimized-orbital exporters share one implementation that preserves the three file synchronization calls of the default path. Both binary grid writers share a rank-ordered merge and retain the parts if the destination cannot be opened. The bulk-orbital writer assembles the complex grid only on the root that receives the reduced data. An error opening a LUMO file still reports the original diagnostic and skips the invalid close of a null stream.

The six noncollinear CWF comparisons that previously differed now match the original files byte for byte. A separate comparison found that leaving the stream buffer in place reproduced the same reference bytes for all four fields of a two-site example. The original buffer lifetime remains undefined. NBO and NHO cube discrepancies for CH and H2 remain open.

The CPU eigensolvers share their reflector kernels, block-cyclic index calculations, tridiagonal partitioning and column transfers. The two-stage drivers now share the forward and reverse transformations and keep their real and complex interfaces. The port checks the output bounds of packed eigenvector sections, reserves both reduction entries for narrow bands and stops before an order-one complex ELPA1 call could use a second reflector slot outside its array.

Both API archive targets now use the Rust source library with the Python entry point confined to the extension. The PIC archive and extension request position-independent code. The API example uses the inherited compiler settings and emits the Fortran module from [its public declarations](include/openmx_api_f08.f90). The Fortran filename adapter shares the allocation and size checks of the translated Fortran routines.

The cluster overlap and Hamiltonian builders now share their real matrix distribution. The overlap uses the path that always fills the local block. The noncollinear cluster and band builders share `trans_indices_n_to_n2`. The alternate cluster Hamiltonian keeps the incoming elements that its exchange does not overwrite. The built version still clears the destination first. Each builder releases its send and receive tables in the original order.

## 2027-01-01

In `Calc_DM_Cluster_collinear_LNO`, the port uses the same atom ownership check when storing the density matrices of either spin. In the multi-rank spin exchange, the original advances the packed index on every rank and then transforms and stores rows even on ranks without a local destination. The [connector](tools/source_graph/connect_program.py) reuses the first spin's guarded loop. Every rank still advances through the complete buffer in the original order.

`RestartFileDFT.Inverse` now initializes the unused row and column zero of its one-based matrix. The eigensolver backs up these elements along with the numerical block. The translation preserves the entries at indices 1 through `n+1` and their evaluation order. The comparison driver supplies zeroed storage for this case in both builds.

The Krylov solver now follows the SSE2 arithmetic order of the CPU makefile. The translation shares products, workspace allocation and projections between serial and threaded functions. The original entry points retain their parameters. The threaded functions retain their own eigensolver selection and distribution of work. The [connector](tools/source_graph/Krylov_openmp.py) checks the generated operations before substituting the shared functions.

## 2026-12-31

The [regression runner](skills/openmx-rs-verify/SKILL.md) gained four comparisons. A third observer on `MD_pac` checks the [stress inputs and steepest-descent geometry updates](skills/openmx-rs-verify/SKILL.md#compare-stress-and-geometry-optimization) of derived CPU cases. A separately instrumented OpenMX build reports the [original lines and branches reached](skills/openmx-rs-verify/SKILL.md#measure-the-original-lines-reached-by-a-batch) by compared batches, for the C units and for the Fortran units of ELPA. `remaining` combines the records of several batches and ranks the units by the lines that are still unreached. Probes stop after the first real entry of `Force`, `Stress`, `Total_Energy`, `truncation` or `Set_OLP_Kin` and compare their [record streams for one, two and four workers](skills/openmx-rs-verify/SKILL.md#compare-openmp-routines-with-several-team-sizes). Both [BoltzTraP converters](skills/openmx-rs-verify/SKILL.md#compare-the-boltztrap-converters) run against the original Bash scripts on the shipped band outputs and on variants for each optional branch. A traced replay of each script lists the command rows it executed. With `--original-steps` a [paired run](skills/openmx-rs-verify/SKILL.md#compare-stress-and-geometry-optimization) compares every geometry step that OpenMX completes, for any optimizer.

In three regions the original `Stress` and `Total_Energy` leave the loop index `i` shared among their workers. The port runs these five loops one worker at a time. The team comparison therefore uses a second original build whose only change is a critical section around the same loops. It records the outcome of the unmodified original with more than one worker separately.

A batch now runs the original and the Rust program of each case at the same time. A case with a saved original observation still checks that observation before it starts the Rust program.

With `--ranks`, the [batch comparison](skills/openmx-rs-verify/SKILL.md#run-and-inspect-a-pair) starts both programs with several MPI processes. `--launcher` names the command that starts them. Each rank writes its own streams. The comparison pairs the streams of the same rank and checks that the ranks together own every atom once at each MD step. The coverage measurement replays such a batch with the same number of ranks.

The new [function-level comparison](skills/openmx-rs-verify/SKILL.md#compare-function-level-cases) runs the one-process cases of `tests/Port_unit_harness.c` against the original objects and against the Rust library. It compares the exit status, both streams and every written file of each case and can measure the original lines that the matched cases reach. One group of cases calls the exchange-correlation functions, the interpolations of radial tables, the special functions, the coordinates and the basis orbitals. Another calls the transport units: the Green's functions of the leads and of the central region, the integration path, the eigenchannels, the matrices and grids of the leads and the checks of the input. A third solves dense eigenvalue problems with every solver that the cluster and band units call, including the arguments that LAPACK refuses. A fourth calls every function of the generator of special k-points for the 14 Bravais types and for crystals with fractional translations, several primitive cells or spin.

Three further comparisons need no tolerance. The [program comparison](skills/openmx-rs-verify/SKILL.md#compare-stand-alone-programs) runs tools with their own `main` function on prepared files, with 158 cases for `DosMain`, `cohp`, `OpticalConductivityMain` and `jx`. The [declaration comparison](skills/openmx-rs-verify/SKILL.md#compare-declarations-with-the-original-headers) lets the C compiler check the variables, functions, types, structures and constants of every translated unit against the original headers. The [comparison of written files](skills/openmx-rs-verify/SKILL.md#compare-every-written-file) runs both programs on complete inputs with one repeatable clock and cleared memory. It requires every file and output stream to be equal byte for byte. Its inputs can continue from the restart or lead files of earlier runs. They can also be generated from the examples of OpenMX, shortened or with one changed keyword or block each, and an input that OpenMX refuses must stop both programs in the same way. Further copies of an input each find one file of their run closed, so that both programs report the file that they cannot open. The modes that the command line selects, such as `-runtest` and `-forcetest`, are compared in the same way with a few examples in each of their folders. A pair can also hold the eleven CPU source units that no makefile rule builds, and an input then selects one of them or one of seven built units that nothing calls. This replaces the numerical comparison of four of these units.

The original program is now built with `-fno-builtin-sin -fno-builtin-cos`. Four noncollinear band units request `-O2` in a pragma, so GCC merged their sine and cosine calls into `sincos` even at `-O0`. With glibc 2.28, 552 of 800,000 test values differed in the last bit between `sincos` and the separate calls, and none differed with the options. The Rust program is unchanged.

The inventory now records `work/MX_TRAP.sh`, `work/MX_TRAP2.sh` and their copies under `work/work4.0` as checked against OpenMX. The [build notes](BUILD.md#boltztrap-converters) describe the 22 compared cases and the traced command rows.

It also records 90 units compared [by function-level cases and by program cases](BUILD.md#functions-and-stand-alone-programs), with the original lines that remain unreached and the reason for each.

The [declaration comparison](BUILD.md#declarations) covers 19 original headers and `mimic_sse.c`. The record lists the declared names that no unit of the release uses.

## 2026-12-30

`FermiFunc` now processes all three entries per requested orbital in the supplied arrays, preserving the original order of repeated matches. The noncollinear entry shares the occupation filter and skips its spin test. The program connector routes calls with two scalar addresses to `port_FermiFunc_scalar`, which bounds the same calculation to the one available element and skips the unused midpoint read. The public five-argument ABI and its parameter names remain unchanged.

The band DOS connector identifies its 17 OpenMP blocks by the original pragma and typed statement positions. It checks the order and loop strides against the generated Rust blocks. This allows statement numbers to change with the compiler environment.

The [CPU comparison suite](skills/openmx-rs-verify/SKILL.md#compare-five-cpu-cases) now checks molecular, spin-polarized and periodic calculations together. The source probes compare common functions and DFT-D3 tables in separate executables and share the Rust build. Both workflows keep individual results and report batch failures.

The progress tool now writes the source counts and percentages directly into a Markdown table in the README. The inventory remains the single source for all figures.

The [local ELPA comparison](skills/openmx-rs-verify/SKILL.md#check-local-elpa-routines) now runs the existing grid and Householder probes together. The fixed-size kernel selector checks its index range. Library probes and observed program builds select artifacts reported by the current Cargo invocation.

The porting tools now use the pinned Port2Rust library for binary64 comparisons, source counts and connector scheduling. The observer grammar, original input checks, translation rules and status decisions remain here.

The [paired comparison workflow](skills/openmx-rs-verify/SKILL.md#build-and-compare-in-one-allocation) now runs both builds and a batch in one allocation and records their elapsed times. It supports concurrent builds, a dedicated Cargo target and explicit reuse of checked OpenMX artifacts. Each invocation links the current Rust binary and compares its observations again.

Each generator connector can start as soon as its inputs are ready. The tool receipt now distinguishes changes in source mappings from review status updates.

The [planner](skills/openmx-rs-plan/SKILL.md) accepts several upstream paths in one request. It scans dependencies once and combines the generation requests, preserving each input's provenance. The [regression runner](skills/openmx-rs-verify/SKILL.md) can compare independent cases concurrently in a compute allocation. Each executable still runs with one MPI process and one thread.

The conversion tools share the C2Rust release and patch settings. The [generation check](tools/source_graph/generator_toolchain/README.md) identifies differences confined to unused scope label numbers and still requires byte equality.

## 2026-12-29

The C to Rust workflow now identifies frontend and connector options and diagnostic files for each planned translation. A regression command exercises the translator's complex arithmetic rules with the existing C99 fixture and Rust helpers.

The porting tools now trace source dependencies, check the jx header output, compare observed SCF calculations and update all inventory mappings of a reviewed unit together. Both test observers use the same snapshot file helper. Four bundled guides document the workflow.

The kSpin targets now use the shared Rust translation of `Inputtools.c`. The two upstream input readers differ only in comments and whitespace. The kSpin helper driver can exercise both originals and the shared reader independently of the numerical routines.

This source review draft adapts OpenMX 4.0 with the 4.0.1 CPU patch. The port translates C, Fortran and selected utility programs into Rust, reorganizes the executable entry points as Cargo targets, and uses Rust build scripts to configure external numerical libraries.

The source mapping is in [SOURCES.tsv](SOURCES.tsv). The C API header is an unchanged upstream file. The Fortran interface provides declarations for the Rust implementation. The test files contain additional driver code. The build utility translates the targets and rules of the upstream `source/makefile` to Cargo. The reference used during translation differs from the official CPU release in one block of compiler and linker settings and comments. The remainder of the file is byte-identical, including the target and dependency lists. The official release supplies the checksum recorded in [SOURCES.tsv](SOURCES.tsv).

The translated program and supporting libraries are modified works. The dates above identify this revision of the source draft. The review also restored attribution, clarified version statements, and updated documentation and comments. This revision does not change numerical operations or target selection.

## Conversion tools in this revision

This draft includes the existing OpenMX conversion rules and parser sources. The C2Rust patch adapts version 0.22.1 to expose declaration information and preserve source scopes. The tool preparation and regeneration commands now read explicit locations, upstream checksums and a minimal set of translation inputs. The identifier scanner shares the implementation of type and generic parameter parsing. The comment formatter uses a portable library location in the zero_fermi build example and a common description for translated source variants. The Rust program and its tests are unchanged from the earlier source review draft.

## Additional attribution

This revision identifies the package containing the original source checker, the ELPA1 version, the Elk routines corresponding to the Bessel functions and the source distributions examined for exchange, correlation and dispersion. [NOTICE.md](NOTICE.md) distinguishes those comparisons from confirmed source versions. The revision retains the upstream notices, numerical tables and executable code.

## Compute allocations

Tool preparation and regeneration now recognize PBS jobs whose node file lists the current host. Slurm jobs still require a job step. The new tests cover missing scheduler metadata, unavailable node files and host mismatches.

## Project license

On 2026-12-29, the project adopted [GNU GPL version 3 only](LICENSE) (`GPL-3.0-only`) for the work as a whole and for its original contributions. The existing [third-party notices](NOTICE.md) and the license terms of the individual components remain in effect.
