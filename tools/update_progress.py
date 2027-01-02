"""Refresh the README porting table and summary from SOURCES.tsv."""
import argparse
import csv
import datetime
import io
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
if __name__ == '__main__':
    sys.path.insert(0, str(ROOT / 'tools'))

START = '<!-- porting-progress:start -->'
END = '<!-- porting-progress:end -->'
STATES = {
    'differential_verified': 'Verified against OpenMX',
    'ported_unverified': 'Ported, awaiting checks',
    'partially_ported': 'Partially ported',
    'unported': 'Not started',
}


def source_rows(stream):
    return csv.DictReader(stream, delimiter='\t')


def read_inventory(stream):
    return group_units(source_rows(stream))


def group_units(rows):
    """Keep all mappings while validating the shared fields of each upstream unit."""
    units = {}
    for row in rows:
        name, state = row['upstream_file'], row['port_status']
        count = int(row['upstream_lines'])
        digest = row['upstream_sha256']
        if (not name or Path(name).is_absolute() or '..' in Path(name).parts or state not in STATES
                or count < 0 or not re.fullmatch('[a-f0-9]{64}', digest)):
            raise ValueError(f'Invalid source entry for {name!r}')
        mappings = units.setdefault(name, [])
        if mappings and any(mappings[0][key] != row[key]
                            for key in ('port_status', 'upstream_lines', 'upstream_sha256')):
            raise ValueError(f'Inconsistent entries for {name}')
        mappings.append(row)
    return units


def summarize(stream):
    """Count an upstream path once, even if it maps to several implementations."""
    from port2rust_pin import core

    units = read_inventory(stream)
    counts = core.tally((rows[0]['port_status'], int(rows[0]['upstream_lines'])) for rows in units.values())
    totals = {state: list(counts.get(state, (0, 0))) for state in STATES}
    total = sum(lines for _, lines in totals.values())
    if not total:
        raise ValueError('Empty upstream inventory')
    return totals, len(units), total


def progress_table(totals, total):
    rows = ['| Source status | Units | Upstream lines | Share of lines |', '| --- | ---: | ---: | ---: |']
    for state, label in STATES.items():
        count, lines = totals[state]
        rows.append(f'| {label} | {count:,} | {lines:,} | {lines / total:.2%} |')
    return '\n'.join(rows)


def revise_status(text, changes):
    """Apply an explicit review decision to all rows with the exact upstream path."""
    reader = source_rows(io.StringIO(text))
    rows = list(reader)
    units = group_units(rows)
    requested = {}
    for name, state in changes:
        if name not in units or state not in STATES or requested.setdefault(name, state) != state:
            raise ValueError(f'Invalid or conflicting review for {name!r} ({state})')
    output = io.StringIO()
    writer = csv.DictWriter(output, reader.fieldnames, delimiter='\t', lineterminator='\n')
    writer.writeheader()
    for row in rows:
        if row['upstream_file'] in requested:
            row['port_status'] = requested[row['upstream_file']]
        writer.writerow(row)
    return output.getvalue()


def update(root, write_date=None, reviews=()):
    readme, inventory = root / 'README.md', root / 'SOURCES.tsv'
    if any(path.is_symlink() for path in (readme, inventory)):
        raise ValueError('Expected regular project files')
    text = readme.read_text(encoding='utf-8')
    if text.count(START) != 1 or text.count(END) != 1:
        raise ValueError('Expected one pair of README progress markers')
    if text.index(END) < text.index(START):
        raise ValueError('README progress markers are out of order')
    before, rest = text.split(START)
    previous, after = rest.split(END)
    if write_date is None:
        stamp = re.search(r'Inventory as of (\d{4}-\d{2}-\d{2})', previous)
        if not stamp:
            raise ValueError('Missing inventory date')
        as_of = datetime.date.fromisoformat(stamp[1])
    else:
        as_of = write_date
    source = inventory.read_text(encoding='utf-8')
    if reviews:
        if write_date is None:
            raise ValueError('Status changes require --write and a review date')
        source = revise_status(source, reviews)
    totals, count, total = summarize(io.StringIO(source))
    checked, verified = totals['differential_verified']
    complete = checked + totals['ported_unverified'][0]
    partial = totals['partially_ported'][0]
    pending, untouched = totals['unported']
    mapped = f'all {count:,}' if not pending else f'{count - pending:,} of {count:,}'
    qualifier = ' This includes partial ports.' if partial else ''
    block = f'''

**{complete:,} of {count:,} units implemented ({complete / count:.2%}).** Of these, {checked:,} have passed whole-unit comparisons with OpenMX. {partial:,} units are partially ported.

**{verified / total:.2%}** of upstream lines ({verified:,} of {total:,}) belong to source units recorded as fully checked against OpenMX.

{progress_table(totals, total)}

A Rust counterpart exists for {mapped} tracked units ({(total - untouched) / total:.2%} by upstream line count).{qualifier}

Inventory as of {as_of}.

'''
    revised = before + START + block + END + after
    changes = [(path, value) for path, value in ((inventory, source), (readme, revised))
               if not path.exists() or path.read_text(encoding='utf-8') != value]
    if write_date is None and changes:
        raise SystemExit('The README is stale. Run --write with the review date.')
    for path, value in changes:
        path.write_text(value, encoding='utf-8')
    return block.strip()


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument('--check', action='store_true', help='check the generated files without writing')
    action.add_argument('--write', type=datetime.date.fromisoformat, metavar='YYYY-MM-DD',
                        help='regenerate both files for this inventory date')
    parser.add_argument('--set-status', nargs=2, action='append', metavar=('UPSTREAM_PATH', 'STATUS'),
                        help='record a reviewed status on every mapping of one source (repeatable)')
    args = parser.parse_args()
    try:
        print(update(ROOT, args.write, args.set_status))
    except (OSError, ValueError, KeyError) as error:
        parser.error(str(error))
