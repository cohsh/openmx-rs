"""Connect original utility modules, with one owner per read_scfout header global.

The steps of unit_connection.py, and the original constants of these programs.
Original numerical/formatting bodies are unchanged.
"""
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bin_formats
from source_text import matches, original_tokens, place, replacements, substituted
from identifier_audit import rust_tokens, strip_c
from unit_connection import (ARRAY_MACROS, PRIVATE, Crate, arguments, connect_functions, constant_uses, generated_units,
                             original_path, original_source, restore_array_macros, share_setvbuf, typed_tree,
                             unused_constants, verify_array_macros, verify_constants, write_connection, xt3_setvbuf)


CUBES = ('add_gcube', 'diff_gcube', 'iprod_gcube')
XT3_UNITS = (*CUBES, 'diff_geo')


def preserve_coordinate_PI(text, original):
    """Retain the original definition, including the unused frac2xyz macro."""
    values = {'PI': '3.1415926535897932384626'}
    uses = constant_uses(original, values)
    assert uses['PI'] in (0, 3)
    if not re.search(r'\bpub\s+const\s+PI\s*:', text):
        text += '\n'+unused_constants(text, original, values)[0]+'\n'
    verify_constants(text, values, uses)
    return text, dict(original_definition=values['PI'], original_uses=uses['PI'], Rust_uses=uses['PI'],
                      unused_in_original=uses['PI']==0)


def restore_reader_numeric_macros(text, original):
    """Restore the names before collapsing the frontend's FREAD expansions."""
    from reader_identifiers import ARRAYS, numeric_names

    assert not set(map(str, ARRAYS.values())) & set(original_tokens(original))
    assert 'MAX_LINE_SIZE' not in rust_tokens(text)
    text = substituted(r'(?=\bpub\s+const\s+fp_bsize\s*:)',
                       f"pub const MAX_LINE_SIZE: ::core::ffi::c_int = {ARRAYS['MAX_LINE_SIZE']} as ::core::ffi::c_int;\n",
                       text)
    text, arrays = restore_array_macros(text, original, ARRAYS)
    sites = dict(fp_bsize_array_extents_and_initializers=arrays['fp_bsize']['restored_declarations'],
                 MAX_LINE_SIZE_array_extent_and_initializer=arrays['MAX_LINE_SIZE']['restored_declarations'],
                 MAX_LINE_SIZE_definition=1)
    for label, pattern, name, count in (
            ('MAX_LINE_SIZE_fread_count',
             r'(\bfread\s*\(\s*&raw\s+mut\s+strg\s+as\s+\*mut\s+::core::ffi::c_char'
             r'\s+as\s+\*mut\s+::core::ffi::c_void\s*,\s*::core::mem::size_of::<'
             r'\s*::core::ffi::c_char\s*,?\s*>\s*\(\s*\)\s+as\s+size_t\s*,\s*)'
             r'256(?=\s+as\s+size_t)', 'MAX_LINE_SIZE', 1),
            ('MAX_LINE_SIZE_endian_loop_count',
             r'(\bwhile\s+dATA\s*<\s*)256(?=\s+as\s+::core::ffi::c_int)', 'MAX_LINE_SIZE', 1),
            ('LATEST_VERSION_endian_detection',
             r'(\bi_vec\s*\[\s*1\s+as\s+::core::ffi::c_int\s+as\s+usize\s*\]\s*>\s*)'
             r'3(?=\s+as\s+::core::ffi::c_int\s*\*\s*4\s+as\s+::core::ffi::c_int'
             r'\s*\+\s*3\s+as\s+::core::ffi::c_int)', 'LATEST_VERSION', 2)):
        text = substituted(pattern, r'\g<1>'+name, text, count)
        sites[label] = count
    return text, dict(numeric_names(text, original, arrays), restored_rust_sites=sites)


