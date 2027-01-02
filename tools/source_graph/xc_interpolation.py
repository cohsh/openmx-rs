"""Share the two 27-point passes and LSDA-PW modes in the formatted CPU kernel."""

from command_archive import file_sha, require_assertions, sha
from source_text import block_end, function_span, matches, operation_text, replacements, scope_ids, tokens, tokens_pattern
from unit_connection import PACKAGE, UNIT_ALIASES


ENTRY = 'Set_XC_Grid'
MODULE = 'Port_xc_interpolation'
FILENAME = 'port_xc_interpolation.rs'
HELPER = f'runtime/source/{FILENAME}'
INCLUDE = f'mod {MODULE} {{ include!("../{FILENAME}"); }}'
INDEX = 'MN2 = i2 * Ng2 * Ng3 + j2 * Ng3 + k2;'

# Pin the complete method-2 branches (including the flag resets, density
# threshold and distinct halos) and the entire XC 3 arm, including PCC.
OPERATIONS = {
    'gradient': '46a7f77c796ebcd0801ac0a686527d00dab855ce65a4ab2112e1771e101879ab',
    'lsda_pw': '169f0bb4bc5b0a49124e6eecbf26acd9f873551f5b137e48b163039062aead2d',
    'divergence': 'c755f6e18b400a25df9387595feb840c34c2895a8f9e26184e8b6c6109370865',
}


def interpolation(original, role):
    """Keep the translated PCC reads and the final mode-dependent potential stores."""
    grid = '&mut inv_calc_flag, Mat, InvMat, [i, j, k], [Ng2, Ng3]'
    if role == 'gradient':
        index, = matches(tokens_pattern(INDEX), original)
        tail = original[index.end():]
        step, = matches(tokens_pattern('p += 1;'), tail)
        sample = tail[:step.start()].strip()
        return f'''{MODULE}::gather({grid}, |p, MN2| {{ {sample} }});
            {MODULE}::gradient(InvMat, &fden0, &fden1, dDen_Grid, MN);'''
    assert role == 'divergence'
    store, = matches(tokens_pattern('if XC_P_switch == 1 as ::core::ffi::c_int {'), original)
    return f'''(sum0, sum1) = {MODULE}::divergence({grid}, dEXC_dGD,
        [[&mut up_x, &mut up_y, &mut up_z], [&mut dn_x, &mut dn_y, &mut dn_z]]);
        {original[store.start():]}'''


def branch_edit(body, match, role):
    """Replace only the interior compound, keeping the original labelled block."""
    start = match.start()
    end = block_end(body, match.end() - 1)
    branch = body[start:end]
    assert sha(operation_text(branch).encode()) == OPERATIONS[role], f'Review {ENTRY} {role} operations'
    flag = 'XC_P_switch' if role == 'lsda_pw' else 'inv_calc_flag'
    opening, = matches(r"'port_c_scope_\d+:\s*\{(?=\s*if " + flag + r' == 0\b)', branch)
    first = start + opening.end()
    last = block_end(body, first - 1) - 1
    assert start < first < last < end
    original = body[first:last]
    if role == 'lsda_pw':
        call = f'''{MODULE}::lsda_pw(SCF_iter, XC_P_switch, &mut ED,
            (&mut Ec_unif, &mut Vc_unif), (&mut Ex_unif, &mut Vx_unif),
            (&mut Exc, &mut Vxc), (Vxc0, Vxc1, MN));'''
    else:
        call = interpolation(original, role)
    return first, last, original, '\n' + call + '\n'


def connect(name, text, record):
    if name != ENTRY:
        return text
    require_assertions()
    assert MODULE not in text and FILENAME not in text
    start, end = function_span(text, ENTRY)
    binding = UNIT_ALIASES[ENTRY]['pow']
    matches(tokens_pattern(f'#[link_name = "{binding}"] fn pow('), text[:start])
    body = text[start:end]
    scope_ids(body)  # No duplicated or referenced labels may disappear.
    method = tokens_pattern('if dDen_Grid_calc_method == 2 as ::core::ffi::c_int {')
    gradient, divergence = matches(method, body, 2)
    switch, = matches(tokens_pattern('match XC_switch {'), body)
    pw, = matches(r'\b3\s*=>\s*\{', body)
    assert gradient.start() < switch.start() < pw.start() < block_end(body, switch.end() - 1) < divergence.start()
    edits = [branch_edit(body, match, role) for role, match in
             (('gradient', gradient), ('lsda_pw', pw), ('divergence', divergence))]

    # The finite-difference workers have private indices. No later operation
    # outside those workers may consume a final interpolation scratch value.
    second, = matches(tokens_pattern('if dDen_Grid_calc_method == 1 as ::core::ffi::c_int {'), body[pw.end():])
    between = body[edits[0][1]:pw.end() + second.start()]
    after = body[edits[2][1]:]
    scratch = {'p', 'q', 'i1', 'j1', 'k1', 'i2', 'j2', 'k2', 'MN2', 'x', 'y', 'z', 'x1', 'y1', 'z1', 'sum0', 'sum1'}
    assert not scratch.intersection(word for part in (between, after) for _, word in tokens(part)), 'live XC scratch'

    connected = replacements(body, edits)
    matches(r'\b(?:Inverse|pow|XC_PW92C|XC_EX)\s*\(', connected, 0)
    result = text[:start] + connected + text[end:] + '\n' + INCLUDE + '\n'
    record['xc_interpolation'] = dict(helper_source=HELPER, helper_sha256=file_sha(PACKAGE / HELPER),
                                      operations=OPERATIONS.copy())
    return result
