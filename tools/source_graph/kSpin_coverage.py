"""Original kSpin object recipes, including both preprocessing conditions."""
OBJECTS = {  # object -> (source, build condition)
    'kSpin': ('kSpin.c', 'SIGMAEK'), 'BD': ('BandDispersion.c', 'SIGMAEK'),
    'FL': ('FermiLoop.c', 'SIGMAEK'), 'GC': ('GridCalc.c', 'SIGMAEK'), 'MO': ('MulPOnly.c', 'SIGMAEK'),
    'BandDispersion': ('BandDispersion.c', 'plain'), 'FermiLoop': ('FermiLoop.c', 'plain'),
    'GridCalc': ('GridCalc.c', 'plain'), 'MulPOnly': ('MulPOnly.c', 'plain'),
    'MulPCalc': ('MulPCalc.c', 'plain'), 'ADenBand': ('ADenBand.c', 'plain'),
    'SigmaEK': ('SigmaEK.c', 'plain'), 'Circular_Search': ('Circular_Search.c', 'plain'),
    'EigenValue_Problem': ('EigenValue_Problem.c', 'plain'), 'Eigen_HH': ('Eigen_HH.c', 'plain'),
    'GetOrbital': ('GetOrbital.c', 'plain'), 'Tools_BandCalc': ('Tools_BandCalc.c', 'plain'),
    'Tools_Search': ('Tools_Search.c', 'plain'), 'Inputtools_kSpin': ('Inputtools_kSpin.c', 'plain'),
}
