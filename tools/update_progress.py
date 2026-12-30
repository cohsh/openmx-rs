"""Refresh the README porting chart and summary from SOURCES.tsv."""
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

CHART = 'porting-progress.svg'
START = '<!-- porting-progress:start -->'
END = '<!-- porting-progress:end -->'
STATES = {
    'differential_verified': ('Verified against OpenMX', '#087d72'),
    'ported_unverified': ('Ported, awaiting checks', '#326ab0'),
    'partially_ported': ('Partially ported', '#ab610c'),
    'unported': ('Not started', '#737c88'),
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


def chart(totals, total, date):
    """Draw a fixed 0 to 100 percent scale. The numeric labels also serve monochrome readers."""
    width = 284
    rows = []
    descriptions = []
    for i, (state, (label, color)) in enumerate(STATES.items()):
        count, lines = totals[state]
        share = lines / total
        y = 75 + i * 44
        descriptions.append(f'{label}, {count} units, {lines:,} lines ({share:.2%})')
        rows.append(f'''  <g transform="translate(0 {y})">
    <text x="20" y="5">{label}</text>
    <text x="284" y="5" text-anchor="end">{count:,}</text>
    <text x="402" y="5" text-anchor="end">{lines:,}</text>
    <rect x="430" y="-7" width="{width}" height="14" rx="3" fill="#e8edf2"/>
    <rect x="430" y="-7" width="{width * share:.3f}" height="14" rx="3" fill="{color}"/>
    <text x="811" y="5" text-anchor="end" font-weight="600">{share:.2%}</text>
  </g>''')
    body = '\n'.join(rows)
    summary = '. '.join(descriptions) + '.'
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 832 232" width="832" height="232" role="img" aria-labelledby="title desc">
  <title id="title">OpenMX porting status by upstream line count, {date}</title>
  <desc id="desc">{summary}</desc>
  <rect x="0.5" y="0.5" width="831" height="231" rx="8" fill="#ffffff" stroke="#d1d9e0"/>
  <g font-family="system-ui, sans-serif" font-size="15" fill="#1f2937" style="font-variant-numeric:tabular-nums">
  <g fill="#475569" font-size="14" font-weight="600">
    <text x="20" y="31">Source status</text>
    <text x="284" y="31" text-anchor="end">Units</text>
    <text x="402" y="31" text-anchor="end">Lines</text>
    <text x="430" y="31">Share of upstream lines</text>
    <text x="811" y="31" text-anchor="end">0 to 100%</text>
  </g>
  <path stroke="#dce3ea" d="M1 49H831"/>
{body}
  </g>
</svg>
'''
    return svg, summary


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
    readme, chart_path = root / 'README.md', root / CHART
    if any(path.is_symlink() for path in (readme, chart_path, root / 'SOURCES.tsv')):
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
    inventory = root / 'SOURCES.tsv'
    source = inventory.read_text(encoding='utf-8')
    if reviews:
        if write_date is None:
            raise ValueError('Status changes require --write and a review date')
        source = revise_status(source, reviews)
    totals, count, total = summarize(io.StringIO(source))
    svg, alt = chart(totals, total, as_of)
    verified = totals['differential_verified'][1]
    pending, untouched = totals['unported']
    mapped = f'all {count:,}' if not pending else f'{count - pending:,} of {count:,}'
    block = f'''

**{verified / total:.2%}** of upstream lines ({verified:,} of {total:,}) belong to source units recorded as fully checked against OpenMX.

![{alt}]({CHART})

A Rust counterpart exists for {mapped} tracked units ({(total - untouched) / total:.2%} by upstream line count). This includes partial ports.

Inventory as of {as_of}.

'''
    revised = before + START + block + END + after
    changes = [(path, value) for path, value in ((inventory, source), (chart_path, svg), (readme, revised))
               if not path.exists() or path.read_text(encoding='utf-8') != value]
    if write_date is None and changes:
        raise SystemExit('The README or chart is stale. Run --write with the review date.')
    for path, value in changes:
        path.write_text(value, encoding='utf-8')
    return block.strip().replace(f'![{alt}]({CHART})', alt)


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
