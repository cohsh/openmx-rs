"""Restore the frozen cif2omx source's scopes, macros and shared header types.

The original-name frontend emits all parser/database/Bravais/CLI bodies.  These
adaptations retain them and recover original lexical scopes lost by its CFG
structuring.  The original declaration/reference parser verifies the result.
"""
from collections import Counter
from pathlib import Path
import json
import re
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from source_text import block_end, finish_declaration, function_names, function_span, original_tokens, replacements
from identifier_audit import C_TOKEN, c_macros, strip_c
from source_scope_correspondence import verify
from unit_connection import (STORAGE_MODULE, arguments, binary, constant_uses, generated_text, generated_units,
                             original_source, restore_loop_destinations, restore_scope, rustfmt, sha, verify_constants)


def restore_jumps(text):
    """Name the loop of every break and continue, which now cross the labelled scope blocks."""
    assert len(function_names(text)) == 84
    text, records = restore_loop_destinations(text, 'port_cif2omx_')
    # c2rust's goto-fail loop marker is an auxiliary, not an original C name.
    label = 'port_cif2omx_parse_loop_values'
    text, count = re.subn(r"'s_274\b", "'" + label, text)
    assert count == 5, (count, [record for record in records if record['function'] == 'parse_loop'])
    return text, [dict(record, target=label) if record['target'] == 's_274' else record for record in records]


def restore_scopes(text):
    """Recover original scope braces and retain the existing jump targets."""
    original = text
    records = []

    def inside(name, pattern, identity):
        nonlocal text
        text = restore_scope(text, name, pattern, identity)
        records.append(dict(function=name, original_scope=identity, placement='block interior'))

    def around(name, start_pattern, end_pattern, identity):
        nonlocal text
        a, b = function_span(text, name)
        body = text[a:b]
        starts = list(re.finditer(start_pattern, body))
        assert len(starts) == 1, (name, identity, 'start', len(starts))
        start = starts[0].start()
        ends = list(re.finditer(end_pattern, body[start:]))
        assert len(ends) == 1, (name, identity, 'end', len(ends))
        end = start+ends[0].end()
        label = "'port_c_scope_"+str(identity)+': {'
        assert label not in body
        body = body[:end]+'\n}'+body[end:]
        body = body[:start]+label+'\n'+body[start:]
        text = text[:a]+body+text[b:]
        records.append(dict(function=name, original_scope=identity, placement='statement range'))

    for name, outer, inner in (
        ('read_all',4236,4290), ('skip_space_and_comments',4639,4640),
        ('read_quoted',4719,4745), ('read_unquoted',4876,4902),
        ('read_textfield',4998,5024), ('parse_loop',35737,37097),
        ('cif_parse',38229,38268),
    ):
        inside(name, r"'port_c_scope_"+str(outer)+r':\s*\{\s*loop\s*\{', inner)
    inside('read_quoted', r'if c == quote\s*\{', 4829)
    inside('parse_symop_expr', r'while \*expr\.offset\(i as isize\) != 0\s*\{', 33348)
    inside('parse_loop', r"== '_' as i32\s*\{", 37118)
    # C's second for(;;) surrounds the value loop; its body is a separate scope.
    around('parse_loop', r"'s_274: loop\s*\{", r'\n    \}\n(?=    match current_block)', 35751)
    inside('parse_loop', r"'s_274: loop\s*\{", 35875)
    inside('parse_loop', r'if t\.type_0 as ::core::ffi::c_uint\s*'
           r'== TOK_WORD as ::core::ffi::c_int as ::core::ffi::c_uint\s*\{', 36718)
    around('parse_loop', r'let mut k: ::core::ffi::c_int = 1 as ::core::ffi::c_int;',
           r'\n            \}\n(?=            if is_symop_loop)', 35881)
    inside('parse_loop', r'while k < ncol\s*\{(?=\s*let mut u: Token)', 36537)
    inside('parse_loop', r'if u\.type_0 as ::core::ffi::c_uint\s*'
           r'== TOK_WORD as ::core::ffi::c_int as ::core::ffi::c_uint\s*\{', 36578)
    inside('cif_parse', r"== '_' as i32\s*\{", 38305)
    inside('cif_expand_to_result', r'while ia < \(\*cif\)\.natom\s*\{', 38848)
    inside('write_openmx', r"'port_c_scope_58178:\s*\{\s*"
           r'let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;\s*while i < ns\s*\{', 58495)
    # Removing only the inserted labels/braces reproduces every old byte.
    assert len(records) == 19
    text,destinations = restore_jumps(text)
    return text, dict(scopes=records, loop_destinations=destinations,
                      generated_sha256=sha(original.encode()), restored_sha256=sha(text.encode()),
                      operation='Original scope braces and explicit nearest-loop jump labels; no condition, operand or branch destination changed.')


