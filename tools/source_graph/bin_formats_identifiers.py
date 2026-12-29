"""Recover the explicit NULL comparisons of the standalone grid converters."""
from openmp_regions import Unit


def restore(name, text, original, typed):
    # These files define their own constants and include no OpenMX header.
    unit = Unit(name, text, original, '', typed)
    if name == 'bin2txt':
        conversions = ('convert_cube', 'convert_xsf', 'convert_grid')
    else:
        assert name == 'cube2xsf'
        conversions = ('cube2xsf', 'cube2xsf_bin')
        unit.kept({'BohrR': '0.529177249'}, BohrR=60)
    functions = unit.functions('main', *conversions)
    # Each dispatch tests strstr once. The other strstr calls bound the
    # filename loops and must keep their original pointer comparisons.
    unit.null({}, {test: len(conversions) for test in ('strstr(', 'fp1', 'fp2')})
    calls = unit.calls('strstr', 'fopen', 'fclose', 'fgets', 'fscanf', 'fread',
                       'fprintf', 'printf', 'sprintf', 'malloc', 'free', 'system', 'exit')
    return unit.text, dict(original_functions=functions, constants=unit.constants, calls=calls)
