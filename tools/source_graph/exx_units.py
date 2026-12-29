"""Exact exchange source sets."""
PROGRAM_UNITS = ('exx', 'exx_index', 'exx_vector', 'exx_log', 'exx_debug', 'exx_file_eri',
                 'exx_file_overlap', 'exx_rhox', 'exx_xc', 'exx_interface_openmx', 'Calc_OLPexp')
STANDALONE_UNITS = ('ker_cp_decomp', 'ker_cp_decomp2', 'ker_cp_decomp3', 'lebedev_euler_xyz')
STEP_FUNCTIONS = {'exx_step1': ('EXX_Step1',), 'exx_step2': ('EXX_Step2', 'step2_core')}
