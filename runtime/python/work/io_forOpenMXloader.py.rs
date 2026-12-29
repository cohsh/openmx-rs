// Original sources: work/io_forOpenMXloader.py and work/work4.0/io_forOpenMXloader.py.
// BoltzTraP2, a program for interpolating band structures and calculating
// semi-classical transport coefficients.
// Copyright (C) 2017-2022 Georg K. H. Madsen <georg.madsen@tuwien.ac.at>
// Copyright (C) 2017-2022 Jesús Carrete <jesus.carrete.montana@tuwien.ac.at>
// Copyright (C) 2017-2022 Matthieu J. Verstraete <matthieu.verstraete@ulg.ac.be>
// Copyright (C) 2018-2019 Genadi Naydenov <gan503@york.ac.uk>
// Copyright (C) 2020 Gavin Woolman <gwoolma2@staffmail.ed.ac.uk>
// Copyright (C) 2020 Roman Kempt <roman.kempt@tu-dresden.de>
// Copyright (C) 2022 Robert Stanton <stantor@clarkson.edu>
//
// This file is part of BoltzTraP2.
//
// BoltzTraP2 is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// BoltzTraP2 is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with BoltzTraP2. If not, see <http://www.gnu.org/licenses/>.

use crate::dft_forOpenMXloader::{
    Port_class, Port_dir_context, Port_method_def, Port_sorted_files, PORT_AIMS_EIGENVALUES,
    PORT_AIMS_GEOMETRY,
};
use crate::Port_Python::Port_loader::*;
use crate::Port_Python::{PyMethodDef, PyModuleDef, PyObject};
use core::ffi::CStr;

unsafe fn _normalize_element_case(
    mixed: &Port_object,
    _: &Port_object,
) -> Port_result<Port_object> {
    if mixed.Port_len()? == 0 {
        return Port_str(c"");
    }
    let Port_first = mixed.Port_index(0)?.Port_attr(c"upper")?.Port_call([])?;
    let Port_rest = mixed
        .Port_item(&Port_slice(Some(&Port_int(1)?), None)?)?
        .Port_attr(c"lower")?
        .Port_call([])?;
    Port_first.Port_add(&Port_rest)
}

struct Port_input {
    lines: Port_object,
    int: Port_object,
    range: Port_object,
    np: Port_object,
    ffloat: Port_object,
}

fn Port_range(range: &Port_object, Port_stop: &Port_object) -> Port_result<Port_iter> {
    range.Port_call([Port_stop])?.Port_iter()
}

unsafe fn Port_enumerate(
    Port_values: &Port_object,
) -> Port_result<impl Iterator<Item = Port_result<(Port_object, Port_object)>>> {
    Ok(Port_from(c"builtins", c"enumerate")?
        .Port_call([Port_values])?
        .Port_iter()?
        .map(|Port_pair| {
            let Port_pair = Port_pair?;
            Ok((Port_pair.Port_index(0)?, Port_pair.Port_index(1)?))
        }))
}

fn Port_fields(line: &Port_object) -> Port_result<Port_object> {
    line.Port_attr(c"split")?.Port_call([])
}

fn Port_array(np: &Port_object, Port_values: &Port_object) -> Port_result<Port_object> {
    np.Port_attr(c"array")?.Port_call([Port_values])
}

unsafe fn Port_typed_array(
    np: &Port_object,
    Port_values: &Port_object,
    Port_dtype: &Port_object,
) -> Port_result<Port_object> {
    np.Port_attr(c"array")?
        .Port_call_kw([Port_values, Port_dtype], [&Port_str(c"dtype")?])
}

fn Port_file_lines(file: &Port_object) -> Port_result<Port_object> {
    file.Port_attr(c"readlines")?.Port_call([])
}

unsafe fn Port_named(Port_fields: &[(&CStr, &Port_object)]) -> Port_result<Port_object> {
    let Port_values = Port_dict()?;
    for &(Port_name, Port_value) in Port_fields {
        Port_values.Port_set_key(Port_name, Port_value)?;
    }
    Ok(Port_values)
}

fn Port_close_file(Port_file: &Port_object) -> Port_result<()> {
    Port_file.Port_attr(c"close")?.Port_call([])?;
    Ok(())
}

fn Port_field(
    Port_convert: &Port_object,
    fields: &Port_object,
    Port_column: core::ffi::c_long,
) -> Port_result<Port_object> {
    Port_convert.Port_call([&fields.Port_index(Port_column)?])
}

fn Port_number(
    line: &Port_object,
    Port_convert: &Port_object,
    Port_column: core::ffi::c_long,
) -> Port_result<Port_object> {
    Port_field(Port_convert, &Port_fields(line)?, Port_column)
}

unsafe fn Port_fixed(
    line: &Port_object,
    Port_convert: &Port_object,
    Port_start: Option<core::ffi::c_long>,
    Port_stop: core::ffi::c_long,
) -> Port_result<Port_object> {
    let Port_start = Port_start
        .map(|Port_index| Port_int(Port_index))
        .transpose()?;
    let Port_key = Port_slice(Port_start.as_ref(), Some(&Port_int(Port_stop)?))?;
    Port_convert.Port_call([&line.Port_item(&Port_key)?])
}

impl Port_input {
    unsafe fn Port_open(filename: &Port_object, Port_globals: &Port_object) -> Port_result<Self> {
        let Port_builtins = Port_import(c"builtins")?;
        let Port_file = Self::Port_file(filename, Port_globals, &Port_builtins, false)?;
        Self::Port_readlines(&Port_file, Port_globals, &Port_builtins, false)
    }

    unsafe fn Port_file(
        filename: &Port_object,
        Port_globals: &Port_object,
        Port_builtins: &Port_object,
        Port_ascii: bool,
    ) -> Port_result<Port_object> {
        let open = Port_builtin(Port_globals, Port_builtins, c"open")?;
        let Port_mode = Port_str(c"r")?;
        if Port_ascii {
            open.Port_call_kw(
                [filename, &Port_mode, &Port_str(c"ascii")?],
                [&Port_str(c"encoding")?],
            )
        } else {
            open.Port_call([filename, &Port_mode])
        }
    }

    unsafe fn Port_readlines(
        Port_file: &Port_object,
        Port_globals: &Port_object,
        Port_builtins: &Port_object,
        Port_close: bool,
    ) -> Port_result<Self> {
        let lines = Port_file_lines(Port_file)?;
        if Port_close {
            Port_close_file(Port_file)?;
        }
        Ok(Self {
            lines,
            int: Port_builtin(Port_globals, Port_builtins, c"int")?,
            range: Port_builtin(Port_globals, Port_builtins, c"range")?,
            np: Port_globals.Port_attr(c"np")?,
            ffloat: Port_globals.Port_attr(c"ffloat")?,
        })
    }

    fn Port_split(&self, linenumber: &Port_object) -> Port_result<Port_object> {
        Port_fields(&self.lines.Port_item(linenumber)?)
    }

    fn Port_ffloat_at(
        &self,
        linenumber: &Port_object,
        Port_column: core::ffi::c_long,
    ) -> Port_result<Port_object> {
        Port_field(&self.ffloat, &self.Port_split(linenumber)?, Port_column)
    }

    fn Port_array(&self, Port_values: &Port_object) -> Port_result<Port_object> {
        Port_array(&self.np, Port_values)
    }

    unsafe fn Port_first_section(&self, Port_marker: &CStr) -> Port_result<Option<Port_object>> {
        for Port_pair in Port_enumerate(&self.lines)? {
            let (index, line) = Port_pair?;
            if line.Port_contains(Port_marker)? {
                return Ok(Some(index));
            }
        }
        Ok(None)
    }

    fn Port_range(&self, Port_stop: &Port_object) -> Port_result<Port_iter> {
        Port_range(&self.range, Port_stop)
    }

    fn Port_blocks(
        &self,
        nspin: &Port_object,
        nk: &Port_object,
        mut Port_block: impl FnMut(&Port_object, &Port_object) -> Port_result<()>,
    ) -> Port_result<()> {
        for ispin in self.Port_range(nspin)? {
            let ispin = ispin?;
            for ik in self.Port_range(nk)? {
                Port_block(&ispin, &ik?)?;
            }
        }
        Ok(())
    }
}

// GENE/OpenMX slice the fields first. CASTEP indexes each requested column,
// so a short row must raise IndexError instead of yielding a shorter vector.
macro_rules! Port_cast_values {
    ($Port_cast:expr, $Port_index:ident, $Port_fields:expr) => {
        Port_cast_values!(
            $Port_cast,
            $Port_index,
            ($Port_fields).Port_iter()?,
            $Port_index?
        )
    };
    ($Port_cast:expr, $Port_index:ident, $Port_items:expr, $Port_item:expr) => {{
        let Port_items = $Port_items;
        let Port_values = Port_list()?;
        for $Port_index in Port_items {
            Port_values.Port_append(&$Port_cast.Port_call([&$Port_item])?)?;
        }
        Port_values
    }};
}

fn Port_occupancy(Port_double: bool) -> i32 {
    if Port_double {
        2
    } else {
        1
    }
}

pub(crate) unsafe fn Port_dosweight(Port_double: bool) -> Port_result<Port_object> {
    Port_float(Port_occupancy(Port_double).into())
}

unsafe fn Port_band_matrix(
    Port_zeros: &Port_object,
    nkpoints: &Port_object,
    nbands: &Port_object,
) -> Port_result<Port_object> {
    Port_zeros.Port_call([&Port_tuple(&[nkpoints, nbands])?])
}

fn Port_minband(minband: &mut Port_object, nband: &Port_object) -> Port_result<()> {
    if nband.Port_compare(Py_LT, minband)? {
        *minband = nband.clone();
    }
    Ok(())
}

fn Port_band_row(
    Port_source: &Port_object,
    Port_index: &Port_object,
    Port_bands: &Port_object,
) -> Port_result<Port_object> {
    Port_source.Port_item(Port_index)?.Port_item(Port_bands)
}

unsafe fn read_GENE_eneandmat(
    filename: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    Port_read_eneandmat(filename, Port_globals, false)
}

unsafe fn read_OpenMX_eneandmat(
    filename: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    Port_read_eneandmat(filename, Port_globals, true)
}

unsafe fn Port_read_eneandmat(
    filename: &Port_object,
    Port_globals: &Port_object,
    Port_OpenMX: bool,
) -> Port_result<Port_object> {
    let Port_data = Port_input::Port_open(filename, Port_globals)?;
    let np = &Port_data.np;
    let Port_one = Port_int(1)?;
    let mut linenumber = Port_one.clone();
    let tmp = Port_data.Port_split(&linenumber)?;
    let nk = Port_field(&Port_data.int, &tmp, 0)?;
    let nspin = Port_field(&Port_data.int, &tmp, 1)?;
    let efermi = Port_field(&Port_data.ffloat, &tmp, 2)?;
    let sW = if Port_OpenMX {
        Some(Port_field(&Port_data.int, &tmp, 3)?)
    } else {
        None
    };

    let mut minband = np.Port_attr(c"infty")?;
    let mut ebands1 = Port_list()?;
    let mut mommat1 = Port_list()?;
    let mut kpoints = Port_list()?;
    let Port_three = Port_int(3)?;
    let Port_xyz = Port_slice(Some(&Port_int(0)?), Some(&Port_three))?;
    let Port_tail = Port_slice(Some(&Port_one), None)?;
    Port_data.Port_blocks(&nspin, &nk, |_, _| {
        linenumber = linenumber.Port_iadd(&Port_one)?;
        let tmp = Port_data.Port_split(&linenumber)?;
        let nband = Port_field(&Port_data.int, &tmp, 3)?;
        Port_minband(&mut minband, &nband)?;
        kpoints.Port_append(&Port_cast_values!(
            Port_data.ffloat,
            i,
            tmp.Port_item(&Port_xyz)?
        ))?;
        let eband = Port_list()?;
        let vband = Port_list()?;
        for ib in Port_data.Port_range(&nband)? {
            ib?;
            linenumber = linenumber.Port_iadd(&Port_one)?;
            let fields = Port_data.Port_split(&linenumber)?;
            let e = Port_field(&Port_data.ffloat, &fields, 0)?;
            let v = if fields.Port_len()? == 4 {
                Port_cast_values!(Port_data.ffloat, i, fields.Port_item(&Port_tail)?)
            } else {
                Port_list()?
            };
            eband.Port_append(&e)?;
            vband.Port_append(&v)?;
        }
        ebands1.Port_append(&eband)?;
        mommat1.Port_append(&vband)
    })?;

    // NumPy rejects ragged input here, before the minband slices.
    kpoints = Port_data.Port_array(&kpoints)?;
    ebands1 = Port_data.Port_array(&ebands1)?;
    mommat1 = Port_data.Port_array(&mommat1)?;
    let Port_stop = kpoints
        .Port_attr(c"shape")?
        .Port_index(0)?
        .Port_floor_divide(&nspin)?;
    let Port_all = Port_slice(None, None)?;
    kpoints = kpoints.Port_item(&Port_tuple(&[
        &Port_slice(None, Some(&Port_stop))?,
        &Port_all,
    ])?)?;

    // Keep the trailing Cartesian axis only for momentum matrix elements.
    let Port_stack = |Port_source: &Port_object, Port_ndim: usize| -> Port_result<Port_object> {
        let Port_shape = [&nk, &nspin, &minband, &Port_three];
        let Port_values = np
            .Port_attr(c"empty")?
            .Port_call([&Port_tuple(&Port_shape[..Port_ndim])?])?;
        let Port_bands = Port_slice(None, Some(&minband))?;
        Port_data.Port_blocks(&nspin, &nk, |ispin, ik| {
            let Port_row = Port_band_row(
                Port_source,
                &ispin.Port_multiply(&nk)?.Port_add(ik)?,
                &Port_bands,
            )?;
            let Port_key = [ik, ispin, &Port_all, &Port_all];
            Port_values.Port_set(&Port_tuple(&Port_key[..Port_ndim])?, &Port_row)
        })?;
        let Port_reshape = Port_values.Port_attr(c"reshape")?;
        let Port_count = nspin.Port_multiply(&minband)?;
        let Port_shape = [&nk, &Port_count, &Port_three];
        Port_reshape.Port_call([&Port_tuple(&Port_shape[..Port_ndim - 1])?])
    };
    let ebands = Port_stack(&ebands1, 3)?;
    let mommat = if mommat1
        .Port_attr(c"ndim")?
        .Port_compare(Py_EQ, &Port_three)?
        && mommat1
            .Port_attr(c"shape")?
            .Port_index(2)?
            .Port_compare(Py_EQ, &Port_three)?
    {
        Some(Port_stack(&mommat1, 4)?)
    } else {
        None
    };

    let Port_half = Port_float(0.5)?;
    let efermi = efermi.Port_imultiply(&Port_half)?;
    let ebands = ebands.Port_imultiply(&Port_half)?;
    let mommat = match mommat {
        Some(mommat) => mommat.Port_imultiply(&Port_half)?,
        None => Port_none(),
    };
    let Port_double = match sW {
        Some(sW) => !sW.Port_compare(Py_EQ, &Port_one)?,
        None => nspin.Port_compare(Py_EQ, &Port_one)?,
    };
    let dosweight = Port_dosweight(Port_double)?;
    Port_tuple(&[
        &efermi,
        &dosweight,
        &kpoints,
        &ebands.Port_attr(c"T")?,
        &mommat,
    ])
}

