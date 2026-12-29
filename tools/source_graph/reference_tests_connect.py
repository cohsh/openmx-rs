"""Connect the 21 original C test/benchmark/ELPA-driver bodies into their crate.

The steps of unit_connection.py.
Every program is an independent executable: its original globals and
functions stay in its original-name module without C export aliases, except
the external-linkage library entry Timetool_times. Original numerical,
communication and formatting bodies come from the frontend unchanged apart
from the recorded restorations in reference_tests_identifiers.py.
"""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from reference_tests_identifiers import OPENMP_UNITS, UNITS, restore
from unit_connection import (EXPORTED_FUNCTION, PRIVATE, Crate, arguments, connect_functions, generated_units,
                             original_source, typed_tree, write_connection)

# Original external-linkage library entries that keep their C symbol.
EXPORTED_FUNCTIONS = {'Timetool': ('Timetool_times',)}


def main():
    args = arguments(__doc__)
    rows = generated_units(args.generation, UNITS)
    crate = Crate(args, 'runtime/reference_tests', UNITS)
    records = {}
    for name in UNITS:
        row, exported = rows[name], list(EXPORTED_FUNCTIONS.get(name, ()))
        original = original_source(row, args.reference).read_bytes().decode()
        text, held, record = crate.join(row, original, lambda static: PRIVATE, blank=False)
        text, private = connect_functions(text, row['original_functions'], exported)
        assert EXPORTED_FUNCTION.findall(text) == exported, name
        text, restoration = restore(name, text, original, typed_tree(row) if name in OPENMP_UNITS else None)
        records[name] = dict(record, **crate.finish(name, text, formatted=False), generation=row,
                             original_globals_with_program_storage=held['private'],
                             original_functions_without_C_export=private, exported_external_functions=exported,
                             restoration=restoration)
    write_connection(args.output, units=records, numerical_acceptance=False)


if __name__ == '__main__':
    main()