def cohp_array_source(original):
    """Separate C array parameters (which decay) from actual buffer extents."""
    pattern = (r'(\bvoid\s+(?:tetrahedron|gaussian_broadening)\s*\([^;{]*?'
               r'\bchar\s+basename)\s*\[\s*YOUSO10\s*\]')
    source, count = re.subn(pattern, r'\1[]', original)
    assert count == 4, 'two original prototypes and two definitions must decay'
    return source, count


def cohp_scalar_constants(original):
    values = {'eV2Hartree': '27.2113845', 'PI': '3.1415926535897932384626', 'show_flag': '0'}
    uses = constant_uses(original, values)
    assert all(uses.values())
    return values, uses


def verify_cohp_macros(text, original):
    """Check the final formatted source's named constants, uses and buffers."""
    values, uses = cohp_scalar_constants(original)
    assert 'Port_cohp_show_flag_marker' not in text
    verify_constants(text, values, uses)
    array_source, decayed = cohp_array_source(original)
    arrays = verify_array_macros(text, array_source, ARRAY_MACROS['cohp'])
    return dict(scalar_values=values, original_scalar_uses=uses,
                original_fixed_diagnostic_branches_preserved=uses['show_flag'],
                marker_removed=True, arrays=arrays, C_array_parameter_extent_decay=decayed)


def restore_cohp_macros(text, original):
    """Keep the original names and constant-false branches, without a stub."""
    _, uses = cohp_scalar_constants(original)
    marker = 'Port_cohp_show_flag_marker'
    assert marker not in original
    text, declarations = re.subn(r'\bfn\s+'+marker+r'\s*\(\s*\)\s*->\s*::core::ffi::c_int\s*;', '', text)
    assert declarations == 1
    text, calls = re.subn(r'\b'+marker+r'\s*\(\s*\)', 'show_flag', text)
    assert calls == uses['show_flag'], (calls, uses['show_flag'])
    assert marker not in text
    assert not re.search(r'\bpub\s+const\s+show_flag\b', text)
    text += '\npub const show_flag: ::core::ffi::c_int = 0;\n'
    array_source, _ = cohp_array_source(original)
    text, _ = restore_array_macros(text, array_source, ARRAY_MACROS['cohp'])
    return text, verify_cohp_macros(text, original)


def verify_optical_macros(text, original):
    """Check original optical constants at their active use sites and bounds."""
    values, extents = {'eV2Hartree': '27.2113845', 'PI': '3.1415926535897932384626'}, ARRAY_MACROS['OpticalConductivityMain']
    uses = constant_uses(original, {**values, **extents})
    assert uses == {'eV2Hartree': 2, 'PI': 1, 'YOUSO10': 1, 'fp_bsize': 2}, uses
    verify_constants(text, values, uses)
    assert re.search(r'\bCGlobals::gaussian\s*=\s*1\s+as\s+::core::ffi::c_int\s+as\s+::core::ffi::c_double\s*/\s*eV2Hartree\s*;', text)
    assert re.search(r'\bCGlobals::Temp\s*=\s*0\.03f64\s*/\s*eV2Hartree\s*;', text)
    assert re.search(r'\bpi2\s*=\s*sqrt\s*\(\s*PI\s*\)\s*;', text)
    assert re.search(r'\bsetvbuf\s*\([^;]*?\bfp_bsize\s+as\s+size_t\s*,?\s*\)', text)
    return dict(scalar_values=values, active_scalar_uses={name: uses[name] for name in values},
                arrays=verify_array_macros(text, original, extents))


def format_streams(original):
    """Successful opens in source order, their first I/O and the line of any xt3-only call."""
    tokens = original_tokens(original)
    source = strip_c(original)
    opens = matches(r'if\s*\(\((fp[12]?) = fopen\([^\n]*\)\) != NULL\)\s*\{\s*'
                    r'(?:#ifdef\s+xt3\s+(setvbuf)\(\1,fp_buf,_IOFBF,fp_bsize\);\s*#endif\s*)?'
                    r'(fscanf|fprintf)\(\1,', source, tokens.count('fopen'))
    assert len(opens) == tokens.count('NULL')
    assert sum(bool(m[2]) for m in opens) == tokens.count('setvbuf') == tokens.count('_IOFBF') > 0
    return [(m[1], m[3], place(source, m.start(2))[0] if m[2] else None) for m in opens]


