"""Restore the five frozen atomic-data utilities' original scopes and macros.

All numerical, parser and table bodies come from the existing original-name
frontend.  These local adaptations add lexical braces/explicit jump targets and
restore names where the frontend expanded fixed array dimensions or NULL.
"""
import hashlib
from pathlib import Path
import re

from source_text import (block_end, finish_declaration, function_names, function_span, original_tokens, position,
                         replacements)
from identifier_audit import c_macros, rust_tokens, strip_c
from unit_connection import (constant_path, constant_uses, only, restore_array_macros, restore_loop_destinations,
                             restore_scope, typed_nodes)


SOURCE_SHA256 = {
    'source/expao.c': '27e46723a7586d5b32cebaa7bbec6ddda9a4e165035744a3f73eff77b550ce96',
    'source/mpao.c': 'e53f5bceb2d77e4a034a3cefaf4c1ad29d390d17772a376c723de20311593a66',
    'source/gen_defile.c': '787f4904ec9e8922627057ac7f1f1690888c03f662053833417404530e7f6a1f',
    'source/pdb2pao.c': '59cd03a564cb340c6a0829cf890156c04e84ea79cada439dcbd10a1caa456bb4',
    'DFT_DATA19/PAO/mpao.c': 'ab9594e6557ba5658d4e97a7cf9be4efc49963ae163da4c008cff18a10df4a2c',
}


def restore_multidimensional_arrays(text, original, name):
    """Retain each original dimension, including equal-valued macro names."""
    records = []
    if name == 'mpao':
        assert 'double ccoes[SizeL][SizeMul][SizeCCoes];' in original
        dimensions = {'ccoes': ['SizeCCoes', 'SizeMul', 'SizeL']}
        values = {'SizeCCoes': 30, 'SizeMul': 30, 'SizeL': 10}
    elif name == 'pdb2pao':
        dimensions = {
            'Name_Residues': ['asize2', 'asize1'],
            'NameAtoms': ['asize2', '2', 'asize1', '30'],
            'Num_Atoms': ['asize1'],
            'list_pao': ['asize1', '100'],
            **{n: ['asize1'] for n in
               ('buffer', 'buffer0', 'buffer1', 'res', 'res1', 'atom', 'pao', 'x', 'y', 'z')},
        }
        values = {'asize1': 100, 'asize2': 100}
    else:
        return text, records
    for variable, dims in dimensions.items():
        matches = list(re.finditer(r'\b(?:let|static)\s+mut\s+'+variable+r'\s*:', text))
        assert len(matches) == 1, (name, variable, len(matches))
        a = matches[0].start()
        b = finish_declaration(text, a)
        before = text[a:b]
        bounds = list(re.finditer(r';\s*(\d+)\s*\]', before))
        assert len(bounds) == 2*len(dims), (variable, len(bounds), dims)
        prefix = constant_path(text, a)
        edits = []
        for m, dimension in zip(bounds, dims*2, strict=True):
            value = values[dimension] if dimension in values else int(dimension)
            assert int(m[1]) == value, (variable, dimension, m[1])
            if dimension in values:
                edits.append((m.start(1), m.end(1), m[1], prefix+dimension+' as usize'))
        text = text[:a]+replacements(before, edits)+text[b:]
        records.append(dict(variable=variable, Rust_inner_to_outer=dims,
                            type_and_initializer=True))
    if name == 'pdb2pao':
        a, b = function_span(text, 'strcpy2')
        before = text[a:b]
        after, n = re.subn(r';\s*100\s*\]', '; asize2 as usize]', before)
        assert n >= 1
        text = text[:a]+after+text[b:]
        records.append(dict(function='strcpy2', retained_inner_parameter_dimension='asize2',
                            occurrences=n, outer_array_parameters='C pointer decay'))
        for constant, value in values.items():
            assert not re.search(r'\bpub const '+constant+r'\b', text)
            text += '\npub const '+constant+': ::core::ffi::c_int = '+str(value)+';\n'
    return text, records


