"""Bind Set_XC_Grid's optional spin components before evaluating their addresses.

Run after OpenMP restoration, including for the OutData_Binary source variant.
Keep the kernel ABI and route its program calls through the checked plane selection.
"""
import re

from command_archive import file_sha, sha
from openmp_regions import calls_of
from source_text import block_end, function_span, matches, operation_text, replacements, substituted, tokens, tokens_pattern
from unit_connection import PACKAGE, rustfmt, split_top


ENTRY = 'Set_XC_Grid'
HELPER = 'runtime/source/port_xc_grid.rs'
CALLERS = {
    'Set_Vpot': ('Set_Vpot',),
    'Total_Energy': ('Calc_Edc', 'Calc_EXC_EH1', 'Energy_Decomposition_CWF'),
    'OutData': ('out_Vxc',),
    'OutData_Binary': ('out_Vxc',),
    'Stress': ('Stress3',),
}
INT = 'as ::core::ffi::c_int'


def share_condition(text):
    """Use the kernel's own condition for the call arguments and the rotation."""
    start, end = function_span(text, ENTRY)
    body = text[text.index('{', start):end]
    condition = tokens_pattern(f'if CGlobals::SpinP_switch == 3 {INT} && '
                               f'(XC_P_switch == 1 {INT} || XC_P_switch == 2 {INT}) {{')
    branch, = matches(condition, body)
    stop = block_end(body, branch.end() - 1)
    # Den2 and Den3 give theta and phi. Stores run in reverse component order
    # because the original entry permits aliased output planes.
    uses = re.compile(r'\b(?:Den|Vxc)[23]\b')
    assert uses.findall(body[branch.end():stop]) == ['Den2', 'Den3', 'Vxc3', 'Vxc2']
    assert not uses.search(body[:branch.start()] + body[stop:]), 'review new transverse grid use'
    text = substituted(condition, 'if Port_xc_grid::components(CGlobals::SpinP_switch, XC_P_switch).transverse {', text)
    # Keep the kernel and its binding rule together.
    marker = text.rfind('#[no_mangle]', 0, start)
    if marker < 0:
        marker = start
    return text[:marker] + 'pub(super) mod Port_xc_grid { include!("../port_xc_grid.rs"); }\n' + text[marker:]


def bind_call(body, function):
    call, = matches(r'\bSet_XC_Grid\s*\(', body)
    end = block_end(body, call.end() - 1)
    args = split_top(body[call.end():end - 1])
    if not args[-1].strip():
        args.pop()
    assert len(args) == 13, function
    # Only a local scalar or a literal may also be used to select the planes.
    mode = {'out_Vxc': f'1 {INT}', 'Stress3': 'XC_P_switch_stress'}.get(function, 'XC_P_switch')
    expected = ['SCF_iter' if function == 'Set_Vpot' else f'2 {INT}', mode, 'CGlobals::XC_switch']
    assert list(map(operation_text, args[:3])) == list(map(operation_text, expected)), function
    if function in ('Stress3', 'Calc_EXC_EH1'):
        value = 3 if function == 'Stress3' else 0
        assert operation_text(body[:call.start()]).endswith(operation_text(f'{mode} = {value} {INT};'))

    # Stress3 passes four NULL outputs and two gradient arrays. All other
    # calls pass Vxc0..3 and leave the gradient allocation to Set_XC_Grid.
    grids = ('Density_Grid_D',) if function == 'Stress3' else ('Density_Grid_D', 'Vxc_Grid_D')
    for grid_index, grid in enumerate(grids):
        for slot in range(4):
            index = 3 + 4 * grid_index + slot
            expression = args[index].strip()
            assert operation_text(expression) == operation_text(
                f'*CGlobals::{grid}.offset({slot} {INT} as isize)'), (function, expression)
    if function == 'Stress3':
        assert [operation_text(arg) for arg in args[7:]] == ['NULL.cast()'] * 4 + ['Axc_D', 'dDen_D']
    else:
        assert all(operation_text(arg) in ('NULL.cast()', 'NULL.cast::<*mut*mut::core::ffi::c_double>()')
                   for arg in args[11:]), function

    gradients = 'Some((Axc_D, dDen_D))' if function == 'Stress3' else 'None'
    selection = f'super::Set_XC_Grid::Port_xc_grid::apply({expected[0]}, {mode}, {gradients})'
    return body[:call.start()] + selection + body[end:]


