"""Inputs and independent checks for the converters run by formats_compare."""
from functools import partial
from itertools import product
from struct import pack


UNITS = ('bin2txt', 'cube2xsf')

# Input restrictions do not exclude any control-flow outcome from gcov.
UNTESTED = (
    'bin2txt.c:73-74,149,173-174,231,255-256,290 and cube2xsf.c:61-62,176,198-199,322 use 300-byte '
    'buffers without checking path lengths. Even cube2xsf formats the unused removal command.',
    'bin2txt.c:80-132,180-222,262-279 and cube2xsf.c:68-158,205-304 assume successful reads and allocations, '
    'terminated strings and representable counts, indices and species conversions.',
    'cube2xsf.c:153-155,299-301 take remainders with grid dimensions as divisors. Zero divisors are undefined.',
    'bin2txt.c:149-150,231-232,290-291 pass unquoted names to the shell. Only plain fixture names are used.',
)


def field(i, j, k):
    return 100*i + 10*j + k


def cube(shape):
    """The original little-endian fixture and its text counterpart, also checked against bin2txt.C."""
    nx, ny, nz = shape
    comments = (b'OpenMX binary grid\n', b'periodic integer scalar field\n')
    header = ((2, 0.125, -0.25, 0.5), (nx, 0.5, 0.125, 0.), (ny, 0., 0.75, 0.125), (nz, 0.125, 0., 1.))
    atoms = ((6, 4., 0.5, 0.75, 1.25), (1, 1., -0.25, 0.5, 0.75))
    lines = [[field(i, j, k) for k in range(nz)] for i, j in product(range(nx), range(ny))]
    data = pack('<200s200s', *comments) + b''.join(pack('<i3d', *row) for row in header)
    data += b''.join(pack('<5d', *atom) for atom in atoms)
    data += b''.join(pack(f'<{nz}d', *line) for line in lines)

    # Supply the same text even for --only, which can omit the producer.
    rows = [f'{n:5d}' + ''.join(f'{v:12.6f}' for v in rest) for n, *rest in (*header, *atoms)]
    rows += [''.join(f'{v:13.3E}' for v in line[start:start+6]) for line in lines for start in range(0, nz, 6)]
    text = b''.join(comments) + ('\n'.join(rows)+'\n').encode()

    def check_text(output):
        assert output == text, 'cube2xsf text input differs from the original bin2txt output'
        return nx*ny*nz

    return data, text, check_text


def periodic_grid_model(shape, data):
    """The XSF field runs fastest along i and repeats the first plane of each axis at the end."""
    rows = [row.strip() for row in data.decode().splitlines()]
    start = rows.index('DATAGRID_3D_UNKNOWN')
    assert list(map(int, rows[start+1].split())) == [n+1 for n in shape]
    payload = rows[start+6:rows.index('END_DATAGRID_3D')]
    nx, ny, nz = shape
    widths = [min(6, nx+1-i) for i in range(0, nx+1, 6)]
    assert [len(row.split()) for row in payload] == widths*((ny+1)*(nz+1))
    values = [float(v) for row in payload for v in row.split()]
    expected = [field(i % nx, j % ny, k % nz) for k in range(nz+1) for j in range(ny+1) for i in range(nx+1)]
    assert values == expected, ('periodic extension/axis order', shape)
    return len(values)


def samples(grid, vector):
    """Vector XSF has six values per site, grid has three and a zero-based serial number."""
    if vector:
        header = pack('<200s200s9d2i4s3d4s3d', b'CRYSTAL\n', b'PRIMVEC\n', 4, 0, 0, 0, 5, 0, 0, 0, 6,
                      2, grid, b'C', 0, 0, 0, b'H', 1, 0.5, 0.25)
        count, width, divisor = grid, 6, 4
    else:
        header = pack('<3i', 2, 2, grid)
        count, width, divisor = 4*grid, 3, 8
    values = [i/divisor for i in range(count*width)]

    def check(output):
        rows = output.decode().splitlines()
        if vector:
            assert rows[5] == 'PRIMCOORD' and rows[6].split() == [str(count+2), '1']
            assert [row.split()[0] for row in rows[7:9]] == ['C', 'H']
            rows = rows[9:]
        assert len(rows) == count
        for i, row in enumerate(rows):
            label, *fields = row.split()
            assert label == ('X' if vector else str(i))
            assert list(map(float, fields)) == values[i*width:(i+1)*width]
        return len(values)

    return header + pack(f'<{len(values)}d', *values), check