def restore_NULL(text, original, name):
    """Separate explicit source NULL from zero placeholders and truth tests."""
    original_count = original_tokens(original).count('NULL')
    records = {}

    def within(function, pattern, replacement, expected):
        nonlocal text
        a, b = function_span(text, function)
        after, n = re.subn(pattern, replacement, text[a:b])
        assert n == expected, (name, function, pattern, n, expected)
        text = text[:a]+after+text[b:]
        records[function+':'+str(len(records))] = n

    if name != 'pdb2pao':
        within('input_open', r'CGlobals::fp\.is_null\(\)',
               'CGlobals::fp == NULL.cast::<FILE>()', 1)
        within('input_close', r'(CGlobals::fp\s*=\s*)::core::ptr::null_mut::<FILE>\(\)',
               r'\1NULL.cast::<FILE>()', 1)
        # Only the first c.is_null is the original explicit comparison; this
        # function has no frontend-generated pointer-truth tests.
        within('mystrcasestr', r'c\.is_null\(\)',
               'c == NULL.cast::<::core::ffi::c_char>()', 1)
        within('mystrcasestr', r'(?<=return )::core::ptr::null_mut::<::core::ffi::c_char>\(\)',
               'NULL.cast::<::core::ffi::c_char>()', 1)
        within('input_find', r'(?<=return )::core::ptr::null_mut::<FILE>\(\)',
               'NULL.cast::<FILE>()', 1)
        text, n = re.subn(r'(\bstatic mut fp:\s*\*mut FILE\s*=\s*)'
                          r'::core::ptr::null::<FILE>\(\) as \*mut FILE',
                          r'\1super::NULL.cast::<FILE>()', text)
        assert n == 1
        records['global_fp_initializer'] = n
        if name == 'gen_defile':
            within('main', r'!fp1\.is_null\(\)', 'fp1 != NULL.cast::<FILE>()', 1)
        else:
            count = 1 if name == 'expao' else 2
            within('main', r'!(fp[23])\.is_null\(\)', r'\1 != NULL.cast::<FILE>()', count)
            within('main', r'!fgets\(([\s\S]*?)\)\s*\.is_null\(\)',
                   r'fgets(\1) != NULL.cast::<::core::ffi::c_char>()', count)
    else:
        within('readfile', r'!fp\.is_null\(\)', 'fp != NULL.cast::<FILE>()', 2)
        within('readfile', r'!fgets\(([\s\S]*?)\)\s*\.is_null\(\)',
               r'fgets(\1) != NULL.cast::<::core::ffi::c_char>()', 2)
    assert sum(records.values()) == original_count, (name, records, original_count)
    assert rust_tokens(text).count('NULL') == original_count+1
    return text, dict(original_uses=original_count, restorations=records)


def restore_scopes(text, original, typed):
    """Recover all CFG-distributed original parser scopes without body edits."""
    nodes = typed_nodes(typed)
    missing = [row for row in typed['scopes'] if row['event'] == 'unrestored']

    def source_range(node):
        return position(original, node['span']), position(original, node['span'], True)+1

    def source_fragment(node):
        a, b = source_range(node)
        return original[a:b]

    source_functions = []
    for function in function_names(text):
        match = re.search(r'(?m)^[ \t]*(?:static\s+)?'
                          r'(?:(?:int|char\s*\*|FILE\s*\*|double|void)\s*)?'
                          +function+r'\s*\([^;{}]*\)\s*\{', original)
        if match:
            a = match.end()-1
            source_functions.append((function, a, block_end(original, a)))

    records = []
    for row in missing:
        identity = row['stmt_id']
        node = nodes[('stmt', identity)]
        a, b = source_range(node)
        function = only((f for f, c, d in source_functions if c <= a < b <= d), identity)
        parent = only((p for p in nodes.values() if {'kind': 'stmt', 'id': identity} in p.get('children', [])), identity)
        fragment = source_fragment(parent)
        options = {}
        if row['kind'].startswith('ForLoop'):
            # The one unlabelled i/nret loop follows its original init.
            child = re.search(r'body: CStmtId\((\d+)\)', row['kind'])[1]
            pattern = (r'i = 0 as ::core::ffi::c_int;\s*while i < nret\s*\{'
                       r'(?=\s*\x27port_c_scope_'+child+r':)')
            options.update(around=True)
            placement = 'for init, condition, body and increment'
        elif parent['kind_debug'].startswith('ForLoop'):
            pattern = r'while i < nret\s*\{(?=\s*c = nexttoken\(c\);)'
            options.update(step=re.compile(r'\bi \+= 1;'))
            placement = 'for body, before original increment'
        elif parent['kind_debug'].startswith('While'):
            if function == 'main':
                pattern = r'while !fgets\([^;]*?\bfp2,\s*\)\s*\.is_null\(\)\s*\{'
            else:
                # The structured loop checks EOF before entering the C body.
                pattern = r'\bloop\s*\{'
                options.update(guard=r'if (?:fgets\([\s\S]*?\)|c)\.is_null\(\)\s*\{')
            placement = 'while body after the original condition'
        elif parent['kind_debug'].startswith('If'):
            compact = re.sub(r'\s+', '', fragment)
            if compact.startswith('if(keylen==buflen&&strncasecmp('):
                pattern = r'\bloop\s*\{'
                options.update(guard=r'if !\(keylen == buflen[\s\S]*?\{(?=\s*continue;\s*\})')
                placement = 'matched-key body following the unchanged continue guard'
            else:
                if compact.startswith('if(nread!='):
                    value = re.search(r'if\(nread!=(\d+)\)', compact)[1]
                    pattern = r'if nread != '+value+r' as ::core::ffi::c_int\s*\{'
                elif compact.startswith('if(iret==0)'):
                    pattern = r'if iret == 0 as ::core::ffi::c_int\s*\{'
                elif compact.startswith('if(input_cmpstring('):
                    pattern = r'if !\(input_cmpstring\([\s\S]*?\) != 0\)\s*\{'
                elif compact.startswith('if(sscanf(c,'):
                    pattern = r'if sscanf\(\s*c,[\s\S]*?\) != 1 as ::core::ffi::c_int\s*\{'
                elif compact.startswith('if(strncmp(') and function == 'main':
                    pattern = r'if strncmp\([\s\S]*?\) == 0 as ::core::ffi::c_int\s*\{'
                else:
                    raise AssertionError((function, identity, compact[:160]))
                placement = 'original conditional branch body'
        else:
            raise AssertionError((function, identity, parent['kind_debug']))
        text = restore_scope(text, function, pattern, identity, separate_lines=True, **options)
        records.append(dict(function=function, original_scope=identity,
                            original_lines=[node['span']['begin_line'], node['span']['end_line']],
                            placement=placement))
    return text, records


