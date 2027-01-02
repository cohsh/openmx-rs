"""Share occupation updates and potential builders across the three CPU profiles."""
from itertools import groupby
import json
import re

from command_archive import file_sha, require_assertions, sha
from identifier_audit import rust_tokens
from source_text import (block_end, finish_declaration, function_span, matches, operation_text, replaced,
                         replacements, scope_ids, substituted, tokens_pattern)
from unit_connection import PACKAGE, counted_doubles, rustfmt

OWNER = 'Occupation_Number_LDA_U'
VARIANTS = (OWNER + '-0', OWNER + '-2')
COMMON = ('mixing_occupation', 'occupation_onsite', 'occupation_full', 'occupation_dual',
          'Induce_Orbital_Polarization', 'Induce_Orbital_Polarization_Together',
          'Induce_NC_Orbital_Polarization', 'Output_Collinear_OcpN', 'Output_NonCollinear_OcpN',
          'Calc_dTN', 'Calc_dSxyz')
OPERATIONS = '31d9c75447a8745d96147caa2092887d0f3f37d2f352ee792cb31f74662da98c'
ABI = '7e3d524f6b43bce615526fb3e1fda286c0b971c9b17403f2dcd931240cb6a8ad'
TRANSFER = 'runtime/source/port_occupation.rs'
PARAMETERS = 'SCF_iter, SucceedReadingDMfile, dUele, ECE, mode, make_v_eff, make_NC_v_eff'
ENTRY = 'Port_apply_occupation'
HELPER = 'runtime/source/port_occupation_variant.rs'
INCLUDE = 'include!("../port_occupation_variant.rs");'


def components(text):
    return {f: text[slice(*function_span(text, f))] for f in (OWNER, *COMMON)}


WRITERS = ('Output_Collinear_OcpN', 'Output_NonCollinear_OcpN')
OUTPUT = 'Port_write_onsite'
CONNECTED = '95757c5814178692613318d44f342375eee565f4888d3c627ff85851e6c74180'


def output_scalars(body, names):
    """Keep the original types and initial values in each part of the writer."""
    declarations = []
    for name in names.split():
        declaration, = matches(rf'let mut {name}: ::core::ffi::c_(?:int|double) = 0\.?;', body)
        declarations.append(declaration[0])
    return grouped_scalars('\n'.join(declarations))


