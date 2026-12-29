"""Check the independent functions and static storage of the Gaussian-cube operators."""
import re

from command_archive import sha
from source_text import function_names, original_tokens


SOURCE_SHA256 = {
    'add_gcube': '09d82c93006c08912b9a78f2db0f9fa8a5e0f5ba950e1e4d7561230723c9b37d',
    'diff_gcube': '1cd589b1333c10e65153b50e10fe0fcc2c555b9ef6fe069de13c9718367582e8',
    'iprod_gcube': 'f9fffd36e563c39c52f2a132bdbf353502ee074ccf0707e2603b02b165d5fc2e',
}


def restore(name, text, original):
    assert name in SOURCE_SHA256
    assert sha(original.encode()) == SOURCE_SHA256[name]
    tokens = original_tokens(original)
    expected_functions = ['main'] + (['Cross_Product', 'Dot_Product'] if name == 'iprod_gcube' else [])
    assert function_names(text) == expected_functions, (name, function_names(text))

    assert tokens.count('fp_bsize') == 2 and tokens.count('setvbuf') == 1
    assert tokens.count('NULL') == (2 if name == 'iprod_gcube' else 3)

    static_names = [
        'i', 'j', 'itmp', 'n1', 'n2', 'n3', 'po', 'atomnum1', 'atomnum2',
        'Ngrid1_1', 'Ngrid1_2', 'Ngrid1_3', 'Ngrid2_1', 'Ngrid2_2', 'Ngrid2_3',
        'Gxyz1', 'Gxyz2', 'CubeData1', 'CubeData2', 'Grid_Origin1', 'Grid_Origin2',
        'gtv1', 'gtv2', 'dtmp', 'ctmp',
    ]
    for variable in static_names:
        assert len(re.findall(r'\bstatic mut ' + variable + r'\s*:', text)) == 1, (name, variable)

    return text, dict(
        original_sha256=SOURCE_SHA256[name], original_functions=expected_functions,
        original_static_names=static_names, numerical_body_edits=0)
