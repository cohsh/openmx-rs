"""Restore the standalone DOS units after the common C frontend."""
from openmp_regions import BUILD, Unit
from identifier_audit import cpp_active, rust_tokens
from source_text import matches, place, replaced, replacements, substituted
from unit_connection import ARRAY_MACROS, restore_array_macros, xt3_setvbuf


# setvbuf lines in the -Dxt3 translation unit. The other spelling is inside #if 0.
XT3_LINES = (386, 688, 1007, 1283, 1384, 1634, 1731, 2072, 2176, 2385, 2484, 3075)
XT3_DISABLED = 1879


def tetrahedron(text):
    # Keep the f2c decrements and all one-based subscripts. Only the final
    # dereference must be in bounds, including when callers pass element 0.
    for pointer, shifts, reads in (('et', 2, 47), ('at', 1, 17)):
        text = replaced(text, f'{pointer} = {pointer}.offset(-1);', f'{pointer} = {pointer}.wrapping_sub(1);', shifts)
        text = substituted(rf'\b{pointer}\.offset\(([1-4]) as ::core::ffi::c_int as isize\)',
                           rf'{pointer}.wrapping_add(\1)', text, reads)
    return text


def disabled_open(unit, call):
    """Keep the whole #if 0 around the first Spectra_Tetrahedron open, including its nested #ifdef."""
    lines = unit.original_text.splitlines()
    assert lines[1867] == '#if 0' and lines[1886] == '#endif'
    anchor, = matches(r'printf\(\s*b"<Spectra_Tetrahedron> start\\n\\0"[^;]*;\s*(?=Max_tnoA\s*=)', unit.text)
    assert unit.entry(anchor.start())[1] == 'Spectra_Tetrahedron'
    block = r'''// DosMain.c:1868-1887 encloses this open in #if 0 even under xt3.
#[cfg(any())]
{
    if strlen(basename) == 0 {
        strcpy(file_Dos.as_mut_ptr(), extension);
    } else {
        sprintf(file_Dos.as_mut_ptr(), c"%s.%s".as_ptr(), basename, extension);
    }
    fp_Dos = fopen(file_Dos.as_ptr(), c"w".as_ptr());
    if fp_Dos == NULL.cast() {
''' + call.rstrip() + r'''
        printf(c"cannot open a file %s\n".as_ptr(), file_Dos.as_mut_ptr());
        return;
    }
    printf(c"<Spectra_Tetrahedron> make %s\n".as_ptr(), file_Dos.as_mut_ptr());
}
'''
    return anchor.end(), anchor.end(), '', block


def restore_dos_xt3(unit):
    """Map each conditional call to its own C failure block, even when other opens use the same stream."""
    record = unit.buffered_output(13, r'fp(?:_Dos)?', 'fp_buf')
    active = cpp_active(unit.original, dict(BUILD, xt3='1'))[0]
    lines = tuple(place(active, m.start())[0] for m in matches(r'\bsetvbuf\(', active, len(XT3_LINES)))
    assert lines == XT3_LINES and 'setvbuf' not in unit.tokens, lines
    # Include both failures without an xt3 call. A swap with either one must
    # be detected even if the other twelve scope labels are still in order.
    count = unit.tokens.count('fopen')
    opens = matches(r'if\s*\(\s*\((fp_Dos|fp)=fopen\((file_Dos|file_ev),\s*\)\)\s*==NULL\s*\)\s*\{\s*'
                    r'(?:#ifdef xt3\s+(setvbuf)\(\1,[^;]+;\s*#endif\s*)?printf\(\s*,\s*\2\);',
                    unit.original, count+1)
    sites = [(m, place(unit.original, m.start(3))[0] if m[3] else None) for m in opens]
    assert [line for _, line in sites if line] == sorted((*lines, XT3_DISABLED))
    assert [m.groups()[:2] for m, line in sites if line] == [('fp_Dos', 'file_Dos')]*12 + [('fp', 'file_ev')]
    branches = matches(r'\b(fp_Dos|fp)\s*=\s*fopen\(\s*(?:&raw mut )?(file_Dos|file_ev)\b[^;]*;\s*'
                       r"if \1 == NULL\.cast\(\)\s*\{\s*'port_c_scope_(\d+):\s*\{\s*"
                       r'(?=printf\(\s*b"cannot open )', unit.text, count)
    guards = [place(unit.original, m.start())[0] for m, line in sites if line != XT3_DISABLED]
    assert [int(b[3]) for b in branches] == unit.statements_at('Compound(', guards), 'reordered DosMain scopes'
    edits, generated = [], iter(branches)
    for site, line in sites:
        call = xt3_setvbuf(site[1], 'OpticalConductivityMain') if line else None
        if line == XT3_DISABLED:
            edits.append(disabled_open(unit, call))
            continue
        branch = next(generated)
        assert branch.groups()[:2] == site.groups()[:2], (unit.name, line, branch[0])
        if call:
            edits.append((branch.end(), branch.end(), '', call))
    assert [e[0] for e in edits] == sorted(e[0] for e in edits), 'reordered DosMain opens'
    unit.text = replacements(unit.text, edits)
    words = rust_tokens(unit.text)
    assert words.count('setvbuf') == words.count('_IOFBF') == unit.text.count('#[cfg(xt3)]') == len(edits)
    record['default_enabled'] = record.pop('enabled')
    unit.constants['xt3'] = dict(record, condition='cfg(xt3)', conditional_xt3_setvbuf_calls=len(lines),
                                 active_lines=lines, disabled_by_if_0=[XT3_DISABLED])


