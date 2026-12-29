// Original sources: work/dft_forOpenMXloader.py and work/work4.0/dft_forOpenMXloader.py.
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

//! DFTData uses the registry. The built-in loaders are listed in Port_init.
use crate::Port_Python::Port_loader::*;
use crate::Port_Python::{PyMethodDef, PyModuleDef, PyObject};
use core::ffi::CStr;

unsafe fn register_loader(
    name: &Port_object,
    loader: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let loaders = Port_globals.Port_attr(c"loaders")?;
    loaders.Port_append(&Port_tuple(&[name, loader])?)?;
    Ok(Port_none())
}

Port_trampoline!(
    Port_register_loader,
    Port_arguments,
    c"OO:register_loader".as_ptr(),
    [c"name", c"loader"],
    |[name, loader], Port_globals| register_loader(name, loader, Port_globals),
);

struct Port_format {
    Port_name: &'static CStr,
    Port_class: &'static CStr,
    Port_doc: &'static CStr,
    Port_get: Option<&'static CStr>,
    // A search suffix, or the exact filename for a loader without a finder.
    Port_file: &'static CStr,
    Port_missing: &'static CStr,
    Port_info: Option<&'static CStr>,
    Port_reader: Port_reader,
}

#[allow(clippy::enum_variant_names)] // Port_ marks Rust-only identifiers.
enum Port_reader {
    Port_Wien2k,
    Port_GPAW,
    Port_pair {
        Port_energy: &'static CStr,
        Port_read_struct: &'static CStr,
        Port_read_eneandmat: &'static CStr,
        Port_layout: Port_layout,
    },
    Port_parsed(Port_parser),
}

#[derive(Clone, Copy)]
#[allow(clippy::enum_variant_names)] // Port_ marks Rust-only identifiers.
enum Port_parser {
    Port_VASP,
    Port_ABINIT,
    Port_AIMS,
    Port_ESPRESSO,
}

enum Port_layout {
    Port_generic,
    Port_CASTEP,
}

const PORT_ENERGY: &CStr = c".energy";

const PORT_VASP: Port_format = Port_format {
    Port_name: c"VASP",
    Port_class: c"VASPLoader",
    Port_doc: c"Loader for VASP calculations.",
    Port_get: None,
    Port_file: c"vasprun.xml",
    Port_missing: c"vasprun.xml not found",
    Port_info: None,
    Port_reader: Port_reader::Port_parsed(Port_parser::Port_VASP),
};

const PORT_W2K: Port_format = Port_format {
    Port_name: c"Wien2k",
    Port_class: c"Wien2kLoader",
    Port_doc: c"Loader for Wien2k calculations following the usual naming convention.",
    Port_get: Some(c"_get_W2Ksystemname"),
    Port_file: c".struct",
    Port_missing: c"cannot determine a Wien2k system name",
    Port_info: Some(c"Wien2k system name:"),
    Port_reader: Port_reader::Port_Wien2k,
};

const PORT_GENE: Port_format = Port_format {
    Port_name: c"GENE",
    Port_class: c"GENELoader",
    Port_doc: c"Loader for data in BoltzTraP's generic format.",
    Port_get: Some(c"_get_GENEsystemname"),
    Port_file: c".structure",
    Port_missing: c"cannot determine a GENE system name",
    Port_info: Some(c"GENE system name:"),
    Port_reader: Port_reader::Port_pair {
        Port_energy: PORT_ENERGY,
        Port_read_struct: c"read_GENE_struct",
        Port_read_eneandmat: c"read_GENE_eneandmat",
        Port_layout: Port_layout::Port_generic,
    },
};

const PORT_OPENMX: Port_format = Port_format {
    Port_name: c"OpenMX",
    Port_class: c"OpenMXLoader",
    Port_doc: c"Loader for data in BoltzTraP's OpenMX refered generic format.",
    Port_get: Some(c"_get_OpenMXsystemname"),
    Port_file: c".MXstructure",
    Port_missing: c"cannot determine a OpenMX system name",
    Port_info: Some(c"OpenMX system name:"),
    Port_reader: Port_reader::Port_pair {
        Port_energy: c".MXenergy",
        Port_read_struct: c"read_OpenMX_struct",
        Port_read_eneandmat: c"read_OpenMX_eneandmat",
        Port_layout: Port_layout::Port_generic,
    },
};

const PORT_CASTEP: Port_format = Port_format {
    Port_name: c"CASTEP",
    Port_class: c"CASTEPLoader",
    Port_doc: c"Loader for CASTEP calculations.",
    Port_get: Some(c"_get_CASTEPsystemname"),
    Port_file: c".castep",
    Port_missing: c"cannot determine a CASTEP system name",
    Port_info: Some(c"CASTEP system name:"),
    Port_reader: Port_reader::Port_pair {
        Port_energy: c".bands",
        Port_read_struct: c"read_CASTEP_output",
        Port_read_eneandmat: c"read_CASTEP_bands",
        Port_layout: Port_layout::Port_CASTEP,
    },
};

const PORT_ABINIT: Port_format = Port_format {
    Port_name: c"ABINIT",
    Port_class: c"ABINITLoader",
    Port_doc: c"Loader for ABINIT calculations.",
    Port_get: Some(c"_get_ABINITsystemname"),
    Port_file: c"_GSR.nc",
    Port_missing: c"no valid abinit run files found",
    Port_info: Some(c"ABINIT GSR file name:"),
    Port_reader: Port_reader::Port_parsed(Port_parser::Port_ABINIT),
};

pub(crate) const PORT_AIMS_GEOMETRY: &CStr = c"geometry.in";
pub(crate) const PORT_AIMS_EIGENVALUES: &CStr = c"Final_KS_eigenvalues.dat";

const PORT_AIMS: Port_format = Port_format {
    Port_name: c"AIMS",
    Port_class: c"AIMSLoader",
    Port_doc: c"Simple loader for AIMS calculations.",
    Port_get: None,
    Port_file: PORT_AIMS_GEOMETRY,
    Port_missing: c"geometry.in file not found",
    Port_info: Some(c"AIMS system name:"),
    Port_reader: Port_reader::Port_parsed(Port_parser::Port_AIMS),
};

const _ESPRESSO_SCHEMA_KEY: &CStr = c"{http://www.w3.org/2001/XMLSchema-instance}schemaLocation";
const _ESPRESSO_SCHEMA_PREFIX: &CStr = c"http://www.quantum-espresso.org/ns/qes/qes-1.0";

const PORT_ESPRESSO: Port_format = Port_format {
    Port_name: c"Quantum ESPRESSO",
    Port_class: c"ESPRESSOLoader",
    Port_doc: c"Loader for Quantum ESPRESSO calculations.",
    Port_get: Some(c"_get_ESPRESSO_filename"),
    Port_file: c".xml",
    Port_missing: c"ESPRESSO XML output file not found",
    Port_info: None,
    Port_reader: Port_reader::Port_parsed(Port_parser::Port_ESPRESSO),
};

const PORT_GPAW: Port_format = Port_format {
    Port_name: c"GPAW",
    Port_class: c"GPAWLoader",
    Port_doc: c"Loader for collinear and unpolarized GPAW calculations.\n    Non-collinear calculations from gpaw.spinorbit are not explicitly included, but can be very easily forced into correct format to fit this leader.",
    Port_get: Some(c"_get_GPAW_filename"),
    Port_file: c".gpw",
    Port_missing: c"Cannot find GPAW system in this directory",
    Port_info: None,
    Port_reader: Port_reader::Port_GPAW,
};

