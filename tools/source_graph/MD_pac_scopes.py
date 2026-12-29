"""Recover the original NPT schedule loop/conditional compounds without renaming."""
import re

from source_scope_correspondence import loop_over, lost_scopes, verify as verify_function
from unit_connection import restore_scope

ORIGINAL_SHA256 = '0fca0a70e47c2c54677774e9d723eecb503224fdef5272e9e188396cda2ab18f'
LOOPS = (
    ('NPT_NH_WV','TempNum',14804,16695,16700), ('NPT_NH_WV','PreNum',14811,16481,16486),
    ('NPT_NH_PR','TempNum',18783,20441,20446), ('NPT_NH_PR','PreNum',18790,20228,20233),
    ('NPT_VS_WV','TempNum',21593,23406,23411), ('NPT_VS_WV','PreNum',21597,23186,23191),
    ('NPT_VS_PR','TempNum',25345,26979,26984), ('NPT_VS_PR','PreNum',25349,26759,26764))


def restore(text, original, typed):
    nodes, record = lost_scopes(text, original, ORIGINAL_SHA256, typed, 'source/MD_pac.c', [
        (identity, 'Compound(') for *_, compound, conditional in LOOPS for identity in (compound, conditional)])
    lines = original.decode().splitlines(keepends=True)
    for _, limit, loop, compound, conditional in LOOPS:
        node = loop_over(nodes, 'source/MD_pac.c', loop, compound)
        header = lines[node['span']['begin_line']-1]
        assert re.search(r'for\s*\(\s*i\s*=\s*1;\s*i\s*<=\s*'+limit+r';\s*i\+\+\s*\)', header)
        text = restore_scope(text, loop, r'\bwhile\s+i\s*<=\s*CGlobals::'+limit+r'\s*\{', compound,
                             step='i += 1;', exit_arm=r'\bbreak\s*;', separate_lines=True)
        text = restore_scope(text, compound, r'\bif\s+iter_begin\s*<\s*iter\s*&&\s*iter\s*<=\s*iter_end\s*\{',
                             conditional, (loop, 'break', 1), separate_lines=True)
    return text, dict(record, increment_outside_original_body=8, exit_to_existing_original_for_scope=8)


def verify(path, generated, reference, parser):
    functions = sorted({row[0] for row in LOOPS})
    proofs = [verify_function(path,generated,reference,parser,fn,ORIGINAL_SHA256) for fn in functions]
    return dict(**{k:v for k,v in proofs[0].items() if k not in ('function','bindings','compiler_temporaries','lexical_references')},
                functions=[dict(function=p['function'],declarations=len(p['bindings']),
                                lexical_references=p['lexical_references']) for p in proofs],
                bindings=[dict(function=p['function'],**b) for p in proofs for b in p['bindings']],
                lexical_references=sum(p['lexical_references'] for p in proofs),
                compiler_temporaries=sum((p['compiler_temporaries'] for p in proofs),[]))