def dos_names(unit):
    # Unit.null covers comparisons and call arguments. The single return
    # in Delete_path_extension is neither; handle just that expression here.
    unit.active = substituted(r'\breturn\s+NULL\s*;', 'return 0;', unit.active)
    unit.tokens.remove('NULL')
    unit.null({'strtok': 2}, {'fp_Dos': 13, 'fp': 12})
    unit.text = replaced(unit.text, 'return ::core::ptr::null_mut::<::core::ffi::c_char>();', 'return NULL.cast();')
    unit.constants['NULL']['original_uses'] += 1
    unit.constants['NULL']['restored_uses'] += 1
    unit.constants['NULL']['returns'] = {'Delete_path_extension': 1}
    restore_dos_xt3(unit)
    # Neither the empty preprocessing marker nor the type has a use in DosMain.c.
    matches(r'^#define\s+BINARYWRITE[ \t]*$', unit.original)
    matches(r'typedef struct DCOMPLEX\{double r,i;\} dcomplex;', unit.original)
    unit.text += '''
#[allow(unused_macros)]
macro_rules! BINARYWRITE {
    () => {};
}
#[repr(C)]
pub struct DCOMPLEX {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub type dcomplex = DCOMPLEX;
'''
    return unit.text


def restore(name, text, original, typed):
    unit = Unit(name, text, original, '', typed)
    if name == 'Tetrahedron_Blochl':
        functions = unit.functions('OrderE0', 'OrderE', 'ATM_Dos', 'ATM_Spectrum')
        return tetrahedron(text), dict(original_functions=functions, f2c_wrapping_address_arithmetic=True)
    functions = unit.functions('main', 'Delete_path_extension', 'Dos_Histgram', 'Dos_Gaussian', 'DosDC_Gaussian',
                               'Dos_NEGF', 'Dos_Tetrahedron', 'Spectra_Gaussian', 'SpectraDC_Gaussian',
                               'Spectra_Tetrahedron', 'Spectra_NEGF', 'Spe_Num_CBasis2Relation',
                               'input_file_eg', 'input_file_ev', 'input_main')
    unit.text, arrays = restore_array_macros(text, original, ARRAY_MACROS[name])
    values = {'eV2Hartree': '27.2113845', 'PI': '3.1415926535897932384626'}
    unit.kept(values, **{k: unit.tokens.count(k) for k in values})
    calls = unit.calls('fopen', 'fclose', 'fread', 'fscanf', 'fgets', 'sscanf', 'strtok', 'exit')
    return dos_names(unit), dict(original_functions=functions, constants=unit.constants, calls=calls, arrays=arrays)