def restore_xt3(text, original):
    """Keep the default frontend scopes. Reinsert only the original xt3 statements before the first I/O."""
    opens = format_streams(original)
    assert 'setvbuf' not in text
    text, arrays = restore_array_macros(text, original, {'fp_bsize': 1048576})
    # Keep each local FILE type and the connected units' original NULL casts.
    text = substituted(r'if !(fp[12]?)\.is_null\(\)',
                       lambda m: f'if {m[1]} != NULL' + (' as *mut FILE' if m[1] == 'fp' else '.cast::<FILE>()'),
                       text, len(opens))
    branches = matches(r"if (fp[12]?) != NULL(?:\.cast::<FILE>\(\)| as \*mut FILE)\s*\{\s*"
                       r"'port_c_scope_\d+:\s*\{\s*(?=(fscanf|fprintf)\(\s*\1,)", text, len(opens))
    edits = []
    for (stream, operation, line), branch in zip(opens, branches):
        assert (stream, operation) == branch.groups()
        if line:
            edits.append((branch.end(), branch.end(), '', xt3_setvbuf(stream, 'gcube2oned')))
    buffers = arrays['fp_bsize']['restored_declarations']
    assert buffers + len(edits) == original_tokens(original).count('fp_bsize')
    text = replacements(text, edits)
    words = rust_tokens(text)
    assert words.count('NULL') == len(opens) + 1 and words.count('fp_bsize') == 1 + 2*buffers + len(edits)
    assert words.count('_IOFBF') == words.count('setvbuf') == len(edits)
    return text, dict(array_correspondence=arrays, NULL_comparisons=len(opens), fp_bsize_array_declarations=buffers,
                      conditional_xt3_setvbuf_calls=len(edits), condition='cfg(xt3)')


def restore_constants(row, text, original):
    """The original names of the constants of one unit, by the restoration that was written for it."""
    name = row['name']
    if name == 'read_scfout':
        return restore_reader_numeric_macros(text, original)
    if name in ('DosMain', 'Tetrahedron_Blochl'):
        from DosMain_identifiers import restore
        return restore(name, text, original, typed_tree(row))
    if name in ('md2axsf', 'bandgnu13'):
        from openmp_regions import Unit
        text, arrays = restore_array_macros(text, original, ARRAY_MACROS[name])
        unit = Unit(name, text, original, '', typed_tree(row))
        if name == 'md2axsf':
            functions = unit.functions('main', 'Atomic_Number', 'Set_Atom_Symbol')
            unit.null({}, {'fp1': 3, 'fp0': 1, 'fgets(': 1})
            unit.text = substituted(r'fgets\(\s*&raw mut read_str as \*mut ::core::ffi::c_char,',
                                    'fgets(read_str.as_mut_ptr(),', unit.text)
            assert rust_tokens(unit.text).count('strsize') == 4
        else:
            functions = unit.functions('len3', 'vk_rtv', 'main')
            # Only the two output opens compare with NULL. The input uses literal 0.
            assert re.search(r'fopen\(argv\[1\],\s*\)\s*\)\s*==0', unit.active)
            first, *_ = matches(r'if fp\.is_null\(\)', unit.text, 3)
            unit.text = replacements(unit.text, [(*first.span(), first[0], 'if fp == 0 as *mut FILE')])
            unit.null({}, {'fp': 2})
            # All three original xt3 calls pass the null stream on an open failure.
            unit.constants['xt3'] = unit.buffered_output(3, 'fp', 'fp_buf')
        return unit.text, dict(arrays=arrays, original_functions=functions, constants=unit.constants,
                               calls=unit.calls('fopen', 'fclose', 'fscanf', 'fgets', 'fprintf', 'printf', 'exit'))
    if name == 'cohp':
        return restore_cohp_macros(text, original)
    if name == 'OpticalConductivityMain':
        text, _ = restore_array_macros(text, original, ARRAY_MACROS[name])
        return share_setvbuf(text), verify_optical_macros(text, original)
    if name == 'gcube2oned':
        from gcube2oned_identifiers import restore
        return restore(text, original)
    if name in bin_formats.UNITS:
        from bin_formats_identifiers import restore
        return restore(name, text, original, typed_tree(row))
    if name in XT3_UNITS:
        if name == 'diff_geo':
            from diff_geo_identifiers import restore
            text, constants = restore(text, original)
        else:
            from gcube_operations_identifiers import restore
            text, constants = restore(name, text, original)
        text, buffers = restore_xt3(text, original)
        return text, constants | buffers
    if name in ('spectra', 'intensity_map', 'tp', 'zero_fermi'):
        from spectrum_utilities_identifiers import restore
        return restore(name, text, original)
    if name in ('expao', 'mpao', 'gen_defile', 'pdb2pao'):
        from atomic_data_identifiers import restore
        return restore(original_path(row), text, original, typed_tree(row))
    if name in ('frac2xyz', 'unit2xyz'):
        return preserve_coordinate_PI(text, original)
    return text, None


