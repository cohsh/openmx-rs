// Grid output from OutData.c and OutData_Binary.c. Each original writer
// owns its FILE type, title format, data encoding and rank merge.
use super::super::Set_XC_Grid::Port_xc_grid;
use super::{
    cos, fclose, fileno, fopen, fp_bsize, fprintf, fsync, log10, printf, setvbuf, sin, sprintf,
    strcat, BohrR, CGlobals, Host_ID, FILE, YOUSO10, _IOFBF,
};
use core::ffi::{c_char, CStr};
use core::ptr::null_mut;

type Name = *mut c_char;
type Suffix = &'static CStr;
type Vector<F> = unsafe extern "C" fn(*mut F, Name, *mut f64, *mut f64, *mut f64, *mut f64);

pub(crate) struct Writer<F> {
    pub extension: *const c_char,
    pub title: unsafe fn(*mut F),
    pub data: unsafe extern "C" fn(*mut F, Name, *mut f64, *mut f64, Name),
    pub vector: unsafe fn() -> Option<Vector<F>>,
}

pub(crate) enum Grid {
    Density(Suffix),
    Partial(unsafe fn()),
    Hartree([Suffix; 1]),
    Neutral([Suffix; 1]),
    Xc([Suffix; 2]),
    Effective([Suffix; 2]),
}

impl Grid {
    fn suffixes(&self) -> &[Suffix] {
        match self {
            Self::Density(_) => &[c".tden", c".den0", c".den1", c".sden", c".dden"],
            Self::Partial(_) => &[c".pden", c".pden0", c".pden1"],
            Self::Hartree(files) | Self::Neutral(files) => files,
            Self::Xc(files) | Self::Effective(files) => files,
        }
    }
}

#[derive(Clone, Copy)]
enum Destination {
    Host,
    Rank(i32),
    Padded(i32, i32),
}

unsafe fn filename(fname: Name, file: *const c_char, dest: Destination) {
    let path = (&raw mut CGlobals::filepath).cast::<c_char>();
    let name = (&raw mut CGlobals::filename).cast::<c_char>();
    match dest {
        Destination::Host => sprintf(fname, c"%s%s%s".as_ptr(), path, name, file),
        Destination::Rank(rank) => sprintf(fname, c"%s%s%s%i".as_ptr(), path, name, file, rank),
        Destination::Padded(rank, digit) => {
            sprintf(fname, c"%s%s%s_%0*i".as_ptr(), path, name, file, digit, rank)
        }
    };
}

// Both binary writers merge the rank files in order after closing their
// own part. The scalar writer waits for the parts before calling this.
pub(crate) unsafe fn merge_parts(
    file: Name, ranks: i32, digit: i32, host: &mut [c_char; 300], part: &mut [c_char; 300],
) -> bool {
    let path = host.as_mut_ptr();
    filename(path, file, Destination::Host);
    let old = fopen(path, c"rb".as_ptr());
    if !old.is_null() {
        fclose(old);
        super::remove(path);
    }
    for rank in 0..ranks {
        let output = fopen(path, c"ab".as_ptr());
        if output.is_null() {
            return false;
        }
        super::fseek(output, 0, super::SEEK_END);
        filename(part.as_mut_ptr(), file, Destination::Padded(rank, digit));
        let input = fopen(part.as_ptr(), c"rb".as_ptr());
        if !input.is_null() {
            loop {
                let byte = super::getc(input);
                if byte == super::EOF {
                    break;
                }
                super::putc(byte, output);
            }
            fclose(input);
        }
        fclose(output);
    }
    true
}

unsafe fn open(file: *const c_char, dest: Destination, mode: *const c_char, buf: Name) -> *mut FILE {
    let mut fname = [0; YOUSO10 as usize];
    let fname = fname.as_mut_ptr();
    filename(fname, file, dest);
    let fp = fopen(fname, mode);
    if !fp.is_null() && !buf.is_null() {
        setvbuf(fp, buf, _IOFBF, fp_bsize as usize);
    }
    fp
}