unsafe fn read_GENE_struct(
    filename: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    Port_read_struct(filename, Port_globals)
}

unsafe fn read_OpenMX_struct(
    filename: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    Port_read_struct(filename, Port_globals)
}

unsafe fn Port_read_struct(
    filename: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let Port_data = Port_input::Port_open(filename, Port_globals)?;
    let np = &Port_data.np;
    let Port_three = Port_int(3)?;
    let cell = Port_empty_cell(np)?;
    let Port_one = Port_int(1)?;
    let Port_all = Port_slice(None, None)?;
    for i in Port_data.Port_range(&Port_three)? {
        let i = i?;
        let Port_row = np.Port_attr(c"array")?.Port_call([&Port_cast_values!(
            Port_data.ffloat,
            j,
            Port_data.Port_split(&i.Port_add(&Port_one)?)?
        )])?;
        cell.Port_set(&Port_tuple(&[&i, &Port_all])?, &Port_row)?;
    }
    let natom = Port_field(&Port_data.int, &Port_data.Port_split(&Port_int(4)?)?, 0)?;
    let mut cart = Port_list()?;
    let mut symbolstring = Port_str(c"")?;
    Port_data.Port_atom_rows(&natom, None, &mut symbolstring, &cart)?;
    cart = Port_data.Port_array(&cart)?;
    Port_atoms(
        Port_globals,
        &symbolstring,
        cart,
        cell,
        Port_positions::Port_bohr,
        None,
    )
}

impl Port_input {
    unsafe fn Port_atom_rows(
        &self,
        Port_count: &Port_object,
        Port_contents: Option<&Port_object>,
        symbolstring: &mut Port_object,
        Port_coordinates: &Port_object,
    ) -> Port_result<()> {
        for i in self.Port_range(Port_count)? {
            let i = i?;
            // CASTEP performs this read too, before accessing Cell Contents.
            let fields = self.Port_split(&Port_int(5)?.Port_add(&i)?)?;
            let (Port_symbol, Port_line) = if let Some(index) = Port_contents {
                let Port_line = index.Port_add(&Port_int(10)?)?.Port_add(&i)?;
                let Port_symbol = Port_from(c"builtins", c"str")?
                    .Port_call([&self.Port_split(&Port_line)?.Port_index(1)?])?;
                (Port_symbol, Some(Port_line))
            } else {
                (fields.Port_index(0)?, None)
            };
            *symbolstring = symbolstring.Port_iadd(&Port_symbol)?;
            let Port_row = if let Some(Port_line) = Port_line {
                Port_cast_values!(
                    self.ffloat,
                    j,
                    3..6,
                    self.Port_split(&Port_line)?.Port_index(j)?
                )
            } else {
                let Port_xyz = Port_slice(Some(&Port_int(1)?), Some(&Port_int(4)?))?;
                Port_cast_values!(self.ffloat, j, fields.Port_item(&Port_xyz)?)
            };
            Port_coordinates.Port_append(&Port_row)?;
        }
        Ok(())
    }
}

unsafe fn Port_empty_cell(np: &Port_object) -> Port_result<Port_object> {
    let Port_three = Port_int(3)?;
    np.Port_attr(c"empty")?
        .Port_call([&Port_tuple(&[&Port_three, &Port_three])?])
}

#[allow(clippy::enum_variant_names)]
enum Port_positions {
    Port_bohr,
    Port_fractional,
    Port_angstrom,
}

unsafe fn Port_atoms(
    Port_globals: &Port_object,
    symbolstring: &Port_object,
    Port_coordinates: Port_object,
    cell: Port_object,
    Port_units: Port_positions,
    tags: Option<&Port_object>,
) -> Port_result<Port_object> {
    let ase = Port_globals.Port_attr(c"ase")?;
    let Port_Atoms = ase.Port_attr(c"Atoms")?;
    let (Port_keyword, positions, cell) = match Port_units {
        Port_positions::Port_fractional => (c"scaled_positions", Port_coordinates, cell),
        Port_positions::Port_angstrom => (c"positions", Port_coordinates, cell),
        Port_positions::Port_bohr => {
            let Angstrom = Port_globals.Port_attr(c"Angstrom")?;
            (
                c"positions",
                Port_coordinates.Port_true_divide(&Angstrom)?,
                cell.Port_true_divide(&Angstrom)?,
            )
        }
    };
    let Port_one = Port_int(1)?;
    let pbc = Port_list()?;
    for _ in 0..3 {
        pbc.Port_append(&Port_one)?;
    }
    let Port_kwargs = Port_named(&[(Port_keyword, &positions), (c"cell", &cell), (c"pbc", &pbc)])?;
    if let Some(tags) = tags {
        Port_kwargs.Port_set_key(c"tags", tags)?;
    }
    Port_Atoms.Port_apply(&Port_tuple(&[symbolstring])?, &Port_kwargs)
}

unsafe fn Port_cartesian_atoms(
    Port_globals: &Port_object,
    elements: &Port_object,
    positions: &Port_object,
    lattvec: Port_object,
) -> Port_result<Port_object> {
    // Keep the original operands, including netCDF4's mask broadcast rules.
    let cartesian = positions.Port_matmul(&lattvec)?;
    let atoms = Port_atoms(
        Port_globals,
        elements,
        cartesian,
        lattvec,
        Port_positions::Port_angstrom,
        None,
    )?;
    Ok(atoms)
}

// CASTEP and Wien2k advance the cursor only after appending a complete row.
macro_rules! Port_read_rows {
    ($Port_data:ident, $Port_rows:ident, $Port_start:ident, $Port_i:ident, $Port_count:expr, $Port_value:ident, $Port_row:expr) => {{
        let Port_one = Port_int(1)?;
        for $Port_i in $Port_data.Port_range($Port_count)? {
            $Port_i?;
            let $Port_value = $Port_row;
            $Port_rows.Port_append(&$Port_value)?;
            $Port_start = $Port_start.Port_iadd(&Port_one)?;
        }
    }};
}

unsafe fn read_CASTEP_bands(
    filename: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let Port_data = Port_input::Port_open(filename, Port_globals)?;
    let lines = &Port_data.lines;
    let np = &Port_data.np;
    let ffloat = &Port_data.ffloat;
    let Port_one = Port_int(1)?;
    let mut kpoints = Port_list()?;
    let mut nspin = None;
    let mut nelect = None;
    let mut nband = None;
    let mut efermi = None;
    let mut diff_efermi = None;
    let Port_single_spin =
        |nspin: Option<&Port_object>| Port_local(nspin, c"nspin")?.Port_compare(Py_EQ, &Port_one);
    for line in lines.Port_iter()? {
        let line = line?;
        if line.Port_contains(c"Number of k-points")? {
            // The original validates nk even though it never uses the count.
            #[allow(unused_variables)]
            let nk = Port_number(&line, &Port_data.int, 3)?;
        } else if line.Port_contains(c"Number of spin components")? {
            nspin = Some(Port_number(&line, &Port_data.int, 4)?);
        } else if line.Port_contains(c"Number of electrons")? {
            let Port_single = Port_single_spin(nspin.as_ref())?;
            let Port_first = Port_number(&line, ffloat, 3)?;
            nelect = Some(if Port_single {
                Port_first
            } else {
                let nelect_up = Port_first;
                let nelect_down = Port_number(&line, ffloat, 4)?;
                nelect_up.Port_add(&nelect_down)?
            });
        } else if line.Port_contains(c"Number of eigenvalues")? {
            nband = Some(Port_number(&line, &Port_data.int, 3)?);
        } else {
            let Port_single = line.Port_contains(c"Fermi energy")?;
            if Port_single || line.Port_contains(c"Fermi energies")? {
                efermi = Some(Port_number(&line, ffloat, 5)?);
                // The spin-up field is converted again for the comparison.
                let Port_different = if Port_single {
                    false
                } else {
                    let efermi_up = Port_number(&line, ffloat, 5)?;
                    let efermi_down = Port_number(&line, ffloat, 6)?;
                    efermi_up.Port_compare(Py_NE, &efermi_down)?
                };
                diff_efermi = Some(Port_bool(Port_different)?);
            } else if line.Port_contains(c"K-point")? {
                kpoints.Port_append(&Port_cast_values!(
                    Port_data.ffloat,
                    j,
                    2..5,
                    Port_fields(&line)?.Port_index(j)?
                ))?;
            }
        }
    }
    kpoints = Port_data.Port_array(&kpoints)?;

    #[allow(unused_variables)] // The original reassigns this list after both spins.
    let ebands = Port_list()?;
    let ebands_up = Port_list()?;
    let ebands_down = Port_list()?;
    for Port_pair in Port_enumerate(lines)? {
        let (index, line) = Port_pair?;
        macro_rules! Port_spin_component {
            ($Port_start:ident, $Port_bands:ident, $Port_target:ident) => {{
                let mut $Port_start = index.Port_add(&Port_one)?;
                let mut $Port_bands = Port_list()?;
                Port_read_rows!(
                    Port_data,
                    $Port_bands,
                    $Port_start,
                    i,
                    Port_local(nband.as_ref(), c"nband")?,
                    Port_value,
                    Port_data.Port_ffloat_at(&$Port_start, 0)?
                );
                $Port_bands = Port_data.Port_array(&$Port_bands)?;
                $Port_target.Port_append(&$Port_bands)?;
            }};
        }
        if line.Port_contains(c"Spin component 1")? {
            Port_spin_component!(eig_start_line1, ebands1, ebands_up);
        } else if line.Port_contains(c"Spin component 2")? {
            Port_spin_component!(eig_start_line2, ebands2, ebands_down);
        }
    }
    let Port_single = Port_single_spin(nspin.as_ref())?;
    let dosweight = Port_dosweight(Port_single)?;
    let Port_transpose =
        |Port_bands: &Port_object| Port_data.Port_array(Port_bands)?.Port_attr(c"T");
    let ebands = if Port_single {
        Port_transpose(&ebands_up)?
    } else {
        np.Port_attr(c"concatenate")?.Port_call([&Port_tuple(&[
            &Port_transpose(&ebands_up)?,
            &Port_transpose(&ebands_down)?,
        ])?])?
    };
    let mommat = Port_none();
    Port_tuple(&[
        Port_local(efermi.as_ref(), c"efermi")?,
        Port_local(diff_efermi.as_ref(), c"diff_efermi")?,
        &dosweight,
        &kpoints,
        &ebands,
        Port_local(nelect.as_ref(), c"nelect")?,
        &mommat,
    ])
}

unsafe fn read_CASTEP_output(
    filename: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let Port_data = Port_input::Port_open(filename, Port_globals)?;
    let lines = &Port_data.lines;
    let Port_one = Port_int(1)?;
    let Port_three = Port_int(3)?;
    let mut cell = Port_list()?;
    if let Some(index) = Port_data.Port_first_section(c"Real Lattice(A)")? {
        let mut start = index.Port_add(&Port_one)?;
        Port_read_rows!(
            Port_data,
            cell,
            start,
            j,
            &Port_three,
            Port_value,
            Port_cast_values!(
                Port_data.ffloat,
                k,
                0..3,
                Port_data.Port_split(&start)?.Port_index(k)?
            )
        );
    }
    cell = Port_data.Port_array(&cell)?;

    // Unlike the three structure blocks, these settings span continuation runs.
    let mut noncollinear = false;
    let mut HubbU = false;
    let mut HubbU_warning = false;
    let mut natoms = None;
    let mut symmetry_castep = None;
    for line in lines.Port_iter()? {
        let line = line?;
        if line.Port_contains(c"treating system as non-collinear")? {
            noncollinear = true;
        } else if line.Port_contains(c"Units for Hubbard U values")? {
            HubbU = true;
        } else if line.Port_contains(c"Total number of ions in cell")? {
            natoms = Some(Port_number(&line, &Port_data.int, 7)?);
        } else if line.Port_contains(c"Number of symmetry operations")? {
            let nsymmops = Port_number(&line, &Port_data.int, 5)?;
            symmetry_castep = Some(nsymmops.Port_compare(Py_NE, &Port_one)?);
        } else if line.Port_contains(c"There are no symmetry operations specified")? {
            symmetry_castep = Some(false);
        } else if line.Port_contains(c"Hubbard U data has reduced the symmetry")? {
            HubbU_warning = true;
        }
    }
    let Port_symmetry = || Port_local(symmetry_castep, c"symmetry_castep");
    let Port_natoms = || Port_local(natoms.as_ref(), c"natoms");
    if HubbU_warning && Port_symmetry()? {
        return Port_from(c"builtins", c"ValueError")?.Port_raise(
            c"Hubbard U found in CASTEP calculation. Please repeat the CASTEP run without symmetry_generate.",
        );
    }

    let mut frac_coordinates = Port_list()?;
    let mut symbolstring = Port_str(c"")?;
    if let Some(index) = Port_data.Port_first_section(c"Cell Contents")? {
        Port_data.Port_atom_rows(
            Port_natoms()?,
            Some(&index),
            &mut symbolstring,
            &frac_coordinates,
        )?;
    }
    frac_coordinates = Port_data.Port_array(&frac_coordinates)?;

    let mut magmom = Port_none();
    if let Some(index) = Port_data.Port_first_section(c"Initial magnetic")? {
        magmom = Port_list()?;
        let mut start = index.Port_add(&Port_three)?;
        Port_read_rows!(
            Port_data,
            magmom,
            start,
            j,
            Port_natoms()?,
            Port_value,
            Port_data.Port_ffloat_at(&start, 4)?
        );
        magmom = Port_data.Port_array(&magmom)?;
    }

    let mut fict_magmom = Port_none();
    if (noncollinear || HubbU) && !Port_symmetry()? {
        fict_magmom = Port_list()?;
        for i in Port_data.Port_range(Port_natoms()?)? {
            let i = i?;
            let temp_magmom = Port_list()?;
            for Port_offset in [1.0, 2.0, 3.0] {
                temp_magmom.Port_append(&i.Port_add(&Port_float(Port_offset)?)?)?;
            }
            fict_magmom.Port_append(&temp_magmom)?;
        }
        fict_magmom = Port_data.Port_array(&fict_magmom)?;
    }
    Port_tuple(&[
        &Port_atoms(
            Port_globals,
            &symbolstring,
            frac_coordinates,
            cell,
            Port_positions::Port_fractional,
            None,
        )?,
        &magmom,
        &fict_magmom,
    ])
}

