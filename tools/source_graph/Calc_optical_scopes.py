"""Recover the original band-pair loop body around optical matrix elements."""
import re

from source_scope_correspondence import loop_over, lost_scopes, verify as verify_function
from source_text import scope_block
from unit_connection import restore_scope

ORIGINAL_SHA256 = '3e402472c147f6609122657ed6b5c745e3c48475bdec0c4c87925b9832f74f30'


def restore(text, original, typed):
    nodes, record = lost_scopes(text, original, ORIGINAL_SHA256, typed, 'source/Calc_optical.c', [(12807, 'Compound(')])
    loop_over(nodes, 'source/Calc_optical.c', 12803, 12807)
    span = record['restored_c_scopes'][0]['source_span']
    assert (span['begin_line'],span['begin_column'],span['end_line']) == (718,43,923)
    text = restore_scope(text, 12803, r'\bwhile\s+ul\b[^{}]+\s*\{', 12807,
                         step=re.compile(r'\bul\s*=\s*ul\.wrapping_add\(1\);'), separate_lines=True)
    start, end = scope_block(text, 12807)
    body = text[start:end]
    assert 'let mut dfd_x_kw:' in body and 'if !(dfd_x_kw == 0.0f64)' in body
    return text, dict(record, increment_outside_original_body='ul', zero_occupation_difference_guard_preserved=True)


def verify(path, generated, reference, parser):
    return verify_function(path, generated, reference, parser, 'Calc_band_optical_col_1', ORIGINAL_SHA256)