// The host writes the same XSF table for the Mulliken spin and orbital
// moments, with distinct angles and magnitudes. Only OutData calls fsync.
unsafe fn moments(file: Suffix, buf: Name, orbital: bool, sync: bool) {
    let fp = open(file.as_ptr(), Destination::Host, c"w".as_ptr(), buf);
    if fp.is_null() {
        let message = if orbital {
            c"Failure of saving orbital magnetic moments\n"
        } else {
            c"Failure of saving the Mulliken spin vector\n"
        };
        printf(message.as_ptr());
        return;
    }
    const LATTICE_WIDTH: i32 = 10;
    const ATOM_WIDTH: i32 = 13;
    fprintf(fp, c"CRYSTAL\n".as_ptr());
    fprintf(fp, c"PRIMVEC\n".as_ptr());
    for axis in 1..=3 {
        fprintf(
            fp,
            c" %*.6f %*.6f %*.6f\n".as_ptr(),
            LATTICE_WIDTH,
            BohrR * CGlobals::tv[axis][1],
            LATTICE_WIDTH,
            BohrR * CGlobals::tv[axis][2],
            LATTICE_WIDTH,
            BohrR * CGlobals::tv[axis][3],
        );
    }
    fprintf(fp, c"PRIMCOORD\n".as_ptr());
    fprintf(fp, c"%4d 1\n".as_ptr(), CGlobals::atomnum);
    for ct_AN in 1..=CGlobals::atomnum as isize {
        let i = *CGlobals::WhatSpecies.offset(ct_AN);
        let j = *CGlobals::Spe_WhatAtom.offset(i as isize);
        let (theta, phi, magnitude) = if orbital {
            (
                *CGlobals::Angle0_Orbital.offset(ct_AN),
                *CGlobals::Angle1_Orbital.offset(ct_AN),
                *CGlobals::OrbitalMoment.offset(ct_AN),
            )
        } else {
            (
                *CGlobals::Angle0_Spin.offset(ct_AN),
                *CGlobals::Angle1_Spin.offset(ct_AN),
                *CGlobals::InitN_USpin.offset(ct_AN) - *CGlobals::InitN_DSpin.offset(ct_AN),
            )
        };
        let vx = magnitude * sin(theta) * cos(phi);
        let vy = magnitude * sin(theta) * sin(phi);
        let vz = magnitude * cos(theta);
        let symbol = (&raw mut CGlobals::Atom_Symbol)
            .cast::<[c_char; 4]>()
            .offset(j as isize);
        let xyz = *CGlobals::Gxyz.offset(ct_AN);
        fprintf(
            fp,
            c"%s %*.3E %*.3E %*.3E %*.3E %*.3E %*.3E\n".as_ptr(),
            symbol.cast::<c_char>(),
            ATOM_WIDTH,
            BohrR * *xyz.offset(1),
            ATOM_WIDTH,
            BohrR * *xyz.offset(2),
            ATOM_WIDTH,
            BohrR * *xyz.offset(3),
            ATOM_WIDTH,
            vx,
            ATOM_WIDTH,
            vy,
            ATOM_WIDTH,
            vz,
        );
    }
    if sync {
        fsync(fileno(fp));
    }
    fclose(fp);
}

#[derive(Clone, Copy)]
enum Plane {
    AtomicDifference,
    Total,
    Partial,
    Spin(isize),
    Difference,
    Hartree,
    Neutral,
    Xc(isize),
    Effective(isize),
}