unsafe fn read_GPAW(
    filename: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    // Defer the GPAW import until the loader reads a `.gpw` file.
    let GPAW = Port_from(c"gpaw", c"GPAW")?;
    let calc = GPAW.Port_call([filename])?;
    let atoms = calc.Port_attr(c"atoms")?;
    let Port_to_Ha = |Port_value: Port_object| {
        let BoltzTraP2 = Port_globals.Port_attr(c"BoltzTraP2")?;
        Port_value.Port_multiply(&BoltzTraP2.Port_attr(c"units")?.Port_attr(c"eV")?)
    };
    let fermi = Port_to_Ha(calc.Port_attr(c"get_fermi_level")?.Port_call([])?)?;
    let nspin = calc.Port_attr(c"get_number_of_spins")?.Port_call([])?;
    let Port_builtins = Port_import(c"builtins")?;
    let Port_spin = |Port_count| {
        Port_builtin(Port_globals, &Port_builtins, c"float")?
            .Port_call([&nspin])?
            .Port_compare(Py_EQ, &Port_float(Port_count)?)
    };
    let Port_double = if Port_spin(1.0)? {
        Some(true)
    } else if Port_spin(2.0)? {
        Some(false)
    } else {
        None
    };
    // GPAW returns integer weights. Other loaders return floats.
    let dosweight = Port_double
        .map(|Port_double| Port_int(Port_occupancy(Port_double).into()))
        .transpose()?;
    let Port_ibz = || calc.Port_attr(c"get_ibz_k_points")?.Port_call([]);
    let nkpoints = Port_int(Port_ibz()?.Port_len()? as _)?;
    let kpoints = Port_ibz()?;
    let nbands = calc.Port_attr(c"get_number_of_bands")?.Port_call([])?;
    let np = Port_globals.Port_attr(c"np")?;
    let ebands = Port_band_matrix(&np.Port_attr(c"zeros")?, &nkpoints, &nbands)?;
    let range = Port_builtin(Port_globals, &Port_builtins, c"range")?;
    for i in Port_range(&range, &nkpoints)? {
        let i = i?;
        // The original passes only the k-point index `i`, including in two-spin calculations.
        let Port_row = Port_to_Ha(calc.Port_attr(c"get_eigenvalues")?.Port_call([&i])?)?;
        ebands.Port_set(&i, &Port_row)?;
    }
    #[allow(unused_variables)] // The slice is evaluated but absent from the returned tuple.
    let sysname = filename.Port_gpaw_sysname()?;
    let nelect = calc
        .Port_attr(c"setups")?
        .Port_attr(c"nvalence")?
        .Port_subtract(&calc.Port_attr(c"parameters")?.Port_attr(c"charge")?)?;
    Port_tuple(&[
        &atoms,
        &fermi,
        Port_local(dosweight.as_ref(), c"dosweight")?,
        &kpoints,
        &ebands.Port_attr(c"T")?,
        &nelect,
    ])
}

unsafe fn W2Kmommat(
    filename: &Port_object,
    kpoints: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let nk = Port_int(kpoints.Port_len()? as _)?;
    let Port_builtins = Port_import(c"builtins")?;
    let fmat = Port_input::Port_file(filename, Port_globals, &Port_builtins, false)?;
    let Port_data = Port_input::Port_readlines(&fmat, Port_globals, &Port_builtins, true)?;
    let matlines = &Port_data.lines;
    let np = &Port_data.np;
    let Port_one = Port_int(1)?;
    let Port_three = Port_int(3)?;
    let mut il = Port_int(2)?;
    let mommat = Port_list()?;
    let brk = Port_list()?;
    for ik in Port_data.Port_range(&nk)? {
        ik?;
        let nemin = Port_number(&matlines.Port_item(&il)?, &Port_data.int, 5)?;
        let nemax = Port_number(&matlines.Port_item(&il)?, &Port_data.int, 6)?;
        il = il.Port_iadd(&Port_int(2)?)?;
        let Port_limits = Port_list()?;
        Port_limits.Port_append(&nemin)?;
        Port_limits.Port_append(&nemax)?;
        brk.Port_append(&Port_limits)?;
        let ne = nemax.Port_subtract(&nemin)?.Port_add(&Port_one)?;
        let complex = Port_builtin(Port_globals, &Port_builtins, c"complex")?;
        let mmk = np.Port_attr(c"zeros")?.Port_call_kw(
            [&Port_tuple(&[&ne, &Port_three])?, &complex],
            [&Port_str(c"dtype")?],
        )?;
        let mut ib1 = Port_int(0)?;
        for ib in Port_data.Port_range(&ne)? {
            let ib = ib?;
            let line = matlines.Port_item(&il.Port_add(&ib1)?)?;
            for i in 0..3 {
                let Port_offset = 2 * i * 13;
                let float = Port_builtin(Port_globals, &Port_builtins, c"float")?;
                let Port_value = complex.Port_call([
                    &Port_fixed(&line, &float, Some(11 + Port_offset), 24 + Port_offset)?,
                    &Port_fixed(&line, &float, Some(24 + Port_offset), 37 + Port_offset)?,
                ])?;
                mmk.Port_set(&Port_tuple(&[&ib, &Port_int(i)?])?, &Port_value)?;
            }
            ib1 = ib1.Port_iadd(&ne.Port_subtract(&ib)?)?;
        }
        mommat.Port_append(&mmk)?;
        il = il.Port_iadd(&ib1.Port_add(&Port_one)?)?;
    }
    let Port_limit = |Port_reduce: &CStr, Port_column| {
        np.Port_attr(Port_reduce)?
            .Port_call_kw([&brk, &Port_int(0)?], [&Port_str(c"axis")?])?
            .Port_index(Port_column)
    };
    let nemax = Port_limit(c"min", 1)?;
    let nemin = Port_limit(c"max", 0)?;
    let mommat2 = Port_list()?;
    for ik in Port_data.Port_range(&nk)? {
        let ik = ik?;
        let Port_matrix = mommat.Port_item(&ik)?;
        let Port_bound =
            |Port_band: &Port_object| Port_band.Port_subtract(&brk.Port_item(&ik)?.Port_index(0)?);
        let Port_start = Port_bound(&nemin)?;
        let Port_stop = Port_bound(&nemax)?.Port_add(&Port_one)?;
        mommat2.Port_append(
            &Port_matrix.Port_item(&Port_slice(Some(&Port_start), Some(&Port_stop))?)?,
        )?;
    }
    Port_tuple(&[&Port_data.Port_array(&mommat2)?, &nemin, &nemax])
}

unsafe fn Port_W2K_attempt<T>(
    Exception: &Port_object,
    Port_body: impl FnOnce() -> Port_result<T>,
) -> Port_result<bool> {
    Port_except(|| Port_body().map(|_| true), Exception, |_| Ok(false))
}

unsafe fn W2Kene(
    filename: &Port_object,
    conv: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let Port_builtins = Port_import(c"builtins")?;
    let f = Port_input::Port_file(filename, Port_globals, &Port_builtins, true)?;
    let Port_data = Port_input::Port_readlines(&f, Port_globals, &Port_builtins, true)?;
    let lines = &Port_data.lines;
    let np = &Port_data.np;
    let mut linenumber = Port_int(0)?;
    let k = np.Port_attr(c"zeros")?.Port_call([&Port_int(3)?])?;
    let Port_one = Port_int(1)?;
    let Exception = Port_builtins.Port_attr(c"Exception")?;
    let Port_header = |linenumber: &Port_object| -> Port_result<Port_object> {
        let ll = lines.Port_item(linenumber)?;
        let float = Port_builtin(Port_globals, &Port_builtins, c"float")?;
        // Evaluate the entire right hand side before assigning any k component.
        let Port_components = [
            Port_fixed(&ll, &float, None, 19)?,
            Port_fixed(&ll, &float, Some(19), 38)?,
            Port_fixed(&ll, &float, Some(38), 57)?,
        ];
        let nband = Port_fixed(&ll, &Port_data.int, Some(73), 79)?;
        for (Port_i, Port_value) in Port_components.iter().enumerate() {
            k.Port_set(&Port_int(Port_i as _)?, Port_value)?;
        }
        Ok(nband)
    };

    // The search retries even on IndexError. The first successful header is
    // read again by the body, where any Exception ends the list of blocks.
    while !Port_W2K_attempt(&Exception, || Port_header(&linenumber))? {
        linenumber = linenumber.Port_iadd(&Port_one)?;
    }
    let mut minband = np.Port_attr(c"infty")?;
    let ebands1 = Port_list()?;
    let mut kpoints = Port_list()?;
    loop {
        let Port_complete = Port_W2K_attempt(&Exception, || {
            let nband = Port_header(&linenumber)?;
            let nband = Port_data.int.Port_call([&nband])?;
            Port_minband(&mut minband, &nband)?;
            linenumber = linenumber.Port_iadd(&Port_one)?;
            let eband = Port_list()?;
            Port_read_rows!(
                Port_data,
                eband,
                linenumber,
                i,
                &nband,
                e,
                Port_data.Port_ffloat_at(&linenumber, 1)?
            );
            ebands1.Port_append(&Port_data.Port_array(&eband)?)?;
            kpoints.Port_append(&Port_copy(&k)?)
        })?;
        if !Port_complete {
            break;
        }
    }
    kpoints = kpoints.Port_matmul(conv)?;
    let ebands = Port_band_matrix(
        &np.Port_attr(c"zeros")?,
        &Port_int(kpoints.Port_len()? as _)?,
        &minband,
    )?;
    let Port_bands = Port_slice(None, Some(&minband))?;
    for i in Port_data.Port_range(&Port_int(kpoints.Port_len()? as _)?)? {
        let i = i?;
        ebands.Port_set(&i, &Port_band_row(&ebands1, &i, &Port_bands)?)?;
    }
    Port_tuple(&[
        &kpoints,
        &ebands.Port_attr(c"T")?.Port_multiply(&Port_float(0.5)?)?,
    ])
}

unsafe fn W2Kfermi(filename: &Port_object, Port_globals: &Port_object) -> Port_result<Port_object> {
    let mut nruter = Port_none();
    let Port_builtins = Port_import(c"builtins")?;
    let Port_context =
        Port_builtin(Port_globals, &Port_builtins, c"open")?.Port_call([filename])?;
    Port_with(&Port_context, core::convert::identity, |f| {
        for l in f.Port_iter()? {
            let l = l?;
            if l.Port_attr(c"startswith")?
                .Port_call([&Port_str(c":FER")?])?
                .Port_truth()?
            {
                let float = Port_builtin(Port_globals, &Port_builtins, c"float")?;
                nruter = Port_float(0.5)?.Port_multiply(&Port_fixed(&l, &float, Some(38), 53)?)?;
            }
        }
        Ok(())
    })?;
    Ok(nruter)
}

unsafe fn _parse_xml_array(line: &Port_object, cast: &Port_object) -> Port_result<Port_object> {
    Ok(Port_cast_values!(cast, i, Port_fields(line)?))
}

pub(crate) fn Port_xml_tree(
    filename: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let et = Port_globals.Port_attr(c"et")?;
    et.Port_attr(c"parse")?.Port_call([filename])
}

impl Port_object {
    fn Port_xml_path(&self, path: &Self) -> Port_result<Self> {
        self.Port_attr(c"find")?.Port_call([path])
    }

    unsafe fn Port_xml_find(&self, Port_path: &CStr) -> Port_result<Self> {
        self.Port_xml_path(&Port_str(Port_path)?)
    }

    unsafe fn Port_xml_text(&self, Port_path: &CStr) -> Port_result<Self> {
        self.Port_xml_find(Port_path)?.Port_attr(c"text")
    }

    unsafe fn Port_xml_number(&self, Port_path: &CStr, Port_convert: &Self) -> Port_result<Self> {
        Port_convert.Port_call([&self.Port_xml_text(Port_path)?])
    }

    fn Port_stripped_text(&self) -> Port_result<Self> {
        self.Port_attr(c"text")?.Port_attr(c"strip")?.Port_call([])
    }

    unsafe fn Port_xml_values(&self, cast: &Self) -> Port_result<Self> {
        _parse_xml_array(&self.Port_attr(c"text")?, cast)
    }
}

// ElementTree interprets a trailing slash as a child lookup. The probes
// below deliberately differ from the paths that select the datasets.
const PORT_VASP_IBZ_VELOCITIES: &CStr =
    c"./calculation/eigenvalues[@comment=\"interpolated_ibz\"]/electronvelocities";
const PORT_VASP_INTERPOLATED: [&CStr; 3] = [
    c"./calculation/eigenvalues[@comment=\"interpolated\"]",
    c"./calculation/eigenvelocities[@comment=\"interpolated\"]",
    PORT_VASP_IBZ_VELOCITIES,
];

macro_rules! Port_vasp_candidates {
    ($Port_tree:ident, $Port_node:ident, $Port_paths:expr, $Port_suffix:expr) => {{
        let candidates = $Port_paths;
        let Port_tail = Port_str($Port_suffix)?;
        let mut Port_found = Port_none();
        for Port_prefix in candidates {
            let i = Port_str(Port_prefix)?.Port_add(&Port_tail)?;
            let $Port_node = $Port_tree.Port_xml_path(&i)?;
            if !$Port_node.Port_is_none() {
                Port_found = i;
                break;
            }
        }
        Port_found
    }};
}

unsafe fn _detect_vasp_broken_interpolation(
    xml_tree: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let xml_eigen =
        xml_tree.Port_xml_find(c"./calculation/eigenvalues[@comment=\"interpolated_ibz\"]/")?;
    Port_bool(!xml_eigen.Port_is_none() && !_parse_vasp_lvel(xml_tree, Port_globals)?.Port_truth()?)
}

unsafe fn _detect_vasp_interpolated_velocities(
    xml_tree: &Port_object,
    _: &Port_object,
) -> Port_result<Port_object> {
    let Port_path = Port_vasp_candidates!(
        xml_tree,
        Port_node,
        [
            c"./calculation/eigenvelocities[@comment=\"interpolated\"]/",
            PORT_VASP_IBZ_VELOCITIES
        ],
        c""
    );
    Port_bool(!Port_path.Port_is_none())
}

unsafe fn _parse_vasp_name(xml_tree: &Port_object, _: &Port_object) -> Port_result<Port_object> {
    let xml_general = xml_tree.Port_xml_find(c"./parameters/separator[@name=\"general\"]")?;
    xml_general.Port_xml_text(c"./i[@name=\"SYSTEM\"]")
}

unsafe fn Port_xml_float(
    Port_element: &Port_object,
    Port_path: &CStr,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let float = Port_globals.Port_global(c"float")?;
    Port_element.Port_xml_number(Port_path, &float)
}

