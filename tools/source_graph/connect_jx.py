"""Connect the eight original jx bodies into their separate Rust target.

The steps of unit_connection.py. Header globals have one original-name C symbol, including the reused reader.
No original OpenMX numerical object is linked by the resulting package.
"""
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from source_text import original_tokens
from site_environment import upstream_bytes
from jx_kernels_restore import SOURCE_SHA256 as KERNELS, restore as restore_kernel
from jx_tools_identifiers import restore as restore_tools
from unit_connection import (Crate, arguments, first_owner, generated_units, generation_record, original_source,
                             restore_array_macros, restore_mpi_handles, reused_unit, typed_tree, write_connection)

FOLDER = 'runtime/jx'
MEMORY_HEADER = 'source/jx_total_mem.h'
MEMORY_UNIT = Path(MEMORY_HEADER).stem
HEADERS = {MEMORY_HEADER: f'{FOLDER}/{MEMORY_UNIT}.rs'}
UNITS = ('jx_config', 'jx_LNO', 'jx', 'jx_tools', 'jx_quicksort',
         'jx_cluster', 'jx_band_psum', 'jx_band_indiv')
CONFIG_GLOBALS = ('filename_scfout', 'filename_jxconfig', 'flag_periodic_sum',
                  'flag_minimal', 'num_poles', 'num_Kgrid', 'num_ij_total',
                  'num_ij_bunch', 'id_atom', 'id_cell', 'flag_LNO', 'LNO_Occ_Cutoff')
LNO_GLOBALS = ('LNO_coes', 'LNO_pops', 'LNO_mat', 'LNO_Num')


def restore_entry(name, text, original):
    tokens = original_tokens(original)
    record = {}
    if name == 'jx':
        text, (definition,), uses = restore_mpi_handles(text, tokens, ['MPI_COMM_WORLD'])
        text += '\n' + definition + '\n'
        assert uses['MPI_COMM_WORLD'] == 1
        assert tokens.count('Host_ID') + 1 == len(re.findall(r'\bHost_ID\b', text))
        record = dict(MPI_COMM_WORLD_uses=uses['MPI_COMM_WORLD'], Host_ID_uses=tokens.count('Host_ID'),
                      dispatch=['Jij_cluster', 'Jij_band_psum', 'Jij_band_indiv'],
                      LNO_calls=['LNO_alloc', 'LNO_Col_Diag', 'LNO_occ_trns_mat', 'LNO_free'])
    elif name == 'jx_config':
        text, record = restore_array_macros(text, original, {'MAXBUF': 1024})
        text, count = re.subn(r'!fp\.is_null\(\)', 'fp != NULL.cast::<FILE>()', text)
        assert count == tokens.count('NULL') == 3
        assert len(re.findall(r'\bNULL\b', text)) == 4
        assert len(re.findall(r'\bMAXBUF\b', text)) == 6
        record['NULL_uses'] = count
        # This inherited C defect is retained, not silently repaired by the
        # connector. Defined numerical testing uses a separate allocator profile.
        assert 'id_cell[j] = (int*)malloc(sizeof(int)*2);' in original
        assert 'id_cell[j][2] = 0;' in original
        record['inherited_id_cell_allocation'] = dict(
            requested_ints=2, original_store_indices=[0, 1, 2],
            product_request_and_store_unchanged=True,
            ordinary_C_defined_behavior_not_claimed=True)
    return text, record


def main():
    args = arguments(__doc__)
    rows = generated_units(args.generation, UNITS)
    crate = Crate(args, FOLDER, (*UNITS, MEMORY_UNIT))
    reused = dict(read_scfout=reused_unit('read_scfout'), Inputtools=reused_unit('Inputtools'))
    owners = {variable: name for name, row in reused.items() for variable in row['owned_globals']}
    assert len(owners) == sum(len(row['owned_globals']) for row in reused.values())
    owned = {'jx_config': CONFIG_GLOBALS, 'jx_LNO': LNO_GLOBALS, MEMORY_UNIT: ('total_mem',)}
    owners.update({variable: name for name, variables in owned.items() for variable in variables})
    assert upstream_bytes(args.reference, MEMORY_HEADER).strip() == b'double total_mem;'
    crate.path(MEMORY_UNIT).write_text(f'// Original source: {MEMORY_HEADER}.\n'
                                       '#[no_mangle]\npub static mut total_mem: ::core::ffi::c_double = 0.;\n')
    records = {}
    for name in UNITS:
        row = rows[name]
        original = original_source(row, args.reference).read_bytes().decode()
        text, held, record = crate.join(row, original, first_owner(owners, name))
        assert sorted(held['own']) == sorted(owned.get(name, ())), (name, held['own'])
        if name in KERNELS:
            text, specific = restore_kernel(name, text, original, typed_tree(row))
        elif name == 'jx_tools':
            text, specific = restore_tools(text, original, (args.reference / 'source/jx_tools.h').read_text())
        else:
            text, specific = restore_entry(name, text, original)
        records[name] = dict(generation_record(row), **record, **crate.finish(name, text),
                             shared_globals=held['shared'], source_specific=specific)
    write_connection(args.output, units=records, owners=owners, reused=reused, numerical_acceptance=False)


if __name__ == '__main__':
    main()
