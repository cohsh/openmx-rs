"""Keep the analysis utilities' original declarations, macros and branches.

Numerical and I/O bodies are emitted by the existing original-name frontend
(port_input.py). This module only (1) prepares pinned translation copies whose
differences from the fixed original are recorded and reversed before
compilation, and (2) restores original macro names at their actual use sites
in the generated Rust. It never edits the fixed original source.
"""
import hashlib
from pathlib import Path
import re

from source_text import original_tokens, tokens_pattern
from identifier_audit import rust_tokens
from unit_connection import (NULL_DEFINITION, PRINTFF_RULES, adapted_frontend, restore_array_macros, restore_mpi_handles,
                             unused_constants)


SOURCE_SHA256 = {
    'polB': 'a3847a33299c545e6fd81f9bad92171b8965e1f3d348e6be0a9b46fea9b01a65',
    'calB': '265aa96dd0c55b1237cbaf8bca7e4fb87e29ee144dbf5ee83000b20867faa2f9',
    'Z2FH': 'e1ca5ae7a2f7effae83b89922d9b8db250e1e27c282ae2f8a08c29d87dff370d',
    'esp': '3c8526c566251d4f3b9717d7c6160f8afdc1016fe8a38cbbc42a6bcd7dd50a50',
    'analysis_cwf_col': '13c44175bb2d87fd4c233ac280738ec55c93c2f24c05019aecb50bd69dc7d8f5',
    'analysis_cwf_noncol': '53d65bc07154f9fbf32643dfd43f6f1de0aa24e4bb0d2173dc6a2f32a74344ca',
}
ALLOCATE_SITES = {'calB': ('Recvcount', 'BerryCproc', 'displs'),
                  'Z2FH': ('Recvcount', 'latticeChernprocLeft', 'latticeChernprocRight', 'displs')}
PRINT_DATA_MARKER = 'Port_analysis_print_data_marker'
ALLOCATE_PATTERN = re.compile(r'\bALLOCATE\(\s*(\w+)\s*,\s*(\w+)\s*,\s*(\w+)\s*\);')


def prepare_frontend(name, data, folder):
    """Return the translation copy and declaration-only frontend flags.

    calB/Z2FH: the frontend binding inventory cannot place a declarator that
    comes from a function-like macro expansion. The copy spells each original
    ALLOCATE(TYPE, NAME, SIZE) call as its exact original replacement text
    TYPE *NAME=(TYPE*)malloc(sizeof(TYPE)*SIZE) on the same line; the connector
    restores the ALLOCATE macro invocation. analysis_cwf_*: the frontend folds
    the constant-false print_data conditions and drops their bodies; an opaque
    declaration-only marker keeps the original branches, then the connector
    restores print_data and removes the marker.
    """
    assert hashlib.sha256(data).hexdigest() == SOURCE_SHA256[name]
    source, declarations = data.decode(), None
    if name in ALLOCATE_SITES:
        definition = '#define ALLOCATE(TYPE, NAME, SIZE) TYPE *NAME=(TYPE*)malloc(sizeof(TYPE)*SIZE)'
        assert source.count(definition) == 1
        names = tuple(m[2] for m in ALLOCATE_PATTERN.finditer(source))
        assert names == ALLOCATE_SITES[name], names
        active = ALLOCATE_PATTERN.sub(lambda m: f'{m[1]} *{m[2]}=({m[1]}*)malloc(sizeof({m[1]})*{m[3]});', source)
        correspondence = dict(function_like_macro='ALLOCATE', expanded_declarations=list(names),
                              replacement='exact original macro replacement text on the same source line',
                              restoration_required_before_compilation=True)
    elif name in ('analysis_cwf_col', 'analysis_cwf_noncol'):
        declarations = 'int ' + PRINT_DATA_MARKER + '(void);\n'
        active, count = re.subn(r'\bif \(print_data\)\{', 'if (' + PRINT_DATA_MARKER + '()){', source)
        assert count == 3
        correspondence = dict(constant_false_conditions='print_data', branches=count,
                              marker=PRINT_DATA_MARKER, markers_have_no_implementation=True,
                              restoration_required_before_compilation=True)
    else:
        active, correspondence = source, dict(translation_copy=False)
    return adapted_frontend(name, data, folder, correspondence, declarations, active.encode())


