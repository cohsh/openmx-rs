"""Keep UCell_Box's unused extents unevaluated on ranks owning no atoms.

Construct_MPI_Data_Structure_Grid leaves +/-1e10 sentinels on such a rank.
The original float-to-int conversion is outside int32's domain; in the Rust
translation it saturates and the unused max-min+1 then overflows in dev mode.
All uses of Ng2/Ng3 are inside Mc_AN=1..Matomnum; Ng1 has no use outside the
OpenMP shared clause. Guard only these dead assignments, keeping every real
atom's expressions and ordering. Never emulate or certify the C undefined
conversions. The pinned reference is read only.
"""
import hashlib
import re


def guard(text, original):
    assert hashlib.sha256(original).hexdigest() == '21a6f6d9c483d004856e36f60e2a69d5c9a88390698a3a46996e5a3186240eb0', 'review the empty-rank proof for a changed original'
    source = original.decode()
    first = source.index('    Ng1 = Max_Grid_Index[1] - Min_Grid_Index[1] + 1;')
    last = source.index('    for (Mc_AN=1; Mc_AN<=Matomnum; Mc_AN++){', first)
    for k in (1, 2, 3):
        assert source.count(f'Ng{k} = Max_Grid_Index[{k}] - Min_Grid_Index[{k}] + 1;') == 1
    assert 'MGridListAtom[Mc_AN][Nc] = n1*Ng2*Ng3 + n2*Ng3 + n3;' in source[last:]
    pattern = r'(?m)^(?P<indent>[ \t]*)Ng1 = CGlobals::Max_Grid_Index\[[\s\S]*?;\s*Ng2 = [\s\S]*?;\s*Ng3 = [\s\S]*?;'
    matches = list(re.finditer(pattern, text))
    assert len(matches) == 1, 'expected the three original UCell_Box extents'
    match = matches[0]
    compact = re.sub(r'\s+', '', match[0])
    expected = ''.join(f'Ng{k}=CGlobals::Max_Grid_Index[{k}as::core::ffi::c_intasusize]'
                       f'-CGlobals::Min_Grid_Index[{k}as::core::ffi::c_intasusize]+1as::core::ffi::c_int;'
                       for k in (1, 2, 3))
    assert compact == expected, 'changed extent expressions must be reviewed'
    indent = match['indent']
    assert text[:match.start()].rfind('if CGlobals::Matomnum > 0') < text[:match.start()].rfind('Construct_MPI_Data_Structure_Grid();'), 'guard already present'
    replacement = (indent + '// Extents are unused when Matomnum == 0; avoid evaluating the empty-rank sentinels.\n'
                   + indent + 'if CGlobals::Matomnum > 0 as ::core::ffi::c_int {\n'
                   + '\n'.join('    ' + line for line in match[0].splitlines()) + '\n' + indent + '}')
    receipt = dict(source='source/truncation.c', function='UCell_Box',
                   original_sha256=hashlib.sha256(original).hexdigest(),
                   original_lines=[source.count('\n', 0, first) + 1, source.count('\n', 0, last) - 1],
                   guarded_assignments=['Ng1', 'Ng2', 'Ng3'], condition='Matomnum > 0',
                   reason='No extent is read when Matomnum == 0. Leave the dead expressions unevaluated; do not emulate undefined C conversions or disable overflow checks.')
    return text[:match.start()] + replacement + text[match.end():], receipt