def restore_macros(text, original):
    """Recover actual named macro uses, with identical expanded operands."""
    source = strip_c(original)
    assert c_macros(source)['SQR'] == [(frozenset({'x'}), ['(', '(', 'x', ')', '*', '(', 'x', ')', ')'])]
    source_tokens = original_tokens(original)

    def storage():
        start = text.index(STORAGE_MODULE)
        return text[start:block_end(text, text.index('{', start))]
    original_storage = storage()
    counts = {}

    def replace(label, pattern, replacement, expected):
        nonlocal text
        text, count = re.subn(pattern, replacement, text)
        assert count == expected, (label, count, expected)
        counts[label] = count

    # Every simple SQR argument has its own counted source spelling.  All
    # multiplication operands remain evaluated twice by the original macro.
    field_counts = Counter(re.findall(r'\bSQR\((bravais(?:\.|->)(?:a|b|c|sina))\)', source))
    for argument, expected in sorted(field_counts.items()):
        operand = argument.replace('bravais->', '(*bravais).')
        pattern = re.escape(operand)+r'\b\s*\*\s*'+re.escape(operand)+r'\b'
        replace('SQR('+argument+')', pattern, 'SQR!('+operand+')', expected)
    integer = r' as ::core::ffi::c_int as ::core::ffi::c_double'
    operand = r'nu\s*-\s*1'+integer+r'\s*-\s*\(\*bravais\)\.sina'
    replace('SQR(nu-1-bravais->sina)',
            r'\(\s*\(\s*('+operand+r')\s*\)\s*\*\s*\(\s*'+operand+r'\s*\)\s*\)',
            lambda m: 'SQR!('+m[1]+')', 1)
    operand = (r'tan\(3\.14159265358979323846f64\s*/\s*180'+integer+
               r'\s*\*\s*\(\*bravais\)\.alpha\s*/\s*2'+integer+r'\)'
               r'\s*as ::core::ffi::c_double')
    replace('SQR(tan(M_PI/180 * bravais->alpha/2))',
            r'\(\s*('+operand+r')\s*\*\s*'+operand+r'\s*\)',
            lambda m: 'SQR!('+m[1].replace('3.14159265358979323846f64', 'M_PI')+')', 1)
    assert sum(v for k,v in counts.items() if k.startswith('SQR(')) == source_tokens.count('SQR')
    definition = 'macro_rules! SQR { ($x:expr) => { (($x) * ($x)) }; }\n'
    position = text.index('unsafe extern "C" fn xmalloc(')
    text = text[:position]+definition+text[position:]
    replace('NAN_uses', r'::core::f32::NAN(?= as ::core::ffi::c_double)', 'NAN', 4)
    text += '\npub const NAN: ::core::ffi::c_float = ::core::f32::NAN;\n'

    # Explicit NULL occurrences are distinguished from the frontend's zero
    # placeholders for C locals which are initialized by a following call.
    null = r'::core::ptr::null(?:_mut)?::<([^>]+)>\(\)'
    replace('NULL_returns', r'\breturn '+null+r';', lambda m: 'return NULL.cast::<'+m[1]+'>();', 11)
    replace('NULL_declarations',
            r'(\blet mut (?:end1|end2|end|spg|ops|out_path|in_path|sys_name_alloc|opt_argv)'
            r'\s*:[^;=]+?=\s*)'+null+r';',
            lambda m: m[1]+'NULL.cast::<'+m[2]+'>();', 10)
    replace('NULL_token_and_options_assignments',
            r'((?:\(\*t\)\.s|t\.s|\(\*opt\)\.system_name)\s*=\s*)'+null+r';',
            lambda m: m[1]+'NULL.cast::<'+m[2]+'>();', 3)
    # Three conditional fallbacks are original NULL; their neighbouring
    # object initializers are synthetic zero placeholders and stay separate.
    replace('NULL_conditional_values', r'(else\s*\{\s*)'+null+r'(\s*\})',
            lambda m: m[1]+'NULL.cast::<'+m[2]+'>()'+m[3], 3)
    replace('NULL_argv_terminator', r'(\*fresh23\s*=\s*)'+null+r';',
            lambda m: m[1]+'NULL.cast::<'+m[2]+'>();', 1)
    replace('NULL_getopt_index', r'(&raw const long_opts as \*const option\s*,\s*)'+null,
            lambda m: m[1]+'NULL.cast::<'+m[2]+'>()', 1)
    assert sum(v for k,v in counts.items() if k.startswith('NULL_')) == source_tokens.count('NULL') == 29
    # c2rust expands enum case labels even when their other named uses remain.
    # Restore these three original switch arms, retaining the default arm.
    a,b = function_span(text,'basis_select_pao')
    body = text[a:b]
    enum_cases = [('BASIS_QUICK',0,'quick'),('BASIS_STANDARD',1,'standard'),
                  ('BASIS_PRECISE',2,'precise')]
    for name,value,field in enum_cases:
        assert len(re.findall(r'case\s+'+name+r'\s*:\s*return\s+e->'+field+r'\s*;',source)) == 1
        body,count = re.subn(r'\b'+str(value)+r'\s*=>\s*return \(\*e\)\.'+field+r'\b',
                             name+' => return (*e).'+field,body)
        assert count == 1, name
        counts[name+'_switch_arm'] = count
    assert len(re.findall(r'_\s*=>\s*return \(\*e\)\.standard',body)) == 1
    text = text[:a]+body+text[b:]
    named = ('CIF2OMX_DEFAULT_KSPACING', 'CIF2OMX_DEFAULT_ENERGYCUTOFF',
             'M_PI', 'EOF', 'required_argument', 'no_argument', 'NULL')
    for name in named:
        assert len(re.findall(r'\bpub const '+name+r'\s*:', text)) == 1, name
        assert len(re.findall(r'\b'+name+r'\b', text)) == source_tokens.count(name)+1, name
    values = {'CIF2OMX_DEFAULT_KSPACING': '0.33', 'CIF2OMX_DEFAULT_ENERGYCUTOFF': '220.0'}
    verify_constants(text, values, constant_uses(original, values))
    assert re.search(r'pub const M_PI:[^;]*= 3\.14159265358979323846f64;', text)
    assert re.search(r'pub const EOF:[^;]*= -\(1 as ::core::ffi::c_int\);', text)
    assert re.search(r'pub const required_argument:[^;]*= 1 as ::core::ffi::c_int;', text)
    assert re.search(r'pub const no_argument:[^;]*= 0 as ::core::ffi::c_int;', text)
    assert storage() == original_storage, 'embedded database/storage was edited'
    # The initializer contains only raw addresses of the static operation
    # arrays.  Rust's raw-address form does not require an unsafe block.
    text,unsafe_count = re.subn(r'(\bstatic mut DB_voperation_xyz:\s*\[VOperation;\s*552\]\s*=\s*)'
                               r'unsafe(?=\s*\{)',r'\1',text)
    assert unsafe_count == 1
    return text, dict(original_use_counts={name: source_tokens.count(name) for name in (*named, 'NAN', 'SQR')},
                      restorations=counts, SQR_evaluations_per_argument=2,
                      M_PI_profile='Linux math.h active definition; original fallback rounds to the same binary64.',
                      NAN_profile='Linux math.h float NAN, promoted at the four original double assignments/returns.',
                      embedded_database_initializer_values_unchanged=True,
                      redundant_Rust_unsafe_initializer_removed=['DB_voperation_xyz'])