def share_output(text):
    """Bind both verified writers to one allocation, file and communication sequence."""
    common = None
    pack = []
    edits = []
    scalars = None
    for index, function in enumerate(WRITERS):
        a, b = function_span(text, function)
        body = text[a:b]
        flag = 'if myid == Host_ID {'
        opening, receive, write, close = matches(re.escape(flag), body, 4)
        assert body[receive.start()-5:receive.start()] == 'else '
        assert 'MPI_Recv(' in body[receive.end():write.start()]
        start = opening.start()
        stop = block_end(body, close.end()-1)
        first = body.index('num = 0 as', body.index('if myid == ID {', start))
        send = body.index('if myid != Host_ID {', first)
        pack.append(body[first:send])
        printed = block_end(body, write.end()-1)
        render = body[write.end():printed-1]
        assert 'fprintf(' in render and 'fclose(fp_DM_onsite);' in body[close.end():stop]
        shared = body[start:first] + 'PACK' + body[send:write.start()]
        shared += '''if !fp_DM_onsite.is_null() {
            visit(fp_DM_onsite, Gc_AN, wan1, &Name_Angular, &Name_Multiple, a, ko, tmp_vec);
        }'''
        shared += body[printed:close.start()] + 'if !fp_DM_onsite.is_null() {' + body[close.end():stop]
        if common is None:
            common = shared
        assert operation_text(shared) == operation_text(common)
        args = 'fp_DM_onsite, Gc_AN, wan1, Name_Angular, Name_Multiple, a, ko, tmp_vec'
        if index:
            # The eight random perturbations must stay in 00, 11, 01, 10 order.
            begin = render.index('(*(*a.offset(')
            end = render.index('num += 1;', render.rindex('rnd(')) + len('num += 1;')
            assert render[begin:end].count('rnd(') == 8
            render = render[:begin]+'''for (s, t) in Port_occupation::SPINOR {
                let z = (*a.offset((i + 1) as isize + s * k as isize))
                    .offset((j + 1) as isize + t * k as isize);
                (*z).r = *tmp_vec.offset(num as isize) + rnd(1.0e-14);
                num += 1;
                (*z).i = *tmp_vec.offset(num as isize) + rnd(1.0e-14);
                num += 1;
            }''' + render[end:]
            dims = 'dcomplex, 5, 11'
            indices = 'i1 j1 num0 num1'
        else:
            dims = 'f64, 20, 10'
            indices = 'spin base'
        # Bind each report label and the numeric layout from its verified format.
        total = (r'fprintf\(\s*fp_DM_onsite,\s*b"( +Sum[^"]*?) = %(\d+)\.(\d+)f\\n\\0"\s*'
                 + tokens_pattern('as *const u8 as *const ::core::ffi::c_char, sum);'))
        fmt, = matches(total, render)
        call = f'Port_occupation::write_sum(fp_DM_onsite, c"{fmt[1]}", {fmt[2]}, {fmt[3]}, sum);'
        render = replaced(render, fmt[0], call)
        names = 'i j k l m mul num ' + indices + ' sum'
        if not index:
            names += ' ele_max'
        work = output_scalars(body[:start], names)
        setup = output_scalars(body[:start], 'Gc_AN wan1 ID Mc_AN i j num spin')
        if scalars is None:
            scalars = setup
        assert setup == scalars
        call = f"""{OUTPUT}::<{dims}>({str(bool(index)).lower()}, |{args}| {{
            {work}
            {render}
        }});"""
        edits.append((a, b, body, body[:body.index('{')+1] + call + '}'))
    common = replaced(common, 'PACK', f'if spinors {{ {pack[1]} }} else {{ {pack[0]} }}')
    common = substituted(tokens_pattern('tmp_vec.offset(0 as ::core::ffi::c_int as isize) '
                                        'as *mut ::core::ffi::c_double'),
                         'tmp_vec', common, 2)
    common = counted_doubles(common, 'tmp_vec')
    helper = '''unsafe fn Port_write_onsite<T, const Port_rows: usize, const Port_width: usize>(
        spinors: bool,
        mut visit: impl FnMut(*mut FILE, i32, i32, &[[*mut ::core::ffi::c_char; Port_width]],
                              &[*mut ::core::ffi::c_char], *mut *mut T, *mut f64, *mut f64),
    ) {
        use crate::native::{port_array, port_comm_info, port_free, port_free_matrix, port_matrix};
        let (_, myid) = port_comm_info(CGlobals::mpi_comm_level1.cast());
        let basis = CGlobals::List_YOUSO[7];
        let Ns = if spinors { 2 * basis } else { basis } + 2;
        let planes = if spinors { 8 } else { CGlobals::SpinP_switch + 1 };
        let a = port_matrix(Ns, |_| Ns as usize);
        let ko = port_array(Ns as usize);
        let tmp_vec: *mut f64 = port_array(Ns as usize * Ns as usize * planes as usize);
        let mut Name_Angular = [[::core::ptr::null_mut(); Port_width]; Port_rows];
        let mut Name_Multiple = [::core::ptr::null_mut(); 20];
        let mut file_DM_onsite = [0 as ::core::ffi::c_char; 500];
        let mut buf = [0 as ::core::ffi::c_char; fp_bsize as usize];
        let mut fp_DM_onsite: *mut FILE = ::core::ptr::null_mut();
    ''' + scalars + '''
        let tag = 999;
    ''' + common + '''
        port_free_matrix(a, Ns);
        port_free(ko.cast());
        port_free(tmp_vec.cast());
    }
    '''
    start, _ = function_span(text, WRITERS[0])
    edits.append((start, start, '', helper))
    return replacements(text, edits)


def verify(text, definitions, *, connected=False):
    """Check all operations and all reachable ABI declarations on every fresh translation."""
    from stress_providers import bindings, declarations

    source = '\n'.join(definitions.values())
    if connected:
        head, = matches(rf'unsafe fn {OUTPUT}<', text)
        end = block_end(text, text.index('{', head.start()))
        source += '\n' + text[head.start():end]
    scope_ids(source)
    digest = CONNECTED if connected else OPERATIONS
    actual = sha(operation_text(source).encode())
    assert actual == digest, ('review occupation statements', actual)
    context = declarations(text, entry=f'pub unsafe extern "C" fn {OWNER}(')
    words = rust_tokens(source, literals=True)
    assert 'static' not in words, 'shared code must not merge independent static state'
    linked = bindings(context, words)
    assert sha(json.dumps(linked, sort_keys=True).encode()) == ABI, 'review occupation bindings'
    return dict(owner=OWNER, shared=COMMON, operations=digest, bindings=ABI)