pub(crate) unsafe fn Port_dir_context(
    Port_globals: &Port_object,
    dirname: &Port_object,
    Port_body: impl FnOnce(&Port_object) -> Port_result<()>,
) -> Port_result<()> {
    let Port_misc = Port_globals.Port_misc()?;
    let os = Port_globals.Port_attr(c"os")?;
    let Port_context = Port_misc.Port_attr(c"dir_context")?.Port_call([dirname])?;
    Port_with(&Port_context, drop, |_| Port_body(&os))
}

fn Port_isfile(os: &Port_object, Port_path: &Port_object) -> Port_result<bool> {
    os.Port_attr(c"path")?
        .Port_attr(c"isfile")?
        .Port_call([Port_path])?
        .Port_truth()
}

pub(crate) unsafe fn Port_sorted_files(
    Port_globals: &Port_object,
    os: &Port_object,
    Port_suffix: &CStr,
) -> Port_result<Port_object> {
    let glob = Port_globals.Port_attr(c"glob")?;
    let Port_pattern = Port_str(c"*")?.Port_add(&Port_str(Port_suffix)?)?;
    let Port_matches = Port_list()?;
    for i in glob
        .Port_attr(c"glob")?
        .Port_call([&Port_pattern])?
        .Port_iter()?
    {
        let i = i?;
        if Port_isfile(os, &i)? {
            Port_matches.Port_append(&i)?;
        }
    }
    Port_from(c"builtins", c"sorted")?.Port_call([&Port_matches])
}

fn Port_require_file(
    Port_globals: &Port_object,
    os: &Port_object,
    Port_file: &Port_object,
    Port_error: &CStr,
) -> Port_result<()> {
    if Port_isfile(os, Port_file)? {
        Ok(())
    } else {
        Port_globals
            .Port_attr(c"LoaderError")?
            .Port_raise(Port_error)
    }
}

unsafe fn Port_ESPRESSO_files(
    xml_filenames: &Port_object,
    Port_globals: &Port_object,
) -> Port_result<Port_object> {
    let et = Port_globals.Port_attr(c"et")?;
    let Port_parse_error = et.Port_attr(c"ParseError")?;
    let KeyError = Port_from(c"builtins", c"KeyError")?;
    let qe_xml_filenames = Port_list()?;
    let mut tree = None;
    for xml_fn in xml_filenames.Port_iter()? {
        let xml_fn = xml_fn?;
        // The original except suite is pass. A failed parse leaves tree
        // unbound on the first iteration or retains its preceding value.
        Port_except(
            || {
                let Port_tree = crate::io_forOpenMXloader::Port_xml_tree(&xml_fn, Port_globals)?;
                tree = Some(Port_tree);
                Ok(())
            },
            &Port_parse_error,
            |_| Ok(()),
        )?;
        let attributes = Port_local(tree.as_ref(), c"tree")?
            .Port_attr(c"getroot")?
            .Port_call([])?
            .Port_attr(c"attrib")?;
        Port_except(
            || {
                if attributes
                    .Port_item(&Port_globals.Port_attr(c"_ESPRESSO_SCHEMA_KEY")?)?
                    .Port_attr(c"startswith")?
                    .Port_call([&Port_globals.Port_attr(c"_ESPRESSO_SCHEMA_PREFIX")?])?
                    .Port_truth()?
                {
                    qe_xml_filenames.Port_append(&xml_fn)?;
                }
                Ok(())
            },
            &KeyError,
            |_| Ok(()),
        )?;
    }
    Ok(qe_xml_filenames)
}

fn Port_first_basename(os: &Port_object, filenames: &Port_object) -> Port_result<Port_object> {
    os.Port_attr(c"path")?
        .Port_attr(c"basename")?
        .Port_call([&filenames.Port_index(0)?])
}

unsafe fn Port_get_systemname(
    dirname: &Port_object,
    Port_globals: &Port_object,
    Port_format: &Port_format,
) -> Port_result<Port_object> {
    // A suppressing __exit__ resumes with exactly the locals assigned so far.
    // In particular, a warning can fail after filenames has been assigned.
    let Port_xml = matches!(
        Port_format.Port_reader,
        Port_reader::Port_parsed(Port_parser::Port_ESPRESSO)
    );
    let Port_gpaw = matches!(Port_format.Port_reader, Port_reader::Port_GPAW);
    let mut Port_filename = None;
    let mut filenames = None;
    Port_dir_context(Port_globals, dirname, |os| {
        let Port_sorted = Port_sorted_files(Port_globals, os, Port_format.Port_file)?;
        let filenames = filenames.insert(if Port_xml {
            Port_ESPRESSO_files(&Port_sorted, Port_globals)?
        } else {
            Port_sorted
        });
        match filenames.Port_len()? {
            0 => {
                *filenames = Port_none();
                return Ok(());
            }
            1 => (),
            _ => {
                let logging = Port_globals.Port_attr(c"logging")?;
                let Port_warning = if Port_gpaw {
                    Port_str(c"There is more than one gpw file - Using the first one")?
                } else {
                    let Port_kind = if Port_xml {
                        Port_str(c"ESPRESSO XML output")?
                    } else {
                        Port_str(Port_format.Port_file)?
                    };
                    Port_str(c"there is more than one ")?
                        .Port_add(&Port_kind)?
                        .Port_add(&Port_str(c" file in the directory - using the first one")?)?
                };
                logging.Port_attr(c"warning")?.Port_call([&Port_warning])?;
            }
        }
        // Both return inside dir_context. GPAW keeps the glob result intact.
        if Port_xml {
            Port_filename = Some(Port_first_basename(os, filenames)?);
        } else if Port_gpaw {
            Port_filename = Some(filenames.Port_index(0)?);
        }
        Ok(())
    })?;
    if Port_xml || Port_gpaw {
        return Ok(Port_filename.unwrap_or_else(|| Port_none()));
    }
    let filenames = Port_local(filenames, c"filenames")?;
    if filenames.Port_is_none() {
        return Ok(filenames);
    }
    let os = Port_globals.Port_attr(c"os")?;
    let Port_base = Port_first_basename(&os, &filenames)?;
    if matches!(Port_format.Port_reader, Port_reader::Port_parsed(_)) {
        return Ok(Port_base);
    }
    os.Port_attr(c"path")?
        .Port_splitext(&Port_base)?
        .Port_index(0)
}

impl Port_format {
    // Only the finders exported in PORT_METHODS have a Python function name.
    const fn Port_get_name(&self) -> *const core::ffi::c_char {
        self.Port_get
            .expect("a registered finder needs a name")
            .as_ptr()
    }

    unsafe fn Port_filenames(
        &self,
        Port_name: &Port_object,
        Port_energy: &CStr,
    ) -> Port_result<(Port_object, Port_object)> {
        let structfn = Port_name.Port_add(&Port_str(self.Port_file)?)?;
        let energyfn = Port_name.Port_add(&Port_str(Port_energy)?)?;
        Ok((structfn, energyfn))
    }

    unsafe fn Port_log_name(
        &self,
        Port_globals: &Port_object,
        Port_name: &Port_object,
    ) -> Port_result<()> {
        if let Some(Port_info) = self.Port_info {
            Port_globals
                .Port_info()?
                .Port_call([&Port_str(Port_info)?, Port_name])?;
        }
        Ok(())
    }

    unsafe fn Port_systemname(
        &self,
        directory: &Port_object,
        Port_globals: &Port_object,
    ) -> Port_result<Port_object> {
        let Port_builtins = Port_import(c"builtins")?;
        let LoaderError = Port_globals.Port_attr(c"LoaderError")?;
        if !Port_builtins
            .Port_attr(c"isinstance")?
            .Port_call([directory, &Port_builtins.Port_attr(c"str")?])?
            .Port_truth()?
        {
            return LoaderError.Port_raise(match self.Port_reader {
                Port_reader::Port_GPAW => c"This loader works with directories",
                _ => c"this loader only works with directories",
            });
        }
        let Some(Port_get) = self.Port_get else {
            return Port_str(self.Port_file);
        };
        let Port_name = Port_globals.Port_attr(Port_get)?.Port_call([directory])?;
        if Port_name.Port_is_none() {
            return LoaderError.Port_raise(self.Port_missing);
        }
        Ok(Port_name)
    }
}

