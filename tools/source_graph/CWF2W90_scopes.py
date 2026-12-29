"""Restore the original directory iteration body containing CWF2W90's path."""
import re

from source_scope_correspondence import lost_scopes, verify as verify_function
from source_text import matches, scope_block
from unit_connection import restore_scope

ORIGINAL_SHA256 = '4235205f1b36b288b1d0a9a359c08bcaf6500dd27fdb7856b34b1979287b306b'
BODY_ID = 11958
BODY = 'Compound([CStmtId(11959), CStmtId(11960), CStmtId(11961), CStmtId(11962), CStmtId(11963)])'


def restore(text, original, typed):
    _, record = lost_scopes(text, original, ORIGINAL_SHA256, typed, 'source/CWF2W90.c', [(BODY_ID, BODY)])
    span = record['restored_c_scopes'][0]['source_span']
    assert (span['begin_line'],span['begin_column'],span['end_line'],span['end_column']) == (328,42,336,8)
    lines = original.decode().splitlines(keepends=True)
    assert re.search(r'while\s*\(\(de\s*=\s*readdir\(dp\)\)\s*!=\s*NULL\)\s*\{', lines[327])
    # The lowered condition belongs outside the original while-body compound.
    head = r'\bloop\s*\{\s*de\s*=\s*readdir\(dp\);\s*if\s+de\.is_null\(\)\s*\{\s*break;\s*\}'
    loop_label = 'port_CWF2W90_directory_entries'
    result = restore_scope(text, None, head, BODY_ID, (loop_label, 'continue', 2), separate_lines=True)
    start, end = scope_block(result, BODY_ID)
    body = result[start:end-1]
    matches(r'\blet\s+mut\s+path\s*:', body)
    matches(r'\bstrcmp\s*\(', body, 2)
    assert re.search(r'\bunlink\([^;]+;\s*$', body)
    return result, dict(record, condition_evaluation_outside_body=True, auxiliary_while_label=loop_label,
                        explicit_continue_destinations=2)


def verify(path, generated, reference, parser):
    return verify_function(path, generated, reference, parser, 'CWF2W90', ORIGINAL_SHA256)