def forward(body):
    from stress_providers import two_center_parameters
    signature = two_center_parameters(body[:body.index('{')]).replace('::core::ffi::c_char', 'core::ffi::c_char')
    return signature + '{\n    super::' + OWNER + '::' + ENTRY + '(' + PARAMETERS + ')\n}'


EXCHANGES = {
    'make_v_eff': ('333eb8f92132346c826fc8f5f0221b11c8baafa005186a8c46811a95937522d8',
                   'e4499f6b837c18aebed6cf4d5ca7d798a1a32a790b653d16072d0f98a6d9a860'),
    'make_NC_v_eff': ('ecb92d57ee3db86ccbaa99b7567522859f45060d3064df9281868fb4dea2eb29',
                      '0eaf0db88f41761d1682612aa713ed28196dfd7de5d82286599e8cda7f3864ac'),
}


TYPES = '3608e52d62d669b896546b86d211807cfb4cf122e5536cb7347cd151df2f3fbc'
SETUP = 'bf60f398b218b6f3575f34e6e574fcaa44b65689c2cbda247222c307ace9ef16'
REDUCTIONS = '18d5620570e363a2d6211d3bfc8c44fa89283748b634eb83a6a29dae45a469b3'


def type_blocks(text, main):
    start = text.index('pub type size_t')
    stop = function_span(text, OWNER)[0]
    end = text.index('#[repr(C)]', text.index('pub mod CGlobals'))
    limit = len(text) if main else text.index('// Rust-only optional')
    types = text[start:stop].replace('#[no_mangle]', '') + text[end:limit]
    assert sha(operation_text(types).encode()) == TYPES, 'review occupation ABI types'
    names = re.findall(r'^pub (?:type|struct|const) (\w+)', text[start:stop], re.M)
    helper = (PACKAGE / HELPER).read_text()
    exported, = matches(r'pub use super::Occupation_Number_LDA_U::\{([^}]+)\};', helper)
    assert set(re.findall(r'\w+', exported[1])) == set(names)
    # The optional variants no longer perform any of the halo MPI calls.
    # MPI_Finalize, used on the older noncollinear exit path, stays local.
    setup = text.index('    fn MPI_Allreduce(')
    status = text.index('\n}', setup)
    saved = '    fn MPI_Finalize() -> ::core::ffi::c_int;' if 'fn MPI_Finalize(' in text[setup:status] else ''
    const = text.index('pub const NULL:')
    last = finish_declaration(text, const)
    assert operation_text(text[const:last]) == 'pubconstNULL:*mut::core::ffi::c_void=::core::ptr::null_mut::<::core::ffi::c_void>();'
    return [(setup, status, text[setup:status], saved), (start, stop, text[start:stop], ''),
            (const, last, text[const:last], '')]


def exchanges(text):
    """Keep each halo traversal once. Only the local potential formulas vary."""
    from stress_providers import bindings, declarations
    context = declarations(text, entry=f'pub unsafe extern "C" fn {OWNER}(')
    for name, (digest, abi) in EXCHANGES.items():
        a, b = function_span(text, name)
        start = text.rindex("'port_c_scope_", a, text.index('ID = 0 as ::core', a, b))
        tail = text[start:b-1]
        assert sha(operation_text(tail).encode()) == digest, name
        nc = name == 'make_NC_v_eff'
        setup = text.index('MPI_Comm_size(', a, start)
        ready = text.index(';', text.index('Rcv_Size = malloc', setup, start)) + 1
        assert sha(operation_text(text[setup:ready]).encode()) == SETUP, name
        if nc:
            reduction = text.index('MPI_Allreduce(', ready, start)
            assert sha(operation_text(text[reduction:start]).encode()) == REDUCTIONS
            start = reduction
        linked = bindings(context, rust_tokens(text[start:b-1], literals=True))
        assert sha(json.dumps(linked, sort_keys=True).encode()) == abi, name
        local = text[ready:start]
        assert not set(rust_tokens(local, literals=True)).intersection(('numprocs', 'myid', 'Snd_Size', 'Rcv_Size'))
        head = text[a:setup]
        state = head.index('let mut stat: MPI_Status')
        assert 'let mut request:' in head[state:]
        assert head[finish_declaration(head, head.index('let mut request:', state)):].strip() == ''
        head = head[:state]
        timer = ('dtime(&raw mut Etime_atom);', '*CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;')
        pattern = re.escape(timer[0]) + r'\s*' + re.escape(timer[1])
        assert len(re.findall(pattern, local)) == local.count('Etime_atom') // 2
        local = re.sub(pattern, 'exchange.record_time(Gc_AN, Stime_atom);', local)

        call = 'exchange.spinors([My_Ucs, My_Uzs, My_Uzo], ECE);' if nc else 'exchange.collinear();'
        adjusted = head + f'let exchange = super::{OWNER}::Port_occupation::Exchange::new();\n' + local + call + '\n}'
        text = text[:a] + adjusted + text[b:]
    return text


