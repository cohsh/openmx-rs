"""The 21 regions of Total_Energy, whose workers divide the work by hand and give their sums to the caller by worker."""
import re

from openmp_regions import CLOCK, without_white_space
from source_text import function_span, operation_text, replacements, scope_block, tokens
from unit_connection import sha

ORIGINAL_SHA256 = 'b1043e58f4d18f942661bbfcecdaf9c1f6109affb72a215d0748c1bf443dff42'
# Line of the pragma: function and scope.
REGIONS = {
    339: ('Calc_Ekin', 35906), 352: ('Calc_Ekin', 36247), 411: ('Calc_Ekin', 35983), 501: ('Calc_Ena', 35083),
    519: ('Calc_Ena', 35422), 578: ('Calc_Ena', 35160), 669: ('Calc_Enl', 34040), 687: ('Calc_Enl', 34595),
    746: ('Calc_Enl', 34117), 841: ('Calc_ECH', 33107), 854: ('Calc_ECH', 33663), 903: ('Calc_ECH', 33184),
    1002: ('Calc_Ecore', 39514), 1011: ('Calc_Ecore', 39517), 1189: ('Calc_EH0', 38723), 1314: ('Calc_EH0', 36729),
    1323: ('Calc_EH0', 36732), 1834: ('Calc_EXC_EH1', 30149), 1891: ('Calc_EXC_EH1', 30353),
    2423: ('EH0_TwoCenter_at_Cutoff', 38277), 2435: ('EH0_TwoCenter_at_Cutoff', 38280)}
# The workers of these functions divide pairs of neighbors, and add to the clock of an atom that they share.
PAIRS = ('Calc_Ekin', 'Calc_Ena', 'Calc_Enl', 'Calc_ECH')


def guard_cwf_energy(unit):
    """Keep the defined prefix of the two groups of host sums and every step of the outer i."""
    function = 'Energy_Decomposition_CWF'
    first, last = function_span(unit.text, function)
    scope, *bodies = unit.statements_at('Compound(', [4313, 4319, 4328])
    start, end = scope_block(unit.text, scope)
    assert first < start < end < last and unit.statement(scope)['span']['end_line'] == 4333

    # Check the entire compound before editing either loop. An extra consumer,
    # address escape or unrelated store would invalidate the dead-sum argument.
    names = ('sp1', 'sp2', 'd1', 'd2', 'Csp', 'Cd')
    arrays = ('CGlobals::CWF_Energy', 'CWF_Energy2', 'CWF_Energy3', 'CGlobals::CWF_Charge')
    original = [name.removeprefix('CGlobals::') for name in arrays]
    c = 'double ' + ','.join(names) + ';'
    rust = ''.join(f'let mut {name}: ::core::ffi::c_double = 0.;' for name in names)
    loads = [f'*(*{name}.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize)' for name in arrays]

    def updates(sums, scale, rows):
        band, correction, charge = sums
        energy, second, third, population = rows
        return (f'{band} += {scale}*{energy}; {correction} += {scale}*({second}+{third}); '
                f'{charge} += {scale}*{population};')

    edits = []
    groups = [(0, '<=', 4, ('sp1', 'sp2', 'Csp')), (5, '<', 10, ('d1', 'd2', 'Cd'))]
    for body, (lo, op, hi, sums) in zip(bodies, groups, strict=True):
        c += ''.join(f'{name}=0.0;' for name in sums)
        c += f'for (i={lo}; i{op}{hi}; i++) {{' + updates(sums, '2.0', [f'{x}[0][i]' for x in original]) + '}'
        rust += ''.join(f'{name}=0.0f64;' for name in sums)
        rust += f'{{ i = {lo} as ::core::ffi::c_int; while i {op} {hi} as ::core::ffi::c_int {{'
        left, right = scope_block(unit.text, body)
        assert start < left < right < end
        block = unit.text[left:right]
        expected = '{' + updates(sums, '2.0f64', loads) + '}'
        assert operation_text(block) == operation_text(expected), (function, body)
        rust += expected + 'i += 1; }}'
        edits.append((left, right, block, 'if i < CGlobals::TNum_CWFs {\n' + block + '\n}'))
    assert without_white_space(unit.source(scope)) == without_white_space('{' + c + '}'), function
    assert operation_text(unit.text[start:end]) == operation_text('{' + rust + '}'), function
    # This is the last function of the C unit. Only i escapes the compound.
    for tail in ('\n'.join(unit.active.splitlines()[4333:]), unit.text[end:last]):
        used = set(names).intersection(word for _, word in tokens(tail))
        assert not used, (function, 'later use of CWF sums', used)

    # Input_std.c:2356-2365 and Total_Energy.c:4126-4135 give all four rows
    # the same extent. The later printed sums use their own orbital indices.
    unit.text = replacements(unit.text, edits)
    return dict(function=function, original_lines=[4313, 4333], guarded_scopes=bodies,
                unused_sums=list(names), arrays=original, condition='i < TNum_CWFs',
                extents='Input_std.c:2356-2365 and Total_Energy.c:4126-4135 allocate TNum_CWFs elements per row.',
                index='The original initializations, increments and exit value i=10 are unchanged.',
                undefined_reference='For TNum_CWFs < 10 the original reads beyond the end of row zero. '
                                    'The guarded Rust execution cannot validate those reads.')