UNUSED_DEFINITIONS = {
    'polB': {'printout': '0', 'dste_flag': '2'},
    'calB': {'printout': '0', 'dste_flag': '2', 'AU2Debye': '2.54174776', 'AU2Mucm': '5721.52891433'},
    'Z2FH': {'printout': '0', 'dste_flag': '2', 'AU2Debye': '2.54174776', 'AU2Mucm': '5721.52891433',
             'Bohr': '0.529177'},
}
NULL_TYPE = r'::core::ptr::null_mut::<([^<>()]*)>\(\)'
ALLOCATE_RULES = ('macro_rules! ALLOCATE {\n'
                  '    ($TYPE:ty, $NAME:ident, $SIZE:expr) => {\n'
                  '        let mut $NAME: *mut $TYPE = malloc(\n'
                  '            (::core::mem::size_of::<$TYPE>() as size_t).wrapping_mul($SIZE as size_t),\n'
                  '        ) as *mut $TYPE;\n'
                  '    };\n'
                  '}\n')
DEALLOCATE_RULES = ('macro_rules! DEALLOCATE {\n'
                    '    ($NAME:ident) => {\n'
                    '        free($NAME as *mut ::core::ffi::c_void);\n'
                    '        $NAME = NULL.cast();\n'
                    '    };\n'
                    '}\n')
MOD2_RULES = ('macro_rules! MOD2 {\n'
              '    ($VALUE:expr) => {\n'
              '        if fmod($VALUE, 2 as ::core::ffi::c_int as ::core::ffi::c_double) > 1.5f64 {\n'
              '            fmod($VALUE, 2 as ::core::ffi::c_int as ::core::ffi::c_double)\n'
              '                - 2 as ::core::ffi::c_int as ::core::ffi::c_double\n'
              '        } else if fmod($VALUE, 2 as ::core::ffi::c_int as ::core::ffi::c_double) < -0.5f64 {\n'
              '            fmod($VALUE, 2 as ::core::ffi::c_int as ::core::ffi::c_double)\n'
              '                + 2 as ::core::ffi::c_int as ::core::ffi::c_double\n'
              '        } else {\n'
              '            fmod($VALUE, 2 as ::core::ffi::c_int as ::core::ffi::c_double)\n'
              '        }\n'
              '    };\n'
              '}\n')
RUST_TYPES = {'int': '::core::ffi::c_int', 'double': '::core::ffi::c_double'}


