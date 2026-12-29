"""Preserve the four original jx numerical units after common ABI connection.

The generated numerical bodies already retain their original names and scopes.
Only expanded MPI constants and the unused source-local measure_time macro need
restoration. The original constant-false LNO diagnostic remains in the source.
"""
import hashlib
import re

from source_text import function_names, original_tokens, scope_block
from identifier_audit import strip_c
from jx_tools_identifiers import DEFINITIONS
from unit_connection import (MPI_HANDLES, restore_mpi_handles, statement, typed_nodes, unused_constants,
                             verify_constants)


SOURCE_SHA256 = {
    'jx_cluster': '47ce5cd780f1ea5143b493a82c30134c5d4cecb31e70e3156860c578d90d8ec1',
    'jx_band_psum': 'fa252d5c35ce9d3cd535b7170189e5c76b4b253f71e0cf2588dee525023e6e61',
    'jx_band_indiv': '905cc0946cb304721335767651dfb1aa50561659639a024b5b43f8f50f0f9d43',
    'jx_LNO': 'c8d29f4e23572c86b74005578648ee313d9d5e8a38e7a030bc89cff2a04e44e5',
}


def restore(name, text, original_text, typed):
    assert name in SOURCE_SHA256
    assert hashlib.sha256(original_text.encode()).hexdigest() == SOURCE_SHA256[name]
    original = strip_c(original_text)
    tokens = original_tokens(original_text)
    assert not re.search(r'^\s*#pragma\s+omp\b', original, re.M)
    expected_functions = {
        'jx_cluster': ['Jij_cluster', 'Jij_cluster_partial_mat_calc'],
        'jx_band_psum': ['Jij_band_psum', 'Jij_band_psum_partial_mat_calc'],
        'jx_band_indiv': ['Jij_band_indiv'],
        'jx_LNO': ['LNO_alloc', 'LNO_free', 'LNO_Col_Diag', 'LNO_occ_trns_mat'],
    }[name]
    assert function_names(text) == expected_functions, (name, function_names(text))

    text, definitions, uses = restore_mpi_handles(text, tokens, ['MPI_DOUBLE', 'MPI_SUM'])
    text += ''.join('\n' + definition + '\n' for definition in definitions)
    mpi_uses = {'jx_cluster': 0, 'jx_band_psum': 2, 'jx_band_indiv': 4, 'jx_LNO': 0}[name]
    assert set(uses.values()) == {mpi_uses}, (name, uses)
    constants = {macro: dict(original_uses=count, restored_uses=count, external_symbol=MPI_HANDLES[macro][0])
                 for macro, count in uses.items() if count}

    preserved = {
        'jx_cluster': {'Host_ID': 2},
        'jx_band_psum': {'Host_ID': 2, 'Flag_interactive': 1},
        'jx_band_indiv': {'Host_ID': 2, 'Flag_interactive': 1, 'PI': 1},
        'jx_LNO': {},
    }[name]
    assert {macro: tokens.count(macro) for macro in preserved} == preserved, name
    values = {macro: DEFINITIONS[macro] for macro in preserved}
    verify_constants(text, values, preserved)
    constants.update({macro: dict(value=values[macro], original_uses=count, preserved_uses=count)
                      for macro, count in preserved.items()})

    fixed_diagnostic = None
    if name == 'jx_LNO':
        text += '\n' + unused_constants(text, original_text, dict(measure_time=0))[0] + '\n'
        constants['measure_time'] = dict(value=0, original_uses=0, restored_uses=0,
                                         unused_in_original=True)

        # This frontend retains the literal-false branch, unlike a few older
        # macro-false source units. Do not replace or reconstruct its body.
        nodes = typed_nodes(typed)
        scope = statement(nodes, 'jx_LNO.c', 11368, 'Compound([CStmtId(11369), CStmtId(11370), CStmtId(11371), '
                          'CStmtId(11372), CStmtId(11373), CStmtId(11374)])')
        assert scope['span']['begin_line'] == 258 and scope['span']['end_line'] == 286
        assert text.count('if 0 as ::core::ffi::c_int != 0 && myid == 0 as ::core::ffi::c_int {') == 1
        start, end = scope_block(text, 11368)
        body = text[start:end]
        preserved_scopes = []
        for (kind, identity), node in nodes.items():
            span = node.get('span', {})
            if (kind == 'stmt' and node.get('source', '').endswith('/jx_LNO.c')
                    and 258 <= span.get('begin_line', 0) <= span.get('end_line', 0) <= 286
                    and node['kind_debug'].startswith(('Compound(', 'ForLoop '))):
                assert body.count("'port_c_scope_" + str(identity) + ': {') == 1, identity
                preserved_scopes.append(dict(identity=identity, source_span=span,
                                              kind=node['kind_debug'].split('(', 1)[0].split(' ', 1)[0]))
        assert len(preserved_scopes) == 19
        assert len(re.findall(r'\bprintf\s*\(', body)) == 6
        for pattern, count in [
                (r'\bB\s*\.offset\(\s*\(j\s*\*\s*tno1\s*\+\s*i\)\s*as\s+isize\s*,?\s*\)', 2),
                (r'\bIWORK\s*\.offset\(\s*k\s+as\s+isize\s*,?\s*\)', 1),
                (r'\bVR\s*\.offset\(\s*\(LDVR\s*\*\s*l\s*\+\s*i\)\s*as\s+isize\s*,?\s*\)', 1),
                (r'\bVL\s*\.offset\(\s*\(LDVL\s*\*\s*l\s*\+\s*j\)\s*as\s+isize\s*,?\s*\)', 1)]:
            assert len(re.findall(pattern, body)) == count
        fixed_diagnostic = dict(
            condition='0 && myid==0', original_scope=11368,
            source_span=scope['span'], preserved_without_body_edits=True,
            body_sha256=hashlib.sha256(body.encode()).hexdigest(),
            scopes=sorted(preserved_scopes, key=lambda item: item['identity']),
            runtime_reached=False)

    return text, dict(original_sha256=SOURCE_SHA256[name],
                      original_functions=expected_functions, constants=constants,
                      openmp_regions=0, numerical_body_edits=0,
                      fixed_false_diagnostic=fixed_diagnostic,
                      original_null_uses=tokens.count('NULL'))