PROFILES = {
    OWNER: ('0e03f7c65ac4443f9f70f0eb677adcd5640129e17cc8cd8016cc07924d75c469',
            '1a276e72a600eb7f21f062fb6c42a07ebfd9206668dd09aa3b677b8c3873f8f2'),
    VARIANTS[0]: ('d931785bbc6b30e0ca44eb773a9edd0990fedd07a165f9a26b2f2558ce5ae1f9',
                  'ab25a7a9581e82996da523ce027be40917cf0ed9b3fdddce3082ae3af838fd5a'),
    VARIANTS[1]: ('8e92ac5e00f64c440a21311a94a2c0c49322459a3750e375d11f9422cc1d6d43',
                  '5bb1d6f123f21b7b065fe53575a64e35ce7935df2ec5264e2f04bdfdec4f21e4'),
}


def grouped_scalars(declarations):
    """Use one initializer per consecutive set of identical scalar work variables."""
    pattern = r'let mut (\w+): (.*?)(?: = )(.*?);$'

    def initializer(line):
        m = re.fullmatch(pattern, line.strip())
        if m and m[2] in ('::core::ffi::c_int', '::core::ffi::c_double', 'dcomplex'):
            if m[3] in ('0', '0.', 'dcomplex { r: 0., i: 0. }'):
                return m[2], m[3]
    result = []
    for shape, group in groupby(declarations.splitlines(), initializer):
        lines = list(group)
        if shape and len(lines) > 1:
            ty, value = shape
            names = ', '.join('mut ' + re.fullmatch(pattern, line.strip())[1] for line in lines)
            result.append(f'let [{names}]: [{ty}; {len(lines)}] = [{value}; {len(lines)}];')
        else:
            result.extend(lines)
    return '\n'.join(result) + '\n'