def main():
    args = arguments(__doc__,
        ('--crate', dict(default='postprocess', help='folder of the units below runtime/')),
        ('--units', dict(nargs='+', required=True,
                         help='original source units of this standalone target, in ownership order')),
        ('--namespace-functions', dict(action='store_true',
            help='keep independent utility functions in their original-name Rust modules, avoiding duplicate C exports')),
        ('--namespace-globals', dict(action='store_true',
            help="keep this independent target's original globals in its Rust storage module, avoiding unrelated C export aliases")))
    rows = generated_units(args.generation, args.units)
    crate = Crate(args, 'runtime/' + args.crate, args.units)
    owners, records = {}, {}
    for name in args.units:
        row = rows[name]
        original = original_source(row, args.reference).read_bytes().decode()

        def owner(static):
            # Separate executables can declare the same C global (e.g. Temp).
            # They must not acquire shared storage when compiled in one crate.
            holder = owners.setdefault(static, name)
            return holder if holder != name else PRIVATE if args.namespace_globals else None
        text, held, record = crate.join(row, original, owner,
                                        lints=('unused_must_use',) if name in ('frac2xyz', 'unit2xyz') else ())
        if args.namespace_globals:
            assert held['private'] and not held['shared'], 'shared target globals need their original owner'
        private = []
        if args.namespace_functions:
            text, private = connect_functions(text, row['original_functions'])
            static = ({'strlen_trim', 'string_toupper', 'nexttoken'} if name in ('expao', 'mpao', 'gen_defile') else set())
            assert set(private) == set(row['original_functions']) - {'main'} - static
        text, constants = restore_constants(row, text, original)
        records[name] = dict(record, **crate.finish(name, text, formatted=False), generation=row,
                             shared_globals=held['shared'], numeric_macro_correspondence=constants,
                             original_name_functions_with_Rust_module_linkage=private,
                             original_name_globals_with_Rust_module_linkage=held['private'])
        if name in ('read_scfout', 'analysis_example'):
            # Bind static i/j in the expanded expressions first. The binding
            # parser deliberately does not resolve tokens inside FREAD!.
            from command_archive import sha
            from reader_identifiers import restore
            path = crate.path(name)
            text, named = restore(name, path.read_text(), original, typed_tree(row))
            path.write_text(text)
            records[name].update(reader_names=named, rust_sha256=sha(path.read_bytes()))
    write_connection(args.output, units=records, owners=owners, numerical_acceptance=False)


if __name__ == '__main__':
    main()
