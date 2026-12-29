"""Preserve jx_tools.h constants, including its three unused definitions."""
import re

from source_text import original_tokens
from unit_connection import check_macros, verify_constants

# The constants of source/jx_tools.h, which the jx units share.
DEFINITIONS = {'Host_ID': '0', 'Flag_interactive': '0', 'printout': '0', 'PI': '3.1415926535897932384626'}


def restore(text, original, header):
    check_macros(header, DEFINITIONS)
    tokens = original_tokens(original)
    uses = {name: tokens.count(name) for name in DEFINITIONS}
    assert uses == {'Host_ID': 0, 'Flag_interactive': 0, 'printout': 0, 'PI': 4}, uses
    added = [name for name in DEFINITIONS if not re.search(r'\bpub\s+const\s+' + name + r'\s*:', text)]
    for name in added:
        assert uses[name] == 0, 'active PI uses must retain their named definition'
        text += '\npub const ' + name + ': ::core::ffi::c_int = ' + DEFINITIONS[name] + ';\n'
    verify_constants(text, DEFINITIONS, uses)
    return text, dict(header='source/jx_tools.h', definitions=DEFINITIONS,
                     original_uses=uses, restored_unused_definitions=added)