def restore(name, text, original):
    """Restore original macro names at their actual use sites; return the record."""
    assert hashlib.sha256(original.encode()).hexdigest() == SOURCE_SHA256[name]
    tokens = original_tokens(original)
    record = dict(original_sha256=SOURCE_SHA256[name],
                  helper_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest())
    assert text.count(NULL_DEFINITION) == 1
    marker = '\npub const ' + {'esp': 'MaxRn1', 'analysis_cwf_col': 'PI',
                               'analysis_cwf_noncol': 'PI'}.get(name, 'Host_ID') + ':'
    assert text.count(marker) == 1
    definitions = []

    # MPI handle macros keep their names at every actual use.
    if name in ('polB', 'calB', 'Z2FH'):
        text, definitions, record['MPI_handle_uses'] = restore_mpi_handles(
            text, tokens, ['MPI_COMM_WORLD', 'MPI_INT', 'MPI_DOUBLE', 'MPI_SUM'])
        assert 'CGlobals::ompi_mpi_' not in text, name

    # Function-like macros of calB/Z2FH at their original sites.
    if name in ALLOCATE_SITES:
        sites = []
        for match in ALLOCATE_PATTERN.finditer(original):
            ctype, variable, size = match[1], match[2], match[3]
            rtype = RUST_TYPES[ctype]
            pattern = (r'let mut ' + variable + r': \*mut ' + re.escape(rtype) + r' = malloc\(\s*\(::core::mem::size_of::<'
                       + re.escape(rtype) + r'>\(\) as size_t\)\s*\.wrapping_mul\(' + size + r' as size_t\),?\s*\)\s*as \*mut '
                       + re.escape(rtype) + r';')
            text, count = re.subn(pattern, 'ALLOCATE!(' + rtype + ', ' + variable + ', ' + size + ');', text)
            assert count == 1, (name, variable, count)
            sites.append([ctype, variable, size])
        deallocated = re.findall(r'\bDEALLOCATE\((\w+)\);', original)
        for variable in deallocated:
            pattern = (r'free\(' + variable + r' as \*mut ::core::ffi::c_void\);\s*' + variable + r' = '
                       + NULL_TYPE + r';')
            text, count = re.subn(pattern, 'DEALLOCATE!(' + variable + ');', text)
            assert count == 1, (name, variable, count)
        literal = '"Error: \\"' + name + '\\" is available only for non-collinear cases.\\n"'
        assert original.count('PRINTFF(' + literal + ');') == 1
        pattern = (r"'port_c_scope_(\d+): \{\s*printf\(\s*(b\"Error: \\\"" + name +
                   r"\\\" is available only for non-collinear cases\.\\n\\0\" as \*const u8\s+as \*const ::core::ffi::c_char),?\s*\);"
                   r"\s*fflush\(CGlobals::stdout\);\s*\}")
        printff = re.findall(pattern, text)
        text, count = re.subn(pattern, lambda m: 'PRINTFF!(' + re.sub(r'\s+', ' ', m[2]) + ');', text)
        assert count == 1, (name, 'PRINTFF', count)
        rules = ALLOCATE_RULES + DEALLOCATE_RULES + PRINTFF_RULES
        mod2 = []
        if name == 'Z2FH':
            assert tokens.count('MOD2') == 12
            expansion = MOD2_RULES.split('=> {\n', 1)[1].rsplit('    };', 1)[0]
            for index in range(6):
                value = 'Z2[' + str(index) + ' as ::core::ffi::c_int as usize]'
                pattern = tokens_pattern(expansion.replace('$VALUE', value))
                text, count = re.subn(pattern, 'MOD2!(' + value + ')', text)
                assert count == 2, (index, count)
                mod2.append(dict(argument='Z2[' + str(index) + ']', sites=count))
            rules += MOD2_RULES
        text = text.replace(marker, '\n' + rules.rstrip('\n') + marker, 1)
        record['function_like_macros'] = dict(
            ALLOCATE=sites, DEALLOCATE=deallocated,
            PRINTFF=dict(sites=1, do_while_zero_body_scope=int(printff[0][0]),
                         representation='block body of the original do { printf; fflush(stdout); } while(0)'),
            MOD2=mod2)
        for macro, uses in (('ALLOCATE', len(sites)), ('DEALLOCATE', len(deallocated)), ('PRINTFF', 1),
                            ('MOD2', 12 if name == 'Z2FH' else 0)):
            assert tokens.count(macro) == uses, (macro, tokens.count(macro))
            assert len(re.findall(r'\b' + macro + r'!\(', text)) == uses, macro

    # NULL at its original uses (assignment, call argument and pointer tests).
    null_uses = tokens.count('NULL')
    restored = {}
    if name in ('polB', 'calB', 'Z2FH'):
        target = 'CGlobals::expOLP' if name == 'polB' else 'CGlobals::expOLP_HWF'
        text, restored['global_assignment'] = re.subn(
            r'(\b' + re.escape(target) + r' = )' + NULL_TYPE, r'\1NULL.cast::<\2>()', text)
        text, restored['in_0_assignment'] = re.subn(
            r'(\*fresh\d+ = )' + NULL_TYPE, r'\1NULL.cast::<\2>()', text)
        text, restored['zhegv_argument'] = re.subn(
            r'(&raw mut fsize2,\s*matrix2,\s*&raw mut fsize2,\s*)' + NULL_TYPE, r'\1NULL.cast::<\2>()', text)
        restored['gettimeofday_argument'] = len(re.findall(r'gettimeofday\(&raw mut timev, NULL\)', text))
        assert restored == dict(global_assignment=1, in_0_assignment=1, zhegv_argument=1,
                                gettimeofday_argument=1), restored
    elif name == 'esp':
        text, restored['pointer_tests'] = re.subn(r'if !fp\.is_null\(\)', 'if fp != NULL.cast::<FILE>()', text)
        assert restored == dict(pointer_tests=4), restored
    else:
        text, restored['pointer_tests'] = re.subn(r'if !fp\.is_null\(\)', 'if fp != NULL.cast::<FILE>()', text)
        assert restored == dict(pointer_tests=1), restored
    assert sum(restored.values()) == null_uses, (name, restored, null_uses)
    in_macro = 1 if name in ALLOCATE_SITES else 0
    assert rust_tokens(text).count('NULL') == null_uses + 1 + in_macro, name
    record['NULL'] = dict(original_uses=null_uses, restored=restored, DEALLOCATE_body_use=in_macro)

    # Constant-false print_data branches: remove the opaque generation marker.
    if name in ('analysis_cwf_col', 'analysis_cwf_noncol'):
        text, removed = re.subn(r'\n\s*fn ' + PRINT_DATA_MARKER + r'\(\) -> ::core::ffi::c_int;', '', text)
        text, uses = re.subn(r'\b' + PRINT_DATA_MARKER + r'\(\) != 0\b', 'print_data != 0', text)
        assert removed == 1 and uses == 3 == tokens.count('print_data') and PRINT_DATA_MARKER not in text
        assert not re.search(r'\bpub const print_data\b', text)
        definitions.append('pub const print_data: ::core::ffi::c_int = 0 as ::core::ffi::c_int;')
        record['print_data'] = dict(original_uses=3, restored_branches=uses, marker_removed=True)

    # esp array bounds: actual declarations keep their macro; parameters decay.
    if name == 'esp':
        array_source, decayed = re.subn(r'\b(char\s+(?:Species|str1|str2))\s*\[\s*YOUSO10\s*\]', r'\1[]', original)
        assert decayed == 6, decayed
        # The three setvbuf(fp,fp_buf,_IOFBF,fp_bsize) uses are under the inactive #ifdef xt3.
        xt3 = re.findall(r'#ifdef xt3\s+(.*?)#endif', original, re.S)
        assert len(xt3) == 3 and all(re.fullmatch(r'setvbuf\(fp,fp_buf,_IOFBF,fp_bsize\);\s*/\* setvbuf \*/\s*', b) for b in xt3)
        text, arrays = restore_array_macros(text, array_source, {'YOUSO10': 500, 'MAXBUF': 1024, 'fp_bsize': 1048576})
        record['arrays'] = dict(arrays, C_array_parameter_extent_decay=decayed,
                                inactive_xt3_setvbuf_fp_bsize_uses=len(xt3), xt3_enabled=False)

    unused = UNUSED_DEFINITIONS.get(name, {})
    definitions += unused_constants(text, original, unused)
    record['unused_original_definitions'] = list(unused)
    text = text.replace(marker, '\n' + '\n'.join(definitions) + marker, 1) if definitions else text

    # Every object-like macro of the unit is defined once and used at each original site.
    macros = re.findall(r'(?m)^#define\s+(\w+)(\(?)', original)
    checked = {}
    for macro, function_like in macros:
        uses = tokens.count(macro)
        rust = rust_tokens(text).count(macro)
        if function_like:
            assert rust == uses + 1, (name, macro, rust, uses)   # macro_rules! definition + invocations
        elif name == 'esp' and macro in ('YOUSO10', 'MAXBUF', 'fp_bsize'):
            # Each restored array declaration names the bound in its type and
            # initializer; six YOUSO10 parameters decay to pointers and the
            # three fp_bsize setvbuf uses are under the inactive #ifdef xt3.
            arrays = {'YOUSO10': 3, 'MAXBUF': 1, 'fp_bsize': 3}[macro]
            assert uses == arrays + {'YOUSO10': 6, 'MAXBUF': 0, 'fp_bsize': 3}[macro], (macro, uses)
            assert rust == 2 * arrays + 1, (macro, rust, uses)
        else:
            assert rust == uses + 1, (name, macro, rust, uses)
        checked[macro] = dict(original_uses=uses, Rust_tokens=rust, function_like=bool(function_like))
    record['macro_correspondence'] = checked
    return text, record