def potential(entry, body):
    """The standard profile clears first. The older sources select different entry and exit rules."""
    from stress_providers import two_center_parameters

    nc = entry == 'make_NC_v_eff'
    worker = 'Port_spinors' if nc else 'Port_collinear'
    args = 'ECE, ' if nc else ''
    signature = two_center_parameters(body[:body.index('{')])
    wrapper = signature + '{' + worker + '(' + args + 'Port_occupation::Profile::Standard);}'
    header = 'ECE: *mut f64, ' if nc else ''
    head = f'pub(super) unsafe fn {worker}({header}profile: Port_occupation::Profile) {{\n'
    head += 'use Port_occupation::Profile;\n'
    inner = body[body.index('{') + 1:]
    assert not re.search(r'\b(SCF_iter|SucceedReadingDMfile|dUele)\b', inner)
    declarations = inner[:inner.index('let exchange')]
    words = set(rust_tokens(inner[len(declarations):], literals=True))
    unused = []
    for match in re.finditer(r'let mut (\w+):', declarations):
        if match[1] not in words and not re.search(rf'\b{match[1]}\b', declarations[match.end():]):
            stop = finish_declaration(declarations, match.start())
            fragment = declarations[match.start():stop]
            assert not re.search(r'\b(?:malloc|free|dtime|MPI_\w+)\(', fragment)
            unused.append((match.start(), stop, fragment, ''))
    inner = grouped_scalars(replacements(declarations, unused)) + inner[len(declarations):]
    flag = 'matches!(profile, Profile::Standard)'
    dispatch = 'match CGlobals::Hub_Type {'
    if not nc:
        start = inner.index("'port_c_scope_", inner.index('let exchange'))
        stop = inner.index(dispatch)
        first = inner.index('1 =>', stop)
        last = inner.index('2 =>', first)
        clear = inner[start:stop]
        apply = inner[inner.index("'port_c_scope_", first):last]
        a = clear.index('*(*(*(*CGlobals::v_eff')
        b = clear.index('to2 += 1;', a)
        c = apply.index('if l1 == l2 && mul1 == mul2')
        d = apply.index('to2 += 1;', c)
        timer = 'exchange.record_time(Gc_AN, Stime_atom);'
        assert operation_text(clear[:a]) == operation_text(apply[:c])
        assert operation_text(clear[b:]) == operation_text(replaced(apply[d:], timer, ''))
        # Preserve the separate zeroing pass, including its clock calls.
        # Only the standard profile needs that pass before dispatch.
        loop = (apply[:c] + 'if clearing {' + clear[a:b] + '} else {' + apply[c:d] + '}'
                + replaced(apply[d:], timer, 'if !clearing { ' + timer + ' }'))
        inner = (inner[:start] + 'for clearing in [true, false] {'
                 + 'if clearing { if !' + flag + ' { continue; } } else if profile.kind() != 1 { continue; }'
                 + loop + '} ' + dispatch + inner[last:])
    else:
        atom = inner.index('Gc_AN = *CGlobals::M2G')
        clear = inner.index('to1 = 0 as', atom)
        guard = 'if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int {'
        stop = inner.index(guard, clear)
        setup = inner[clear:stop]
        point = setup.index('(*(*(*(*(*CGlobals::NC_v_eff')
        last = setup.index('to2 += 1;', point)
        zeros = setup[point:last].rstrip()
        assert zeros.count('= 0.0f64;') == 8
        assert zeros.count('CGlobals::NC_v_eff') == 8
        zero = 'Port_occupation::clear(Mc_AN, to1, to2);'
        setup = replaced(setup, zeros, zero)
        legacy = 'matches!(profile, Profile::Dudarev)'
        # The legacy clock starts before the atom lookup. The other
        # clocks start inside the selected potential arm.
        inner = (inner[:atom] + 'if ' + legacy + ' { dtime(&raw mut Stime_atom); }\n'
                 + inner[atom:clear] + 'if ' + flag + ' {' + setup + '}\n'
                 + 'if !' + flag + ' || CGlobals::Hub_U_switch == 1 {'
                 + inner[stop + len(guard):])
        start = inner.index('1 => {', inner.index(dispatch))
        end = block_end(inner, inner.index('{', start))
        arm = inner[start:end]
        a = arm.index('if l1 == l2 && mul1 == mul2')
        b = arm.index('to2 += 1;', a)
        expr = arm[a:b]
        assert expr.count('CGlobals::NC_OcpN') == 16
        arm = (arm[:a] + 'if ' + flag + ' || CGlobals::Hub_U_switch == 1 {'
               + expr + '} else {' + zero + '}' + arm[b:])
        clock = 'dtime(&raw mut Stime_atom);'
        arm = replaced(arm, clock, 'if !' + legacy + ' {' + clock + '}')
        inner = inner[:start] + arm[:-1] + 'profile.finish(1);}' + inner[end:]
        second = inner.index('2 => {', start + len(arm))
        end = block_end(inner, inner.index('{', second))
        inner = inner[:end - 1] + 'profile.finish(2);' + inner[end - 1:]
    atom = tokens_pattern("""Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);""")
    inner = substituted(atom, '(Gc_AN, wan1) = Port_occupation::local_atom(Mc_AN);', inner, 1 if nc else 2)
    inner = inner.replace('dtime(&raw mut Stime_atom);', 'Stime_atom = Port_occupation::now();')
    return wrapper + '\n' + head + replaced(inner, dispatch, 'match profile.kind() {')


def profile(name):
    head = 'const PORT_PROFILE: Profile = Profile::'
    if name == VARIANTS[0]:
        return head + 'Dudarev;\n' + INCLUDE
    return head + 'Diagnostic(Port_stop);\n' + r'''
unsafe fn Port_stop(kind: i32) -> ! {
    if CGlobals::Matomnum > 0 {
        printf(if kind == 1 { c"ABC1\n" } else { c"ABC2\n" }.as_ptr());
    }
    MPI_Finalize();
    exit(0)
}
''' + INCLUDE