def restore(relativepath, text, original, typed):
    assert hashlib.sha256(original.encode()).hexdigest() == SOURCE_SHA256[relativepath]
    name = Path(relativepath).stem
    before = text
    text, scopes = restore_scopes(text, original, typed)
    text, jumps = restore_loop_destinations(text, 'port_atomic_')
    arrays = {}
    if name != 'pdb2pao':
        values = {'MAXNEST': 14, 'BUFSIZE': 500 if name == 'gen_defile' else 200,
                  'SIZE_LOGICAL_DEFAULT': 10}
        if name == 'mpao':
            values['SizeMul'] = 30
        if name == 'gen_defile':
            values['MAXBUF'] = 1024
        text, arrays = restore_array_macros(text, original, values)
    text, dimensions = restore_multidimensional_arrays(text, original, name)
    text, nulls = restore_NULL(text, original, name)
    tokens = original_tokens(original)
    macros = c_macros(strip_c(original))
    if 'fp_bsize' in macros:
        assert constant_uses(original, dict(fp_bsize=1048576)) == dict(fp_bsize=0)
        assert not re.search(r'\bfp_bsize\b', text)
        text += '\npub const fp_bsize: ::core::ffi::c_int = 1048576;\n'
    # Scalar references survive the frontend. Array dimensions above add their
    # original names to types and repeated Rust initializer extents.
    scalar = ('EOF', 'SEEK_END', 'BohrR', 'asize3')
    for constant in scalar:
        count = tokens.count(constant)
        if count:
            assert rust_tokens(text).count(constant) == count+1, (name, constant, count)
    a, b = function_span(text, 'main')
    assert re.search(r'return 0;\s*\}$', text[a:b]), name
    return text, dict(
        original_relativepath=relativepath, original_sha256=SOURCE_SHA256[relativepath],
        helper_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        source_scope_restorations=scopes, explicit_jump_destinations=jumps,
        arrays=arrays, multidimensional_arrays=dimensions, NULL=nulls,
        original_macro_uses={m: tokens.count(m) for m in macros},
        unchanged_scalar_uses={m: tokens.count(m) for m in scalar if tokens.count(m)},
        C99_main_fallthrough='return 0',
        generated_before_sha256=hashlib.sha256(before.encode()).hexdigest(),
        restored_sha256=hashlib.sha256(text.encode()).hexdigest())