# These fingerprints include the index order, full halo predicate, nested
# spin bounds, source and destination, and all six gradient stores.
TRANSFERS = {
    False: '6ca137aebeda9e67cf08b536f3856494266578720a3033c4f082c30c5daaf513',
    True: 'f43da4c29429c37affccc8912b6ae7bc12fb8f0a4fcd15338d687a729f003caa',
}


def transfer(body, function):
    """Replace an exact transfer only when none of its scratch values escape."""
    gradient = function == 'Stress3'
    entry = 'super::Set_XC_Grid::Port_xc_grid::apply('
    after = body.index(entry)
    close = block_end(body, after + len(entry) - 1)
    start = body.index('Ng1 =', after)
    loop = body.index("'port_c_scope_", start)
    end = block_end(body, body.index('{', loop))
    assert sha(operation_text(body[start:end]).encode()) == TRANSFERS[gradient], function
    scratch = {'Ng1', 'Ng2', 'Ng3', 'n', 'i', 'j', 'k', 'DN', 'BN'}
    if not gradient:
        scratch.add('spin')
    words = iter(tokens(body[end:]))
    for _, word in words:
        if word in scratch:
            scratch.remove(word)
            assert next(words)[1] in ('=', ':'), (function, word, 'live grid index')
    if gradient:
        call = 'super::Set_XC_Grid::Port_xc_grid::copy_gradients(myid, spin, [(Axc_B, Axc_D), (dDen_B, dDen_D)])'
    else:
        assert body[close:start].strip() == ';'
        first, mode, absent = split_top(body[after+len(entry):close-1])
        assert absent.strip() == 'None'
        start = after
        call = f'super::Set_XC_Grid::Port_xc_grid::potential({first}, {mode.strip()}, myid)'
    return body[:start] + call + ';' + body[end:]


def energy_channels(body):
    condition = tokens_pattern(f'''if CGlobals::SpinP_switch == 0 {INT} {{
        spinmax = 0 {INT};
    }} else if CGlobals::SpinP_switch == 1 {INT} {{
        spinmax = 1 {INT};
    }} else if CGlobals::SpinP_switch == 3 {INT} {{
        spinmax = 1 {INT};
    }}''')
    return re.sub(condition, 'spinmax = super::Set_XC_Grid::Port_xc_grid::spin_limit(CGlobals::SpinP_switch);', body)


def communicator(text):
    """Use the same pair of native MPI calls in the grid entry points."""
    pair = tokens_pattern('MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs); '
                          'MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);')
    query = 'crate::native::port_comm_info(CGlobals::mpi_comm_level1.cast());'
    declarations = tokens_pattern('let mut numprocs: ::core::ffi::c_int = 0; let mut myid: ::core::ffi::c_int = 0;')
    # Delay the two bindings to the actual query if only independent
    # local declarations separate it from their zero initializers.
    gap = r'(?P<gap>(?:\s*let mut (?!numprocs\b|myid\b)[^{};]+;)*\s*)'
    def joined(match):
        other = match['gap']
        if re.search(r'\b(numprocs|myid)\b', other):
            return match[0]
        return other + 'let (mut numprocs, mut myid) = ' + query

    text = re.sub(declarations + gap + pair, joined, text)
    return re.sub(pair, '(numprocs, myid) = ' + query, text)


DENSITY = 'runtime/source/port_density.rs'
# These include the imaginary-block condition, which differs for constraints,
# and the complete real and imaginary allocation and release loops.
STORAGE = {
    'Force': ('s >= 1', 'd4d1bd4bdc7d8119d570c3e9434cdf57afb4d54ce1554af8a9ef0d6ab9c9b988',
              'e3b5b6f36e985ed25839ab5059c00df3cb09c7725646adeecae231afb67b467b'),
    'Stress': ('s == 1', '0972cdb48d810410e53950be866bd94732f734d84ba06e4ad11d3075bcdd337c',
               'd85a2a56acf82bfa17e04e1bac6c44751673537c13588e31f13a0c0fd58877f7'),
}