unsafe fn _parse_vasp_fermi(
    xml_tree: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let xml_dos = xml_tree.Port_xml_find(c"./calculation/dos")?;
    Port_xml_float(&xml_dos, c"./i[@name=\"efermi\"]", Port_globals)
}

unsafe fn _parse_vasp_magmom(
    xml_tree: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let xml_spin = xml_tree.Port_xml_find(
        c"./parameters/separator[@name=\"electronic\"]/separator[@name=\"electronic spin\"]",
    )?;
    let Port_text = |Port_path: &CStr| xml_spin.Port_xml_find(Port_path)?.Port_stripped_text();
    let int = Port_globals.Port_global(c"int")?;
    let ispin = int.Port_call([&Port_text(c"./i[@name=\"ISPIN\"]")?])?;
    let noncollinear =
        Port_text(c"./i[@name=\"LNONCOLLINEAR\"]")?.Port_compare(Py_EQ, &Port_str(c"T")?)?;
    let np = Port_globals.Port_attr(c"np")?;
    let cast = Port_globals.Port_attr(c"Port_xml_cast")?;
    let Port_vector = |Port_path: &CStr| {
        np.Port_attr(c"array")?
            .Port_call([&_parse_xml_array(&Port_text(Port_path)?, &cast)?])
    };
    let mut magmom = Port_vector(c"./v[@name=\"MAGMOM\"]")?;
    let saxis = Port_vector(c"./v[@name=\"SAXIS\"]")?;
    if noncollinear {
        let magmom0 = magmom
            .Port_attr(c"reshape")?
            .Port_call([&Port_tuple(&[&Port_int(-1)?, &Port_int(3)?])?])?;
        let Port_xy = |Port_function: &CStr| {
            np.Port_attr(Port_function)?
                .Port_call([&saxis.Port_index(1)?, &saxis.Port_index(0)?])
        };
        let alpha = Port_xy(c"arctan2")?;
        let beta = np
            .Port_attr(c"arctan2")?
            .Port_call([&Port_xy(c"hypot")?, &saxis.Port_index(2)?])?;
        magmom = np.Port_attr(c"empty_like")?.Port_call([&magmom0])?;
        let Port_all = Port_slice(None, None)?;
        let Port_key = |Port_i| Port_tuple(&[&Port_all, &Port_int(Port_i)?]);
        let Port_column = |Port_i| magmom0.Port_item(&Port_key(Port_i)?);
        let Port_trig = |Port_function: &CStr, Port_angle: &Port_object| {
            np.Port_attr(Port_function)?.Port_call([Port_angle])
        };
        // Form the first two terms of each column before evaluating the third.
        for (Port_i, Port_main, Port_cross) in [(0, c"cos", c"sin"), (1, c"sin", c"cos")] {
            let Port_product = |Port_function: &CStr, Port_axis| {
                Port_trig(Port_function, &beta)?
                    .Port_multiply(&Port_trig(Port_main, &alpha)?)?
                    .Port_multiply(&Port_column(Port_axis)?)
            };
            let Port_first = Port_product(c"cos", 0)?;
            let Port_second = Port_trig(Port_cross, &alpha)?.Port_multiply(&Port_column(1)?)?;
            let Port_sum = if Port_i == 0 {
                Port_first.Port_subtract(&Port_second)?
            } else {
                Port_first.Port_add(&Port_second)?
            };
            let Port_value = Port_sum.Port_add(&Port_product(c"sin", 2)?)?;
            magmom.Port_set(&Port_key(Port_i)?, &Port_value)?;
        }
        let Port_z = Port_trig(c"sin", &beta)?
            .Port_negative()?
            .Port_multiply(&Port_column(0)?)?
            .Port_add(&Port_trig(c"cos", &beta)?.Port_multiply(&Port_column(2)?)?)?;
        magmom.Port_set(&Port_key(2)?, &Port_z)?;
    } else if ispin.Port_compare(Py_EQ, &Port_int(1)?)? {
        magmom = Port_none();
    }
    Ok(magmom)
}

unsafe fn _parse_vasp_nelect(
    xml_tree: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let xml_electronic = xml_tree
        .Port_xml_find(c"./parameters")?
        .Port_xml_find(c"./separator[@name=\"electronic\"]")?;
    Port_xml_float(&xml_electronic, c"./i[@name=\"NELECT\"]", Port_globals)
}

unsafe fn Port_vasp_incar(
    xml_tree: &Port_object,
    Port_type: &CStr,
    Port_name: &CStr,
    mut nruter: Port_object,
    Port_convert: impl FnOnce(&Port_object) -> Port_result<Port_object>,
) -> Port_result<Port_object> {
    let xml_incar = xml_tree.Port_xml_find(c"./incar")?;
    for e in xml_incar.Port_iter()? {
        let e = e?;
        let attribs = e.Port_attr(c"attrib")?;
        if attribs.Port_contains(c"type")?
            && attribs
                .Port_key(c"type")?
                .Port_compare(Py_EQ, &Port_str(Port_type)?)?
            && attribs
                .Port_key(c"name")?
                .Port_compare(Py_EQ, &Port_str(Port_name)?)?
        {
            nruter = Port_convert(&e.Port_stripped_text()?)?;
            break;
        }
    }
    Ok(nruter)
}

unsafe fn _parse_vasp_kinter(
    xml_tree: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    Port_vasp_incar(xml_tree, c"int", c"KINTER", Port_int(0)?, |Port_text| {
        Port_globals.Port_global(c"int")?.Port_call([Port_text])
    })
}

unsafe fn _parse_vasp_lvel(xml_tree: &Port_object, _: &Port_object) -> Port_result<Port_object> {
    Port_vasp_incar(
        xml_tree,
        c"logical",
        c"LVEL",
        Port_bool(false)?,
        |Port_text| Port_text.Port_rich_compare(Py_EQ, &Port_str(c"T")?),
    )
}

unsafe fn Port_xml_rows(
    Port_nodes: &Port_object,
    Port_rows: &Port_object,
    cast: &Port_object,
) -> Port_result<()> {
    for line in Port_nodes.Port_iter()? {
        let p = line?;
        Port_rows.Port_append(&p.Port_xml_values(cast)?)?;
    }
    Ok(())
}

unsafe fn _parse_vasp_structure(
    xml_tree: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let np = Port_globals.Port_attr(c"np")?;
    let lattvec = Port_empty_cell(&np)?;
    let mut positions = Port_list()?;
    let elements = Port_list()?;
    let xml_basis =
        xml_tree.Port_xml_find(c"./calculation/structure/crystal/varray[@name=\"basis\"]")?;
    let cast = Port_globals.Port_attr(c"Port_xml_cast")?;
    Port_fill_xml_lattice(&lattvec, &xml_basis, false, |line| {
        line.Port_xml_values(&cast)
    })?;
    let xml_positions =
        xml_tree.Port_xml_find(c"./calculation/structure/varray[@name=\"positions\"]")?;
    Port_xml_rows(&xml_positions, &positions, &cast)?;
    positions = Port_array(&np, &positions)?;
    let xml_elements = xml_tree
        .Port_attr(c"iterfind")?
        .Port_call([&Port_str(c"./atominfo/array[@name=\"atoms\"]/set/rc")?])?;
    for element in xml_elements.Port_iter()? {
        let element = element?;
        elements.Port_append(&element.Port_xml_find(c"./c")?.Port_stripped_text()?)?;
    }
    Port_cartesian_atoms(Port_globals, &elements, &positions, lattvec)
}

unsafe fn Port_vasp_plain(xml_tree: &Port_object, Port_globals: &Port_object) -> Port_result<bool> {
    let kinter = _parse_vasp_kinter(xml_tree, Port_globals)?;
    kinter.Port_compare(Py_EQ, &Port_int(0)?)
}

// With KINTER=0 the original returns the regular path without probing it.
macro_rules! Port_vasp_dataset {
    ($Port_tree:ident, $Port_globals:ident, $Port_node:ident, $Port_normal:literal, $Port_suffix:literal, $Port_error:literal) => {{
        if Port_vasp_plain($Port_tree, $Port_globals)? {
            Port_str($Port_normal)?.Port_add(&Port_str($Port_suffix)?)
        } else {
            let Port_path =
                Port_vasp_candidates!($Port_tree, $Port_node, PORT_VASP_INTERPOLATED, $Port_suffix);
            if Port_path.Port_is_none() {
                Port_from(c"builtins", c"ValueError")?.Port_raise($Port_error)
            } else {
                Ok(Port_path)
            }
        }
    }};
}

unsafe fn _get_vasp_kpoints_path(
    xml_tree: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    Port_vasp_dataset!(
        xml_tree,
        Port_globals,
        xml_kpoints,
        c".",
        c"/kpoints/varray[@name=\"kpointlist\"]",
        c"vasprun.xml uses interpolation, but no suitable list of k points was found"
    )
}

unsafe fn _get_vasp_energies_path(
    xml_tree: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    Port_vasp_dataset!(
        xml_tree,
        Port_globals,
        xml_energ,
        c"./calculation",
        c"/eigenvalues/array/set",
        c"vasprun.xml uses interpolation, but no suitable list of band energies was found"
    )
}

unsafe fn _get_vasp_velocities_path(
    xml_tree: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let Port_paths: &[&CStr] = if Port_vasp_plain(xml_tree, Port_globals)? {
        &[c"./calculation/electronvelocities"]
    } else {
        &[c"./calculation/eigenvelocities", PORT_VASP_IBZ_VELOCITIES]
    };
    Ok(Port_vasp_candidates!(xml_tree, xml_vels, Port_paths, c""))
}

unsafe fn Port_vasp_kpoints(
    xml_kpoints: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let kpoints = Port_list()?;
    Port_xml_rows(
        xml_kpoints,
        &kpoints,
        &Port_globals.Port_attr(c"Port_xml_cast")?,
    )?;
    Ok(kpoints)
}

unsafe fn _parse_vasp_ikpoints(
    xml_tree: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let path = _get_vasp_kpoints_path(xml_tree, Port_globals)?;
    let xml_kpoints = xml_tree.Port_xml_path(&path)?;
    let kpoints = Port_vasp_kpoints(&xml_kpoints, Port_globals)?;
    Port_array(&Port_globals.Port_attr(c"np")?, &kpoints)
}

// Both tables nest spin, point and band in that order. Parse the entire
// band line before selecting the energy or the trailing velocity components.
unsafe fn Port_vasp_bands(
    xml_data: &Port_object,
    Port_globals: &Port_object,
    Port_velocities: bool,
) -> Port_result<Port_object> {
    let data = Port_list()?;
    let cast = Port_globals.Port_attr(c"Port_xml_cast")?;
    let Port_key = if Port_velocities {
        Port_slice(Some(&Port_int(1)?), None)?
    } else {
        Port_int(0)?
    };
    for spin in xml_data.Port_iter()? {
        let spin = spin?;
        let dspin = Port_list()?;
        for point in spin.Port_iter()? {
            let point = point?;
            let dpoint = Port_list()?;
            for band in point.Port_iter()? {
                let band = band?;
                dpoint.Port_append(&band.Port_xml_values(&cast)?.Port_item(&Port_key)?)?;
            }
            dspin.Port_append(&dpoint)?;
        }
        data.Port_append(&dspin)?;
    }
    Ok(data)
}

unsafe fn _parse_vasp_eigenvalues(
    xml_tree: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let path = _get_vasp_energies_path(xml_tree, Port_globals)?;
    let xml_eigenvalues = xml_tree.Port_xml_path(&path)?;
    let data = Port_vasp_bands(&xml_eigenvalues, Port_globals, false)?;
    Port_array(&Port_globals.Port_attr(c"np")?, &data)
}

unsafe fn _parse_vasp_velocities(
    xml_tree: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let path = _get_vasp_velocities_path(xml_tree, Port_globals)?;
    if path.Port_is_none() {
        return Ok(Port_none());
    }
    let xml_vels = xml_tree.Port_xml_path(&path)?;
    let xml_kpoints = xml_vels.Port_xml_find(c"./kpoints/varray")?;
    let kpoints = Port_vasp_kpoints(&xml_kpoints, Port_globals)?;
    let xml_data = xml_vels.Port_xml_find(c"./eigenvalues/array/set")?;
    let data = Port_vasp_bands(&xml_data, Port_globals, true)?;
    let np = Port_globals.Port_attr(c"np")?;
    Port_tuple(&[&Port_array(&np, &kpoints)?, &Port_array(&np, &data)?])
}

unsafe fn parse_vasprunxml(
    filename: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let xml_tree = Port_xml_tree(filename, Port_globals)?;
    if _detect_vasp_broken_interpolation(&xml_tree, Port_globals)?.Port_truth()? {
        return Port_from(c"builtins", c"ValueError")?.Port_raise(
            c"the interpolated band data in vasprun.xml is incorrect: KINTER!=0 and LVEL=F, but the file was created with an old version of VASP",
        );
    }
    let nruter = Port_named(&[
        (c"fermi", &_parse_vasp_fermi(&xml_tree, Port_globals)?),
        (c"name", &_parse_vasp_name(&xml_tree, Port_globals)?),
        (c"atoms", &_parse_vasp_structure(&xml_tree, Port_globals)?),
        (c"nelect", &_parse_vasp_nelect(&xml_tree, Port_globals)?),
        (c"magmom", &_parse_vasp_magmom(&xml_tree, Port_globals)?),
        (c"kpoints", &_parse_vasp_ikpoints(&xml_tree, Port_globals)?),
        (c"E", &_parse_vasp_eigenvalues(&xml_tree, Port_globals)?),
    ])?;
    let toreduce = _detect_vasp_interpolated_velocities(&xml_tree, Port_globals)?.Port_truth()?;
    if toreduce {
        let subset = Port_reciprocal_subset(&nruter, Port_globals)?;
        let np = Port_globals.Port_attr(c"np")?;
        let Port_points = Port_contiguous_subset(&np, &nruter.Port_key(c"kpoints")?, &subset, 2)?;
        nruter.Port_set_key(c"kpoints", &Port_points)?;
    }
    let res = _parse_vasp_velocities(&xml_tree, Port_globals)?;
    let Port_indices = Port_select_velocities(&nruter, &res, Port_globals)?;
    if let Some(indices) = Port_indices.filter(|_| toreduce) {
        nruter.Port_set_key(
            c"E",
            &Port_select_points(&nruter.Port_key(c"E")?, &indices, 3)?,
        )?;
    }
    Ok(nruter)
}

unsafe fn Port_inconsistent_kpoints<T>() -> Port_result<T> {
    Port_from(c"builtins", c"ValueError")?.Port_raise(c"inconsistent sets of k points")
}

unsafe fn Port_reciprocal_subset(
    nruter: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    Port_iksubset(Port_globals, || {
        Ok([
            nruter.Port_key(c"atoms")?,
            nruter.Port_key(c"magmom")?,
            nruter.Port_key(c"kpoints")?,
        ])
    })
}