def conversion(case, name, tool, files, models, *, blocked=None):
    """Only bin2txt consumes its arguments, even when fopen of the output fails."""
    def check(stdout, outputs):
        assert stdout == ''.join(f'converting {path}\n' for path in files)
        count = sum(model(outputs[path]) for path, model in models.items())
        observations = dict(analytic_values=count)
        if tool == 'cube2xsf' and models:
            observations['analytic_periodic_grid_values'] = count
        return observations

    # The common runner protects every supplied input. Give bin2txt disposable
    # copies in the case directory. A surviving copy is an unexpected output.
    consume = tool == 'bin2txt'
    inputs = {f'inputs/{path}' if consume else path: data for path, data in files.items()}
    if blocked:
        inputs[blocked+'/keep'] = b''
    row = case(name, tool, inputs, list(files), models, model=check)
    if consume:
        row['prefix'] = ['sh', '-ec', 'cp inputs/* .; exec "$@"', 'bin2txt-inputs']
    return row


def cases(case):
    """Use the common case constructor for all builds, checks and coverage."""
    yield case('bin2txt-usage', 'bin2txt', {}, [], diagnostic='Invalid argument\n')
    yield case('cube2xsf-usage', 'cube2xsf', {}, [], diagnostic='\nUsage : \n')
    for tool, name in zip(UNITS, ('ignored-extension', 'cube2xsf-ignored-extension')):
        yield case(name, tool, {'keep.dat': b'unchanged\n'}, ['keep.dat'])

    # The first four shapes are the original cases. In XSF, nx+1=6 finishes
    # a full line, while nx+1=7 must continue onto a second line.
    for shape in ((1, 1, 1), (2, 2, 6), (1, 3, 5), (2, 2, 7), (5, 1, 2), (6, 2, 1)):
        stem = 'cube-' + 'x'.join(map(str, shape))
        data, text, check_text = cube(shape)
        binary = {stem+'.cube.bin': data}
        yield conversion(case, stem+'-text', 'bin2txt', binary, {stem+'.cube': check_text})
        model = {stem+'.xsf': partial(periodic_grid_model, shape)}
        yield conversion(case, stem+'-xsf-bin', 'cube2xsf', binary, model)
        yield conversion(case, stem+'-xsf-text', 'cube2xsf', {stem+'.cube': text}, model)

    for grid in (1, 7):
        for kind, path in (('vector', 'vectors.xsf'), ('grid', 'sample.grid')):
            data, check = samples(grid, kind == 'vector')
            yield conversion(case, f'{kind}-{grid}', 'bin2txt', {path+'.bin': data}, {path: check})

    shape = (2, 2, 6)
    data, text, check_text = cube(shape)
    vector, check_vector = samples(1, True)
    grid, check_grid = samples(1, False)
    # strstr matches anywhere. Dispatch order and the delimiter that ends
    # the output stem are different decisions in both programs.
    yield conversion(case, 'bin2txt-multiple', 'bin2txt',
                     {'a.xsf.bin.cube.bin.extra': data, 'b.grid.bin.xsf.bin': vector, 'c.grid.bin': grid},
                     {'a.xsf': check_text, 'b.grid': check_vector, 'c.grid': check_grid})
    yield conversion(case, 'cube2xsf-multiple', 'cube2xsf',
                     {'a.cube.copy.cube.bin.extra': data, 'b.cube.extra': text},
                     dict.fromkeys(('a.cube.copy.xsf', 'b.xsf'), partial(periodic_grid_model, shape)))

    for tool, suffix, content, output in (
            ('bin2txt', 'cube.bin', data, 'a.cube'), ('bin2txt', 'xsf.bin', vector, 'a.xsf'),
            ('bin2txt', 'grid.bin', grid, 'a.grid'), ('cube2xsf', 'cube.bin', data, 'a.xsf'),
            ('cube2xsf', 'cube', text, 'a.xsf')):
        name, path, later = tool+'-'+suffix, 'a.'+suffix, 'later.'+suffix
        yield case(name+'-missing', tool, {later: content}, [path, later],
                   diagnostic=f'converting {path}\nFailure of reading {path}.\n')
        yield conversion(case, name+'-save-failure', tool, {path: content}, {}, blocked=output)
