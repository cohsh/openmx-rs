"""Connect the eleven standalone variant-tool bodies into their Rust target.

The steps of unit_connection.py. dc resolves the original read_scfout.h globals
to the reused reader's single C symbol owner, as an original dc link would
contain read_scfout.o; check_lead and dc call the reused original Inputtools.
Every other original global and function of these separate executables keeps its
original name with Rust module linkage, so the programs share one crate
without unrelated C export aliases. No original OpenMX numerical object is
linked by the resulting package.
"""
from pathlib import Path
import json
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from standalone_tools_identifiers import restore
from unit_connection import Crate, arguments, generated_units, reused_unit, write_connection

UNITS = ('1d_periodic_well', 'check_lead', 'BentNT', 'chi_symmetry', 'rot', 'find_Emin', 'find_Emin0',
         'find_Emin2', 'find_Emin_withS', 'dc', 'TRAN_Read')
READER_UNITS = ('dc',)
# Units with original functions or states that no original main reaches; their
# optional forwarding probes live in runtime/standalone_tools/<unit>/port_test_probe.rs.
PROBED_UNITS = ('check_lead', 'chi_symmetry', 'find_Emin', 'find_Emin0', 'find_Emin2', 'find_Emin_withS', 'dc',
                'TRAN_Read')
# check_lead's fnjoint2 keeps the original `*f1++;` value-discarding statements
# (as frac2xyz/unit2xyz do). dc.c has no <stdlib.h>/<string.h>: the frontend
# types its implicit library-builtin malloc/realloc/memcpy declarations, and their
# call expressions, with unsigned long rather than size_t, the same LP64 type.
ALLOW = {'check_lead': ('unused_must_use',),
         'dc': ('clashing_extern_declarations', 'suspicious_runtime_symbol_definitions')}


def main():
    args = arguments(__doc__)
    rows = generated_units(args.generation, UNITS, gaps=('dc',))
    generations = {row['name']: str(path) for path in args.generation for row in json.loads(path.read_bytes())['units']}
    crate = Crate(args, 'runtime/standalone_tools', UNITS)
    reused = dict(read_scfout=reused_unit('read_scfout', users=list(READER_UNITS)),
                  Inputtools=reused_unit('Inputtools', users=['check_lead', 'dc']))
    assert not reused['Inputtools']['owned_globals']
    gaps = {name: row['details']['unrestored'] for name, row in rows.items()}
    connected = crate.executables(rows, lambda name, *texts: restore(name, *texts, gaps[name]), reused['read_scfout'],
                                  READER_UNITS, PROBED_UNITS, ALLOW)
    records = {name: dict(record, generation=generations[name], frontend_unrestored_scopes=gaps[name],
                          frontend_flags=rows[name].get('frontend_flags')) for name, record in connected}
    write_connection(args.output, units=records, reused=reused, numerical_acceptance=False)


if __name__ == '__main__':
    main()
