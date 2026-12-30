# Changes from upstream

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
