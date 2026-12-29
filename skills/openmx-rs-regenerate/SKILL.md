---
name: openmx-rs-regenerate
description: Reproduce generated openmx-rs files, investigate byte differences or update a translation rule and regenerate its affected outputs.
---

# Regenerate translated Rust files

Ordinary Cargo builds use the checked-in Rust files. For a translation change,
inspect the selected outputs from the repository root with Python 3.12 or later.

```sh
python3 -IB tools/source_graph/port_plan.py source/Force.c
python3 -IB tools/source_graph/regenerate.py --list
```

Use `regeneration.selectors` from the first command and review all expanded
requests. Follow the [generation guide](../../tools/source_graph/README.md)
to prepare the patched reference tree, toolchain, allocation and private
output locations. Keep the reference unchanged. Use a fresh directory for
each comparison.

```sh
python3 -IB tools/source_graph/regenerate.py --verify-inputs
python3 -IB tools/source_graph/regenerate.py "$OUTPUT_PARENT/before" Force
```

- Investigate failed connectors and unexplained differences before updating files. Check `summary.json`, `diff/` and the relevant connector log. Keep these artifacts outside the repository.
- Change the rule that produces the code. Reuse [unit_connection.py](../../tools/source_graph/unit_connection.py) for shared names, globals and linkage. Preserve definition order, original identifiers, scopes, indexing, arithmetic order and attribution. Keep one implementation across targets. Avoid hand edits to generated bodies.
- Run the [generator tests](../../tools/source_graph/README.md#tests) and compare again in a new directory. Review the entire diff, including outputs from other inputs. For an intentional update, follow the guide's clean-tree and recovery precautions before using `--write`.

```sh
python3 -IB tools/source_graph/regenerate.py "$OUTPUT_PARENT/update" Force --write
python3 -IB tools/source_graph/regenerate.py "$OUTPUT_PARENT/after" Force
```

Accept regeneration only when the final comparison succeeds and all selected
outputs match byte for byte. Record the scope and any untested targets.
Use `$openmx-rs-verify` for independent numerical checks before recording
verified coverage with `$openmx-rs-progress`.