impl Plane {
    // Resolve the grid only after a successful open and the host title.
    // Print_CubeData reads the operation strings without modifying them.
    unsafe fn arguments(self) -> (*mut f64, *mut f64, Name) {
        let density = |spin| *CGlobals::Density_Grid_B.offset(spin);
        let data = match self {
            Self::AtomicDifference => {
                for MN in 0..CGlobals::My_NumGridB_AB as isize {
                    let atomic = CGlobals::ADensity_Grid_B.offset(MN);
                    *atomic = *density(0).offset(MN) + *density(1).offset(MN) - 2.0 * *atomic;
                }
                CGlobals::ADensity_Grid_B
            }
            Self::Total | Self::Partial => {
                if CGlobals::SpinP_switch != 0 {
                    return (density(0), density(1), c"add".as_ptr().cast_mut());
                }
                for MN in 0..CGlobals::My_NumGridB_AB as isize {
                    let value = density(0).offset(MN);
                    *value = 2.0 * *value;
                }
                density(0)
            }
            Self::Spin(spin) => density(spin),
            Self::Difference => return (density(0), density(1), c"diff".as_ptr().cast_mut()),
            Self::Hartree => CGlobals::dVHart_Grid_B,
            Self::Neutral => CGlobals::VNA_Grid_B,
            Self::Xc(spin) => *CGlobals::Vxc_Grid_B.offset(spin),
            Self::Effective(spin) => *CGlobals::Vpot_Grid_B.offset(spin),
        };
        (data, null_mut(), null_mut())
    }
}

impl<F> Writer<F> {
    // Resolve the writer and read the four planes only after opening file10.
    unsafe fn vectors(
        &self,
        file10: Suffix,
        myid: i32,
        rank: Destination,
        mode: *const c_char,
        buf: Name,
        binary: bool,
    ) {
        let dest = if binary { rank } else { Destination::Rank(myid) };
        let buffer = if binary { buf } else { null_mut() };
        let fp = open(file10.as_ptr(), dest, mode, buffer);
        if fp.is_null() {
            printf(c"Failure of saving the electron spin density with a vector\n".as_ptr());
        } else if let Some(write) = (self.vector)() {
            let plane = |s| *CGlobals::Density_Grid_B.offset(s);
            // Both original vector writers only read the suffix.
            write(
                fp.cast(),
                file10.as_ptr().cast_mut(),
                plane(0),
                plane(1),
                plane(2),
                plane(3),
            );
        }
        if myid == Host_ID {
            moments(c".nc.xsf", buf, false, !binary);
            moments(c".nco.xsf", buf, true, !binary);
        }
    }

    pub(crate) unsafe fn write(
        &self,
        grid: Grid,
        override_mode: Option<&CStr>,
        buf: Option<&mut [c_char; fp_bsize as usize]>,
    ) {
        let (numprocs, myid) = crate::native::port_comm_info(CGlobals::mpi_comm_level1.cast());
        let binary = override_mode.is_some();
        let mode = override_mode.map_or((&raw const CGlobals::write_mode).cast(), CStr::as_ptr);
        let rank = if binary && matches!(grid, Grid::Xc(_)) {
            Destination::Rank(myid)
        } else {
            Destination::Padded(myid, log10(numprocs as f64) as i32 + 1)
        };
        let mut files = [[0; YOUSO10 as usize]; 5];
        for (file, suffix) in files.iter_mut().zip(grid.suffixes()) {
            let len = suffix.to_bytes_with_nul().len();
            assert!(len <= file.len());
            suffix.as_ptr().copy_to_nonoverlapping(file.as_mut_ptr(), len);
            strcat(file.as_mut_ptr(), self.extension);
        }
        let [file1, file2, file3, file4, file11] = files.each_mut().map(|s| s.as_mut_ptr());
        let buf = buf.map_or(null_mut(), |b| b.as_mut_ptr());
        let save = |file: Name, plane: Plane| {
            let buffer = if binary || matches!(plane, Plane::AtomicDifference | Plane::Total) {
                buf
            } else {
                null_mut()
            };
            let fp = open(file, rank, mode, buffer);
            if fp.is_null() {
                let message = if matches!(plane, Plane::Partial) {
                    c"Failure of saving total partial electron density\n"
                } else {
                    c"Failure of saving the electron density\n"
                };
                printf(message.as_ptr());
                return;
            }
            if myid == Host_ID {
                (self.title)(fp.cast());
            }
            let (data0, data1, op) = plane.arguments();
            (self.data)(fp.cast(), file, data0, data1, op);
        };

        let spin_files = |up, down| {
            save(up, Plane::Spin(0));
            save(down, Plane::Spin(1));
        };
        let potential = |select: fn(isize) -> Plane| {
            save(file1, select(0));
            if 1 <= CGlobals::SpinP_switch {
                save(file2, select(1));
            }
        };
        match grid {
            Grid::Density(file10) => {
                save(file11, Plane::AtomicDifference);
                save(file1, Plane::Total);
                if Port_xc_grid::spin_limit(CGlobals::SpinP_switch) == 1 {
                    spin_files(file2, file3);
                    save(file4, Plane::Difference);
                }
                if CGlobals::SpinP_switch == 3 {
                    self.vectors(file10, myid, rank, mode, buf, binary);
                }
            }
            Grid::Partial(prepare) => {
                prepare();
                save(file1, Plane::Partial);
                if CGlobals::SpinP_switch == 1 {
                    spin_files(file2, file3);
                }
            }
            Grid::Hartree(_) => save(file1, Plane::Hartree),
            Grid::Neutral(_) => save(file1, Plane::Neutral),
            Grid::Xc(_) => {
                Port_xc_grid::potential(2, 1, myid);
                potential(Plane::Xc);
            }
            Grid::Effective(_) => potential(Plane::Effective),
        }
    }
}