fn Port_iksubset(
    Port_globals: &Port_object,
    Port_args: impl FnOnce() -> Port_result<[Port_object; 3]>,
) -> Port_result<Port_object> {
    let calc_reciprocal_iksubset = Port_globals.Port_attr(c"calc_reciprocal_iksubset")?;
    calc_reciprocal_iksubset.Port_call(Port_args()?.each_ref())
}

unsafe fn Port_select_points(
    Port_values: &Port_object,
    indices: &Port_object,
    Port_rank: usize,
) -> Port_result<Port_object> {
    let Port_all = Port_slice(None, None)?;
    let Port_axes = [&Port_all, indices, &Port_all, &Port_all];
    // Coordinates have k points on axis 0. Energies and velocities have
    // a leading spin axis.
    let Port_start = usize::from(Port_rank == 2);
    Port_values.Port_item(&Port_tuple(&Port_axes[Port_start..Port_start + Port_rank])?)
}

unsafe fn Port_contiguous_subset(
    np: &Port_object,
    Port_values: &Port_object,
    subset: &Port_object,
    Port_rank: usize,
) -> Port_result<Port_object> {
    np.Port_attr(c"ascontiguousarray")?
        .Port_call([&Port_select_points(Port_values, subset, Port_rank)?])
}

// ABINIT and VASP use the same matching rule. The returned indices also
// select energies when the interpolated VASP grid needs reduction.
unsafe fn Port_select_velocities(
    nruter: &Port_object,
    res: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Option<Port_object>> {
    if res.Port_is_none() {
        return Ok(None);
    }
    let [k, v] = res.Port_unpack::<2>()?;
    let Port_one = Port_float(1.0)?;
    let reduk = nruter.Port_key(c"kpoints")?.Port_remainder(&Port_one)?;
    let fullk = k.Port_remainder(&Port_one)?;
    let sp = Port_globals.Port_attr(c"sp")?;
    let distances = sp
        .Port_attr(c"spatial")?
        .Port_attr(c"distance")?
        .Port_attr(c"cdist")?
        .Port_call([&reduk, &fullk])?;
    let indices = Port_list()?;
    let Port_all = Port_slice(None, None)?;
    let range = Port_from(c"builtins", c"range")?;
    for i in Port_range(&range, &reduk.Port_attr(c"shape")?.Port_index(0)?)? {
        let i = i?;
        let pos = distances
            .Port_item(&Port_tuple(&[&i, &Port_all])?)?
            .Port_attr(c"argmin")?
            .Port_call([])?;
        if distances
            .Port_item(&Port_tuple(&[&i, &pos])?)?
            .Port_compare(Py_GT, &Port_float(1e-6)?)?
        {
            return Port_inconsistent_kpoints();
        }
        indices.Port_append(&pos)?;
    }
    if Port_from(c"builtins", c"set")?
        .Port_call([&indices])?
        .Port_len()?
        != indices.Port_len()?
    {
        return Port_inconsistent_kpoints();
    }
    nruter.Port_set_key(c"v", &Port_select_points(&v, &indices, 4)?)?;
    Ok(Some(indices))
}

fn Port_copy(Port_value: &Port_object) -> Port_result<Port_object> {
    Port_value.Port_attr(c"copy")?.Port_call([])
}

unsafe fn Port_nc_slice(
    gsrfile: &Port_object,
    Port_name: &CStr,
    Port_rank: usize,
) -> Port_result<Port_object> {
    let Port_variable = gsrfile.Port_key(Port_name)?;
    let Port_all = Port_slice(None, None)?;
    if Port_rank == 1 {
        Port_variable.Port_item(&Port_all)
    } else {
        Port_variable.Port_item(&Port_tuple(&vec![&Port_all; Port_rank])?)
    }
}

fn Port_nc_scalar(gsrfile: &Port_object, Port_name: &CStr) -> Port_result<Port_object> {
    Port_copy(
        &gsrfile
            .Port_key(Port_name)?
            .Port_attr(c"getValue")?
            .Port_call([])?,
    )
}

unsafe fn _parse_abinit_structure(
    gsrfile: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let typat = Port_copy(&Port_nc_slice(gsrfile, c"atom_species", 1)?)?;
    let nc = Port_globals.Port_attr(c"nc")?;
    let atom_names = nc.Port_attr(c"chartostring")?.Port_call([&gsrfile
        .Port_key(c"atom_species_names")?
        .Port_item(&Port_from(c"builtins", c"Ellipsis")?)?])?;
    let elements = Port_list()?;
    for ia in typat.Port_iter()? {
        elements.Port_append(&atom_names.Port_item(&ia?.Port_subtract(&Port_int(1)?)?)?)?;
    }
    let pcell_angstr = Port_copy(&Port_nc_slice(gsrfile, c"primitive_vectors", 2)?)?
        .Port_true_divide(&Port_globals.Port_attr(c"Angstrom")?)?;
    Port_cartesian_atoms(
        Port_globals,
        &elements,
        &Port_nc_slice(gsrfile, c"reduced_atom_positions", 2)?,
        pcell_angstr,
    )
}

#[allow(unused_variables)] // The original rejects every velocity input.
unsafe fn _parse_abinit_velocities(
    gsrfile: &Port_object,
    _: &Port_object,
) -> Port_result<Port_object> {
    Port_from(c"builtins", c"ValueError")?.Port_raise(c"Not implemented yet")
}

unsafe fn parse_abinitrun(
    filename: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let nc = Port_globals.Port_attr(c"nc")?;
    let gsrfile = nc
        .Port_attr(c"Dataset")?
        .Port_call_kw([filename, &Port_str(c"r")?], [&Port_str(c"mode")?])?;
    let nruter = Port_named(&[
        (c"fermi", &Port_nc_scalar(&gsrfile, c"fermie")?),
        (c"name", &Port_str(c"abinit GSR file import for BT2")?),
        (c"atoms", &_parse_abinit_structure(&gsrfile, Port_globals)?),
        (c"nelect", &Port_nc_scalar(&gsrfile, c"nelect")?),
        (
            c"kpoints",
            &Port_copy(&Port_nc_slice(
                &gsrfile,
                c"reduced_coordinates_of_kpoints",
                2,
            )?)?,
        ),
        (
            c"E",
            &Port_copy(&Port_nc_slice(&gsrfile, c"eigenvalues", 3)?)?,
        ),
    ])?;
    Port_close_file(&gsrfile)?;

    // The original leaves the 1WF call disabled. Matching is unreachable
    // and unverified through ABINIT, even for a successfully read GSR.
    let res = Port_none();
    let _ = Port_select_velocities(&nruter, &res, Port_globals)?;
    Ok(nruter)
}

struct Port_AIMS<'a> {
    Port_instance: &'a Port_object,
    Port_globals: &'a Port_object,
}

impl Port_AIMS<'_> {
    fn Port_parameter(&self, Port_name: &CStr) -> Port_result<Port_object> {
        self.Port_instance
            .Port_attr(c"parameters")?
            .Port_key(Port_name)
    }

    unsafe fn Port_float_array(&self, content: &Port_object) -> Port_result<Port_object> {
        let np = self.Port_globals.Port_attr(c"np")?;
        let float = self.Port_globals.Port_global(c"float")?;
        Port_typed_array(&np, content, &float)
    }

    unsafe fn Port_to_Ha(&self, Port_value: &Port_object) -> Port_result<Port_object> {
        let eV = self.Port_globals.Port_global(c"eV")?;
        Port_value.Port_multiply(&eV)
    }

    unsafe fn Port_read_content(
        &self,
        filename: &Port_object,
        Port_body: impl FnOnce(Port_object) -> Port_result<()>,
    ) -> Port_result<()> {
        let Port_builtins = Port_import(c"builtins")?;
        let Port_context =
            Port_input::Port_file(filename, self.Port_globals, &Port_builtins, false)?;
        Port_with(&Port_context, core::convert::identity, |file| {
            Port_body(Port_file_lines(file)?)
        })
    }

    unsafe fn __init__(&self, directory: &Port_object) -> Port_result<Port_object> {
        let Port_instance = self.Port_instance;
        let outputfile = Port_instance
            .Port_attr(c"_get_AIMS_output")?
            .Port_call([directory])?;
        let parameters = Port_instance
            .Port_attr(c"read_AIMS_output")?
            .Port_call([&outputfile])?;
        Port_instance.Port_set_attr(c"parameters", &parameters)?;
        let Port_read = |Port_method: &CStr, Port_name: &CStr| {
            let Port_reader = Port_instance.Port_attr(Port_method)?;
            let os = self.Port_globals.Port_attr(c"os")?;
            let filename = os
                .Port_attr(c"path")?
                .Port_join(directory, &Port_str(Port_name)?)?;
            Port_reader.Port_call([&filename])
        };
        Port_instance.Port_set_attr(
            c"atoms",
            &Port_read(c"read_AIMS_struct", PORT_AIMS_GEOMETRY)?,
        )?;
        Port_instance.Port_set_attr(
            c"kpoints",
            &Port_read(c"read_AIMS_kpoints", PORT_AIMS_EIGENVALUES)?,
        )?;
        let [fermi_level, dosweight, eigenvalues] =
            Port_read(c"read_AIMS_energies", PORT_AIMS_EIGENVALUES)?.Port_unpack::<3>()?;
        Port_instance.Port_set_attr(c"fermi_level", &fermi_level)?;
        Port_instance.Port_set_attr(c"dosweight", &dosweight)?;
        Port_instance.Port_set_attr(c"eigenvalues", &eigenvalues)?;

        let toreduce = Port_bool(true)?;
        if toreduce.Port_truth()? {
            let logging = self.Port_globals.Port_attr(c"logging")?;
            let Port_log_count = |Port_template: &CStr| -> Port_result<()> {
                logging.Port_attr(c"info")?.Port_call([&Port_message(
                    Port_template,
                    [&Port_int(
                        Port_instance.Port_attr(c"kpoints")?.Port_len()? as _
                    )?],
                )?])?;
                Ok(())
            };
            Port_log_count(c"Reducing {} kpoints...")?;
            let subset = Port_iksubset(self.Port_globals, || {
                Ok([
                    Port_instance.Port_attr(c"atoms")?,
                    Port_none(),
                    Port_instance.Port_attr(c"kpoints")?,
                ])
            })?;
            if self
                .Port_parameter(c"spin")?
                .Port_compare(Py_EQ, &Port_str(c"collinear")?)?
            {
                logging.Port_attr(c"warning")?.Port_call([&Port_str(
                    c"Post-SCF magnetic moments are not printed to the outputfile.\n                Symmetry reduction is performed without taking these into account.\n                Hence, results might be wrong.",
                )?])?;
            }
            let np = self.Port_globals.Port_attr(c"np")?;
            for (Port_name, Port_rank) in [(c"kpoints", 2), (c"eigenvalues", 3)] {
                let Port_values = Port_instance.Port_attr(Port_name)?;
                let Port_reduced = Port_contiguous_subset(&np, &Port_values, &subset, Port_rank)?;
                Port_instance.Port_set_attr(Port_name, &Port_reduced)?;
            }
            Port_log_count(c"Reduced to {} kpoints.")?;
        }
        Ok(Port_none())
    }

    unsafe fn read_AIMS_struct(&self, filename: &Port_object) -> Port_result<Port_object> {
        let ase = self.Port_globals.Port_attr(c"ase")?;
        ase.Port_attr(c"io")?
            .Port_attr(c"read")?
            .Port_call([filename])
    }

    unsafe fn read_AIMS_kpoints(&self, filename: &Port_object) -> Port_result<Port_object> {
        let mut content = None;
        self.Port_read_content(filename, |Port_lines| {
            content = Some(Port_lines);
            Ok(())
        })?;
        let mut kpoints = Port_list()?;
        let Port_tail = Port_slice(Some(&Port_int(-3)?), None)?;
        for line in Port_local(content, c"content")?.Port_iter()? {
            let line = line?;
            if line.Port_contains(c"k-point in recip. lattice units:")? {
                kpoints.Port_append(&Port_fields(&line)?.Port_item(&Port_tail)?)?;
            }
        }
        kpoints = self.Port_float_array(&kpoints)?;
        let range = self.Port_globals.Port_global(c"range")?;
        let Port_half = Port_float(0.5)?;
        let Port_one = Port_int(1)?;
        for row in Port_range(&range, &kpoints.Port_attr(c"shape")?.Port_index(0)?)? {
            let row = row?;
            // Only one subtraction, even for coordinates greater than 1.5.
            for Port_axis in 0..3 {
                let Port_key = Port_int(Port_axis)?;
                if kpoints
                    .Port_item(&row)?
                    .Port_item(&Port_key)?
                    .Port_compare(Py_GT, &Port_half)?
                {
                    let Port_row = kpoints.Port_item(&row)?;
                    let Port_value = Port_row.Port_item(&Port_key)?.Port_isubtract(&Port_one)?;
                    Port_row.Port_set(&Port_key, &Port_value)?;
                }
            }
        }
        let Port_count = Port_int(kpoints.Port_len()? as _)?;
        self.Port_instance
            .Port_attr(c"parameters")?
            .Port_set_key(c"nkpoints", &Port_count)?;
        Ok(kpoints)
    }

    unsafe fn Port_groups(
        &self,
        groupby: &Port_object,
        content: &Port_object,
    ) -> Port_result<Port_object> {
        let (_, Port_def) = Port_method_def!(
            c"<lambda>",
            Port_empty,
            core::ptr::null(),
            Port_unary,
            c"O:<lambda>".as_ptr(),
            c"x",
            |x, _| x.Port_rich_compare(Py_EQ, &Port_list()?),
        );
        let Port_empty = self.Port_globals.Port_function(Port_def)?;
        let Port_groups = Port_list()?;
        let list = self.Port_globals.Port_global(c"list")?;
        for Port_pair in groupby.Port_call([content, &Port_empty])?.Port_iter()? {
            let [k, group] = Port_pair?.Port_unpack::<2>()?;
            if !k.Port_truth()? {
                Port_groups.Port_append(&list.Port_call([&group])?)?;
            }
        }
        Ok(Port_groups)
    }

    unsafe fn read_AIMS_energies(&self, filename: &Port_object) -> Port_result<Port_object> {
        let groupby = Port_from(c"itertools", c"groupby")?;
        let nspins = if self.Port_parameter(c"spin")?.Port_is_none() {
            1
        } else {
            2
        };
        let Port_soc = || self.Port_parameter(c"SOC")?.Port_truth();
        let dosweight = Port_dosweight(!Port_soc()? && nspins == 1)?;
        let Port_split = || -> Port_result<bool> { Ok(!Port_soc()? && nspins == 2) };
        let Port_builtins = Port_import(c"builtins")?;
        let mut content = None;
        let mut spinup = None;
        let mut spindown = None;
        self.Port_read_content(filename, |Port_lines| {
            let Port_rows = Port_list()?;
            for line in Port_lines.Port_iter()? {
                let line = line?;
                if !line.Port_contains(c"k-point")?
                    && !line.Port_contains(c"#")?
                    && !line.Port_contains(c"occupation number (dn), eigenvalue (dn)")?
                {
                    Port_rows
                        .Port_append(&Port_fields(&line.Port_attr(c"strip")?.Port_call([])?)?)?;
                }
            }
            let Port_rows = content.insert(Port_rows);
            let Port_groups = self.Port_groups(&groupby, Port_rows)?;
            let content = content.insert(Port_groups);
            let Port_column = |Port_index| {
                let Port_values = self.Port_float_array(content)?;
                let Port_all = Port_slice(None, None)?;
                let Port_key = Port_tuple(&[&Port_all, &Port_all, &Port_int(Port_index)?])?;
                self.Port_to_Ha(&Port_values.Port_item(&Port_key)?)
            };
            if Port_split()? {
                spinup = Some(Port_column(2)?);
                spindown = Some(Port_column(4)?);
            } else {
                *content = Port_column(2)?;
            }
            Ok(())
        })?;

        let Port_up = || Port_local(spinup.as_ref(), c"spinup");
        let Port_down = || Port_local(spindown.as_ref(), c"spindown");
        let Port_content = || Port_local(content.as_ref(), c"content");
        let Port_shape = |Port_values: &Port_object, Port_axis| {
            Port_values.Port_attr(c"shape")?.Port_index(Port_axis)
        };
        let (nbands, nks) = if Port_split()? {
            let nbands = Port_shape(Port_up()?, 1)?;
            let nks = Port_shape(Port_up()?, 0)?;
            let nbands2 = Port_shape(Port_down()?, 1)?;
            if Port_builtins.Port_attr(c"__debug__")?.Port_truth()?
                && !nbands.Port_compare(Py_EQ, &nbands2)?
            {
                return Port_builtins
                    .Port_attr(c"AssertionError")?
                    .Port_raise(c"Number of spin-up and spin-down bands is not the same.");
            }
            (nbands, nks)
        } else {
            let int = Port_builtin(self.Port_globals, &Port_builtins, c"int")?;
            let nbands = int.Port_call([&Port_shape(Port_content()?, 1)?])?;
            let nks = Port_shape(Port_content()?, 0)?;
            (nbands, nks)
        };
        let np = self.Port_globals.Port_attr(c"np")?;
        let ebands = np.Port_attr(c"empty")?.Port_call([&Port_tuple(&[
            &Port_int(nspins)?,
            &nks,
            &nbands,
        ])?])?;
        let Port_all = Port_slice(None, None)?;
        let Port_assign = |Port_spin, Port_values: &Port_object| {
            ebands.Port_set(
                &Port_tuple(&[&Port_int(Port_spin)?, &Port_all, &Port_all])?,
                Port_values,
            )
        };
        if Port_split()? {
            Port_assign(0, Port_up()?)?;
            Port_assign(1, Port_down()?)?;
        } else {
            // With SOC and two spins the original leaves ebands[1] untouched.
            Port_assign(0, Port_content()?)?;
        }
        Port_tuple(&[&self.Port_parameter(c"fermi_level")?, &dosweight, &ebands])
    }

    unsafe fn read_AIMS_output(&self, outputfile: &Port_object) -> Port_result<Port_object> {
        let parameters = Port_named(&[(c"SOC", &Port_bool(false)?), (c"spin", &Port_none())])?;
        let Port_builtins = Port_import(c"builtins")?;
        let float = Port_builtin(self.Port_globals, &Port_builtins, c"float")?;
        let int = Port_builtin(self.Port_globals, &Port_builtins, c"int")?;
        let mut up_fermi_level = None;
        self.Port_read_content(outputfile, |Port_lines| {
            for line in Port_lines.Port_iter()? {
                let line = line?;
                if line.Port_contains(c"include_spin_orbit")? {
                    parameters.Port_set_key(c"SOC", &Port_bool(true)?)?;
                }
                if line.Port_contains(c"spin")? & line.Port_contains(c"collinear")? {
                    parameters.Port_set_key(c"spin", &Port_str(c"collinear")?)?;
                }
                if line.Port_contains(c"Chemical potential")?
                    && !parameters.Port_key(c"spin")?.Port_is_none()
                {
                    if line.Port_contains(c"spin up")? {
                        up_fermi_level = Some(Port_number(&line, &float, -2)?);
                    } else if line.Port_contains(c"spin dn")? {
                        let down_fermi_level = Port_number(&line, &float, -2)?;
                        let max = Port_builtin(self.Port_globals, &Port_builtins, c"max")?;
                        let Port_pair = Port_list()?;
                        Port_pair
                            .Port_append(Port_local(up_fermi_level.as_ref(), c"up_fermi_level")?)?;
                        Port_pair.Port_append(&down_fermi_level)?;
                        parameters.Port_set_key(c"fermi_level", &max.Port_call([&Port_pair])?)?;
                    }
                }
                if line.Port_contains(c"Chemical potential (Fermi level)")? {
                    let fermi_level = line
                        .Port_attr(c"replace")?
                        .Port_call([&Port_str(c"eV")?, &Port_str(c"")?])?;
                    parameters
                        .Port_set_key(c"fermi_level", &Port_number(&fermi_level, &float, -1)?)?;
                }
                for (Port_marker, Port_name, Port_convert, Port_column) in [
                    (c"Chemical potential is", c"fermi_level", &float, -2),
                    (
                        c"number of electrons (from input files)",
                        c"nelectrons",
                        &float,
                        -1,
                    ),
                    (c"Number of k-points", c"k_points", &int, -1),
                ] {
                    if line.Port_contains(Port_marker)? {
                        parameters.Port_set_key(
                            Port_name,
                            &Port_number(&line, Port_convert, Port_column)?,
                        )?;
                    }
                }
            }
            Ok(())
        })?;
        let fermi_level = self.Port_to_Ha(&parameters.Port_key(c"fermi_level")?)?;
        parameters.Port_set_key(c"fermi_level", &fermi_level)?;
        Ok(parameters)
    }
}