def connect(name, path, text, record):
    """Pass the two variant-specific functions at the dispatch point in the original entry."""
    if name not in (OWNER, *VARIANTS):
        return text
    require_assertions()
    path.write_text(text)
    rustfmt(path)
    text = path.read_text()
    functions = components(text)
    details = verify(text, functions)
    text = exchanges(text)
    details['transfer_sha256'] = file_sha(PACKAGE / TRANSFER)
    body = functions[OWNER]
    entry = forward(body)
    edits = []
    for function, digest in zip(EXCHANGES, PROFILES[name], strict=True):
        start, end = function_span(text, function)
        body_text = text[start:end]
        assert sha(operation_text(body_text).encode()) == digest, (name, function)
        result = potential(function, body_text) if name == OWNER else ''
        edits.append((start, end, body_text, result))
    details['potential_operations'] = PROFILES[name]
    if name == OWNER:
        original = body[body.index('{'):]
        # Preserve the complete dispatch and write order. Only the two
        # potential calls now resolve to the arguments bound by the entry.
        for f in ('make_v_eff', 'make_NC_v_eff'):
            matches(rf'\b{f}\(', original)
        declaration = body[:body.index(')')]
        declaration = replaced(declaration, f'pub unsafe extern "C" fn {OWNER}', 'pub(super) unsafe fn ' + ENTRY)
        entry += '\n' + declaration + '''
    make_v_eff: unsafe extern "C" fn(i32, i32, f64),
    make_NC_v_eff: unsafe extern "C" fn(i32, i32, f64, *mut f64),
) ''' + original
        entry += '\npub(super) mod Port_occupation { include!("../port_occupation.rs"); }\n'
        type_blocks(text, True)
        a, _ = function_span(text, 'Calc_dTN')
        edits.append((a, a, '', 'pub(super) '))
    else:
        # The public derivative and the optional test probes use the owner's C ABI types.
        edits.extend(type_blocks(text, False))
        entry = profile(name)
        details.update(helper_source=HELPER, helper_sha256=file_sha(PACKAGE / HELPER))
        for f in COMMON:
            start, end = function_span(text, f)
            edits.append((start, end, functions[f], ''))
    edits.append((*function_span(text, OWNER), body, entry))
    record['occupation_providers'] = details
    text = replacements(text, edits)
    return share_output(text) if name == OWNER else text


def definitions(path):
    """Check the actual provider when the header comparison follows a variant."""
    from stress_providers import definitions as ordinary

    text = ordinary(path)
    if path.stem not in VARIANTS or f'fn {ENTRY}' in text or 'fn occupation_full(' in text:
        return text
    require_assertions()
    owner = path.with_name(OWNER + '.rs').read_text(encoding='utf-8')
    try:
        helper = (PACKAGE / HELPER).read_text(encoding='utf-8')
        assert operation_text(profile(path.stem)) in operation_text(text), 'check the potential selection'
        text = replaced(text, INCLUDE, helper)
        wrapper = helper[slice(*function_span(helper, OWNER))]
        assert operation_text(wrapper[wrapper.index('{'):]) == operation_text('{' + ENTRY + '(' + PARAMETERS + ')}')
        assert f'pub use super::{OWNER}::Calc_dSxyz;' in helper
        assert f'use super::{OWNER}::{{{ENTRY}, Port_collinear, Port_spinors}};' in helper
        apply = owner[slice(*function_span(owner, ENTRY))]
        parts = components(owner)
        signature = parts[OWNER][:parts[OWNER].index('{')]
        # Restore parameter binding mutability from the shared entry.
        head = apply[:apply.index('make_v_eff:')].rstrip()
        initial = head[head.index('(') + 1:]
        dispatch = signature[:signature.index('(')+1] + initial + ') ' + apply[apply.index('{'):]
        parts[OWNER] = dispatch
        verify(owner, parts, connected=True)
    except (AssertionError, IndexError, ValueError) as error:
        raise ValueError(f'Invalid shared occupation path in {path.name}') from error
    return text + '\n' + '\n'.join(parts[f] for f in COMMON)