impl Port_object {
    // Python unpacking probes one extra item, even for a one-shot iterator.
    // Complete the unpack before assigning any of the targets.
    pub(crate) unsafe fn Port_unpack<const PORT_N: usize>(&self) -> Port_result<[Self; PORT_N]> {
        let Port_values = self
            .Port_iter()?
            .take(PORT_N + 1)
            .collect::<Port_result<Vec<_>>>()?;
        match <[Self; PORT_N]>::try_from(Port_values) {
            Ok(Port_values) => Ok(Port_values),
            Err(Port_values) => {
                let Port_expected = Port_int(PORT_N as _)?;
                let Port_error = if Port_values.len() < PORT_N {
                    Port_message(
                        c"not enough values to unpack (expected {}, got {})",
                        [&Port_expected, &Port_int(Port_values.len() as _)?],
                    )?
                } else {
                    Port_message(c"too many values to unpack (expected {})", [&Port_expected])?
                };
                Port_from(c"builtins", c"ValueError")?.Port_raise_value(&Port_error)
            }
        }
    }

    fn Port_misc(&self) -> Port_result<Self> {
        self.Port_attr(c"BoltzTraP2")?.Port_attr(c"misc")
    }

    fn Port_info(&self) -> Port_result<Self> {
        self.Port_misc()?.Port_attr(c"info")
    }

    fn Port_splitext(&self, Port_path: &Self) -> Port_result<Self> {
        self.Port_attr(c"splitext")?.Port_call([Port_path])
    }

    pub(crate) fn Port_join(&self, directory: &Self, i: &Self) -> Port_result<Self> {
        self.Port_attr(c"join")?.Port_call([directory, i])
    }

    unsafe fn Port_split_component(
        &self,
        Port_marker: &CStr,
        Port_index: core::ffi::c_long,
    ) -> Port_result<Self> {
        self.Port_attr(c"split")?
            .Port_call([&Port_str(Port_marker)?])?
            .Port_index(Port_index)
    }

    fn Port_cell_transpose(&self) -> Port_result<Self> {
        self.Port_attr(c"atoms")?
            .Port_attr(c"get_cell")?
            .Port_call([])?
            .Port_attr(c"T")
    }

    unsafe fn Port_log_lattice(&self, Port_globals: &Self, Port_separate: bool) -> Port_result<()> {
        let Port_info = Port_globals.Port_info()?;
        let Port_label = Port_str(c"lattice:")?;
        if Port_separate {
            Port_info.Port_call([&Port_label])?;
            Port_globals
                .Port_info()?
                .Port_call([&self.Port_cell_transpose()?])?;
        } else {
            Port_info.Port_call([&Port_label, &self.Port_cell_transpose()?])?;
        }
        Ok(())
    }

    fn Port_set_bands(&self, kpoints: &Self, ebands: &Self) -> Port_result<()> {
        self.Port_set_attr(c"kpoints", kpoints)?;
        self.Port_set_attr(c"ebands", ebands)
    }

    unsafe fn Port_generic_Wien2k(
        &self,
        Port_globals: &Self,
        w2kname: &Self,
        dosweight: &Self,
        Port_files: [&Self; 4],
    ) -> Port_result<Self> {
        let [scffn, structfn, energyfn, derfn] = Port_files;
        PORT_W2K.Port_log_name(Port_globals, w2kname)?;
        self.Port_set_attr(c"sysname", w2kname)?;
        let os = Port_globals.Port_attr(c"os")?;
        Port_require_file(Port_globals, &os, scffn, c".scf file not found")?;
        self.Port_set_attr(c"dosweight", dosweight)?;
        Port_require_file(Port_globals, &os, energyfn, c"energy(so) file not found")?;
        Port_globals
            .Port_info()?
            .Port_call([&Port_str(c"matching energy and scf files were found")?])?;
        let ase = Port_globals.Port_attr(c"ase")?;
        let Port_ase_io = ase.Port_attr(c"io")?;
        let atoms = Port_ase_io.Port_attr(c"read")?.Port_call([structfn])?;
        self.Port_set_attr(c"atoms", &atoms)?;
        let Port_wien2k = Port_ase_io.Port_attr(c"wien2k")?;
        let dum = Port_wien2k.Port_attr(c"read_struct")?.Port_call_kw(
            [structfn, &Port_from(c"builtins", c"False")?],
            [&Port_str(c"ase")?],
        )?;
        let mut latt = dum.Port_index(1)?;
        if latt.Port_compare(Py_EQ, &Port_str(c"R")?)? {
            latt = Port_str(c"P")?;
        }
        let conv = Port_wien2k.Port_attr(c"c2p")?.Port_call([&latt])?;
        self.Port_log_lattice(Port_globals, false)?;
        for Port_value in [&conv, &latt] {
            Port_globals
                .Port_info()?
                .Port_call([&Port_str(c"conv:")?, Port_value])?;
        }
        let Port_io = Port_globals.Port_attr(c"io_forOpenMXloader")?;
        let [kpoints, ebands] = Port_io
            .Port_attr(c"W2Kene")?
            .Port_call([energyfn, &conv])?
            .Port_unpack::<2>()?;
        self.Port_set_bands(&kpoints, &ebands)?;
        let fermi = Port_io.Port_attr(c"W2Kfermi")?.Port_call([scffn])?;
        self.Port_set_attr(c"fermi", &fermi)?;
        if Port_isfile(&os, derfn)? {
            Port_globals
                .Port_info()?
                .Port_call([&Port_str(c"a matching .mommat2 file was found")?])?;
            let [mommat, nemin, nemax] = Port_io
                .Port_attr(c"W2Kmommat")?
                .Port_call([derfn, &self.Port_attr(c"kpoints")?])?
                .Port_unpack::<3>()?;
            self.Port_set_attr(c"mommat", &mommat)?;
            let ebands = self.Port_attr(c"ebands")?;
            let Port_start = nemin.Port_subtract(&Port_int(1)?)?;
            let Port_bands = Port_slice(Some(&Port_start), Some(&nemax))?;
            self.Port_set_attr(c"ebands", &ebands.Port_item(&Port_bands)?)?;
        }
        Ok(Port_none())
    }

    unsafe fn Port_Wien2k(
        &self,
        directory: &Self,
        w2kname: &Self,
        Port_globals: &Self,
    ) -> Port_result<Self> {
        let scffn = w2kname.Port_add(&Port_str(c".scf")?)?;
        let (structfn, mut energyfn) = PORT_W2K.Port_filenames(w2kname, c".energyso")?;
        Port_dir_context(Port_globals, directory, |os| {
            if !Port_isfile(os, &energyfn)? {
                energyfn = os
                    .Port_attr(c"path")?
                    .Port_splitext(&energyfn)?
                    .Port_index(0)?
                    .Port_add(&Port_str(PORT_ENERGY)?)?;
            }
            Ok(())
        })?;
        // Restore the caller's directory before joining the four paths.
        let Port_path = Port_globals.Port_attr(c"os")?.Port_attr(c"path")?;
        let Port_extension = Port_path.Port_splitext(&energyfn)?.Port_index(1)?;
        let Port_plain = Port_extension.Port_compare(Py_EQ, &Port_str(PORT_ENERGY)?)?;
        let dosweight = crate::io_forOpenMXloader::Port_dosweight(Port_plain)?;
        let derfn = w2kname.Port_add(&Port_str(c".mommat2")?)?;
        let GenericWien2kLoader = Port_globals.Port_attr(c"GenericWien2kLoader")?;
        GenericWien2kLoader.Port_attr(c"__init__")?.Port_call([
            self,
            w2kname,
            &dosweight,
            &Port_path.Port_join(directory, &scffn)?,
            &Port_path.Port_join(directory, &structfn)?,
            &Port_path.Port_join(directory, &energyfn)?,
            &Port_path.Port_join(directory, &derfn)?,
        ])?;
        Ok(Port_none())
    }

