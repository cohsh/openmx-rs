"""Recheck a connected function's declarations, references and original scopes."""
from collections import Counter
import json
from pathlib import Path
import re

from source_text import position
from unit_connection import (HELPER, PACKAGE, binary, original_declarations, original_scopes, parsed, sha, source_scopes,
                             statement, typed_nodes)
from identifier_audit import C_DEFINE, strip_c


def restored_references(before, after, original, adjustments=None):
    """Account for reviewed macro restoration, keeping bound references exact. Returns the additions by name.

    Only unbound Port_ translation markers may become original macro names.
    Added unbound macro references require explicit counts; the caller also
    verifies their definitions and use sites. Never filter/rename a binding.
    Where another record of the restoration has the counts, adjustments give
    allowed_additions instead: names that may be added besides the macros of
    the original. The caller compares what is returned with that record.
    """
    adjustments = adjustments or {}
    assert set(adjustments) <= {'markers', 'added_constants', 'allowed_additions'}
    left = [(r['name'], r['binding']) for r in before]
    right = [(r['name'], r['binding']) for r in after]
    macros = set(C_DEFINE.findall(strip_c(original))) if adjustments else set()
    for old, record in adjustments.get('markers', {}).items():
        new, count = record['name'], record['count']
        assert old.startswith('Port_') and new in macros
        assert left.count((old, None)) == count and right.count((old, None)) == 0
        left = [(new if name == old and binding is None else name, binding) for name, binding in left]
    constants = adjustments.get('added_constants', {})
    for name, count in constants.items():
        assert name in macros and count > 0 and (name, None) not in left
    allowed = {*constants, *(macros if 'allowed_additions' in adjustments else ()),
               *adjustments.get('allowed_additions', ())}
    added, matched = Counter(), 0
    for item in right:
        if matched < len(left) and item == left[matched]:
            matched += 1
            continue
        assert item[1] is None and item[0] in allowed, ('unreviewed reference change', item)
        added[item[0]] += 1
    assert matched == len(left), 'a generated reference is missing from the product'
    assert all(added[name] == count for name, count in constants.items()), (constants, added)
    return dict(sorted(added.items()))


def verify(path, generated, reference, parser, function, original_sha256, reference_adjustments=None):
    """Check the actual, possibly formatted Rust against pinned C declaration IDs."""
    path, generated, reference, parser = map(Path, (path, generated, reference, parser))
    assert sha(reference.read_bytes()) == original_sha256
    base = generated.parents[2]
    typed_path, prior_path = base/'typed-metadata.json', base/'original-bindings.json'
    typed, prior = json.loads(typed_path.read_bytes()), json.loads(prior_path.read_bytes())
    functions, _ = original_declarations(typed_nodes(typed), typed['events'], reference, prior['functions'])
    original = functions[function]

    def bound(file):
        result = next(f for f in parsed(parser, file)[0]['functions'] if f['name'] == function)
        assert not result['unparsed_macros']
        return result

    before, after = bound(generated), bound(path)
    assert [r['name'] for r in before['bindings']] == [r['name'] for r in after['bindings']]
    added = restored_references(before['references'], after['references'], reference.read_text(), reference_adjustments)
    if 'allowed_additions' in (reference_adjustments or {}):
        reference_adjustments = dict(reference_adjustments, observed_unbound_additions=added)
    text = path.read_text()
    bindings, temporaries, matched = [], [], set()
    for binding in after['bindings']:
        old = [v for v in original['bindings'] if v['original'] == binding['name']]
        if not old:
            # The frontend's raw-reference temporaries are not C declarations.
            # Their names/order/references must still equal the frozen generation.
            assert re.fullmatch(r'fresh\d+|vla(?:_\d+)?|current_block(?:_\d+)?', binding['name']), binding
            temporaries.append(binding['name'])
            continue
        actual = source_scopes(text, after, binding)
        candidates = [v for v in old if original_scopes(original, v['decl']) == actual and v['decl'] not in matched]
        assert len(candidates) == 1, (binding['name'], actual,
                                      [(v['decl'], original_scopes(original, v['decl'])) for v in old])
        declaration = candidates[0]['decl']
        matched.add(declaration)
        bindings.append(dict(name=binding['name'], original_decl_id=declaration, scopes=actual))
    assert len(bindings) == len(original['bindings'])
    assert matched == {v['decl'] for v in original['bindings']}
    digest = lambda p: sha(p.read_bytes())
    return dict(function=function, original_source=str(reference), original_sha256=original_sha256,
                rust_sha256=digest(path), bindings=bindings, compiler_temporaries=temporaries,
                lexical_references=len(after['references']),
                unrestored_scopes=[], binding_parser=str(parser), binding_parser_sha256=digest(parser),
                generated_path=str(generated), generated_sha256=digest(generated),
                typed_metadata_sha256=digest(typed_path), original_bindings_sha256=digest(prior_path),
                reference_adjustments=reference_adjustments,
                source_scope_helper=HELPER, source_scope_helper_sha256=digest(PACKAGE/HELPER),
                verifier_sha256=digest(Path(__file__)),
                scope='Original declaration IDs, exact names, lexical reference identity and original scope paths; no claim of general Rust HIR resolution.'
                      + (' Reviewed unbound macro restorations are listed separately; bound variable references stay exact.'
                         if reference_adjustments else ''))


