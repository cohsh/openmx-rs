"""Recover the original C scopes around TRAN_Check_Region's structured loops.

The frontend lowered the exiting goto to a loop break, losing the enclosing
scope markers. Restore those scopes without renaming any binding. Original
source bytes and typed statement identities are required, not inferred from
successful numerical examples.
"""
import re

from source_scope_correspondence import loop_over, lost_scopes, verify as verify_function
from source_text import braces, matches, position, substituted
from unit_connection import restore_scope, statement

ORIGINAL_SHA256 = 'bbad2eb698c3c9e89668ac64ce86692a8f114756f2c8225686df5c7e2ad96145'
FOR_SCOPES = (('ct_AN', 3530, 3545), ('ct_BN', 3552, 3556),
              ('iy', 3565, 3569), ('iz', 3570, 3574))
IF_SCOPES = (('ct_AN', 3548), ('ct_BN', 3559), ('len', 3580))


def restore(text, original, typed):
    file = 'source/TRAN_Check_Region.c'
    nodes, record = lost_scopes(text, original, ORIGINAL_SHA256, typed, file, [
        *(row for _, loop, body in FOR_SCOPES for row in ((loop, 'ForLoop '), (body, 'Compound('))),
        *((identity, 'Compound(') for _, identity in IF_SCOPES)])
    source = original.decode()
    assert len(re.findall(r'\bgoto\s+lastproc\s*;', source)) == 1
    assert len(re.findall(r'(?m)^\s*lastproc\s*:', source)) == 1
    for name, loop, body in FOR_SCOPES:
        node = loop_over(nodes, file, loop, body)
        assert re.match(r'for\s*\(\s*'+name+r'\s*=', source[position(source, node['span']):])
    statement(nodes, file, 3581, 'Compound(')

    entry = re.search(r'\bpub\s+unsafe\s+extern\s+"C"\s+fn\s+TRAN_Check_Region\b', text)
    assert entry is not None
    opening = text.index('{', entry.end())
    pairs = braces(text)
    end = pairs[opening]
    body = text[opening+1:end]
    # Each range is a block interior or a whole loop with a brace-free initializer,
    # so successive restorations can nest but cannot cross.
    for name, loop, compound in FOR_SCOPES:
        head = r'\bwhile\s+'+name+r'\s*<=[^{}]*\{'
        test, = matches(head, body)
        init = r'\b'+name+r'\s*=\s*[^;{}]+;'
        matches(init, body[:test.start()])
        body = restore_scope(body, None, init + r"\s*(?:'s_35\s*:\s*)?" + head, loop, around=True, separate_lines=True)
        # Only iz has its increment in the false arm. The true arm exits the outer loop.
        exit_arm = r"error\s*=\s*1\s+as\s+::core::ffi::c_int\s*;\s*break\s+'s_35\s*;" if name == 'iz' else None
        body = restore_scope(body, loop, head, compound, step=re.compile(r'\b'+name+r'\s*\+=\s*1\s*;'),
                             exit_arm=exit_arm, separate_lines=True)
    for name, identity in IF_SCOPES:
        pattern = r'\bif\s+len\s*<=\s*rcutAB\s*\{' if name == 'len' else (
            r'\bif\s+\*CGlobals::TRAN_region\.offset\('+name+r'\s+as\s+isize\)[^{}]*\{')
        if name == 'ct_BN':
            first = re.search(pattern, body)
            assert first and '||' in first[0]
            pattern = re.escape(first[0])
        body = restore_scope(body, None, pattern, identity, separate_lines=True)
    body = substituted(r"'s_35\b(?=\s*[:;])", "'lastproc", body, 2)
    result = text[:opening+1]+body+text[end:]
    assert len(braces(result)) == len(pairs)+len(record['restored_c_scopes'])-1
    return result, dict(record, for_increment_recovered_outside_body='iz', original_exit_label='lastproc',
                        generated_exit_label_before='s_35', retained_exit_label='lastproc')


def verify(path, generated, reference, parser):
    proof = verify_function(path, generated, reference, parser, 'TRAN_Check_Region', ORIGINAL_SHA256)
    assert len(proof['bindings']) == 25
    return proof