    // Both GPAW entry points slice their respective input, even though the
    // IO function uses a joined path and omits sysname from its return tuple.
    pub(crate) unsafe fn Port_gpaw_sysname(&self) -> Port_result<Self> {
        self.Port_item(&Port_slice(Some(&Port_int(0)?), Some(&Port_int(-4)?))?)
    }

    unsafe fn Port_GPAW(
        &self,
        directory: &Self,
        gpaw_name: &Self,
        Port_globals: &Self,
    ) -> Port_result<Self> {
        let gpaw_file = Port_globals
            .Port_attr(c"os")?
            .Port_attr(c"path")?
            .Port_join(directory, gpaw_name)?;
        let [atoms, fermi, dosweight, kpoints, ebands, nelect] = Port_globals
            .Port_attr(c"io_forOpenMXloader")?
            .Port_attr(c"read_GPAW")?
            .Port_call([&gpaw_file])?
            .Port_unpack::<6>()?;
        self.Port_set_attr(c"atoms", &atoms)?;
        self.Port_set_attr(c"fermi", &fermi)?;
        self.Port_set_attr(c"dosweight", &dosweight)?;
        self.Port_set_bands(&kpoints, &ebands)?;
        self.Port_set_attr(c"nelect", &nelect)?;
        let sysname = gpaw_name.Port_gpaw_sysname()?;
        self.Port_set_attr(c"sysname", &sysname)?;
        Ok(Port_none())
    }

    unsafe fn Port_transpose(&self, Port_order: &[core::ffi::c_long]) -> Port_result<Self> {
        let Port_axes = Port_order
            .iter()
            .map(|&Port_axis| Port_int(Port_axis))
            .collect::<Port_result<Vec<_>>>()?;
        let Port_axes = Port_tuple(&Port_axes.iter().collect::<Vec<_>>())?;
        self.Port_attr(c"transpose")?.Port_call([&Port_axes])
    }

    // Spin-major parsers share the energy and velocity axis permutation.
    // Keep the array operations on the Python objects, including masked arrays.
    unsafe fn Port_spin_transpose(&self, Port_velocity: bool) -> Port_result<Self> {
        let Port_axes = [0, 2, 1, 3];
        let Port_rank = if Port_velocity { 4 } else { 3 };
        self.Port_transpose(&Port_axes[..Port_rank])
    }

    unsafe fn Port_spin_array(
        &self,
        Port_globals: &Self,
        Port_unit: &CStr,
        Port_velocity: bool,
    ) -> Port_result<Self> {
        let Port_key = if Port_velocity { c"v" } else { c"E" };
        self.Port_key(Port_key)?
            .Port_spin_transpose(Port_velocity)?
            .Port_multiply(&Port_globals.Port_global(Port_unit)?)
    }

    fn Port_band_shape(&self) -> Port_result<Self> {
        self.Port_attr(c"ebands")?.Port_attr(c"shape")
    }

    unsafe fn Port_reshape_ebands(&self, Port_source: Port_parser) -> Port_result<()> {
        let Port_reshape = self.Port_attr(c"ebands")?.Port_attr(c"reshape")?;
        let ebands = match Port_source {
            Port_parser::Port_VASP | Port_parser::Port_ABINIT | Port_parser::Port_AIMS => {
                let Port_dims = [Port_int(-1)?, self.Port_band_shape()?.Port_index(-1)?];
                if matches!(Port_source, Port_parser::Port_ABINIT) {
                    Port_reshape.Port_call(Port_dims.each_ref())?
                } else {
                    Port_reshape.Port_call([&Port_tuple(&Port_dims.each_ref())?])?
                }
            }
            Port_parser::Port_ESPRESSO => {
                let Port_shape =
                    Port_tuple(&[&self.Port_band_shape()?.Port_index(0)?, &Port_int(-1)?])?;
                Port_reshape
                    .Port_call([&Port_shape])?
                    .Port_attr(c"transpose")?
                    .Port_call([])?
            }
        };
        self.Port_set_attr(c"ebands", &ebands)
    }

    unsafe fn Port_reshape_mommat(&self) -> Port_result<()> {
        let Port_reshape = self.Port_attr(c"mommat")?.Port_attr(c"reshape")?;
        let Port_shape = Port_list()?;
        Port_shape.Port_append(&Port_int(-1)?)?;
        let Port_tail = self
            .Port_attr(c"mommat")?
            .Port_attr(c"shape")?
            .Port_item(&Port_slice(Some(&Port_int(2)?), None)?)?;
        let Port_tail = Port_from(c"builtins", c"list")?.Port_call([&Port_tail])?;
        let Port_shape =
            Port_from(c"builtins", c"tuple")?.Port_call([&Port_shape.Port_add(&Port_tail)?])?;
        self.Port_set_attr(c"mommat", &Port_reshape.Port_call([&Port_shape])?)?;
        self.Port_set_attr(
            c"mommat",
            &self.Port_attr(c"mommat")?.Port_transpose(&[1, 0, 2])?,
        )
    }

