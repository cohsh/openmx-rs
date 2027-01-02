# Regenerating translated OpenMX units

The translated Rust files and their conversion rules are maintained together. Building the Rust program uses the files in the source tree directly. Generation is a separate maintenance operation.

For an unsupported C construct or an unexplained difference, follow the [C to Rust workflow](../../skills/openmx-rs-regenerate/SKILL.md). The [translation examples](../../skills/openmx-rs-regenerate/references/translation-rules.md) connect each stage to the relevant rules and regression tests.

The plan covers 26 targets and 372 distinct Rust files. The C frontend handles 375 translation requests for 371 files because four kSpin files each use two preprocessing configurations. The jx connector produces one additional file directly from a header. The plan covers part of the port. Other files include handwritten code, support modules, Fortran translations and tests. A matching plan by itself gives no assurance of equivalent output or numerical agreement.

## Inspect the plan

From the package root, use Python 3.12 or later with assertions enabled.

```sh
python3 -IB tools/source_graph/regenerate.py --list
```

The 376 rows give the group, target, unit, input path and Rust path. The plan checks every pair against [SOURCES.tsv](../../SOURCES.tsv). [program-order.txt](program-order.txt) supplies the order of the 247 main program units. The first definition of a shared global determines ownership. Keep this order when changing a connector.

Selecting `Inputtools_kSpin` selects the program unit `Inputtools`. Both kSpin configurations use the same Rust reader. Check the standalone reader against both originals with the [verification guide](../../skills/openmx-rs-verify/SKILL.md).

Selecting `jx_total_mem` runs the entire jx connector, including its eight C inputs. The connector reads `source/jx_total_mem.h` and writes `runtime/jx/jx_total_mem.rs`. This output participates in comparison and updates. Its row in `summary.json` records the input path in the `header` field. There is no raw frontend record for this row.

## Prepare the inputs

1. Prepare a separate, unmodified reference tree from the two CPU archives listed in [BUILD.md](../../BUILD.md). Apply the indicated upstream patch. Keep the source directory free of generated files and symbolic links. Set `OPENMX_REFERENCE` to the absolute directory containing `source` and `DFT_DATA19`.
2. Run `python3 -IB tools/source_graph/regenerate.py --verify-inputs`. The check covers 481 files, including headers, declarations and the original CPU makefile used by regression builds. It checks the mapped source inputs only. Build the original executable in a separate directory using the upstream instructions. The symbol table must be intact.
3. Prepare the [conversion tools](generator_toolchain/README.md). Keep the source tree and both private work directories on separate, non-overlapping paths. Use a personal filesystem and a private parent directory with mode `0700`. The working paths, tool receipt, translation copies, preprocessed inputs, compiler diagnostics, metadata, diffs and generation reports are local artifacts.

## Compare and update

Run generation in a Slurm job step or on a PBS compute node. Under PBS, the scheduler must set `PBS_JOBID` and supply a readable `PBS_NODEFILE` listing the current host. The allocation check is an operational safeguard. It does not authenticate the environment or grant access. Use the same toolchain, original executable and reference tree for each comparison. Set `OUTPUT_PARENT` to an existing owner-only directory outside the checkout, the original and `OPENMX_RUNS`. Use an unused output path for each command. Select the worker count to fit the allocation.

```sh
python3 -IB tools/source_graph/regenerate.py "$OUTPUT_PARENT/one" Force --workers 1
python3 -IB tools/source_graph/regenerate.py "$OUTPUT_PARENT/full" all
```

The frontend and connectors share the `--workers` limit. Each connector starts as soon as its own frontend requests have finished, including both kSpin variants where required. The comparison still follows the plan order.

The default operation compares files byte for byte. An unsuccessful connector or any difference makes this check fail. Inspect `summary.json` and `diff` in the chosen output directory. The intermediate files in `raw` and `connected` can contain absolute paths and upstream source. Keep these directories outside the package.

