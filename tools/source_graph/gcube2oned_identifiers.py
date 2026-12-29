"""Restore gcube2oned's macro names in the connected original source body."""
import re

from source_text import original_tokens
from unit_connection import constant_uses, restore_array_macros, share_setvbuf, unused_constants, verify_constants


def restore(text, original):
    expected = {'fp_bsize': '1048576', 'Hartree2eV': '27.2113845', 'BohrR': '0.529177249'}
    uses = constant_uses(original, expected)
    assert uses == {'fp_bsize': 2, 'Hartree2eV': 0, 'BohrR': 1}, uses

    text, arrays = restore_array_macros(text, original, {'fp_bsize': 1048576})
    text = share_setvbuf(text)
    assert len(re.findall(r'\bfp_bsize\s+as\s+size_t\b', text)) == 1
    assert len(re.findall(r'\bstep\s*=\s*BohrR\b', text)) == 1
    verify_constants(text, {'BohrR': expected['BohrR']}, uses)
    definition, = unused_constants(text, original, {'Hartree2eV': expected['Hartree2eV']})
    text = text.replace('pub const BohrR:', definition + '\npub const BohrR:')

    # The original pointer comparison uses the stdlib NULL macro. Retain the
    # name at that comparison instead of leaving only an unused definition.
    assert original_tokens(original).count('NULL') == 1
    text, count = re.subn(r'if !fp1\.is_null\(\)', 'if fp1 != NULL as *mut FILE', text)
    assert count == 1
    assert re.search(r'pub const NULL: \*mut ::core::ffi::c_void', text)
    assert len(re.findall(r'\bNULL\b', text)) == 2
    return text, dict(definitions=expected, original_uses=uses,
                     array_correspondence=arrays,
                     fp_bsize_runtime_uses=1, BohrR_runtime_uses=1,
                     Hartree2eV_originally_unused=True, NULL_comparisons=1)
