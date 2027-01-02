"""Express source statements in a connector's numbering while it restores scoped operations.

The compiler visits declarations in system headers first. A change there can move the
statement IDs of the whole C file. Use a source anchor, keep every difference between
IDs, and restore the frontend IDs before verifying lexical references.
"""
import re

from source_text import replacements, tokens


# The first parallel directive and the corresponding statement in the reviewed rules.
# The connector still checks the original pragma, function, nesting, and region body.
PARALLEL = {
    'truncation': (3468, 66095), 'Set_Nonlocal': (146, 11188), 'Set_ProExpn_VNA': (196, 33909),
    'Set_Aden_Grid': (162, 13820), 'Set_Hamiltonian': (620, 12975), 'DIIS_Mixing_DM': (314, 13029),
    'Set_Density_Grid': (316, 9724), 'Force': (717, 10594), 'Set_dOrbitals_Grid': (62, 10234),
    'DIIS_Mixing_Rhok': (454, 18171), 'Mixing_V': (414, 12545), 'Band_DFT_kpath': (308, 19225),
    'Voronoi_Charge': (69, 10349), 'Set_CoreHoleMatrix': (489, 11462), 'Band_DFT_kpath_LNO': (351, 14894),
    'Set_XMCD_penalty': (133, 11461), 'Band_DFT_MO': (382, 20903), 'Band_DFT_NonCol_Optical': (908, 20372),
    'Cluster_DFT_Optical': (376, 20654), 'Cluster_DFT_Optical_ScaLAPACK': (1215, 15793),
    'Set_Vpot': (388, 12279), 'Set_XC_Grid': (163, 17434), 'Total_Energy': (339, 35906),
    'OutData': (4365, 15233), 'Stress': (712, 80261),
}
# Compound statements that need restoration even in the single-threaded translation.
COMPOUND = {'MD_pac': (10646, 16695), 'CWF2W90': (328, 11958), 'Calc_optical': (718, 12807)}


def labels(text, offset):
    """Relabel definitions and jumps together. Literals and comments are not tokens of this kind."""
    if not offset:
        return text
    edits = []
    for at, word in tokens(text):
        if word.startswith("'port_c_scope_"):
            number = int(word.removeprefix("'port_c_scope_")) + offset
            assert number > 0
            edits.append((at, at + len(word), word, f"'port_c_scope_{number}"))
    return replacements(text, edits)


def statements(nodes, offset):
    """Use a consistent view of the statement keys, child edges and debug spellings."""
    if not offset:
        return nodes

    def shifted(kind, number):
        return number + offset if kind == 'stmt' else number

    def view(node):
        result = dict(node)
        if 'kind_debug' in node:
            result['kind_debug'] = re.sub(r'CStmtId\((\d+)\)', lambda m: f'CStmtId({int(m[1]) + offset})',
                                          node['kind_debug'])
        if 'children' in node:
            result['children'] = [dict(c, id=shifted(c['kind'], c['id'])) for c in node['children']]
        return result

    return {(k, shifted(k, n)): view(node) for (k, n), node in nodes.items()}


def parallel(unit):
    if unit.name not in PARALLEL:
        return 0
    line, anchor = PARALLEL[unit.name]
    assert unit.parallel()[0] == line
    actual = unit.construct(line)
    offset = anchor - actual
    unit.nodes = statements(unit.nodes, offset)
    unit.statements = [(at, i + offset) for at, i in unit.statements]
    unit.text = unit.generated = labels(unit.text, offset)
    assert unit.construct(line) == anchor
    return offset


def compounds(name, text, original, typed, restore):
    if name not in COMPOUND:
        return restore(text, original, typed)
    from unit_connection import typed_nodes
    line, anchor = COMPOUND[name]
    nodes = typed_nodes(typed)
    actual, = [i for (k, i), node in nodes.items() if k == 'stmt'
               and (node.get('source') or '').endswith('/' + name + '.c')
               and node['kind_debug'].startswith('Compound(') and node['span']['begin_line'] == line]
    offset = anchor - actual
    view = dict(typed, nodes=list(statements(nodes, offset).items()))
    result, notes = restore(labels(text, offset), original, view)
    return labels(result, -offset), dict(notes, statement_offset=offset)