    unsafe fn Port_parsed_data(
        &self,
        Port_globals: &Self,
        r: &Self,
        Port_source: Port_parser,
    ) -> Port_result<()> {
        if matches!(Port_source, Port_parser::Port_AIMS) {
            // AIMSReader supplies the weights and energies in the target units.
            let aimsreader = r;
            self.Port_set_attr(c"atoms", &aimsreader.Port_attr(c"atoms")?)?;
            self.Port_set_attr(c"kpoints", &aimsreader.Port_attr(c"kpoints")?)?;
            self.Port_set_attr(c"fermi", &aimsreader.Port_attr(c"fermi_level")?)?;
            self.Port_set_attr(c"dosweight", &aimsreader.Port_attr(c"dosweight")?)?;
            let ebands = aimsreader.Port_attr(c"eigenvalues")?;
            let nelect = aimsreader
                .Port_attr(c"parameters")?
                .Port_key(c"nelectrons")?;
            self.Port_set_attr(c"nelect", &nelect)?;
            self.Port_set_attr(c"ebands", &ebands.Port_spin_transpose(false)?)?;
            return self.Port_reshape_ebands(Port_source);
        }

        let Port_espresso = matches!(Port_source, Port_parser::Port_ESPRESSO);
        let Port_abinit = matches!(Port_source, Port_parser::Port_ABINIT);
        let Port_title = if Port_espresso { c"title" } else { c"name" };
        self.Port_set_attr(c"sysname", &r.Port_key(Port_title)?)?;
        self.Port_set_attr(c"atoms", &r.Port_key(c"atoms")?)?;
        self.Port_log_lattice(Port_globals, !Port_abinit)?;
        self.Port_set_attr(c"kpoints", &r.Port_key(c"kpoints")?)?;

        let fermi = r.Port_key(c"fermi")?;
        let Port_unit = match Port_source {
            Port_parser::Port_VASP => Some(c"eV"),
            Port_parser::Port_ABINIT => Some(c"Ha"),
            Port_parser::Port_AIMS | Port_parser::Port_ESPRESSO => None,
        };
        let fermi = match Port_unit {
            Some(Port_unit) => fermi.Port_multiply(&Port_globals.Port_global(Port_unit)?)?,
            None => fermi,
        };
        self.Port_set_attr(c"fermi", &fermi)?;
        let ebands = match Port_unit {
            Some(Port_unit) => r.Port_spin_array(Port_globals, Port_unit, false)?,
            None => r.Port_key(c"E")?,
        };
        self.Port_set_attr(c"ebands", &ebands)?;

        let Port_one = Port_int(1)?;
        let Port_spin = self
            .Port_band_shape()?
            .Port_index(if Port_espresso { 1 } else { 0 })?;
        let Port_polarized = Port_spin.Port_compare(Py_GT, &Port_one)?
            || (!Port_abinit
                && !r.Port_key(c"magmom")?.Port_is_none()
                && if Port_espresso {
                    r.Port_key(c"magmom")?
                        .Port_attr(c"ndim")?
                        .Port_compare(Py_GT, &Port_one)?
                } else {
                    r.Port_key(c"magmom")?
                        .Port_attr(c"shape")?
                        .Port_index(1)?
                        .Port_compare(Py_EQ, &Port_int(3)?)?
                });
        let dosweight = crate::io_forOpenMXloader::Port_dosweight(!Port_polarized)?;
        self.Port_set_attr(c"dosweight", &dosweight)?;

        self.Port_reshape_ebands(Port_source)?;
        self.Port_set_attr(c"nelect", &r.Port_key(c"nelect")?)?;
        if let Some(Port_unit) = Port_unit {
            if r.Port_contains(c"v")? {
                if Port_abinit {
                    Port_globals.Port_info()?.Port_call([&Port_str(
                        c"ABINIT velocity reading is not implemented yet. Should not be here",
                    )?])?;
                }
                let mommat = r.Port_spin_array(Port_globals, Port_unit, true)?;
                let mommat = if Port_abinit {
                    let Bohr = Port_globals.Port_global(c"Bohr")?;
                    mommat.Port_true_divide(&Bohr)?
                } else {
                    let Angstrom = Port_globals.Port_global(c"Angstrom")?;
                    mommat.Port_multiply(&Angstrom)?
                };
                self.Port_set_attr(c"mommat", &mommat)?;
                self.Port_reshape_mommat()?;
            }
        }
        if !Port_abinit {
            self.Port_set_attr(c"magmom", &r.Port_key(c"magmom")?)?;
        }
        Ok(())
    }

    unsafe fn Port_parse_file(
        &self,
        directory: &Self,
        Port_name: &Self,
        Port_globals: &Self,
        Port_format: &Port_format,
        Port_source: Port_parser,
    ) -> Port_result<Self> {
        let (Port_parse, Port_input, kpointfn) = match Port_source {
            Port_parser::Port_VASP => (c"parse_vasprunxml", Port_name, None),
            Port_parser::Port_ABINIT => {
                let abinitname = Port_name;
                let radixDS = abinitname.Port_split_component(c"_GSR", 0)?;
                let radix = radixDS.Port_split_component(c"_DS", 0)?;
                // The original computes radix but does not read the 1WF files.
                drop(radix);
                (c"parse_abinitrun", abinitname, None)
            }
            Port_parser::Port_AIMS => {
                let kpointfn = Port_str(PORT_AIMS_EIGENVALUES)?;
                #[allow(unused_variables)] // The source checks this file only via kpointfn.
                let energyfn = kpointfn.clone();
                // Pass the original directory even after dir_context changes cwd.
                (c"parse_aims", directory, Some(kpointfn))
            }
            Port_parser::Port_ESPRESSO => (c"parse_ESPRESSO_xml", Port_name, None),
        };
        Port_dir_context(Port_globals, directory, |os| {
            Port_format.Port_log_name(Port_globals, Port_input)?;
            if Port_format.Port_get.is_none() {
                Port_require_file(Port_globals, os, Port_name, Port_format.Port_missing)?;
            }
            if let Some(kpointfn) = &kpointfn {
                Port_require_file(
                    Port_globals,
                    os,
                    kpointfn,
                    c"Final_KS_eigenvalues.dat not found",
                )?;
            }
            let r = Port_globals
                .Port_attr(c"io_forOpenMXloader")?
                .Port_attr(Port_parse)?
                .Port_call([Port_input])?;
            self.Port_parsed_data(Port_globals, &r, Port_source)
        })?;
        if matches!(Port_source, Port_parser::Port_AIMS) {
            // A trailing slash gives the empty string in the source.
            self.Port_set_attr(c"sysname", &directory.Port_split_component(c"/", -1)?)?;
        }
        Ok(Port_none())
    }

    unsafe fn Port_load(
        &self,
        directory: &Port_object,
        Port_name: &Port_object,
        Port_globals: &Port_object,
        Port_format: &Port_format,
    ) -> Port_result<Port_object> {
        let (Port_energy, Port_read_struct, Port_read_eneandmat, Port_kind) = match &Port_format
            .Port_reader
        {
            Port_reader::Port_Wien2k => {
                return self.Port_Wien2k(directory, Port_name, Port_globals)
            }
            Port_reader::Port_GPAW => return self.Port_GPAW(directory, Port_name, Port_globals),
            Port_reader::Port_parsed(Port_source) => {
                return self.Port_parse_file(
                    directory,
                    Port_name,
                    Port_globals,
                    Port_format,
                    *Port_source,
                );
            }
            Port_reader::Port_pair {
                Port_energy,
                Port_read_struct,
                Port_read_eneandmat,
                Port_layout,
            } => (
                *Port_energy,
                *Port_read_struct,
                *Port_read_eneandmat,
                Port_layout,
            ),
        };
        let (structfn, energyfn) = Port_format.Port_filenames(Port_name, Port_energy)?;
        Port_dir_context(Port_globals, directory, |os| {
            Port_format.Port_log_name(Port_globals, Port_name)?;
            if !Port_isfile(os, &energyfn)? {
                return Port_from(c"builtins", c"ValueError")?.Port_raise(c"energy file not found");
            }
            let Port_io = Port_globals.Port_attr(c"io_forOpenMXloader")?;
            let Port_output = Port_io
                .Port_attr(Port_read_struct)?
                .Port_call([&structfn])?;
            let (atoms, Port_moments) = match Port_kind {
                Port_layout::Port_generic => (Port_output, None),
                Port_layout::Port_CASTEP => {
                    let [atoms, magmom, fict_magmom] = Port_output.Port_unpack::<3>()?;
                    (atoms, Some((magmom, fict_magmom)))
                }
            };
            self.Port_set_attr(c"atoms", &atoms)?;
            self.Port_log_lattice(Port_globals, false)?;
            let Port_bands = Port_io
                .Port_attr(Port_read_eneandmat)?
                .Port_call([&energyfn])?;
            let (Port_common, Port_castep) = match Port_moments {
                None => (Port_bands.Port_unpack::<5>()?, None),
                Some((magmom, fict_magmom)) => {
                    let [fermi, castep_fermi_mismatch, dosweight, kpoints, ebands, nelect, mommat] =
                        Port_bands.Port_unpack::<7>()?;
                    (
                        [fermi, dosweight, kpoints, ebands, mommat],
                        Some((castep_fermi_mismatch, nelect, magmom, fict_magmom)),
                    )
                }
            };
            let [fermi, dosweight, kpoints, ebands, mommat] = Port_common;
            self.Port_set_attr(c"fermi", &fermi)?;
            if let Some((castep_fermi_mismatch, ..)) = &Port_castep {
                self.Port_set_attr(c"castep_fermi_mismatch", castep_fermi_mismatch)?;
            }
            self.Port_set_attr(c"dosweight", &dosweight)?;
            self.Port_set_bands(&kpoints, &ebands)?;
            if let Some((_, nelect, magmom, fict_magmom)) = Port_castep {
                self.Port_set_attr(c"nelect", &nelect)?;
                // CASTEP uses fictitious moments to break symmetry for
                // non-collinear or Hubbard U runs without symmetry operations.
                self.Port_set_attr(
                    c"magmom",
                    if fict_magmom.Port_is_none() {
                        &magmom
                    } else {
                        &fict_magmom
                    },
                )?;
            }
            if !mommat.Port_is_none() {
                self.Port_set_attr(c"mommat", &mommat)?;
            }
            Ok(())
        })?;
        self.Port_set_attr(c"sysname", Port_name)?;
        Ok(Port_none())
    }
}

