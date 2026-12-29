"""The regions of Stress: 23 whose workers divide the work by hand, one of them behind `if (0)`, and that of Stress3 with
two divided loops, a reduction of twelve sums and a master."""
import re

from openmp_regions import BARRIER, in_place, master, reduction, through_pointer
from source_text import matches, replaced
from unit_connection import sha

ORIGINAL_SHA256 = '574c6724dee1c05692d447b20d997526bff5555c8c820665f3b4ce40d9fa7d67'
# Line of the pragma: function and scope.
REGIONS = {
    712: ('Stress', 80261), 729: ('Stress', 80265), 1054: ('Stress', 76714), 1132: ('Stress', 76911),
    1392: ('Stress', 10299), 1405: ('Stress', 10302), 1877: ('Stress', 10324), 1889: ('Stress', 10327),
    3057: ('Stress4B', 57967), 3163: ('Stress4B', 66923), 3380: ('Stress4B', 64491), 3629: ('Stress4B', 57989),
    3916: ('Stress_core', 15482), 3932: ('Stress_core', 15485), 4161: ('Stress_H0', 14583),
    4277: ('Stress_H0', 12332), 4292: ('Stress_H0', 12335), 4664: ('Stress_HNL', 17658), 5355: ('Stress_HNL', 17698),
    5884: ('Stress_plus_U_dual', 11027), 5899: ('Stress_plus_U_dual', 11030),
    8722: ('EH0_TwoCenter_at_Cutoff', 14134), 8734: ('EH0_TwoCenter_at_Cutoff', 14137)}
SHARED_I = {729: [80549], 1132: [77417, 77418, 77423]}  # loops over a shared i, by the pragma of their region
SUMS = ['sumx', 'sumy', 'sumz', *(f'sumt{i}' for i in range(9))]
SUMMED = f'for reduction (+:{", ".join(SUMS)})'
FUNCTIONS = ('Stress', 'Stress3', 'Stress4', 'Stress4B', 'Stress_core', 'Stress_H0', 'Stress_H1', 'Stress_HNL',
             'Stress_plus_U_dual', 'dHVNA', 'dHNL', 'dHNL_SO', 'MPI_OLP', 'EH0_TwoCenter', 'EH0_TwoCenter_at_Cutoff')

# The frontend leaves out the branch `if (0)` of the original, line 3161, with its region.
INACTIVE_VNA = r'''
if 0 as ::core::ffi::c_int != 0 {
'port_c_scope_66922: {
'port_c_scope_66923: {
    OMPID = omp_get_thread_num();
    Nthrds = omp_get_num_threads();
    Nprocs = omp_get_num_procs();
    'port_c_scope_66927: {
        kk = 1 as ::core::ffi::c_int;
        while kk <= 3 as ::core::ffi::c_int {
            'port_c_scope_66931: {
                'port_c_scope_66932: {
                    Mc_AN = OMPID * CGlobals::Matomnum / Nthrds + 1 as ::core::ffi::c_int;
                    while Mc_AN < (OMPID + 1 as ::core::ffi::c_int) * CGlobals::Matomnum / Nthrds + 1 as ::core::ffi::c_int {
                        'port_c_scope_66936: {
                            Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                            'port_c_scope_66940: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_66944: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                                        Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        'port_c_scope_66947: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_66951: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    'port_c_scope_66953: {
                                                        l1 = 0 as ::core::ffi::c_int;
                                                        while l1 < Num_RVNA {
                                                            'port_c_scope_66957: {
                                                                LL = *VNA_List.offset(l1 as isize);
                                                                Mul1 = *VNA_List2.offset(l1 as isize);
                                                                ene = *(*(*CGlobals::VNA_proj_ene.offset(Hwan as isize)).offset(LL as isize)).offset(Mul1 as isize);
                                                                l2 = 2 as ::core::ffi::c_int * *VNA_List.offset(l1 as isize);
                                                                if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                                                                    'port_c_scope_66964: {
                                                                        'port_c_scope_67037: {
                                                                            l3 = 0 as ::core::ffi::c_int;
                                                                            while l3 <= l2 {
                                                                                'port_c_scope_67041: {
                                                                                    *(*(*(*(*CGlobals::DS_VNA.offset(kk as isize)).offset(Mc_AN as isize)).offset(h_AN as isize)).offset(i as isize)).offset(l as isize) = (ene * (*(*(*(*(*CGlobals::DS_VNA.offset(kk as isize)).offset(Mc_AN as isize)).offset(h_AN as isize)).offset(i as isize)).offset(l as isize) as ::core::ffi::c_double)) as Type_DS_VNA;
                                                                                    l += 1;
                                                                                }
                                                                                l3 += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                    'port_c_scope_66965: {
                                                                        'port_c_scope_66966: {
                                                                            l3 = 0 as ::core::ffi::c_int;
                                                                            while l3 <= l2 {
                                                                                'port_c_scope_66970: {
                                                                                    *(*(*(*(*CGlobals::DS_VNA.offset(kk as isize)).offset(Mc_AN as isize)).offset(h_AN as isize)).offset(i as isize)).offset(l as isize) = (ene * (*(*(*(*(*CGlobals::CntDS_VNA.offset(kk as isize)).offset(Mc_AN as isize)).offset(h_AN as isize)).offset(i as isize)).offset(l as isize) as ::core::ffi::c_double)) as Type_DS_VNA;
                                                                                    l += 1;
                                                                                }
                                                                                l3 += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            l1 += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        Mc_AN += 1;
                    }
                }
            }
            kk += 1;
        }
    }
}
}
}
'''