def restore(unit):
    assert sha(unit.original_text.encode()) == ORIGINAL_SHA256
    unit.expect(REGIONS)
    clocks = 0
    for line, (function, scope) in REGIONS.items():
        size, shared_i = unit.directives[line].names('shared') == ['Nthrds0'], line == 1891
        region = unit.region(line, function, scope, writes=['Nthrds0'] * size + ['i'] * shared_i)
        adaptations = []
        if size:
            region.only_team_size()
            adaptations.append('Original shared Nthrds0 same-value stores use the same-name atomic; all reads follow join.')
        elif function in PAIRS:
            region.serialize(CLOCK)
            clocks += 1
            adaptations.append('Only the original clock += is synchronized: different neighbor pairs can share Gc_AN.')
        if shared_i:
            region.holds(*(f'*{name}.offset(i as isize) = 0.0f64;' for name in ('sum_gx', 'sum_gy', 'sum_gz')))
            assert len(re.findall(r'\bi\b', region.body)) == 6
            region.serialize_loops('i', 30781)
            adaptations.append('Implicit-shared i stays one original object through its same-name raw view; all six '
                               'accesses are inside the complete scope30781 critical region.')
        region.join('Original private bindings and original compound; join precedes the continuation.',
                    adaptations=adaptations, join='synchronous libgomp GOMP_parallel return')
    sizes = unit.shared_team_size(8, 8)
    unit.handles(MPI_DOUBLE=40, MPI_SUM=31)
    unit.null({'Set_XC_Grid': 6}, {'fp_DPM': 1, 'fp_CWF': 1})
    unit.arrays()
    unit.common(PI=11, Host_ID=6)
    # The second setvbuf of the original is for xt3.
    unit.kept({'measure_time': 0}, measure_time=9, AU2Debye=12, CoarseGL_Mesh=4, MPI_IN_PLACE=1, _IOFBF=1)
    unit.constants['_IOFBF']['inactive_xt3_uses'] = 1
    return dict(original_sha256=ORIGINAL_SHA256, Nthrds0=sizes, synchronized_clock_updates=clocks,
                cwf_energy=guard_cwf_energy(unit),
                synchronized_shared_i_scope=30781, shared_i_accesses=6,
                reduction='Original worker-indexed arrays and ascending-thread serial folds unchanged; no pragma '
                          'reduction.',
                direct_callee_changes=[],
                original_races='Nthrds0 same-value stores; eight neighbor-pair clock additions; shared i in the '
                               'fine-grid scratch initialization. The synchronized C variant must isolate these '
                               'adaptations; it is not an unchanged-original guarantee for those racing executions.')