def density_storage(name, text, record):
    """Share the shape, counts and release order of the two density exchanges."""
    if name not in STORAGE:
        return text
    start, end = function_span(text, name)
    body = text[start:end]
    constraint, allocate, release = STORAGE[name]
    first = body.index('size_CDM0 = 0 as')
    branch = body.index('if CGlobals::SO_switch', first)
    close = block_end(body, body.index('{', branch))
    loop = body.rindex('while k <= CGlobals::SpinP_switch', close, body.index('free(Rcv_CDM0_Size'))
    last = body.rindex("'port_c_scope_", close, loop)
    stop = block_end(body, body.index('{', body.index('if CGlobals::SO_switch', last)))
    assert sha(operation_text(body[first:close]).encode()) == allocate, name
    assert sha(operation_text(body[last:stop]).encode()) == release, name
    between = body[close:last]
    # The first use after allocation must not depend on a final loop index.
    scratch = {'k', 'Mc_AN', 'Gc_AN', 'Cwan', 'tno0', 'tno1', 'h_AN', 'Gh_AN', 'Hwan', 'i'}
    words = iter(tokens(between))
    for _, word in words:
        if word in scratch:
            scratch.remove(word)
            assert next(words)[1] in ('=', ':'), (name, word)
    provider = 'super::Force::Port_density'
    predicate = f'|s| {constraint}'
    active = f'if {provider}::imaginary({predicate}) {{'
    # The force memory report uses the allocation predicate as well.
    condition = tokens_pattern(body[branch:body.index('{', branch) + 1])
    between = substituted(condition, active, between, int(name == 'Force'))
    real = 'CDM0, [Snd_CDM0_Size, Rcv_CDM0_Size]'
    imag = 'iDM0, [Snd_iDM0_Size, Rcv_iDM0_Size]'
    setup = (f'(({real}, size_CDM0), ({imag}, size_iDM0)) = '
             f'{provider}::setup(numprocs, {predicate});')
    finish = f'return {provider}::finish(({real}), || ({imag}), {predicate}, TStime);'
    expected = 'return crate::native::port_elapsed_after_barrier(CGlobals::mpi_comm_level1.cast(), TStime);'
    assert operation_text(body[stop:]) == operation_text(expected + '}')
    if name == 'Force':
        # All three axes have the same vector and square-matrix extents.
        a = body.index('Fx = malloc(')
        b = between.index('free(Fx as')
        assert sha(operation_text(body[a:first]).encode()) == 'cb2a9cd01ae3675273fc5aa8857e1536df3e7ce54393c9ac024f5fd814adf647'
        assert sha(operation_text(between[b:]).encode()) == '7ebd81652d39de18ec59ea041ad4ac6eea866d30f3842100c2b22d6adab66893'
        setup = """[Fx, Fy, Fz] = [(); 3].map(|_| crate::native::port_array((CGlobals::Matomnum + 1) as usize));
            [HVNAx, HVNAy, HVNAz] = [(); 3].map(|_| {
                let side = CGlobals::List_YOUSO[7];
                crate::native::port_matrix(side, |_| side as usize)
            });
            """ + setup
        first = a
        between = between[:b] + """for axis in [Fx, Fy, Fz] { free(axis.cast()); }
            for axis in [HVNAx, HVNAy, HVNAz] { crate::native::port_free_matrix(axis, CGlobals::List_YOUSO[7]); }
            """
    text = text[:start] + body[:first] + setup + between + finish + '}' + text[end:]
    if name == 'Force':
        marker = text.rindex('#[no_mangle]', 0, start)
        text = text[:marker] + 'pub(super) mod Port_density { include!("../port_density.rs"); }\n' + text[marker:]
    record['density_storage'] = dict(provider='Force', helper_source=DENSITY, helper_sha256=file_sha(PACKAGE / DENSITY))
    return text


def connect(name, text, record):
    """Check all known call sites and reject new unchecked calls."""
    if name in ('Force', 'Stress'):
        start, end = function_span(text, name + '3')
        text = text[:start] + communicator(text[start:end]) + text[end:]
        start, end = function_span(text, name)
        finish = tokens_pattern('MPI_Barrier(CGlobals::mpi_comm_level1); dtime(&raw mut TEtime); '
                                'time0 = TEtime - TStime; return time0;')
        elapsed = 'return crate::native::port_elapsed_after_barrier(CGlobals::mpi_comm_level1.cast(), TStime);'
        text = text[:start] + substituted(finish, elapsed, text[start:end]) + text[end:]
    if name != ENTRY and name not in CALLERS and ENTRY not in text:
        return text
    functions = CALLERS.get(name, ())
    assert calls_of(ENTRY, text) == len(functions), f'Review {ENTRY} calls in {name}'
    if name == ENTRY:
        text = share_condition(text)
    elif functions:
        edits = []
        for function in functions:
            start, end = function_span(text, function)
            body = text[start:end]
            connected = transfer(bind_call(body, function), function)
            if name == 'Total_Energy':
                connected = energy_channels(connected)
            if name == 'Set_Vpot' or function == 'Calc_EXC_EH1':
                connected = communicator(connected)
            edits.append((start, end, body, connected))
        text = replacements(text, edits)
    else:
        return text
    record['xc_grid_arguments'] = dict(provider=ENTRY, callers=functions, helper_source=HELPER,
                                       helper_sha256=file_sha(PACKAGE / HELPER))
    return text