def header_declarations(original, header):
    """The source duplicates its header's public typedefs; retain one owner."""
    def declarations(source):
        source = strip_c(source)
        found = {}
        for match in re.finditer(r'\btypedef\s+(?:struct|enum)\s*\{[^{}]*\}\s*(\w+)\s*;', source):
            found[match[1]] = C_TOKEN.findall(match[0])
        return found
    names = ('AtomOut', 'CIF_Result', 'BasisMode', 'CoordMode', 'CIF2OMX_Options')
    body, public = declarations(original), declarations(header)
    assert set(public) == set(names)
    for name in names:
        assert body[name] == public[name], name
    return dict(owner='cif2omx', shared_types=list(names),
                header_sha256=sha(header.encode()),
                source_and_header_typedef_tokens_identical=True,
                public_functions=['cif2omx_options_init', 'cif_fp_to_openmx_opt', 'cif_result_free'])


def restore_example(text, original, owner_text):
    """Use the real public Rust body and its header ABI without duplicate types."""
    names = ('AtomOut','CIF_Result','BasisMode','BASIS_QUICK','BASIS_STANDARD','BASIS_PRECISE',
             'CoordMode','COORD_XYZ','COORD_FRAC','CIF2OMX_Options')
    edits = []
    for name in names:
        pattern = r'(?:#\[[^\]]*\]\s*)*pub (struct|type|const) '+name+r'\b'
        matches = list(re.finditer(pattern,text)); owners = list(re.finditer(pattern,owner_text))
        assert len(matches) == len(owners) == 1, name
        def span(source, match):
            if match[1] == 'struct':
                return match.start(), block_end(source,source.index('{',match.end()))
            return match.start(),finish_declaration(source,match.start())
        a,b = span(text,matches[0]); c,d = span(owner_text,owners[0])
        assert re.sub(r'\s+', '', text[a:b]) == re.sub(r'\s+', '', owner_text[c:d]), name
        edits.append((a,b,text[a:b],''))
    text = replacements(text,edits)
    text,n = re.subn(r'pub type FILE = _IO_FILE;', 'pub use crate::cif2omx::FILE;',text)
    assert n == 1
    for name in ('cif2omx_options_init','cif_fp_to_openmx_opt'):
        text,n = re.subn(r'\bfn '+name+r'\s*\([^;]*;', '',text)
        assert n == 1, name
    imports = (*names,'cif2omx_options_init','cif_fp_to_openmx_opt')
    text += '\npub use crate::cif2omx::{'+','.join(imports)+'};\n'
    # The original three NULL uses (two comparisons, one API argument).
    assert len(re.findall(r'\bNULL\b',original)) == 3
    for name in ('fp_cif','fp_out'):
        text,n = re.subn(r'if '+name+r'\.is_null\(\)', 'if '+name+' == NULL.cast::<FILE>()', text)
        assert n == 1
    text,n = re.subn(r'::core::ptr::null_mut::<CIF_Result>\(\)', 'NULL.cast::<CIF_Result>()',text)
    assert n == 1
    return text, dict(shared_declarations=list(names),owner='cif2omx',
                      direct_Rust_calls=['cif2omx_options_init','cif_fp_to_openmx_opt'],
                      FILE_owner='cif2omx::FILE',explicit_NULL_uses=3)


