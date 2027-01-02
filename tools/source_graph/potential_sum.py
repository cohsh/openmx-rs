"""Share the diagonal B-grid sums of Set_Vpot.c before potential mixing."""
import re

from command_archive import file_sha, sha
from source_text import block_end, function_span, matches, operation_text, replacements, scope_ids, tokens, tokens_pattern
from unit_connection import PACKAGE, PROGRAM


HELPER = 'runtime/source/port_potential_sum.rs'
# Set_Vpot.c:153-265. Both sets of four diagonal stores, their switches
# and loop bounds, and the intervening XC-only loop for channels 2 and 3.
OPERATIONS = '4b49b075668529b7644667549e2222a18e79b66136bd78f2363ac301ce8e1f2c'
MODULE = '''pub(super) mod Port_potential_sum {
    include!("../port_potential_sum.rs");
}
'''


def connect(name, text, record):
    """Replace only the reviewed sum between the field transfer and mixing."""
    if name != 'Set_Vpot':
        return text
    start, end = function_span(text, name)
    body = text[start:end]
    export, = matches(r'#\[no_mangle\]\s*\Z', text[:start])
    assert 'Port_potential_sum' not in text
    copy, = matches(tokens_pattern('Data_Grid_Copy_B2C_1(CGlobals::VEF_Grid_B, CGlobals::VEF_Grid); } }'), body)
    mixing, = matches(tokens_pattern('if CGlobals::Mixing_switch == 7 as ::core::ffi::c_int {'), body)
    first, last = copy.end(), mixing.start()
    original = body[first:last]
    assert first < last and sha(operation_text(original).encode()) == OPERATIONS, 'Review Set_Vpot sums'
    # The transverse loop initializes both indices itself. No later code
    # may consume the final indices of the removed collinear loops.
    assert not any(word in ('spin', 'MN') for _, word in tokens(body, last)), 'Live Set_Vpot loop index'

    # Keep the original spin-3 condition, enclosing scope and transverse
    # loop verbatim. Remove the field if/else from that arm only.
    noncollinear = original[:block_end(original, original.index('{'))]
    field, = matches(tokens_pattern('if CGlobals::E_Field_switch == 1 as ::core::ffi::c_int {'), noncollinear)
    on = block_end(noncollinear, field.end() - 1)
    off = block_end(noncollinear, noncollinear.index('{', on))
    transverse = noncollinear[:field.start()].rstrip() + noncollinear[off:]
    shared = '\n    Port_potential_sum::diagonal();' + transverse + '\n    '
    result = replacements(text, [(export.start(), export.start(), '', MODULE),
                                 (start + first, start + last, original, shared)])
    record['potential_sum'] = dict(provider=name, operations_sha256=OPERATIONS,
                                   helper_source=HELPER, helper_sha256=file_sha(PACKAGE / HELPER))
    return result


PROLOGUE = {
    'Force': 'fec1b039fb72b9bbd74833341429ecf640eefe438e28a9beed7ae4fbc5456ee8',
    'Stress': '2d08eea1d40a4d8fdbaa6b9e5491b54475059cb8c66d1a6fa7f02b25bf192f13',
}
DERIVATIVE = '9b3a09d2ec38366b1e22c17a60e25f8775bac632d6786b0a2f207608e6bf4d0e'
CLEANUP = '742f99c0e27a671655b5094d2bd33eadeb6497bffdf3fa8a0c7adab81f4bb9ac'


def derivative(name, text, record):
    """Check both grid traversals, preserving each primitive and accumulation body."""
    first, last = function_span(text, name + '3')
    body = text[first:last]
    start = body.index('let mut dorbs0:')
    condition = body.index('if CGlobals::Cnt_switch == 0', start)
    primitive = body.index('{', condition)
    assert operation_text(body[condition:primitive]) == 'ifCGlobals::Cnt_switch==0as::core::ffi::c_int'
    contracted = block_end(body, primitive)
    clock = 'last_time = current_time;'
    accumulate = body.index(clock, contracted) + len(clock)
    done = body.index('dtime(&raw mut current_time);', accumulate)
    destroy = 'Get_dOrbitals_free(work_dObs);'
    stop = body.index(destroy, done) + len(destroy)
    for part, digest in ((body[start:condition], PROLOGUE[name]), (body[contracted:accumulate], DERIVATIVE),
                         (body[done:stop], CLEANUP)):
        assert sha(operation_text(re.sub(r'fresh[0-9]+', 'fresh', part)).encode()) == digest, name
    if name == 'Force':
        verify_inlining(text, body[condition:contracted])
    else:
        assert operation_text(body[primitive:contracted]) == '{{Get_dOrbitals_work(Cwan,dx,dy,dz,dorbs0,work_dObs);}}'
    coordinates = 'Some(dxyz)' if name == 'Stress' else 'None'
    call = f"""super::Set_Vpot::Port_potential_sum::worker(
        Vpot_grid, dChi0, {coordinates},
        |Mc_AN, Gc_AN, NO0, orbs1| {{ {body[accumulate:done]} }}
    );"""
    record['derivative_potential'] = dict(provider='Set_Vpot', operations_sha256=DERIVATIVE,
                                          helper_source=HELPER, helper_sha256=file_sha(PACKAGE / HELPER))
    return text[:first + start] + call + text[first + stop:]


def verify_inlining(text, branch):
    """Force.c directly inlines Get_dOrbitals_work. Require the same operations and C bindings."""
    from identifier_audit import rust_tokens
    from stress_providers import bindings, declarations

    provider = (PACKAGE / PROGRAM / 'Get_dOrbitals.rs').read_text()
    work = provider[slice(*function_span(provider, 'Get_dOrbitals_work'))]
    for part, digest in ((branch, '7abee97607b30f4a9b66cb35bc8020597962d2a006e656107cb48b3169929055'),
                         (work, 'fe61d885b7b78c37ff1764f2909a33f1d1144618952d61c86f865e9e53add78d')):
        scope_ids(part)
        assert sha(operation_text(part).encode()) == digest
    # The direct version has an extra outer compound. The function
    # terminates its last compound with an empty statement.
    direct = operation_text(branch[branch.index('let mut i:'):])
    original = operation_text(work[work.index('let mut i:'):])
    assert direct.endswith('}}') and original.endswith(';}')
    assert direct[:-2].replace('work_dObs.', 'buffer.').replace('dorbs0.', 'dChi.') == original[:-2]
    calls = rust_tokens(work, literals=True)
    assert bindings(declarations(text), calls) == bindings(declarations(provider), calls)