// CPython keeps the PyMethodDef address for the lifetime of the descriptor.
macro_rules! Port_method_def {
    ($Port_name:literal, $Port_entry:ident, $Port_doc:expr, $Port_call:ident, $($Port_arg:expr,)+) => {{
        $crate::Port_Python::Port_loader::Port_trampoline!($Port_entry, $Port_call, $($Port_arg,)+);
        static mut PORT_DEF: $crate::Port_Python::PyMethodDef = $crate::Port_Python::PyMethodDef {
            ml_doc: $Port_doc,
            ..$crate::Port_Python::PyMethodDef::Port_keywords($Port_name.as_ptr(), $Port_entry)
        };
        ($Port_name, core::ptr::addr_of_mut!(PORT_DEF))
    }};
}
pub(crate) use Port_method_def;

unsafe fn GenericWien2kLoader(Port_globals: &Port_object) -> Port_result<Port_object> {
    Port_class(
        Port_globals,
        c"GenericWien2kLoader",
        c"Generic Loader for Wien2k calculations, not intended for direct use.\n\n    This class gives total control over the file names to be loaded.\n    ",
        &[],
        &[Port_method_def!(
            c"__init__",
            __init__,
            core::ptr::null(),
            Port_method_call,
            |Port_globals, Port_args, Port_kwargs| {
                let Port_values = Port_args.Port_parameters(
                    Port_kwargs,
                    c"OOOOOO|O:__init__",
                    [
                        c"self",
                        c"w2kname",
                        c"dosweight",
                        c"scffn",
                        c"structfn",
                        c"energyfn",
                        c"derfn",
                    ],
                    &[&Port_str(c"")?],
                )?;
                let [Port_instance, w2kname, dosweight, scffn, structfn, energyfn, derfn] =
                    Port_values.each_ref();
                Port_instance.Port_generic_Wien2k(
                    Port_globals,
                    w2kname,
                    dosweight,
                    [scffn, structfn, energyfn, derfn],
                )
            },
        )],
    )
}

// Keep the original local names and a distinct method for each class, even
// for subclasses or explicit calls to Class.__init__(instance, directory).
macro_rules! Port_loader {
    ($Port_class:ident, $Port_name:ident, $Port_format:ident $(, $Port_get:ident)?) => {
        $(
            Port_trampoline!(
                $Port_get,
                Port_unary,
                Port_unary_format!($Port_get),
                c"dirname",
                |dirname, Port_globals| Port_get_systemname(dirname, Port_globals, &$Port_format),
            );
        )?

        unsafe fn $Port_class(Port_globals: &Port_object) -> Port_result<Port_object> {
            let Port_base = match $Port_format.Port_reader {
                Port_reader::Port_Wien2k => Some(GenericWien2kLoader(Port_globals)?),
                _ => None,
            };
            let loader = Port_class(
                Port_globals,
                $Port_format.Port_class,
                $Port_format.Port_doc,
                Port_base.as_ref().as_slice(),
                &[Port_method_def!(
                    c"__init__",
                    __init__,
                    match $Port_format.Port_reader {
                        Port_reader::Port_Wien2k => c"Guess the name of the system and call the base cosntructor to do\n        the real work.\n        ".as_ptr(),
                        _ => core::ptr::null(),
                    },
                    Port_arguments,
                    c"OO:__init__".as_ptr(),
                    [c"self", c"directory"],
                    |[Port_instance, directory], Port_globals| {
                        let $Port_name = $Port_format.Port_systemname(directory, Port_globals)?;
                        Port_instance.Port_load(directory, &$Port_name, Port_globals, &$Port_format)
                    },
                )],
            )?;
            register_loader(&Port_str($Port_format.Port_name)?, &loader, Port_globals)?;
            Ok(loader)
        }
    };
}

Port_loader!(VASPLoader, vasprunxml, PORT_VASP);
Port_loader!(Wien2kLoader, w2kname, PORT_W2K, _get_W2Ksystemname);
Port_loader!(GENELoader, genename, PORT_GENE, _get_GENEsystemname);
Port_loader!(OpenMXLoader, openmxname, PORT_OPENMX, _get_OpenMXsystemname);
Port_loader!(CASTEPLoader, castepname, PORT_CASTEP, _get_CASTEPsystemname);
Port_loader!(ABINITLoader, abinitname, PORT_ABINIT, _get_ABINITsystemname);
Port_loader!(AIMSLoader, structfn, PORT_AIMS);
Port_loader!(
    ESPRESSOLoader,
    filename,
    PORT_ESPRESSO,
    _get_ESPRESSO_filename
);
Port_loader!(GPAWLoader, gpaw_name, PORT_GPAW, _get_GPAW_filename);