// Read the final ten LF-delimited lines as bytes, then decode the selected
// output as a text stream. Filenames never pass through a shell.
unsafe fn Port_aims_tail(filename: &Port_object) -> Port_result<Port_object> {
    let mut check = Port_str(c"")?;
    let io = Port_import(c"io")?;
    Port_except(
        || {
            let Port_source = io
                .Port_attr(c"open")?
                .Port_call([filename, &Port_str(c"rb")?])?;
            Port_with(&Port_source, core::convert::identity, |file| {
                let Port_tail =
                    Port_from(c"collections", c"deque")?.Port_call([file, &Port_int(10)?])?;
                let Port_bytes = Port_from(c"builtins", c"bytes")?
                    .Port_call([])?
                    .Port_attr(c"join")?
                    .Port_call([&Port_tail])?;
                let Port_buffer = io.Port_attr(c"BytesIO")?.Port_call([&Port_bytes])?;
                check = io
                    .Port_attr(c"TextIOWrapper")?
                    .Port_call([&Port_buffer])?
                    .Port_attr(c"read")?
                    .Port_call([])?;
                Ok(())
            })
        },
        &Port_from(c"builtins", c"OSError")?,
        // A failed tail command yielded no stdout for the original search.
        |_| Ok(()),
    )?;
    Ok(check)
}

impl Port_AIMS<'_> {
    unsafe fn _get_AIMS_output(&self, dirname: &Port_object) -> Port_result<Port_object> {
        let mut Port_output = Port_none();
        Port_dir_context(self.Port_globals, dirname, |os| {
            let filenames = Port_sorted_files(self.Port_globals, os, c".out")?;
            if !filenames.Port_truth()? {
                return Ok(());
            }
            let Port_join =
                |outfile: &Port_object| os.Port_attr(c"path")?.Port_join(dirname, outfile);
            if filenames.Port_len()? == 1 {
                Port_output = Port_join(&filenames.Port_index(0)?)?;
                return Ok(());
            }
            let logging = self.Port_globals.Port_attr(c"logging")?;
            logging.Port_attr(c"warning")?.Port_call([&Port_str(
                c"There is more than one .out file in the directory - looking for 'Have a nice day.' in outputfiles.",
            )?])?;
            for outfile in filenames.Port_iter()? {
                let outfile = outfile?;
                let check = Port_aims_tail(&Port_join(&outfile)?)?;
                if check.Port_contains(c"Have a nice day")? {
                    Port_output = Port_join(&outfile)?;
                    return Ok(());
                }
            }
            // LoaderError is normally absent from this module's globals.
            let LoaderError = self.Port_globals.Port_global(c"LoaderError")?;
            LoaderError.Port_raise(c"Could not find outputfile.")
        })?;
        Ok(Port_output)
    }
}

macro_rules! Port_aims_method {
    ($Port_name:literal, $Port_method:ident, $Port_format:literal, $Port_arg:literal, [$($Port_default:ident),*]) => {
        Port_method_def!(
            $Port_name,
            Port_entry,
            core::ptr::null(),
            Port_method_call,
            |Port_globals, Port_args, Port_kwargs| {
                let [Port_instance, Port_value] = Port_args.Port_parameters(
                    Port_kwargs,
                    $Port_format,
                    [c"self", $Port_arg],
                    &[$(&Port_str($Port_default)?),*],
                )?;
                let Port_reader = Port_AIMS { Port_instance: &Port_instance, Port_globals };
                Port_reader.$Port_method(&Port_value)
            },
        )
    };
}

unsafe fn AIMSReader(Port_globals: &Port_object) -> Port_result<Port_object> {
    Port_class(
        Port_globals,
        c"AIMSReader",
        c"Reader for AIMS calculations.",
        &[],
        &[
            Port_aims_method!(c"__init__", __init__, c"OO:__init__", c"directory", []),
            Port_aims_method!(
                c"read_AIMS_struct",
                read_AIMS_struct,
                c"O|O:read_AIMS_struct",
                c"filename",
                [PORT_AIMS_GEOMETRY]
            ),
            Port_aims_method!(
                c"read_AIMS_kpoints",
                read_AIMS_kpoints,
                c"O|O:read_AIMS_kpoints",
                c"filename",
                [PORT_AIMS_EIGENVALUES]
            ),
            Port_aims_method!(
                c"read_AIMS_energies",
                read_AIMS_energies,
                c"O|O:read_AIMS_energies",
                c"filename",
                [PORT_AIMS_EIGENVALUES]
            ),
            Port_aims_method!(
                c"read_AIMS_output",
                read_AIMS_output,
                c"OO:read_AIMS_output",
                c"outputfile",
                []
            ),
            Port_aims_method!(
                c"_get_AIMS_output",
                _get_AIMS_output,
                c"OO:_get_AIMS_output",
                c"dirname",
                []
            ),
        ],
    )
}

unsafe fn parse_aims(
    directory: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let logging = Port_globals.Port_attr(c"logging")?;
    logging
        .Port_attr(c"info")?
        .Port_call([&Port_str(c"Parsing AIMS ...")?])?;
    Port_globals
        .Port_attr(c"AIMSReader")?
        .Port_call([directory])
}

unsafe fn _unpack_ESPRESSO_element(
    ESPRESSO_element_name: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let ValueError = Port_from(c"builtins", c"ValueError")?;
    if ESPRESSO_element_name.Port_len()? > 3 {
        return ValueError.Port_raise_value(&Port_message(
            c"Quantum ESPRESSO element name {} is too long",
            [ESPRESSO_element_name],
        )?);
    }
    let Port_known = |Port_symbol: &Port_object| {
        Port_globals
            .Port_attr(c"ase")?
            .Port_attr(c"data")?
            .Port_attr(c"chemical_symbols")?
            .Port_has(Port_symbol)
    };
    let Port_separated =
        ESPRESSO_element_name.Port_contains(c"_")? || ESPRESSO_element_name.Port_contains(c"-")?;
    let (element_name, suffix) = if Port_separated {
        let Port_separator = Port_str(c"_")?;
        let fields = ESPRESSO_element_name
            .Port_attr(c"replace")?
            .Port_call([&Port_str(c"-")?, &Port_separator])?
            .Port_attr(c"split")?
            .Port_call([&Port_separator])?;
        if fields.Port_len()? != 2 {
            // The original evaluates this f-string without raising it.
            Port_message(
                c"invalid Quantum ESPRESSO element name {}",
                [ESPRESSO_element_name],
            )?;
        }
        let element_name = _normalize_element_case(&fields.Port_index(0)?, Port_globals)?;
        let suffix = fields.Port_index(1)?;
        if !Port_known(&element_name)? {
            let Port_template =
                c"Quantum ESPRESSO element name {} references the invalid chemical element \"{}\"";
            let Port_error = Port_message(Port_template, [ESPRESSO_element_name, &element_name])?;
            return ValueError.Port_raise_value(&Port_error);
        }
        (element_name, suffix)
    } else {
        let normalized_name = _normalize_element_case(ESPRESSO_element_name, Port_globals)?;
        let mut Port_match = None;
        for i in (1..=normalized_name.Port_len()?).rev() {
            let substring =
                normalized_name.Port_item(&Port_slice(None, Some(&Port_int(i as _)?))?)?;
            if Port_known(&substring)? {
                Port_match = Some(substring);
                break;
            }
        }
        let Some(substring) = Port_match else {
            // The original adjacent string literals join without a space.
            let Port_template =
                c"no valid chemical symbol could be found in theQuantum ESPRESSO element name {}";
            return ValueError
                .Port_raise_value(&Port_message(Port_template, [ESPRESSO_element_name])?);
        };
        let element_name = substring;
        let suffix = ESPRESSO_element_name.Port_item(&Port_slice(
            Some(&Port_int(element_name.Port_len()? as _)?),
            None,
        )?)?;
        (element_name, suffix)
    };
    if suffix.Port_len()? > 1 {
        return ValueError.Port_raise_value(&Port_message(
            c"Quantum ESPRESSO element name {} contains too long a suffix",
            [ESPRESSO_element_name],
        )?);
    }
    Port_tuple(&[&element_name, &suffix])
}

unsafe fn _parse_ESPRESSO_title(
    xml_tree: &Port_object,
    _: &Port_object,
) -> Port_result<Port_object> {
    let nruter = xml_tree.Port_xml_text(c"./input/control_variables/title")?;
    if nruter.Port_is_none() {
        Port_str(c"")
    } else {
        Ok(nruter)
    }
}

