# Diagnosing a C to Rust translation

## Find the first incorrect stage

Read `regeneration.requests` from the [planner](../../../tools/source_graph/port_plan.py).
The log and record paths are relative to the output directory for that
selection. A group run can use different connector options from a single
unit run. Reproduce the failing selection before narrowing it.

| Symptom | Evidence to inspect | Where to make a correction |
| --- | --- | --- |
| No generation record | Check the command's exit status and `frontend_log`. Check the source hashes, allocation and tool receipt. | Resolve setup failures before diagnosing the C code. A header product goes straight to its connector. |
| C declaration or macro is wrong | Compare `frontend_options` with the unit's actual `frontend_flags` in `generation_record` and its `compile_commands.json` when available. | Check the recipe in [regenerate.py](../../../tools/source_graph/regenerate.py) and preparation in [port_input.py](../../../tools/source_graph/port_input.py). |
| Transpilation or scope restoration fails | Read the unit's `status`, `error` and `details.unrestored` when present. Compare the active C copy with the original, then inspect `typed-metadata.json` and `original-bindings.json` if emitted. | Use the typed declaration and source position to trace the binding through `restore_bindings` in [unit_connection.py](../../../tools/source_graph/unit_connection.py). |
| Raw Rust is correct but the final file differs | Check `connect_log`, the connector's `connection.json` if available, and `diff/`. | Trace the connector named in the request. Fix shared ownership, scope or linkage in the common helper used by all affected targets. |
| Reproduction succeeds but results differ | Compare input observations first, then the earliest differing event and field. | Trace the operands, selected branch and writes back to the original. Preserve the comparison criteria and keep the original independent. |

Read `summary.json` together with the exit status. A connector can consume
multiple raw records for a single output. The kSpin connector compares a
shared file once. The jx header has no raw record. The exact exchange
[connector](../../../tools/source_graph/exx_connect.py) checks for a specific
`exx` parser failure involving `r#self` and restores that binding. Investigate
any other failure on its own evidence. Keep rejection checks in place.

When a row has `renumbered_scopes`, only the numbers of that many unique,
unreferenced `'port_c_scope_N` definitions differ. Check the frontend flags,
headers and statement identities in the typed tree. The comparison still
fails. Keep the original diff and hashes for review.

## Choose a rule and a regression

**Unsupported syntax.** Reduce the failure to the smallest declaration or
expression with the original types and preprocessing conditions. Check the
Clang tree before changing the C2Rust patch. For missing declarations, obtain
the prototype from the pinned definition. For a source adaptation, reuse
`adapted_frontend` and the unit's `prepare_frontend` where applicable. Keep
line numbers stable, restore any temporary marker in the connector and test
that unexpected input fails. Use the existing `Generation` and `AbcCol` cases
in [test_unit_connection.py](../../../tools/source_graph/test_unit_connection.py).

**Pointers and arrays.** Distinguish a pointer to a row from a table of row
pointers. Check the C element type, dimensions, lower bounds and stride.
Follow the order of reads and writes when arguments can overlap. The
[Cross_Product test](../../../tests/source_public.rs) passes the same array
as input and output. Computing all components before writing would change
the result. For macro indexing, see `restore_aref` in
[abc_col_identifiers.py](../../../tools/source_graph/abc_col_identifiers.py).
Its storage order is `i, k, j` for arguments `i, j, k`. Use different indices
in the regression so a swap is observable.

**Structs, unions and ABI.** Reuse the existing type across modules. Check
field order, size, alignment and offsets with the C compiler and Rust under
the same defines. The [C ABI probe](../../../tests/Port_python_abi.c) and its
[Rust counterpart](../../../runtime/python/examples/Port_python_abi.rs)
illustrate the comparison. For a union, check overlapping storage and which
member is initialized at each read. Preserve the C representation at the
boundary and avoid reading padding as data. An identifier check alone only
establishes names.

**Conditional compilation.** For `source/FermiLoop.c`, inspect both plain
and `SIGMAEK` requests. [test_kSpin_connect.py](../../../tools/source_graph/test_kSpin_connect.py)
checks the committed source. Review both newly generated objects and the
conditional regions before changing a pin in `kSpin-objects.json`. Require
[`kSpin_connect.verify`](../../../tools/source_graph/kSpin_connect.py) to
match both extracted branches to their respective objects. Compare the
standalone `FermiLoop` and the corresponding `kSpin` mode separately with
their C originals.

**Shared state.** In kSpin, inspect `owners`, `reused` and each condition's
`shared_globals` and `owned_globals` in `connection.json`. The reused
`read_scfout` reader owns its globals. `Tools_BandCalc` owns the remaining
header globals. For the main program, follow `owners_in`, `first_owner` and
`connect_globals`. Compare the complete `program` selection when ownership
changes. A single-unit run uses existing definitions from the checkout
and can conceal an ordering error.

**Floating-point expressions.** Preserve promotions, operation order and
rounding. For OpenMP reductions, [omp_reduction.py](../../../tools/source_graph/omp_reduction.py)
accumulates from zero and combines with the prior value at the end, even
with one worker. Exercise a nonzero starting value. Use
[test_openmp_regions.py](../../../tools/source_graph/test_openmp_regions.py)
for the connector and compare computed values separately.

For C99 complex expressions, extend [complex_lowering.py](../../../tools/source_graph/complex_lowering.py)
and reuse the [Rust helpers](../../../runtime/source/port_complex.rs).
Keep real and complex operands distinct. Add the affected expression to the
[fixture](../../../tests/complex_lowering_fixture.c) and cover its result
in the [driver](../../../tests/complex_lowering_driver.c). Run the
[complex arithmetic regression](../../openmx-rs-verify/SKILL.md#check-complex-arithmetic)
before comparing affected OpenMX calculations.