def main():
    """Restore the lost scopes, connect both units like the other utilities, then restore macros and shared types."""
    args = arguments(__doc__)
    units = ('cif2omx','example_cif2omx')
    rows = generated_units(args.generation,units,gaps=('cif2omx',))
    row,example = (rows[unit] for unit in units)
    assert example['frontend_defines'] == []
    assert row['frontend_defines'] == ['CIF2OPENMX_MAIN'] and '-DCIF2OPENMX_MAIN' in row['frontend_flags']
    raw,raw_sha256 = Path(row['generated_path']),row['generated_sha256']
    source,example_source = (original_source(unit,args.reference) for unit in (row,example))
    restored,scopes = restore_scopes(generated_text(row))
    scope_dir = args.output/'scopes';scope_dir.mkdir(parents=True)
    path = scope_dir/'cif2omx.rs';path.write_text(restored)
    functions = sorted({entry['function'] for entry in scopes['scopes']})
    assert set(entry['function'] for entry in row['details']['unrestored']) <= set(functions)
    parser = binary('binding-parser-v4',args.runs)
    scopes['proof'] = [verify(path,raw,source,parser,function,row['original_sha256']) for function in functions]
    insertions = scope_dir/'scope-insertions.json'
    insertions.write_text(json.dumps(scopes,indent=2)+'\n')
    row['details'].update(unrestored_before_source_scope_restoration=row['details']['unrestored'],unrestored=[],
                          source_scope_restoration=str(insertions))
    row.update(generated_path=str(path),generated_sha256=sha(path.read_bytes()),bytes=path.stat().st_size)
    generation = scope_dir/'generation.json'
    generation.write_text(json.dumps(dict(units=[row,example]),indent=2)+'\n')
    command = [sys.executable,'-I',str(Path(__file__).with_name('connect_utilities.py')),
               '--reference',str(args.reference),'--runs',str(args.runs),
               '--generation',str(generation),'--units',*units,'--output',str(args.output)]
    subprocess.run(command,check=True)
    cif,example_path = (args.output/'runtime/postprocess'/(unit+'.rs') for unit in units)
    text,macros = restore_macros(cif.read_text(),source.read_text())
    header_path = args.reference/'source/cif2omx.h'
    header = header_declarations(source.read_text(),header_path.read_text())
    example_text,shared = restore_example(example_path.read_text(),example_source.read_text(),text)
    cif.write_text(text);example_path.write_text(example_text)
    rustfmt(cif,example_path)
    digests = lambda paths: {path.name: sha(path.read_bytes()) for path in paths}
    receipt = dict(source_sha256=digests((source,header_path,example_source)),
                   original_functions=row['original_functions'],frontend_defines=row['frontend_defines'],
                   generation_manifests=[str(path) for path in args.generation],
                   raw_sha256=raw_sha256,scopes=str(insertions),
                   macros=macros,header=header,example=shared,rust_sha256=digests((cif,example_path)),
                   helper_sha256=sha(Path(__file__).read_bytes()),connector_command=command,
                   formatting='rustfmt --edition 2021',numerical_acceptance=False)
    (args.output/'restoration.json').write_text(json.dumps(receipt,indent=2)+'\n')
    print(json.dumps(receipt,indent=2))


if __name__ == '__main__':
    main()