class Report:
    """The report of a tool that checks every original function of several units, whose restorations another record counts."""

    def __init__(self, tool, description, args):
        self.output, self.parser, self.totals = args.output, binary('binding-parser-v4', args.runs), Counter()
        self.record = dict(scope=__doc__.strip(), wrapper=description.strip(),
                           verifier_sha256=sha(Path(__file__).read_bytes()),
                           wrapper_sha256=sha(Path(tool).read_bytes()), binding_parser=str(self.parser),
                           binding_parser_sha256=sha(self.parser.read_bytes()), units={})

    def functions(self, names, path, generated, reference, original_sha256, adjustments, skipped=None):
        """What verify() finds in each of these functions; adjustments gives those of a name. With skipped, a function
        that does not pass goes there with the reason, and does not stop the tool."""
        checked = {}
        for name in names:
            try:
                result = verify(path, generated, reference, self.parser, name, original_sha256, adjustments(name))
            except AssertionError as error:
                if skipped is None:
                    raise
                skipped[name] = repr(error)[:300]
                continue
            assert not result['unrestored_scopes']
            checked[name] = dict(bindings=len(result['bindings']), lexical_references=result['lexical_references'],
                                 compiler_temporaries=result['compiler_temporaries'],
                                 declaration_scopes=[[b['name'], b['original_decl_id'], b['scopes']]
                                                     for b in result['bindings']],
                                 unbound_additions=result['reference_adjustments']['observed_unbound_additions'])
            self.totals.update(functions=1, bindings=len(result['bindings']),
                               lexical_references=result['lexical_references'])
        return checked

    def write(self, **shown):
        """Write the report, and print its totals and what is shown besides."""
        self.record['totals'] = dict(self.totals)
        self.output.write_text(json.dumps(self.record, indent=1)+'\n')
        print(json.dumps(dict(totals=self.record['totals'], **shown)))


def lost_scopes(text, original, original_sha256, typed, file, scopes):
    """The C statements whose scopes the frontend lost, before their restoration.

    original is the file that the tree typed describes, and scopes gives the identity and the kind of each statement.
    The text has no label of them yet. Returns the nodes of the tree, and the record, which the restoration completes.
    """
    assert sha(original) == original_sha256
    nodes, source, records = typed_nodes(typed), original.decode(), []
    for identity, kind in scopes:
        node = statement(nodes, file, identity, kind)
        assert not kind.startswith('Compound(') or source[position(source, node['span'])] == '{', identity
        assert "'port_c_scope_"+str(identity)+':' not in text, identity
        records.append(dict(id=identity, kind=node['kind_debug'], source_span=node['span']))
    return nodes, dict(original_sha256=original_sha256, restored_c_scopes=records,
                       binding_acceptance='pending independent parser check')


def loop_over(nodes, file, loop, body):
    """The C loop with this identity, whose body is the statement with the other one."""
    node = statement(nodes, file, loop, 'ForLoop ')
    assert 'body: CStmtId('+str(body)+')' in node['kind_debug'], (loop, body)
    return node