def restore(unit):
    assert sha(unit.original_text.encode()) == ORIGINAL_SHA256
    unit.expect([*REGIONS, 2260], {2260: 'parallel', 2293: 'barrier', 2297: 'for', 2488: SUMMED, 2555: 'master'},
                omitted={2592: 'master'})
    false_branch = restore_false_branch(unit)
    for line, (function, scope) in REGIONS.items():
        size = unit.directives[line].names('shared') == ['Nthrds0']
        region = unit.region(line, function, scope, writes=['Nthrds0'] * size + ['i'] * (line in SHARED_I))
        if size:
            region.only_team_size()
        if line in SHARED_I:
            region.serialize_loops('i', *SHARED_I[line])
        region.join('Original private declarations, manual bounds and compound.',
                    compound_private=('All declarations inside the original compound' if line == 5899
                                      else 'Preserved in original scope'),
                    synchronized_shared_i_scopes=SHARED_I.get(line, []),
                    original_condition='if (0)' if line == 3163 else None,
                    retained_mpi_failure_calls=re.findall(r'\bMPI_Finalize\(', region.body),
                    join='synchronous libgomp parallel return')
    restore_stress3(unit)
    sizes = unit.shared_team_size(7, 10)
    unit.handles(MPI_DOUBLE=21, MPI_INT=10, MPI_SUM=13, extra=unit.vna_type(2))
    unit.null({'Set_XC_Grid': 4}, {})
    unit.common(PI=14, Host_ID=22)
    unit.kept({'measure_time': 0}, measure_time=16, CoarseGL_Mesh=5)
    return dict(original_sha256=ORIGINAL_SHA256, functions=unit.functions(*FUNCTIONS), active_parallel_regions=23,
                original_false_parallel_regions=1, restored_false_branch_scopes=false_branch,
                compile_time_disabled_master_line=2592, synchronized_clock_updates=0,
                synchronized_shared_i_scopes=[scope for scopes in SHARED_I.values() for scope in scopes], Nthrds0=sizes,
                diagnostics='Original runtime measure_time/printf/fflush and MPI_Finalize/exit branches retained.',
                original_races='Shared i in four loops and ten same-value Nthrds0 stores; the synchronized C comparison '
                               'must isolate these adaptations.',
                continuation='Original ascending-worker stress folds, communication and all fifteen function bodies '
                             'retained.')


def restore_false_branch(unit):
    """Put INACTIVE_VNA back. Returns its scopes, which the C tree has."""
    matches(r'if\s*\(0\)\s*\{\s*#pragma omp parallel', unit.original)
    scopes = []
    for scope in map(int, re.findall(r"'port_c_scope_(\d+):", INACTIVE_VNA)):
        node = unit.statement(scope)
        assert 3161 <= node['span']['begin_line'] <= node['span']['end_line'] <= 3217, scope
        assert node['kind_debug'].startswith(('Compound(', 'ForLoop ')), scope
        assert f"'port_c_scope_{scope}:" not in unit.text, scope
        scopes.append(dict(scope=scope, source_span=node['span'], kind=node['kind_debug']))
    point = matches(r'dtime\(&raw mut stime\);\s*(?=dtime\(&raw mut etime\);)', unit.text)[0].end()
    unit.text = unit.text[:point] + INACTIVE_VNA + unit.text[point:]
    return scopes


def restore_stress3(unit):
    """The region of Stress3. Its reduction has copies of the sums that the team shares, and its master has no barrier
    behind it."""
    assert [unit.construct(line) for line in (2297, 2488, 2555)] == [70893, 71117, 70899]
    region = unit.region(2260, 'Stress3', 68923, writes=['My_Stress', *SUMS])
    shared = region.views = {f'Port_{name}': name for name in ('My_Stress', *SUMS)}

    def summed(block):
        loop, added = reduction(block, 71117, SUMS)
        return '\n'.join(["'port_c_scope_71092: {", *(f'let mut {name}: ::core::ffi::c_double = 0.0;' for name in SUMS),
                          unit.divided(loop, 2488, nowait=True),
                          '// Complete every worker reduction before the original implicit barrier.', added, BARRIER, '}'])

    def by_master(block):
        for pointer, name in shared.items():
            block = through_pointer(block, name, pointer)
        return master(block)

    region.text = in_place(in_place(unit.divided(region.text, 2297), 71092, summed), 70899, by_master)
    region.text = replaced(region.text, 'dtime(&raw mut last_time);', BARRIER + '\ndtime(&raw mut last_time);')
    region.join(private='Original compound declarations, work_dObs and scratch allocations', for_scope=70893,
                reduction_wrapper_scope=71092, reduction_loop_scope=71117,
                reduction=dict(operator='+', variables=SUMS, identity=0.0,
                               combine='critical followed by original implicit barrier'),
                explicit_barrier_line=2293, master_line=2555, master_scope=70899, schedule='default static',
                master_end_barrier=False)
    assert 'Port_omp_sum' not in unit.text