When a change is intentional, update the conversion rule first. Use `--write` only with a clean source tree and an independent recovery copy. A group can produce multiple files. The writer checks all requested connectors and destinations before replacing individual files. A disk error or interruption can still leave a partially updated group. Repeat the comparison without `--write` in a fresh output directory, inspect the changed sources, and repeat the build and independent numerical checks in [BUILD.md](../../BUILD.md). Keep local build details and the complete output directory out of any distribution.

## Statement numbering

System headers can change the frontend's numeric statement IDs. For units with fixed scope references, [statement_numbers.py](statement_numbers.py) uses the construct governed by a specific parallel directive or a compound at a checked source line. The connector shifts the statement keys, child references and Rust labels by the same amount. The region and lexical checks still require the specified operations and nesting. The output uses the frontend's own IDs. The connection record stores the offset when the two numberings differ.

## Distributed matrix builders

Use `port_plan.py` to include the provider of a shared operation when selecting a consumer. The [matrix connector](cluster_matrices.py) checks the translated operations before sharing them. `Hamiltonian_Cluster_Hs` also assembles the real overlap matrix. The two equal world arguments select the unconditional store of `Overlap_Cluster_Ss`.

The four built noncollinear units and the optional `Hamiltonian_NC_Hs2` use the index map in `Hamiltonian_Cluster_NC_Hs2`. The declaration comparison checks the parameters of that definition against each original. The optional unit delegates its entire exchange and skips the destination clear. The [variant observer](../../tests/Port_source_variants_observer.c) fills the destination with distinct real and imaginary sentinels before calling it.

## Wannier mesh operations

Selecting either `Generate_Wannier` or `CWF2W90` regenerates both program units. After restoring the OpenMP regions and statement scopes, [wannier_providers.py](wannier_providers.py) checks the two versions of each mesh operation against the CPU translation and compares their declarations and referenced storage. The two spellings of the Bohr radius must denote the same constant.

`Generate_Wannier` owns the shell search, ordering, weight calculation and Wigner–Seitz vector construction. The weight and vector routines retain their original entry points. Only the private `CWF2W90` callers pass an error counter. The connector checks the order of the counter update relative to the error return or MPI finalization.

## Krylov products

Select `Krylov` and `mimic_sse` together. For the x86-64 CPU target, the frontend reads the seven prototypes from the pinned `mimic_sse.h` with a two-double vector type. This keeps unrelated MMX declarations out of the translation. The separate prototype unit still selects `nosse`.

The connector checks the generated operations, replaces repeated row products and records the checksum of [the shared Rust implementation](../../runtime/source/port_krylov.rs). A changed operation or implementation requires a new review of the indices, bounds, accumulation order and stores. Repeat the generation comparison and the [whole-file checks](../../skills/openmx-rs-verify/SKILL.md#compare-every-written-file) on the Krylov examples before accepting the change.

## Tests

Use the prepared reference tree and a private temporary directory in the computation environment. The following command verifies source hashes and progress figures and runs the Python tests for both the porting tools and the translator. These include original identifiers, conditional branches, OpenMP regions, source positions and the generation plan. The tool preparation step also runs the parser crate tests.

```sh
TMPDIR="$OPENMX_RUNS/tmp" python3 -IB tools/regression.py check-tools
```

## Implementation notes

- [regenerate.py](regenerate.py) owns the generation plan. [port_input.py](port_input.py) runs the frontend. [unit_connection.py](unit_connection.py) contains shared rules for names, scopes, symbols and module linkage.
- [source_text.py](source_text.py) and [identifier_audit.py](../identifier_audit.py) provide the text and declaration checks. OpenMP reconstruction modules are selected by unit name. Separate modules restore scopes for four units.
- [kSpin-objects.json](kSpin-objects.json) pins eight intermediate Rust object texts before merging the plain and SIGMAEK conditions. These are source checksums. They do not encode computed observables. Updating a pin requires reviewing the two generated versions and the conditional layout.
- [identifier-auxiliaries.json](identifier-auxiliaries.json) lists the permitted kSpin helper and system names. External function names come from the symbol table of the supplied OpenMX executable. A binary digest identifies that local file but cannot establish how it was built.
- The source-specific rules incorporate OpenMX material. See [NOTICE.md](../../NOTICE.md) for attribution, the C2Rust patch terms and the review status.

