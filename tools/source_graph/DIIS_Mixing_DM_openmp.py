"""The region of DIIS_Mixing_DM: the loop over the spins, which sums My_A over the workers. Its `if` clause asks for a
team only when there are more than one spin."""

PRAGMA = ('parallel for reduction(+:My_A) private(spin, Mc_AN, Gc_AN, wan1, TNO1, h_AN, Gh_AN, wan2, TNO2, i, j, dum1, dum2) '
          'if(SpinP_num > 1) schedule(static,1)')


def restore(unit):
    unit.expect([314], {314: PRAGMA})
    region = unit.region(314, 'DIIS_Mixing_DM', 13029, wrapper=12956)
    region.holds('My_A += dum1 * dum2;', count=2)
    region.holds('MPI_', count=0)
    region.views['Port_My_A'] = 'My_A'
    region.copies.insert(0, 'let mut My_A: ::core::ffi::c_double = 0 as ::core::ffi::c_int as ::core::ffi::c_double;')
    region.text = (unit.divided(region.text, 314)
                   + '\n// Original addition reduction; worker completion order is unspecified.\n' + region.added)
    region.join('Original private reduction identity and private loop bindings.',
                condition='SpinP_num > 1 as ::core::ffi::c_int', serial_reduction_wrapper_scope=region.wrapper,
                original_body_scope=13044, reduction={'operator': '+', 'variable': 'My_A', 'identity': 0},
                shared_reads=['SpinP_num', 'SCFi', 'SCFj', 'ResidualDM', 'iResidualDM', 'Matomnum', 'M2G', 'WhatSpecies',
                              'Spe_Total_CNO', 'FNAN', 'natn', 'SpinP_switch', 'SO_switch', 'Hub_U_switch',
                              'Constraint_NCS_switch', 'Zeeman_NCS_switch', 'Zeeman_NCO_switch'],
                schedule=region.directive.clauses['schedule'],
                join='work-sharing implicit barrier, serialized sum, synchronous parallel return')
    unit.handles(MPI_DOUBLE=2, MPI_SUM=2)
    unit.null({'PrintMemory': 2}, {'strstr(': 4})
    return dict(direct_callee_changes=[],
                diagnostics='Both firsttime PrintMemory calls and all four original strstr spellings retained; Inverse '
                            'and fallback unchanged.')