impl Port_object {
    unsafe fn __init__(
        &self,
        directory: &Port_object,
        derivatives: &Port_object,
        args: &Port_object,
        kwargs: &Port_object,
        Port_globals: &Port_object,
    ) -> Port_result<Port_object> {
        let Port_builtins = Port_import(c"builtins")?;
        let ValueError = Port_builtins.Port_attr(c"ValueError")?;
        let AttributeError = Port_builtins.Port_attr(c"AttributeError")?;
        let loaders = Port_globals.Port_attr(c"loaders")?;
        // Slice before iterating: a loader may register another loader.
        let mut Port_candidates = loaders
            .Port_item(&Port_slice_step(None, None, Some(&Port_int(-1)?))?)?
            .Port_iter()?;
        let loaded = loop {
            let Some(Port_entry) = Port_candidates.next() else {
                return ValueError.Port_raise_value(&Port_message(
                    c"no calculation found in directory {}",
                    [directory],
                )?);
            };
            let [label, loader] = Port_entry?.Port_unpack::<2>()?;
            Port_globals
                .Port_info()?
                .Port_call([&Port_message(c"looking for a {} calculation", [&label])?])?;
            let LoaderError = Port_globals.Port_attr(c"LoaderError")?;
            let loaded = Port_except(
                || {
                    loader
                        .Port_apply(&Port_tuple(&[directory])?.Port_add(args)?, kwargs)
                        .map(Some)
                },
                &LoaderError,
                |e| {
                    Port_globals
                        .Port_info()?
                        .Port_call([&Port_message(c"error in {} loader: {}", [&label, e])?])?;
                    Ok(None)
                },
            )?;
            let Some(loaded) = loaded else { continue };
            self.Port_set_attr(c"source", &label)?;
            break loaded;
        };
        Port_globals.Port_info()?.Port_call([&Port_message(
            c"successfully loaded a {} calculation",
            [&self.Port_attr(c"source")?],
        )?])?;

        let Port_copy =
            |Port_name: &CStr| self.Port_set_attr(Port_name, &loaded.Port_attr(Port_name)?);
        if derivatives.Port_truth()? {
            Port_except(
                || Port_copy(c"mommat"),
                &AttributeError,
                |_| {
                    ValueError.Port_raise_value(&Port_message(
                        c"no derivative information found in directory {}",
                        [directory],
                    )?)
                },
            )?;
        } else {
            // Only the lookup is inside the source try block.
            if Port_except(
                || loaded.Port_attr(c"mommat").map(|_| true),
                &AttributeError,
                |_| Ok(false),
            )? {
                Port_globals
                    .Port_info()?
                    .Port_call([&Port_str(c"derivative information will be discarded")?])?;
            }
            self.Port_set_attr(c"mommat", &Port_none())?;
        }
        Port_except(
            || {
                for Port_name in [
                    c"sysname",
                    c"atoms",
                    c"dosweight",
                    c"kpoints",
                    c"fermi",
                    c"ebands",
                ] {
                    Port_copy(Port_name)?;
                }
                Ok(())
            },
            &AttributeError,
            |_| ValueError.Port_raise(c"some essential piece of information was not loaded"),
        )?;
        Port_except(
            || {
                Port_copy(c"castep_fermi_mismatch")?;
                if self.Port_attr(c"castep_fermi_mismatch")?.Port_truth()? {
                    Port_globals.Port_info()?.Port_call([&Port_str(
                        c"CASTEP WARNING: Different spin up and spin down Fermi energy.\nProceeding with spin up Fermi energy. Transport results might be inaccurate.",
                    )?])?;
                }
                Ok(())
            },
            &AttributeError,
            |_| Ok(()),
        )?;
        Port_globals
            .Port_info()?
            .Port_call([&Port_str(c"Fermi energy:")?, &self.Port_attr(c"fermi")?])?;
        Port_except(
            || Port_copy(c"magmom"),
            &AttributeError,
            |_| {
                self.Port_set_attr(c"magmom", &Port_none())?;
                Port_globals
                    .Port_info()?
                    .Port_call([&Port_str(c"Assuming a non-spin-polarized calculation")?])?;
                Ok(())
            },
        )?;
        Port_except(
            || Port_copy(c"nelect"),
            &AttributeError,
            |_| {
                let BoltzTraP2 = Port_globals.Port_attr(c"BoltzTraP2")?;
                let degeneracies = BoltzTraP2
                    .Port_attr(c"sphere")?
                    .Port_attr(c"calc_reciprocal_degeneracies")?
                    .Port_call([
                        &self.Port_attr(c"atoms")?,
                        &self.Port_attr(c"magmom")?,
                        &self.Port_attr(c"kpoints")?,
                    ])?;
                let np = Port_globals.Port_attr(c"np")?;
                let weights = degeneracies
                    .Port_attr(c"astype")?
                    .Port_call([&np.Port_attr(c"float64")?])?
                    .Port_true_divide(&degeneracies.Port_attr(c"sum")?.Port_call([])?)?;
                let occupancy = loaded
                    .Port_attr(c"ebands")?
                    .Port_rich_compare(Py_LT, &loaded.Port_attr(c"fermi")?)?
                    .Port_attr(c"astype")?
                    .Port_call([&np.Port_attr(c"intc")?])?;
                let nelect = Port_builtins.Port_attr(c"round")?.Port_call([&self
                    .Port_attr(c"dosweight")?
                    .Port_multiply(
                        &occupancy
                            .Port_multiply(&weights)?
                            .Port_attr(c"sum")?
                            .Port_call([])?,
                    )?])?;
                self.Port_set_attr(c"nelect", &nelect)
            },
        )?;
        Ok(Port_none())
    }

    unsafe fn bandana(
        &self,
        emin: &Port_object,
        emax: &Port_object,
        Port_globals: &Port_object,
    ) -> Port_result<Port_object> {
        let np = Port_globals.Port_attr(c"np")?;
        let Port_edge = |Port_op: &CStr| {
            np.Port_attr(Port_op)?.Port_call_kw(
                [&self.Port_attr(c"ebands")?, &Port_int(1)?],
                [&Port_str(c"axis")?],
            )
        };
        let bandmin = Port_edge(c"min")?;
        let bandmax = Port_edge(c"max")?;
        let ntoolow = np
            .Port_attr(c"count_nonzero")?
            .Port_call([&bandmax.Port_rich_compare(Py_LE, emin)?])?;
        let accepted = np.Port_attr(c"logical_and")?.Port_call([
            &bandmin.Port_rich_compare(Py_LT, emax)?,
            &bandmax.Port_rich_compare(Py_GT, emin)?,
        ])?;
        Port_globals
            .Port_info()?
            .Port_call([&Port_str(c"BANDANA output")?])?;
        for iband in 0..self.Port_attr(c"ebands")?.Port_len()? {
            let iband = Port_int(iband as _)?;
            Port_globals.Port_info()?.Port_call([
                &iband,
                &bandmin.Port_item(&iband)?,
                &bandmax.Port_item(&iband)?,
                &accepted.Port_item(&iband)?,
            ])?;
        }
        self.Port_set_attr(c"ebands", &self.Port_attr(c"ebands")?.Port_item(&accepted)?)?;
        if !self.Port_attr(c"mommat")?.Port_is_none() {
            let Port_all = Port_slice(None, None)?;
            let mommat = self
                .Port_attr(c"mommat")?
                .Port_item(&Port_tuple(&[&Port_all, &accepted, &Port_all])?)?;
            self.Port_set_attr(c"mommat", &mommat)?;
        }
        let nelect = self
            .Port_attr(c"nelect")?
            .Port_isubtract(&self.Port_attr(c"dosweight")?.Port_multiply(&ntoolow)?)?;
        self.Port_set_attr(c"nelect", &nelect)?;
        Ok(accepted)
    }

    unsafe fn Port_cached(
        &self,
        Port_probe: &CStr,
        Port_name: &CStr,
        Port_compute: impl FnOnce() -> Port_result<Self>,
    ) -> Port_result<Self> {
        let AttributeError = Port_from(c"builtins", c"AttributeError")?;
        Port_except(
            || self.Port_attr(Port_probe).map(drop),
            &AttributeError,
            |_| self.Port_set_attr(Port_name, &Port_compute()?),
        )?;
        self.Port_attr(Port_name)
    }

    unsafe fn get_lattvec(&self, Port_globals: &Port_object) -> Port_result<Self> {
        self.Port_cached(c"lattvec", c"lattvec", || {
            let Port_cell = self.Port_cell_transpose()?;
            let Angstrom = Port_globals.Port_global(c"Angstrom")?;
            Port_cell.Port_multiply(&Angstrom)
        })
    }

    unsafe fn get_volume(&self, Port_globals: &Port_object) -> Port_result<Self> {
        // The original tests UCVol but assigns and returns UCvol.
        self.Port_cached(c"UCVol", c"UCvol", || {
            let lattvec = self.Port_attr(c"get_lattvec")?.Port_call([])?;
            let np = Port_globals.Port_attr(c"np")?;
            np.Port_attr(c"abs")?.Port_call([&np
                .Port_attr(c"linalg")?
                .Port_attr(c"det")?
                .Port_call([&lattvec])?])
        })
    }

    unsafe fn get_formula_count(&self, Port_globals: &Port_object) -> Port_result<Self> {
        let collections = Port_globals.Port_attr(c"collections")?;
        let counts = collections.Port_attr(c"Counter")?.Port_call([&self
            .Port_attr(c"atoms")?
            .Port_attr(c"get_chemical_symbols")?
            .Port_call([])?])?;
        let functools = Port_globals.Port_attr(c"functools")?;
        let math = Port_globals.Port_attr(c"math")?;
        functools.Port_attr(c"reduce")?.Port_call([
            &math.Port_attr(c"gcd")?,
            &counts.Port_attr(c"values")?.Port_call([])?,
        ])
    }
}

