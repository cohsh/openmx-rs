# Conversion toolchain

The generator uses C2Rust 0.22.1 with the [local patch](c2rust-0.22.1.patch) and two Rust source parsers in [parsers](parsers/Cargo.toml). [toolchain.json](toolchain.json) records the original package checksums, the patch checksum, checksums of the five files before and after patching, and the TinyCBOR source revision. The compiler, original OpenMX program and other third-party dependencies are separate inputs.

## Local prerequisites

Use Linux on x86-64 with Python 3.12 or later, Git, GNU patch, GNU nm, CMake, compatible system build tools, LLVM and Clang 18 development libraries, Open MPI with `mpicc --showme:compile`, and FFTW3 headers. The original tool recipe specified Rust 1.98.1 with rustfmt and LLVM 18.1.3. Record the actual versions used. Toolchain differences may affect the generated text.

Use trusted local copies of the following materials.

- The unmodified release archives [c2rust-0.22.1.crate](https://static.crates.io/crates/c2rust/c2rust-0.22.1.crate) and [c2rust-transpile-0.22.1.crate](https://static.crates.io/crates/c2rust-transpile/c2rust-transpile-0.22.1.crate) in one directory.
- A complete local bare TinyCBOR repository containing the revision recorded in the toolchain file. Native build scripts use the local mirror.
- A private Cargo cache with the crates and index entries needed by the upstream compiler lock file and [parser lock file](parsers/Cargo.lock). Cargo is invoked with `--offline --locked`. Prepare the cache separately. Use a network-isolated build environment when third-party build scripts require isolation.
- A separately built, unstripped OpenMX CPU executable from the reference release.

## Build

Use absolute paths. `OPENMX_REFERENCE` points to the original source tree described in the [generation guide](../README.md). `OPENMX_RUNS` must be a new, empty, owner-only directory outside both source trees. `OPENMX_FFTW` must contain `include/fftw3.h`. Set `CLANG_PATH` to the Clang executable. Configure `LLVM_CONFIG_PATH`, `LIBCLANG_PATH`, library search paths and CMake package paths for the selected LLVM installation. Keep them consistent through generation.

Check these paths on the build node. The Clang executable can be present even when the development headers or CMake packages are missing. For a single LLVM installation, inspect the version, directories and required system libraries with

```sh
"$CLANG_PATH" --version
"$LLVM_CONFIG_PATH" --version --includedir --libdir --cmakedir
"$LLVM_CONFIG_PATH" --shared-mode
"$LLVM_CONFIG_PATH" --system-libs
```

If CMake reports a missing `Terminfo::terminfo` target, check that it can find the development library for the selected LLVM build. If the linker reports undefined versioned `NCURSES_TINFO` symbols, check the ABI of the library selected by the linker and the runtime loader. Both must satisfy the requirements of `libclang-cpp`.

Set `CRATE_DIR`, `TINYCBOR_MIRROR` and `ORIGINAL_OPENMX` to the three local inputs above. In a Slurm job step or on an allocated PBS compute node, run the following from the package root. The [generation guide](../README.md) describes the allocation checks.

```sh
python3 -IB tools/source_graph/generator_toolchain/build_toolchain.py \
    --crates "$CRATE_DIR" --tinycbor "$TINYCBOR_MIRROR" --program "$ORIGINAL_OPENMX"
```

The builder checks the archives and applies the patch in the work directory. It redirects the locked transpiler to the patched local package. It builds the compiler and its companion, tests and builds both parsers, and writes `tools.json` with the local binary paths and checksums. Keep that receipt and build tree private. If the build fails, inspect its output and use a new empty directory for a retry.

## Reuse a build

Keep `OPENMX_RUNS` and the tool environment unchanged between comparisons. The `sources` field in `tools.json` records the complete checksum of the original inventory at build time. The `source_digest` field covers its column names and ordered rows, excluding only validated `port_status` values. Updating review status alone leaves the toolchain usable. Source checksums, mappings, the tool recipe, parser sources and binaries are still checked.

Rebuild in a new empty directory when the inputs change or an older receipt lacks `source_digest`. Keep the previous build intact until its active jobs finish.

## Reproduction check

With Rust 1.98.1 and LLVM and Clang 18.1.8, the offline build completed and all 15 parser tests passed. Run the [generation comparison](../README.md) separately from the build. Use a fresh output directory under a private parent.

```sh
python3 -IB tools/source_graph/regenerate.py "$OUTPUT_PARENT/compare" \
    md2axsf Inputtools EulerAngle_Spin Nonlocal_Basis mimic_sse Set_OLP_p PrintMemory_Fix
```

All seven units translated. Five files matched the checked-in Rust sources byte for byte. The comparison returned a nonzero status for two differences.

- `md2axsf` differed only in the numbers of 19 unreferenced scope labels.
- `Inputtools` differed in system header definitions and generated control flow identifiers.

Inspect `summary.json` and the files in `diff/` before changing any translation rule. This check left all checked-in files unchanged.

## Changes and attribution

The patch records declaration and type information using `C2RUST_PORT_DECL_MAP` and retains scope boundaries using `C2RUST_PORT_PRESERVE_SCOPES`. The parsers report identifiers and source spans for the connectors. The parser sources share one implementation of tree loading and source positions.

The patch includes source excerpts from the C2Rust and c2rust-transpile 0.22.1 releases. The [C2Rust copyright notice and BSD three-clause terms](../../../LICENSES/C2Rust-BSD-3-Clause.txt) apply to those excerpts. See [NOTICE.md](../../../NOTICE.md) for the scope of this draft.

