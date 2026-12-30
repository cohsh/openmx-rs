"""The 17 regions of Band_DFT_Dosout, whose workers take every Nthrds-th column, row or atom."""
from source_text import matches, scope_block, substituted

COLUMNS, ROWS = 'H2[spin] columns indexed by private i1', 'H2[spin] rows indexed by private i1'
ATOMS, SPINS = 'SD orbital intervals assigned by MP[GA_AN]', 'SD doubled spin intervals assigned by MP[GA_AN]'
# Line of the pragma: the variable of the loop that the worker strides, its bound, and what the worker writes.
REGIONS = {
    'Band_DFT_DosoutGauss_Col': {
        585: ('i1', 'n', 'C columns indexed by private i1'), 614: ('i1', 'n', ROWS),
        725: ('i1', 'n', COLUMNS), 816: ('GA_AN', 'atomnum', ATOMS),
        859: ('GA_AN', 'atomnum', 'Dos[ie][spin] orbital intervals assigned by MP[GA_AN]')},
    'Band_DFT_DosoutGauss_NonCol': {
        1918: ('i1', '2 * n', 'C columns indexed by private i1'),
        1959: ('j1', '2 * n', 'H columns indexed by private j1'),
        2065: ('j1', 'n1', 'H rows indexed by private j1'), 2156: ('GA_AN', 'atomnum', SPINS)},
    'Band_DFT_Dosout_Col': {
        3576: ('i1', 'n', 'C columns indexed by private i1'), 3605: ('i1', 'n', ROWS),
        3681: ('i1', 'n', COLUMNS), 3762: ('GA_AN', 'atomnum', ATOMS)},
    'Band_DFT_Dosout_NonCol': {
        5455: ('i1', '2 * n', 'C columns indexed by private i1'),
        5496: ('j1', '2 * n', 'H columns indexed by private j1'),
        5602: ('j1', 'n1', 'H rows indexed by private j1'), 5693: ('GA_AN', 'atomnum', SPINS)}}


def ordered_scopes(unit, lines):
    """Each of these pragmas has one compound on the next line, in the same order in Rust."""
    scopes = unit.statements_at('Compound(', [line+1 for line in lines])
    end = 0
    for scope in scopes:
        start, stop = scope_block(unit.generated, scope)
        assert start >= end, (unit.name, scope, start, end)
        end = stop
    return scopes


def restore(unit):
    unit.expect([line for rows in REGIONS.values() for line in rows])
    for function, rows in REGIONS.items():
        lines = sorted(rows)
        for line, scope in zip(lines, ordered_scopes(unit, lines), strict=True):
            variable, bound, written = rows[line]
            region = unit.region(line, function, scope)
            assert region.loops == [(variable, '1+OMPID', '<=', bound.replace(' ', ''))], (line, region.loops)
            region.join(iteration=region.stride(), original_bound=bound, shared_writes=written,
                        shared_race_adaptation=None, join='Synchronous GOMP_parallel return before original continuation')
    unit.arrays(dict(YOUSO10=({'file_ev': 4, 'file_eig': 4, 'file_fermi': 4, 'file_ev0': 2, 'file_cohp': 1,
                               'file_cohp0': 1}, 33), fp_bsize=({'buf1': 4, 'buf2': 4}, 17)))
    unit.handles(MPI_INT=10, MPI_DOUBLE=10, MPI_FLOAT=2, MPI_SUM=8)
    # The frontend turns the two tests of fp_ev that go to Finishing round.
    unit.null({}, dict(fp_eig=6, fp_ev=8, fp=6, fp_cohp=2, fp_ev0=2, fp_cohp0=1), inverted=('fp_ev', 'fp_ev'))
    restore_maxint(unit)
    unit.common('PI', 'eV2Hartree', 'Threshold_OLP_Eigen', 'Host_ID', 'Shift_K_Point')
    unit.kept({'measure_time': 0}, measure_time=13, MPI_IN_PLACE=2)
    return dict(retained_calls=unit.calls(
                    'printf', 'fprintf', 'sprintf', 'fflush', 'dtime', 'fopen', 'fclose', 'fwrite', 'fread', 'remove',
                    'Overlap_Band', 'Hamiltonian_Band', 'Hamiltonian_Band_NC', 'EigenBand_lapack', 'FermiFunc',
                    'FermiFunc_NC', 'MPI_Comm_size', 'MPI_Comm_rank', 'MPI_Barrier', 'MPI_Bcast', 'MPI_Allreduce',
                    'MPI_Reduce'),
                preserved_timing=unit.preserved_timing([465, 487, 497, 501, 570, 668, 675, 682, 693, 752, 1061, 1156,
                                                        1161]),
                functions=unit.functions('Band_DFT_Dosout', *REGIONS),
                xt3=dict(unit.buffered_output(2, 'fp_eig', 'buf1'),
                         condition='Original #ifdef xt3 in fopen-failure branches; outside the generated Linux profile.'),
                private_initialization='Existing C2Rust placeholders; each used private is assigned before use.',
                entry_dispatch='Original Dos_fileout priority, then DosGauss_fileout; spin 0/1 Col and 3 NonCol.',
                direct_callee_changes=[])


def restore_maxint(unit):
    """The function-like macro maxint at its four uses, which test the larger value twice as the original does."""
    matches(r'^#define maxint\(a,b\) \(\(\(a\)>\(b\)\)\?\s*\(a\):\(b\)\)\s*$', unit.original)
    assert unit.tokens.count('maxint') == 4 and 'maxint' not in unit.text
    for divisor in (20, 10):
        larger = rf'n / {divisor} as ::core::ffi::c_int'
        unit.text = substituted(rf'if {larger} > 10 as ::core::ffi::c_int\s*\{{\s*{larger}\s*\}} else \{{\s*'
                                r'10 as ::core::ffi::c_int\s*\}', f'maxint!({larger}, 10 as ::core::ffi::c_int)',
                                unit.text, 2)
    unit.define('macro_rules! maxint {\n($a:expr, $b:expr) => { if ($a) > ($b) { ($a) } else { ($b) } };\n}')
    unit.constants['maxint'] = dict(parameters=['a', 'b'], original_uses=4, restored_uses=4,
                                    expression='(((a)>(b))? (a):(b)); preserves conditional re-evaluation')
