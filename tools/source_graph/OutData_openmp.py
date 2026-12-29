"""The region of Set_Partial_Density_Grid in OutData, and the branches of system_call_flag, which the original sets to 0."""
from openmp_regions import MPI_CALL
from source_text import function_span, matches, replaced, replacements
from unit_connection import common_extents, restore_array_macros, sha

ORIGINAL_SHA256 = '6993150d4ca5b3c60fb7437c151e0b726031ff96eb89b132386ccdbeffad7bc3'
TEXT_SHA256 = '86be27faf6962298cdc85529d0088a8af71c2c931ecec85d08cd648bed09cee9'  # with the line ends of read_text()


def restore(unit):
    assert sha(unit.original_text.encode()) == TEXT_SHA256
    unit.expect([4365], {4577: 'flush(Tmp_Den_Grid)'})
    region = unit.region(4365, 'Set_Partial_Density_Grid', 15233)
    assert (len(region.shared), len(region.private)) == (22, 50)
    assert region.loops == [('Mc_AN', 'OMPID*Matomnum/Nthrds+1', '<', '(OMPID+1)*Matomnum/Nthrds+1')], region.loops
    assert not MPI_CALL.search(region.body)
    region.holds('let mut spinmax: ::core::ffi::c_int = 0;',
                 '*CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;')
    matches(r'free\(tmp_CDM as \*mut ::core::ffi::c_void\);\s*\}\Z', region.body)  # its last statement
    region.finish(4577)
    region.join('Original private bindings; atom blocks and arithmetic remain intact.', compound_local='spinmax',
                iteration='Mc_AN = OMPID*Matomnum/Nthrds+1; Mc_AN < (OMPID+1)*Matomnum/Nthrds+1; Mc_AN++',
                explicit_flush_line=4577, explicit_flush_list=unit.directives[4577].names('flush'),
                join='Original flush followed by synchronous libgomp parallel return')
    unit.handles(MPI_DOUBLE=26, MPI_INT=5, MPI_SUM=20)
    # The frontend keeps the name in the six arguments (void*)NULL.
    unit.null({'Print_CubeData': 26, 'Print_CubeData_MO': 11, 'Print_CubeData_MO2': 6, 'Set_XC_Grid': 2},
              {'fp': 42, 'fp1': 4, 'fp2': 6, 'op': 5, 'sp0': 1, 'fgets(': 1})
    assert '.is_null()' not in unit.text
    restore_system_calls(unit)
    restore_arrays(unit)
    unit.common(PI=4, BohrR=70, Host_ID=76)
    unit.kept(MPI_IN_PLACE=4, _IOFBF=23, EOF=4, SEEK_END=4)
    return dict(original_sha256=ORIGINAL_SHA256, synchronized_clock_updates=0, race_adaptations=[],
                direct_callee_changes=[],
                preserved_continuation='Original spinmax, A-to-B sends/receives/waits (including self), ordered B '
                                       'accumulation, Data_Grid_Copy_B2C_2, and frees.',
                preserved_outputs='Original text/binary output, diagnostics, rank-file concatenation and caller branches '
                                  'retained.')


def restore_system_calls(unit):
    """The two branches `if (system_call_flag)` of Print_CubeData, behind the assignment that they follow."""
    matches(r'^#define\s+system_call_flag\s+0\s*$', unit.original)
    matches(r'if\s*\(system_call_flag\)', unit.original, 2)
    matches(r'\bsystem_call_flag\b', unit.text)
    files = ('&raw mut CGlobals::filepath as *mut ::core::ffi::c_char,\n'
             '&raw mut CGlobals::filename as *mut ::core::ffi::c_char,\nfext,\n')
    begin, end = function_span(unit.text, 'Print_CubeData')
    points = matches(r'ret = 1 as ::core::ffi::c_int;(?=\s*if ret != 0 as ::core::ffi::c_int)', unit.text[begin:end], 2)
    scopes, edits = [], []
    for found, scope, statements, lines, command, names in (
            (points[0], 13563, (13564, 13565), (3081, 3089), 'echo %s%s%s_* | xargs cat > %s%s%s', files * 2),
            (points[1], 13343, (13344, 13345), (3131, 3135), 'echo %s%s%s_* | xargs rm -f', files)):
        node = unit.statement(scope, 'Compound([' + ', '.join(f'CStmtId({each})' for each in statements) + '])')
        assert (node['span']['begin_line'], node['span']['end_line']) == lines, scope
        assert f"'port_c_scope_{scope}:" not in unit.text, scope
        scopes.append(dict(original_scope=scope, source_span=node['span']))
        branch = ('\nif system_call_flag != 0 as ::core::ffi::c_int {\n'
                  f"'port_c_scope_{scope}: {{\n"
                  'sprintf(&raw mut operate as *mut ::core::ffi::c_char,\n'
                  f'b"{command}\\0" as *const u8 as *const ::core::ffi::c_char,\n{names});\n'
                  'ret = system(&raw mut operate as *mut ::core::ffi::c_char);\n}\n}\n')
        edits.append((begin + found.end(), begin + found.end(), '', branch))
    unit.text = replacements(unit.text, edits)
    unit.kept({'system_call_flag': 0}, system_call_flag=2)
    unit.constants['system_call_flag']['restored_compounds'] = scopes


def restore_arrays(unit):
    """The sizes of the local arrays. operate has the macro in OutData, and the number 500 in Print_CubeData."""
    begin, end = function_span(unit.text, 'OutData')
    entry = replaced(unit.text[begin:end], 'let mut operate: [::core::ffi::c_char; 500] = [0; 500];',
                     'let mut operate: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];')
    unit.text = unit.text[:begin] + entry + unit.text[end:]
    source = replaced(unit.active, 'operate[YOUSO10]', 'operate[500]')
    unit.text, arrays = restore_array_macros(unit.text, source, common_extents(source), unit.header)
    assert {name: row['restored_declarations'] for name, row in arrays.items()} == dict(YOUSO10=43, fp_bsize=19)
    sizes = arrays['YOUSO10']
    sizes['original_array_declarations']['operate'] = 1
    sizes.update(restored_declarations=44, separate_literal_array='Print_CubeData::operate[500] remains literal.')
    unit.constants.update(arrays)
