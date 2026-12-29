"""Frontend adaptation and restoration for the exact_exchange units.

ker_cp_decomp.c, ker_cp_decomp2.c and ker_cp_decomp3.c select their initial
factor matrices with constant conditions (`if (0)`, `else if (1)`,
`else if (0)`). The C frontend drops statically dead branches, so a pinned
translation copy passes each constant through an opaque marker; connection
(tools/source_graph/exx_connect.py) restores the original constant before
compilation. The marker has no implementation and is never executed. The
fixed reference is never edited.
"""
import re

from unit_connection import (adapted_frontend, add_definitions, c_macros, check_macros, original_tokens, restore_array_macros,
                             sha, sized_arrays, strip_c, unused_constants, verified_array_expansion)
from identifier_audit import c_parse, cpp_active
from source_text import finish_declaration, function_span, matches, replacements

PATH_FIELDS = ('path_cachedir',)
CACHE_DIR = 'g_exx_cachedir'
INTERFACE = 'exx_interface_openmx'
DECLARATION_ONLY = 'EXX_Cluster'


def openmx_switches(header):
    """The empty define represents presence, not an integer supplied by C."""
    switches = {'EXX_USE_MPI': '', 'EXX_MIX_DM': '1'}
    check_macros(header, switches)
    active = {}
    cpp_active(strip_c(header), active)
    assert all(active.get(name) == value for name, value in switches.items()), active
    excluded = {'nompi': '1'}
    cpp_active(strip_c(header), excluded)
    assert 'EXX_USE_MPI' not in excluded, excluded
    return switches


def restore_interface(text, definition, interface):
    """Restore the two selected conditions and the unused prototype dropped by the frontend."""
    switches = openmx_switches(definition)
    const, = unused_constants(text, definition, {'EXX_MIX_DM': switches['EXX_MIX_DM']})
    text = add_definitions(text, [
        '// EXX_USE_MPI is an empty define in the original Linux MPI configuration.',
        'pub const EXX_USE_MPI: bool = true;', const], 'pub const EXX_SYSTEM_PERIODIC:')
    # No body, alias or call to force a relocation. The ABI probe checks the
    # types against the original header independently of this translation.
    params, = c_parse(interface).prototypes[DECLARATION_ONLY]
    types = ('*mut *mut ::core::ffi::c_double', '*mut ::core::ffi::c_double',
             '*mut EXX_t', '*mut *mut *mut dcomplex', '*const ::core::ffi::c_int')
    args = ', '.join(f'{name}: {kind}' for name, kind in zip(params, types, strict=True))
    step, = matches(r'\bfn EXX_Step2\(', text)
    at = finish_declaration(text, step.start())
    edits = [(at, at, '', f'\n    pub fn {DECLARATION_ONLY}({args});')]
    log, = matches(r'\bEXX_Log_Print\(\s*b"MPI MODE ', text)
    start, end = function_span(text, 'EXX_Simple_Mixing_DM')
    weights, = matches(r'\bw2\s*=\s*1\.0f64\s*-\s*mix_wgt\s*;\s*', text[start:end])
    for a, b, condition in ((log.start(), finish_declaration(text, log.start()), 'EXX_USE_MPI'),
                            (start + weights.end(), end-1, 'EXX_MIX_DM != 0')):
        body = text[a:b]
        edits.append((a, b, body, 'if ' + condition + ' {\n' + body.strip() + '\n}'))
    return replacements(text, edits)


def header_constants(header):
    """Object-like integer macros of exx.h, excluding its empty include guard."""
    values = {name: body[0][1][0] for name, body in c_macros(strip_c(header)).items() if body[0][1]}
    check_macros(header, values)
    assert len(values) == 4 and 'EXX_PATHLEN' in values
    return values


def path_arrays(text, original, header, macros, *, verify=False):
    """Restore the compiler-folded lengths or require those exact sites in the product."""
    declarations = sized_arrays(original, 'EXX_PATHLEN')
    external = CACHE_DIR not in declarations and CACHE_DIR in original_tokens(original)
    if external:
        # The declaration in exx.h uses EXX_PATHLEN. The caller's PATHLEN has
        # the same value but does not determine the size of this array.
        words = original_tokens(header)
        assert words.count(CACHE_DIR) == 1, CACHE_DIR
        at = words.index(CACHE_DIR)
        declaration = words[at-2:at+5]
        assert declaration == ['extern', 'char', CACHE_DIR, '[', 'EXX_PATHLEN', ']', ';'], declaration
        original += '\n' + ' '.join(declaration)
    elif not declarations:
        return text, {}
    transform = verified_array_expansion if verify else restore_array_macros
    result, records = transform(text, original, {'EXX_PATHLEN': macros['EXX_PATHLEN']}, header, fields=PATH_FIELDS)
    if external:
        records['EXX_PATHLEN']['external_declarations'] = [CACHE_DIR]
    return result, records['EXX_PATHLEN']


MARKER_CONSTANT = 'Port_exx_constant'
# Original constant conditions per unit, in source order.
CONSTANT_BRANCHES = {
    'ker_cp_decomp': [('if', '0')],
    'ker_cp_decomp2': [('if', '0'), ('else if', '1'), ('else if', '0')],
    'ker_cp_decomp3': [('if', '0')],
}


def prepare_frontend(name, data, folder):
    """Return the marker declaration flags and the pinned translation copy."""
    assert name in CONSTANT_BRANCHES, name
    source = data.decode()
    pattern = re.compile(r'(?m)^(\s*)(if|else if) \(([01])\)\{')
    found = [(m[2], m[3]) for m in pattern.finditer(source)]
    assert found == CONSTANT_BRANCHES[name], (name, found)
    active = pattern.sub(lambda m: m[1] + m[2] + ' (' + MARKER_CONSTANT + '(' + m[3] + ')){', source).encode()
    correspondence = dict(constant_branches=[dict(keyword=k, value=v) for k, v in found],
                          marker=MARKER_CONSTANT, translation_copy_sha256=sha(active),
                          restoration_required_before_compilation=True)
    return adapted_frontend(name, data, folder, correspondence, 'int ' + MARKER_CONSTANT + '(int Port_value);', active)


def restore_constants(name, text):
    """Replace each marker call by the original constant condition."""
    expected = CONSTANT_BRANCHES.get(name, [])
    text = re.sub(r'\n\s*fn ' + MARKER_CONSTANT + r'\(Port_value: ::core::ffi::c_int\) -> ::core::ffi::c_int;',
                  '', text)
    values = re.findall(MARKER_CONSTANT + r'\(([01]) as ::core::ffi::c_int\) != 0', text)
    assert values == [v for _, v in expected], (name, values)
    text = re.sub(MARKER_CONSTANT + r'\(([01]) as ::core::ffi::c_int\) != 0',
                  r'\1 as ::core::ffi::c_int != 0', text)
    assert MARKER_CONSTANT not in text
    return text, dict(constant_branches=len(values))
