"""Keep diff_geo's original macro uses in the connected Cartesian routines."""
import re

from source_text import original_tokens
from unit_connection import constant_uses, verify_constants


def translation_copy(data):
    """Keep the original old-style, zero-argument call through a marker.

    The frontend cannot lower that call against the later two-argument
    definition. Only the translation copy uses the marker; restoration casts
    the actual original function to the original call's zero-argument ABI.
    """
    marker = b'Port_diff_geo_generate_vec_without_prototype'
    assert marker not in data
    assert len(re.findall(rb'void generate_vec\(double \*\*xyz1, double \*\*xyz2\)', data)) == 1
    active, declarations = re.subn(rb'(?m)^void generate_vec\(\);$',
                                  b'void generate_vec();\nvoid '+marker+b'(void);', data)
    active, calls = re.subn(rb'(?m)^([ \t]*)generate_vec\(\);[ \t]*$',
                           lambda match: match[1]+marker+b'();', active)
    assert declarations == calls == 1
    return active, dict(function='generate_vec', marker=marker.decode(),
                        original_call_arguments=0, original_definition_arguments=2,
                        original_branch='main: anal_switch == 4',
                        CLI_reachability_not_claimed=True,
                        original_call_has_undefined_behavior_if_reached=True,
                        restoration_required_before_compilation=True)


def restore(text, original):
    expected = {'fp_bsize': '1048576', 'PI': '3.1415926535897932384626'}
    tokens, uses = original_tokens(original), constant_uses(original, expected)
    assert uses == {'fp_bsize': 5, 'PI': 12}, uses
    assert tokens.count('NULL') == 3 and tokens.count('_IOFBF') == 3

    marker = 'Port_diff_geo_generate_vec_without_prototype'
    text, declarations = re.subn(r'\bfn\s+'+marker+r'\s*\(\s*\)\s*;', '', text)
    signature = ('unsafe extern "C" fn(*mut *mut ::core::ffi::c_double, '
                 '*mut *mut ::core::ffi::c_double)')
    call = ('/* Retain the original main old-style zero-argument call. '
            'The missing definition arguments make this call undefined if reached. */\n'
            '::core::mem::transmute::<'+signature+', unsafe extern "C" fn()>(generate_vec)()')
    text, calls = re.subn(r'\b'+marker+r'\s*\(\s*\)', lambda _: call, text)
    assert declarations == calls == 1 and marker not in text

    verify_constants(text, {'PI': expected['PI']}, uses)
    assert re.search(r'pub const NULL: \*mut ::core::ffi::c_void', text)
    return text, dict(definitions=expected, original_uses=uses, PI_runtime_uses=12,
                     old_style_generate_vec_call=dict(original_arguments=0,
                         definition_arguments=2, marker_removed=True,
                         representation='original function cast to zero-argument C ABI',
                         CLI_reachability_not_claimed=True,
                         original_undefined_call_not_claimed_defined=True))