unsafe fn Port_xml_vector(
    line: &Port_object,
    Port_globals: &Port_object,
    Port_length: bool,
) -> Port_result<Port_object> {
    let np = Port_globals.Port_attr(c"np")?;
    let Port_vector = np
        .Port_attr(c"array")?
        .Port_call([&line.Port_xml_values(&Port_globals.Port_attr(c"Port_xml_cast")?)?])?;
    if Port_length {
        Port_vector.Port_true_divide(&Port_globals.Port_attr(c"Angstrom")?)
    } else {
        Ok(Port_vector)
    }
}

unsafe fn Port_fill_xml_lattice(
    nruter: &Port_object,
    Port_vectors: &Port_object,
    Port_reciprocal: bool,
    Port_read: impl Fn(&Port_object) -> Port_result<Port_object>,
) -> Port_result<()> {
    let Port_all = Port_slice(None, None)?;
    for Port_pair in Port_enumerate(Port_vectors)? {
        let (i, line) = Port_pair?;
        let Port_vector = Port_read(&line)?;
        let Port_key = if Port_reciprocal {
            [&Port_all, &i]
        } else {
            [&i, &Port_all]
        };
        nruter.Port_set(&Port_tuple(&Port_key)?, &Port_vector)?;
    }
    Ok(())
}

unsafe fn Port_ESPRESSO_lattice(
    Port_vectors: &Port_object,
    Port_globals: &Port_object,
    Port_reciprocal: bool,
) -> Port_result<Port_object> {
    let nruter = Port_empty_cell(&Port_globals.Port_attr(c"np")?)?;
    Port_fill_xml_lattice(&nruter, Port_vectors, Port_reciprocal, |line| {
        Port_xml_vector(line, Port_globals, !Port_reciprocal)
    })?;
    Ok(nruter)
}

unsafe fn _parse_ESPRESSO_rlattvec(
    xml_tree: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let xml_rlattvec = xml_tree.Port_xml_find(c"./output/basis_set/reciprocal_lattice")?;
    Port_ESPRESSO_lattice(&xml_rlattvec, Port_globals, true)
}

unsafe fn _parse_ESPRESSO_structure(
    xml_tree: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let xml_structure = xml_tree.Port_xml_find(c"./input/atomic_structure")?;
    let xml_cell = xml_structure.Port_xml_find(c"./cell")?;
    let lattvec = Port_ESPRESSO_lattice(&xml_cell, Port_globals, false)?;
    let xml_positions = xml_structure.Port_xml_find(c"./atomic_positions")?;
    let extended_elements = Port_list()?;
    let elements = Port_list()?;
    let positions = Port_list()?;
    let tags = Port_list()?;
    for line in xml_positions.Port_iter()? {
        let line = line?;
        let element =
            _unpack_ESPRESSO_element(&line.Port_attr(c"attrib")?.Port_key(c"name")?, Port_globals)?;
        elements.Port_append(&element.Port_index(0)?)?;
        if !extended_elements.Port_has(&element)? {
            extended_elements.Port_append(&element)?;
        }
        tags.Port_append(
            &extended_elements
                .Port_attr(c"index")?
                .Port_call([&element])?,
        )?;
        positions.Port_append(&Port_xml_vector(&line, Port_globals, true)?)?;
    }
    Port_atoms(
        Port_globals,
        &elements,
        positions,
        lattvec,
        Port_positions::Port_angstrom,
        Some(&tags),
    )
}

unsafe fn _parse_ESPRESSO_bands(
    xml_tree: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let rlattvec = _parse_ESPRESSO_rlattvec(xml_tree, Port_globals)?;
    let xml_bands = xml_tree.Port_xml_find(c"./output/band_structure")?;
    let xml_fermi = xml_bands.Port_xml_find(c"./fermi_energy")?;
    let Port_builtins = Port_import(c"builtins")?;
    let float = Port_builtin(Port_globals, &Port_builtins, c"float")?;
    let Port_energy = |Port_path: &CStr| xml_bands.Port_xml_number(Port_path, &float);
    let fermi = if xml_fermi.Port_is_none() {
        let xml_lul = Port_energy(c"./lowestUnoccupiedLevel")?;
        let xml_hol = Port_energy(c"./highestOccupiedLevel")?;
        Port_float(0.5)?.Port_multiply(&xml_lul.Port_add(&xml_hol)?)?
    } else {
        float.Port_call([&xml_fermi.Port_attr(c"text")?])?
    };
    let int = Port_builtin(Port_globals, &Port_builtins, c"int")?;
    let round = Port_builtin(Port_globals, &Port_builtins, c"round")?;
    let nelect = int.Port_call([&round.Port_call([&Port_energy(c"./nelec")?])?])?;
    let nruter = Port_named(&[(c"nelect", &nelect), (c"fermi", &fermi)])?;
    let Port_flag = |Port_path: &CStr| {
        xml_bands
            .Port_xml_text(Port_path)?
            .Port_compare(Py_EQ, &Port_str(c"true")?)
    };
    let non_collinear = Port_flag(c"./noncolin")?;
    if non_collinear {
        return Port_builtins
            .Port_attr(c"ValueError")?
            .Port_raise(c"non-collinear ESPRESSO calculations are not supported yet");
    }
    let spin_polarized = Port_flag(c"./lsda")?;
    let n_spin = if spin_polarized {
        let nbands_up = xml_bands.Port_xml_number(c"./nbnd_up", &int)?;
        let nbands_down = xml_bands.Port_xml_number(c"./nbnd_dw", &int)?;
        if nbands_up.Port_compare(Py_NE, &nbands_down)? {
            return Port_builtins.Port_attr(c"ValueError")?.Port_raise(
                c"ESPRESSO runs with different number of up and down bands are not supported",
            );
        }
        Port_int(2)?
    } else {
        Port_int(1)?
    };
    let xml_kpoints = xml_bands.Port_xml_find(c"./starting_k_points")?;
    let xml_mp = xml_kpoints.Port_xml_find(c"./monkhorst_pack")?;
    if xml_mp.Port_is_none() {
        return Port_builtins
            .Port_attr(c"ValueError")?
            .Port_raise(c"this ESPRESSO calculation does not use a Monkhorst-Pack grid");
    }

    let kpoints = Port_list()?;
    let bands = Port_list()?;
    let np = Port_globals.Port_attr(c"np")?;
    let cast = Port_globals.Port_attr(c"Port_xml_cast")?;
    for xml_kpoint in xml_bands
        .Port_attr(c"iter")?
        .Port_call([&Port_str(c"ks_energies")?])?
        .Port_iter()?
    {
        let xml_kpoint = xml_kpoint?;
        let Port_values =
            |Port_path: &CStr| xml_kpoint.Port_xml_find(Port_path)?.Port_xml_values(&cast);
        kpoints.Port_append(
            &np.Port_attr(c"linalg")?
                .Port_attr(c"solve")?
                .Port_call([&rlattvec, &Port_values(c"k_point")?])?,
        )?;
        bands.Port_append(&Port_values(c"eigenvalues")?)?;
    }
    nruter.Port_set_key(c"kpoints", &Port_array(&np, &kpoints)?)?;
    let Port_points = nruter.Port_key(c"kpoints")?;
    let Port_round = np
        .Port_attr(c"round")?
        .Port_call([&nruter.Port_key(c"kpoints")?])?;
    nruter.Port_set_key(c"kpoints", &Port_points.Port_isubtract(&Port_round)?)?;
    nruter.Port_set_key(c"E", &Port_array(&np, &bands)?)?;
    // The original reshape leaves the k-point axis first.
    let E = nruter.Port_key(c"E")?;
    nruter.Port_set_key(
        c"E",
        &E.Port_attr(c"reshape")?.Port_call([&Port_tuple(&[
            &E.Port_attr(c"shape")?.Port_index(0)?,
            &n_spin,
            &Port_int(-1)?,
        ])?])?,
    )?;
    if !spin_polarized {
        nruter.Port_set_key(c"magmom", &Port_none())?;
    }
    Ok(nruter)
}

unsafe fn parse_ESPRESSO_xml(
    filename: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let xml_tree = Port_xml_tree(filename, Port_globals)?;
    let nruter = Port_named(&[
        (c"title", &_parse_ESPRESSO_title(&xml_tree, Port_globals)?),
        (
            c"atoms",
            &_parse_ESPRESSO_structure(&xml_tree, Port_globals)?,
        ),
    ])?;
    let np = Port_globals.Port_attr(c"np")?;
    let Port_tags = Port_typed_array(
        &np,
        &nruter
            .Port_key(c"atoms")?
            .Port_attr(c"get_tags")?
            .Port_call([])?,
        &np.Port_attr(c"float64")?,
    )?;
    nruter.Port_set_key(c"magmom", &Port_tags.Port_add(&Port_float(1.0)?)?)?;
    nruter
        .Port_attr(c"update")?
        .Port_call([&_parse_ESPRESSO_bands(&xml_tree, Port_globals)?])?;
    let subset = Port_reciprocal_subset(&nruter, Port_globals)?;
    if Port_int(subset.Port_len()? as _)?.Port_compare(
        Py_NE,
        &nruter
            .Port_key(c"kpoints")?
            .Port_attr(c"shape")?
            .Port_index(0)?,
    )? {
        return Port_inconsistent_kpoints();
    }
    Ok(nruter)
}

const PORT_UNIFORM_TAU: &CStr = c"uniform_tau";
const PORT_SEEBECK: &CStr = c"S[V/K]";
const PORT_HALL: &CStr = c"RH[m**3/C]";

#[allow(clippy::enum_variant_names)] // Rust-only variants carry the Port_ prefix.
#[derive(Clone, Copy)]
enum Port_table<'a> {
    Port_trace(&'a Port_object),
    Port_condtens(&'a Port_object),
    Port_halltens,
}

struct Port_grid<'a> {
    Port_globals: &'a Port_object,
    data: &'a Port_object,
    Tr: &'a Port_object,
    mur: Port_object,
    N: &'a Port_object,
    nmu: Port_object,
}

struct Port_point<'a> {
    iT: &'a Port_object,
    imu: &'a Port_object,
    T: &'a Port_object,
    mu: Port_object,
    Port_key: Port_object,
    data: &'a Port_object,
    N: &'a Port_object,
}

unsafe fn Port_format(
    Port_prefix: &CStr,
    Port_column: &CStr,
    Port_columns: usize,
) -> Port_result<Port_object> {
    let Port_fields = Port_list()?;
    Port_fields.Port_append(&Port_str(Port_column)?)?;
    let Port_tail = Port_int((Port_columns - 2) as _)?.Port_multiply(&Port_fields)?;
    Port_str(Port_prefix)?.Port_add(
        &Port_str(c" ")?
            .Port_attr(c"join")?
            .Port_call([&Port_tail])?,
    )
}

impl Port_table<'_> {
    unsafe fn Port_header(
        self,
        Port_globals: &Port_object,
        header: &mut [&'static CStr],
    ) -> Port_result<Port_object> {
        header[0] = c"Ef[Ry]";
        header[1] = c"T[K]";
        header[2] = c"N[e/uc]";
        let (scattering_model, Port_sigma, Port_kappae) = match self {
            Self::Port_trace(scattering_model) => {
                header[3] = c"DOS(ef)[1/(Ha*uc)]";
                header[4] = PORT_SEEBECK;
                header[6] = PORT_HALL;
                header[8] = c"cv[J/(mol*K)]";
                header[9] = c"chi[m**3/mol]";
                (scattering_model, 5, 7)
            }
            Self::Port_condtens(scattering_model) => {
                header[12] = PORT_SEEBECK;
                (scattering_model, 3, 21)
            }
            Self::Port_halltens => {
                header[3] = PORT_HALL;
                return Ok(Port_none());
            }
        };
        header[Port_sigma] = c"sigma/tau0[1/(ohm*m*s)]";
        header[Port_kappae] = c"kappae/tau0[W/(m*K*s)]";
        let mut conductivity_factor = Port_float(1.0)?;
        if scattering_model.Port_compare(Py_EQ, &Port_str(c"uniform_lambda")?)? {
            header[Port_sigma] = c"sigma/lambda0[1/(ohm*m**2)]";
            // The two original lambda headers differ by one asterisk.
            header[Port_kappae] = if matches!(self, Self::Port_trace(_)) {
                c"kappae/lambda0[W/(m**2*K)]"
            } else {
                c"kappae/lambda0[W/(m*2*K)]"
            };
            let sp = Port_globals.Port_attr(c"sp")?;
            let Port_alpha = sp.Port_attr(c"constants")?.Port_attr(c"alpha")?;
            conductivity_factor = conductivity_factor.Port_true_divide(
                &Port_alpha.Port_multiply(&sp.Port_attr(c"constants")?.Port_attr(c"c")?)?,
            )?;
        } else if scattering_model.Port_compare(Py_EQ, &Port_str(c"custom_tau")?)? {
            header[Port_sigma] = c"sigma[1/(ohm*m)]";
            header[Port_kappae] = c"kappae[W/(m*K)]";
            conductivity_factor = Port_float(1e-9)?;
        } else if scattering_model.Port_compare(Py_NE, &Port_str(PORT_UNIFORM_TAU)?)? {
            return Port_from(c"builtins", c"ValueError")?
                .Port_raise(c"unsupported scattering model");
        }
        Ok(conductivity_factor)
    }
}

impl<'a> Port_grid<'a> {
    unsafe fn Port_new(
        Port_globals: &'a Port_object,
        data: &'a Port_object,
        Tr: &'a Port_object,
        mur: &Port_object,
        N: &'a Port_object,
    ) -> Port_result<Self> {
        let nmu = mur.Port_attr(c"shape")?.Port_index(-1)?;
        let mur = if mur.Port_attr(c"ndim")?.Port_compare(Py_EQ, &Port_int(1)?)? {
            let np = Port_globals.Port_attr(c"np")?;
            np.Port_attr(c"broadcast_to")?
                .Port_call([mur, &Port_tuple(&[&Port_int(Tr.Port_len()? as _)?, &nmu])?])?
        } else {
            mur.clone()
        };
        Ok(Self {
            Port_globals,
            data,
            Tr,
            mur,
            N,
            nmu,
        })
    }