def mixing_parameters(text):
    """The Kerker and DIIS entries use the same reciprocal-grid scale."""
    edits = []
    for fn, enabled, digest in (
            ('DIIS_Mixing_VKSk', 'true', '21fcec88652c0624c20a21574b60db63df72aa9da73b3c263720506ccf23e4fb'),
            ('Kerker_Mixing_VKSk', 'Change_switch != 0', 'b5763feb144b8789a1d4e5aeff8e8731414e7e3f328ff87a838415ac295cb8de')):
        first, last = function_span(text, fn)
        a = text.index('G12 = CGlobals::rtv', first, last)
        b = text.index('}', text.index('spinmax = 3 as', a, last), last) + 1
        assert sha(operation_text(text[a:b]).encode()) == digest, fn
        assert not re.search(r'\b(?:G12|G22|G32|G0)\b', text[b:last])
        edits.append((a, b, text[a:b], f'(G02, G02p, spinmax) = Port_mixing_parameters({enabled});'))
    target = replacements(text, edits)
    at, _ = function_span(target, 'Inverse')
    return target[:at] + """
unsafe fn Port_mixing_parameters(enabled: bool) -> (f64, f64, i32) {
    let [first, second, third] = [1, 2, 3].map(|axis| {
        let r = |j: usize| CGlobals::rtv[axis][j];
        r(1) * r(1) + r(2) * r(2) + r(3) * r(3)
    });
    let mut shortest = if first < second { first } else { second };
    if third < shortest {
        shortest = third;
    }
    let g = if enabled { sqrt(shortest) } else { 0.0 };
    let factor = CGlobals::Kerker_factor;
    let small = 0.1 * factor * g;
    let channels = match CGlobals::SpinP_switch {
        0 => 1, 1 => 2, 3 => 3, _ => 0,
    };
    (factor * factor * g * g, small * small, channels)
}
""" + target[at:]


def outer_grid_locals(text):
    """Set_Vpot has no OpenMP worker. Its three unused declarations are local to this entry."""
    a, b = function_span(text, 'Set_Vpot')
    body = text[a:b]
    for name in ('OMPID', 'Nthrds', 'Nprocs'):
        matches(rf'\b{name}\b', body)
        body = substituted(rf'^    let mut {name}: ::core::ffi::c_int = 0;\n', '', body)
    return text[:a] + body + text[b:]


def formatted(name, path, text, record):
    """Apply matrix and grid checks to formatted program and variant sources."""
    import potential_sum
    import stress_providers

    if name not in (ENTRY, 'Mixing_V', 'Set_Vpot', 'OutData', 'OutData_Binary') and name not in stress_providers.UNITS:
        return text
    path.write_text(text)
    rustfmt(path)
    text = path.read_text()
    if name in stress_providers.UNITS:
        text = stress_providers.connect(name, text, record)
        if name in STORAGE:
            text = potential_sum.derivative(name, text, record)
            if name == 'Stress':
                text = energy_channels(text)
        return density_storage(name, text, record)
    if name in (ENTRY, 'Mixing_V'):
        text = stress_providers.inverse(name, text, record)
    if name == 'Mixing_V':
        text = mixing_parameters(text)
    if name == ENTRY:
        import xc_interpolation
        text = xc_interpolation.connect(name, text, record)
    if name == 'Set_Vpot':
        text = outer_grid_locals(potential_sum.connect(name, text, record))
    if name in ('OutData', 'OutData_Binary'):
        import bulk_grid
        import output_grid
        return bulk_grid.connect(name, output_grid.connect(name, text, record), record)
    return communicator(text) if name == ENTRY else text