macro_rules! Port_getter {
    ($Port_name:literal, $Port_method:ident, $Port_doc:expr) => {
        Port_method_def!(
            $Port_name,
            Port_entry,
            $Port_doc,
            Port_unary,
            Port_unary_format!($Port_method),
            c"self",
            Port_object::$Port_method,
        )
    };
}

unsafe fn DFTData(Port_globals: &Port_object) -> Port_result<Port_object> {
    // Python evaluates defaults once, when the class is defined.
    let np = Port_globals.Port_attr(c"np")?;
    let emin = np.Port_attr(c"inf")?.Port_attr(c"__neg__")?.Port_call([])?;
    let emax = np.Port_attr(c"inf")?;
    Port_globals.Port_bind(c"Port_bandana_defaults", Port_tuple(&[&emin, &emax])?)?;
    Port_class(
        Port_globals,
        c"DFTData",
        c"Objects of this class hold structural and dynamical information from DFT\n    results in any supported format.\n    ",
        &[],
        &[
            Port_method_def!(
                c"__init__",
                Port_init_data,
                c"Create a DFTData object.".as_ptr(),
                Port_method_call,
                |Port_globals, Port_args, kwargs| {
                    let ([Port_instance, directory, derivatives], args) = Port_args.Port_variadic(
                        kwargs,
                        c"OO|O:__init__",
                        [c"self", c"directory", c"derivatives"],
                        &[&Port_from(c"builtins", c"False")?],
                    )?;
                    Port_instance.__init__(&directory, &derivatives, &args, kwargs, Port_globals)
                },
            ),
            Port_method_def!(
                c"bandana",
                Port_bandana,
                core::ptr::null(),
                Port_method_call,
                |Port_globals, Port_args, Port_kwargs| {
                    let Port_defaults = Port_globals.Port_attr(c"Port_bandana_defaults")?;
                    let [Port_instance, emin, emax] = Port_args.Port_parameters(
                        Port_kwargs,
                        c"O|OO:bandana",
                        [c"self", c"emin", c"emax"],
                        &[&Port_defaults.Port_index(0)?, &Port_defaults.Port_index(1)?],
                    )?;
                    Port_instance.bandana(&emin, &emax, Port_globals)
                },
            ),
            Port_getter!(c"get_lattvec", get_lattvec, core::ptr::null()),
            Port_getter!(c"get_volume", get_volume, core::ptr::null()),
            Port_getter!(
                c"get_formula_count",
                get_formula_count,
                c"Return the number of irreducible formulas in the unit cell.\n\n        Useful for computing molar quantities.\n        ".as_ptr()
            ),
        ],
    )
}

pub(crate) unsafe fn Port_class(
    Port_globals: &Port_object,
    Port_name: &CStr,
    Port_doc: &CStr,
    Port_bases: &[&Port_object],
    Port_methods: &[(&CStr, *mut PyMethodDef)],
) -> Port_result<Port_object> {
    let Port_builtins = Port_import(c"builtins")?;
    let Port_dict = Port_dict()?;
    Port_dict.Port_set_key(c"__module__", &Port_globals.Port_attr(c"__name__")?)?;
    Port_dict.Port_set_key(c"__doc__", &Port_str(Port_doc)?)?;
    for &(Port_name, Port_def) in Port_methods {
        Port_dict.Port_set_key(Port_name, &Port_globals.Port_method(Port_def)?)?;
    }
    let Port_type = Port_builtins.Port_attr(c"type")?.Port_call([
        &Port_str(Port_name)?,
        &Port_tuple(Port_bases)?,
        &Port_dict,
    ])?;
    Port_globals.Port_bind(Port_name, Port_type)
}

static mut PORT_METHODS: [PyMethodDef; 9] = [
    PyMethodDef::Port_keywords(c"register_loader".as_ptr(), Port_register_loader),
    PyMethodDef::Port_keywords(PORT_W2K.Port_get_name(), _get_W2Ksystemname),
    PyMethodDef::Port_keywords(PORT_GENE.Port_get_name(), _get_GENEsystemname),
    PyMethodDef::Port_keywords(PORT_OPENMX.Port_get_name(), _get_OpenMXsystemname),
    PyMethodDef::Port_keywords(PORT_CASTEP.Port_get_name(), _get_CASTEPsystemname),
    PyMethodDef::Port_keywords(PORT_ABINIT.Port_get_name(), _get_ABINITsystemname),
    PyMethodDef::Port_keywords(PORT_ESPRESSO.Port_get_name(), _get_ESPRESSO_filename),
    PyMethodDef::Port_keywords(PORT_GPAW.Port_get_name(), _get_GPAW_filename),
    PyMethodDef::PORT_END,
];

static mut PORT_MODULE: PyModuleDef = PyModuleDef {
    m_doc: c"DFTData supports VASP, Wien2k, GENE, OpenMX, CASTEP, ABINIT, AIMS, Quantum ESPRESSO, GPAW and user-registered loaders.".as_ptr(),
    ..PyModuleDef::Port_new(
        c"dft_forOpenMXloader",
        core::ptr::addr_of_mut!(PORT_METHODS).cast(),
    )
};

unsafe fn Port_init() -> Port_result<Port_object> {
    let Port_globals = Port_module(core::ptr::addr_of_mut!(PORT_MODULE))?;
    for Port_name in [
        c"collections",
        c"functools",
        c"glob",
        c"logging",
        c"math",
        c"os",
        c"ase",
        c"BoltzTraP2",
        c"io_forOpenMXloader",
    ] {
        Port_globals.Port_bind(Port_name, Port_import(Port_name)?)?;
    }
    Port_globals.Port_bind(c"et", Port_import(c"xml.etree.ElementTree")?)?;
    Port_import(c"ase.io.wien2k")?;
    Port_import(c"BoltzTraP2.misc")?;
    Port_import(c"BoltzTraP2.sphere")?;
    Port_globals.Port_bind(c"np", Port_import(c"numpy")?)?;
    let Port_units = Port_import(c"BoltzTraP2.units")?.Port_attr(c"__dict__")?;
    let Port_exports = Port_units
        .Port_attr(c"get")?
        .Port_call([&Port_str(c"__all__")?, &Port_units])?;
    for Port_name in [c"Angstrom", c"Ha", c"Bohr", c"eV"] {
        if Port_exports.Port_contains(Port_name)? {
            Port_globals.Port_bind(Port_name, Port_units.Port_key(Port_name)?)?;
        }
    }
    Port_class(
        &Port_globals,
        c"LoaderError",
        c"Generic exception class for problems in loaders.",
        &[&Port_from(c"builtins", c"Exception")?],
        &[],
    )?;
    Port_globals.Port_bind(c"loaders", Port_list()?)?;
    VASPLoader(&Port_globals)?;
    Wien2kLoader(&Port_globals)?;
    GENELoader(&Port_globals)?;
    OpenMXLoader(&Port_globals)?;
    CASTEPLoader(&Port_globals)?;
    ABINITLoader(&Port_globals)?;
    AIMSLoader(&Port_globals)?;
    Port_globals.Port_bind(c"_ESPRESSO_SCHEMA_KEY", Port_str(_ESPRESSO_SCHEMA_KEY)?)?;
    Port_globals.Port_bind(
        c"_ESPRESSO_SCHEMA_PREFIX",
        Port_str(_ESPRESSO_SCHEMA_PREFIX)?,
    )?;
    ESPRESSOLoader(&Port_globals)?;
    GPAWLoader(&Port_globals)?;
    DFTData(&Port_globals)?;
    Ok(Port_globals)
}

#[export_name = "PyInit_dft_forOpenMXloader"]
unsafe extern "C" fn Port_init_dft_forOpenMXloader() -> *mut PyObject {
    Port_return(Port_init())
}