// The caller owns the stream, including its buffer. A field can follow a
// title or another field, and the caller may flush after this function exits.
pub(crate) unsafe fn dimensions() -> [i32; 3] {
    [CGlobals::Ngrid1, CGlobals::Ngrid2, CGlobals::Ngrid3]
}

unsafe fn text_field(fp: *mut FILE, [nx, ny, nz]: [i32; 3], value: impl Fn(usize) -> f64) {
    let mut index = 0;
    for _ in 0..nx {
        for _ in 0..ny {
            for z in 1..=nz {
                fprintf(fp, c"%*.3E".as_ptr(), 13_i32, value(index));
                index += 1;
                if z % 6 == 0 || z == nz {
                    fprintf(fp, c"\n".as_ptr());
                }
            }
        }
    }
}

pub(super) unsafe fn wannier(fp: *mut FILE, data: *const f64) {
    let mut shape = dimensions();
    for (axis, length) in shape.iter_mut().enumerate() {
        *length *= 2 * CGlobals::CWF_Plot_SuperCells[axis] + 1;
    }
    text_field(fp, shape, |i| *data.add(i));
}

pub(super) unsafe fn complex_part(fp: *mut FILE, data: *const super::dcomplex, op: Name) {
    let real = match CStr::from_ptr(op).to_bytes() {
        b"r" => true,
        b"i" => false,
        _ => {
            printf(c"Print_CubeCData: op=%s not supported\n".as_ptr(), op);
            return;
        }
    };
    text_field(fp, dimensions(), |i| {
        let entry = data.add(i);
        if real {
            (*entry).r
        } else {
            (*entry).i
        }
    });
}

pub(crate) unsafe fn orbital(
    fp: *mut FILE,
    data: *mut f64,
    other: *const f64,
    op: Name,
    shape: [i32; 3],
    binary: i32,
) {
    let add = if op.is_null() {
        None
    } else {
        match CStr::from_ptr(op).to_bytes() {
            b"add" => Some(true),
            b"diff" => Some(false),
            _ => {
                printf(c"Print_CubeData: op=%s not supported\n".as_ptr(), op);
                return;
            }
        }
    };
    let sample = |i, operation| {
        let x = *data.add(i);
        match operation {
            None => x,
            Some(true) => x + *other.add(i),
            Some(false) => x - *other.add(i),
        }
    };
    if binary == 0 {
        text_field(fp, shape, |i| sample(i, add));
    } else if binary == 1 {
        let n = shape.into_iter().product::<i32>() as usize;
        // Preserve both in-place operations, including their rounding.
        let update = |plus| {
            for i in 0..n {
                *data.add(i) = sample(i, Some(plus));
            }
        };
        if let Some(plus) = add {
            update(plus);
        }
        super::fwrite(data.cast(), size_of::<f64>(), n, fp);
        if let Some(plus) = add {
            update(!plus);
        }
    }
}