    unsafe fn Port_write(
        &self,
        filename: &Port_object,
        Port_table: Port_table<'_>,
        Port_row: impl Fn(&Port_point<'_>, &Port_object) -> Port_result<Vec<Port_object>>,
    ) -> Port_result<Port_object> {
        let Port_columns = if matches!(Port_table, Port_table::Port_trace(_)) {
            10
        } else {
            30
        };
        let headerfmt = Port_format(c"#{:>9s} {:>9s}", c"{:>25s}", Port_columns)?;
        let mut header = vec![c""; Port_columns];
        let conductivity_factor = Port_table.Port_header(self.Port_globals, &mut header)?;
        let rowfmt = Port_format(c"{:>10g} {:>9g}", c"{:>25g}", Port_columns)?;

        let Port_builtins = Port_import(c"builtins")?;
        let Port_context = Port_builtin(self.Port_globals, &Port_builtins, c"open")?
            .Port_call([filename, &Port_str(c"w")?])?;
        Port_with(&Port_context, core::convert::identity, |f| {
            let print = Port_builtin(self.Port_globals, &Port_builtins, c"print")?;
            let Port_file = Port_str(c"file")?;
            let Port_kwargs = Port_dict()?;
            let Port_print = |Port_fmt: &Port_object,
                              Port_values: Vec<Port_object>,
                              Port_strip: bool|
             -> Port_result<()> {
                let Port_args = Port_tuple(&Port_values.iter().collect::<Vec<_>>())?;
                let mut Port_text = Port_fmt
                    .Port_attr(c"format")?
                    .Port_apply(&Port_args, &Port_kwargs)?;
                if Port_strip {
                    Port_text = Port_text.Port_attr(c"strip")?.Port_call([])?;
                }
                print.Port_call_kw([&Port_text, f], [&Port_file])?;
                Ok(())
            };
            Port_print(
                &headerfmt,
                header
                    .into_iter()
                    .map(|Port_field| Port_str(Port_field))
                    .collect::<Port_result<_>>()?,
                true,
            )?;
            for imu in Port_range(&Port_builtins.Port_attr(c"range")?, &self.nmu)? {
                let imu = imu?;
                for Port_pair in Port_enumerate(self.Tr)? {
                    let (iT, T) = Port_pair?;
                    let Port_key = Port_tuple(&[&iT, &imu])?;
                    let mu = self.mur.Port_item(&Port_key)?;
                    let Port_point = Port_point {
                        iT: &iT,
                        imu: &imu,
                        T: &T,
                        mu,
                        Port_key,
                        data: self.data,
                        N: self.N,
                    };
                    Port_print(&rowfmt, Port_row(&Port_point, &conductivity_factor)?, false)?;
                }
            }
            Ok(())
        })?;
        Ok(Port_none())
    }
}

fn Port_scaled(
    Port_value: Port_object,
    Port_factor: Option<&Port_object>,
) -> Port_result<Port_object> {
    match Port_factor {
        Some(conductivity_factor) => Port_value.Port_multiply(conductivity_factor),
        None => Ok(Port_value),
    }
}

impl Port_point<'_> {
    unsafe fn Port_first(&self) -> Port_result<Vec<Port_object>> {
        Ok(vec![
            self.mu.Port_multiply(&Port_float(2.0)?)?,
            self.T.clone(),
            self.N
                .Port_item(&self.Port_key)?
                .Port_add(&self.data.Port_attr(c"nelect")?)?,
        ])
    }

    unsafe fn Port_tensors<const PORT_N: usize>(
        &self,
        Port_rank: usize,
        Port_tensors: [(&Port_object, Option<&Port_object>); PORT_N],
    ) -> Port_result<Vec<Port_object>> {
        let mut Port_values = self.Port_first()?;
        let Port_all = Port_slice(None, None)?;
        let Port_key = [self.iT, self.imu, &Port_all, &Port_all, &Port_all];
        let Port_key = Port_tuple(&Port_key[..2 + Port_rank])?;
        let Port_order = Port_str(c"order")?;
        let Port_fortran = Port_str(c"F")?;
        for (Port_source, Port_factor) in Port_tensors {
            let Port_flat = Port_source
                .Port_item(&Port_key)?
                .Port_attr(c"ravel")?
                .Port_call_kw([&Port_fortran], [&Port_order])?;
            for Port_value in Port_scaled(Port_flat, Port_factor)?.Port_iter()? {
                Port_values.push(Port_value?);
            }
        }
        Ok(Port_values)
    }
}

unsafe fn save_trace(
    [filename, data, Tr, mur, N, sdos, cv, cond, seebeck, kappa, hall, scattering_model]: [&Port_object;
        12],
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let Port_grid = Port_grid::Port_new(Port_globals, data, Tr, mur, N)?;
    let nformulas = data.Port_attr(c"get_formula_count")?.Port_call([])?;
    Port_grid.Port_write(
        filename,
        Port_table::Port_trace(scattering_model),
        |Port_point, conductivity_factor| {
            let Port_key = &Port_point.Port_key;
            let ocv = cv
                .Port_item(Port_key)?
                .Port_multiply(&Port_globals.Port_attr(c"AVOGADRO")?)?
                .Port_true_divide(&nformulas)?;
            let Port_hall = |Port_a, Port_b, Port_c| {
                hall.Port_item(&Port_tuple(&[
                    Port_point.iT,
                    Port_point.imu,
                    &Port_int(Port_a)?,
                    &Port_int(Port_b)?,
                    &Port_int(Port_c)?,
                ])?)
            };
            let Port_three = Port_float(3.0)?;
            let ohall = Port_hall(0, 1, 2)?
                .Port_add(&Port_hall(2, 0, 1)?)?
                .Port_add(&Port_hall(1, 2, 0)?)?
                .Port_true_divide(&Port_three)?;
            let Port_numerator = sdos
                .Port_item(Port_key)?
                .Port_multiply(&Port_globals.Port_attr(c"MU0")?)?
                .Port_multiply(&Port_globals.Port_attr(c"MUB")?.Port_power(&Port_int(2)?)?)?
                .Port_multiply(&Port_globals.Port_attr(c"AVOGADRO")?)?;
            let Port_volume = data
                .Port_attr(c"atoms")?
                .Port_attr(c"get_volume")?
                .Port_call([])?;
            let Meter = Port_globals.Port_attr(c"Meter")?;
            let magsus = Port_numerator
                .Port_true_divide(&Port_volume.Port_multiply(&Meter.Port_power(&Port_int(3)?)?)?)?;
            let Port_trace = |Port_source: &Port_object, Port_factor: Option<&Port_object>| {
                let Port_value = Port_source
                    .Port_item(Port_key)?
                    .Port_attr(c"trace")?
                    .Port_call([])?;
                Port_scaled(Port_value, Port_factor)?.Port_true_divide(&Port_three)
            };
            let mut Port_values = Port_point.Port_first()?;
            Port_values.extend([
                sdos.Port_item(Port_key)?,
                Port_trace(seebeck, None)?,
                Port_trace(cond, Some(conductivity_factor))?,
                ohall,
                Port_trace(kappa, Some(conductivity_factor))?,
                ocv,
                magsus,
            ]);
            Ok(Port_values)
        },
    )
}

unsafe fn save_condtens(
    [filename, data, Tr, mur, N, cond, seebeck, kappa, scattering_model]: [&Port_object; 9],
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    Port_grid::Port_new(Port_globals, data, Tr, mur, N)?.Port_write(
        filename,
        Port_table::Port_condtens(scattering_model),
        |Port_point, conductivity_factor| {
            Port_point.Port_tensors(
                2,
                [
                    (cond, Some(conductivity_factor)),
                    (seebeck, None),
                    (kappa, Some(conductivity_factor)),
                ],
            )
        },
    )
}

unsafe fn save_halltens(
    [filename, data, Tr, mur, N, hall]: [&Port_object; 6],
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    Port_grid::Port_new(Port_globals, data, Tr, mur, N)?.Port_write(
        filename,
        Port_table::Port_halltens,
        |Port_point, _| Port_point.Port_tensors(3, [(hall, None)]),
    )
}

macro_rules! Port_io_method {
    ($Port_function:ident, $Port_call:ident, $($Port_arg:expr,)+) => {{
        Port_trampoline!(Port_entry, $Port_call, $($Port_arg,)+);
        PyMethodDef::Port_keywords(
            concat!(stringify!($Port_function), "\0").as_ptr().cast(),
            Port_entry,
        )
    }};
}

macro_rules! Port_read_method {
    ($Port_function:ident, $Port_keyword:expr) => {
        Port_io_method!(
            $Port_function,
            Port_unary,
            Port_unary_format!($Port_function),
            $Port_keyword,
            $Port_function,
        )
    };
    ($Port_function:ident, $Port_keyword:expr, $Port_second:expr) => {
        Port_io_method!(
            $Port_function,
            Port_arguments,
            concat!("OO:", stringify!($Port_function), "\0")
                .as_ptr()
                .cast(),
            [$Port_keyword, $Port_second],
            |[filename, Port_arg], Port_globals| $Port_function(filename, Port_arg, Port_globals),
        )
    };
}

macro_rules! Port_save_method {
    ($Port_function:ident, $Port_format:literal, [$($Port_field:literal),+], [$($Port_default:ident),*]) => {
        Port_io_method!(
            $Port_function,
            Port_method_call,
            |Port_globals, Port_args, Port_kwargs| {
                let Port_values = Port_args.Port_parameters(
                    Port_kwargs,
                    $Port_format,
                    [c"filename", c"data", c"Tr", c"mur", c"N", $($Port_field),+],
                    &[$(&Port_str($Port_default)?),*],
                )?;
                $Port_function(Port_values.each_ref(), Port_globals)
            },
        )
    };
}

static mut PORT_METHODS: [PyMethodDef; 42] = [
    Port_read_method!(_normalize_element_case, c"mixed"),
    Port_read_method!(read_GENE_eneandmat, c"filename"),
    Port_read_method!(read_GENE_struct, c"filename"),
    Port_read_method!(read_OpenMX_eneandmat, c"filename"),
    Port_read_method!(read_OpenMX_struct, c"filename"),
    Port_read_method!(read_CASTEP_bands, c"filename"),
    Port_read_method!(read_CASTEP_output, c"filename"),
    Port_read_method!(read_GPAW, c"filename"),
    Port_read_method!(W2Kmommat, c"filename", c"kpoints"),
    Port_read_method!(W2Kene, c"filename", c"conv"),
    Port_read_method!(W2Kfermi, c"filename"),
    Port_io_method!(
        _parse_xml_array,
        Port_method_call,
        |Port_globals, Port_args, Port_kwargs| {
            let [line, cast] = Port_args.Port_parameters(
                Port_kwargs,
                c"O|O:_parse_xml_array",
                [c"line", c"cast"],
                &[&Port_globals.Port_attr(c"Port_xml_cast")?],
            )?;
            _parse_xml_array(&line, &cast)
        },
    ),
    Port_read_method!(_detect_vasp_broken_interpolation, c"xml_tree"),
    Port_read_method!(_detect_vasp_interpolated_velocities, c"xml_tree"),
    Port_read_method!(_parse_vasp_name, c"xml_tree"),
    Port_read_method!(_parse_vasp_fermi, c"xml_tree"),
    Port_read_method!(_parse_vasp_magmom, c"xml_tree"),
    Port_read_method!(_parse_vasp_nelect, c"xml_tree"),
    Port_read_method!(_parse_vasp_kinter, c"xml_tree"),
    Port_read_method!(_parse_vasp_lvel, c"xml_tree"),
    Port_read_method!(_parse_vasp_structure, c"xml_tree"),
    Port_read_method!(_get_vasp_kpoints_path, c"xml_tree"),
    Port_read_method!(_get_vasp_energies_path, c"xml_tree"),
    Port_read_method!(_get_vasp_velocities_path, c"xml_tree"),
    Port_read_method!(_parse_vasp_ikpoints, c"xml_tree"),
    Port_read_method!(_parse_vasp_eigenvalues, c"xml_tree"),
    Port_read_method!(_parse_vasp_velocities, c"xml_tree"),
    Port_read_method!(parse_vasprunxml, c"filename"),
    Port_read_method!(_parse_abinit_structure, c"gsrfile"),
    Port_read_method!(_parse_abinit_velocities, c"gsrfile"),
    Port_read_method!(parse_abinitrun, c"filename"),
    Port_read_method!(parse_aims, c"directory"),
    Port_read_method!(_unpack_ESPRESSO_element, c"ESPRESSO_element_name"),
    Port_read_method!(_parse_ESPRESSO_title, c"xml_tree"),
    Port_read_method!(_parse_ESPRESSO_rlattvec, c"xml_tree"),
    Port_read_method!(_parse_ESPRESSO_structure, c"xml_tree"),
    Port_read_method!(_parse_ESPRESSO_bands, c"xml_tree"),
    Port_read_method!(parse_ESPRESSO_xml, c"filename"),
    Port_save_method!(
        save_trace,
        c"OOOOOOOOOOO|O:save_trace",
        [
            c"sdos",
            c"cv",
            c"cond",
            c"seebeck",
            c"kappa",
            c"hall",
            c"scattering_model"
        ],
        [PORT_UNIFORM_TAU]
    ),
    Port_save_method!(
        save_condtens,
        c"OOOOOOOO|O:save_condtens",
        [c"cond", c"seebeck", c"kappa", c"scattering_model"],
        [PORT_UNIFORM_TAU]
    ),
    Port_save_method!(save_halltens, c"OOOOOO:save_halltens", [c"hall"], []),
    PyMethodDef::PORT_END,
];

static mut PORT_MODULE: PyModuleDef = PyModuleDef::Port_new(
    c"io_forOpenMXloader",
    core::ptr::addr_of_mut!(PORT_METHODS).cast(),
);

unsafe fn Port_init() -> Port_result<Port_object> {
    let Port_globals = Port_module(core::ptr::addr_of_mut!(PORT_MODULE))?;
    for Port_name in [c"glob", c"logging", c"os"] {
        Port_globals.Port_bind(Port_name, Port_import(Port_name)?)?;
    }
    Port_globals.Port_bind(c"et", Port_import(c"xml.etree.ElementTree")?)?;
    Port_globals.Port_bind(c"ase", Port_import(c"ase")?)?;
    Port_import(c"ase.data")?;
    Port_globals.Port_bind(c"nc", Port_import(c"netCDF4")?)?;
    Port_globals.Port_bind(c"np", Port_import(c"numpy")?)?;
    Port_import(c"numpy.linalg")?;
    Port_globals.Port_bind(c"sp", Port_import(c"scipy")?)?;
    Port_import(c"scipy.constants")?;
    Port_import(c"scipy.spatial.distance")?;
    Port_globals.Port_bind(c"BoltzTraP2", Port_import(c"BoltzTraP2")?)?;
    Port_globals.Port_bind(c"ffloat", Port_from(c"BoltzTraP2.misc", c"ffloat")?)?;
    Port_globals.Port_bind(
        c"calc_reciprocal_iksubset",
        Port_from(c"BoltzTraP2.sphere", c"calc_reciprocal_iksubset")?,
    )?;
    for Port_name in [c"Angstrom", c"AVOGADRO", c"MU0", c"MUB", c"Meter", c"eV"] {
        Port_globals.Port_bind(Port_name, Port_from(c"BoltzTraP2.units", Port_name)?)?;
    }
    Port_globals.Port_bind(c"Port_xml_cast", Port_from(c"builtins", c"float")?)?;
    AIMSReader(&Port_globals)?;
    Ok(Port_globals)
}

#[export_name = "PyInit_io_forOpenMXloader"]
unsafe extern "C" fn Port_init_io_forOpenMXloader() -> *mut PyObject {
    Port_return(Port_init())
}
