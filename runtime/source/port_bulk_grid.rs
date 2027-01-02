// Bulk orbital grids from OutData.c and OutData_Binary.c. A single
// traversal serves both orbital sets and both output formats.
use super::{
    cos, dcomplex, fclose, fileno, fopen, fp_bsize, fsync, fwrite, printf, setvbuf, sin, sprintf,
    CGlobals, Host_ID, MPI_Barrier, MPI_Reduce, Print_CubeCData_MO, _IOFBF, FILE, MPI_DOUBLE,
    MPI_SUM, PI, YOUSO10,
};
use crate::native::{port_array, port_comm_info, port_free};
use core::ffi::c_char;
use core::mem::size_of;

type Coefficients = *mut *mut dcomplex;

unsafe fn collect(wave: [f64; 3], coeff: Coefficients, [real, imag, rbuf, ibuf]: [*mut f64; 4]) {
    for gn in 0..CGlobals::TNumGrid as isize {
        *rbuf.offset(gn) = 0.0;
        *ibuf.offset(gn) = 0.0;
    }
    for mc in 1..=CGlobals::Matomnum as isize {
        let gc = *CGlobals::M2G.offset(mc) as isize;
        let species = *CGlobals::WhatSpecies.offset(gc);
        let width = *CGlobals::Spe_Total_CNO.offset(species as isize);
        for nc in 0..*CGlobals::GridN_Atom.offset(gc) as isize {
            let [gn, cell] = super::super::Set_XC_Grid::Port_xc_grid::indices(
                mc,
                nc,
                [CGlobals::GridListAtom, CGlobals::CellListAtom],
            )
            .map(|i| i as isize);
            let [l1, l2, l3] = [1, 2, 3].map(|j| -(*(*CGlobals::atv_ijk.offset(cell)).offset(j)));
            let phase = wave[0] * l1 as f64 + wave[1] * l2 as f64 + wave[2] * l3 as f64;
            let si = sin(2.0 * PI * phase);
            let co = cos(2.0 * PI * phase);
            for i in 0..width as isize {
                let c = *(*coeff.offset(gc)).offset(i);
                let re = co * c.r - si * c.i;
                let im = co * c.i + si * c.r;
                let basis = *(*(*CGlobals::Orbs_Grid.offset(mc)).offset(nc)).offset(i) as f64;
                *rbuf.offset(gn) += re * basis;
                *ibuf.offset(gn) += im * basis;
            }
        }
    }
    for (source, target) in [(rbuf, real), (ibuf, imag)] {
        MPI_Reduce(
            source.cast(),
            target.cast(),
            CGlobals::TNumGrid,
            MPI_DOUBLE,
            MPI_SUM,
            Host_ID,
            CGlobals::mpi_comm_level1,
        );
    }
}

pub(crate) unsafe fn write(
    binary: bool,
    extension: *const c_char,
    spin_limit: impl FnOnce(i32) -> i32,
    title: unsafe fn(*mut FILE, f64),
) {
    let (_, rank) = port_comm_info(CGlobals::mpi_comm_level1.cast());
    let count = CGlobals::TNumGrid as usize;
    let combined: *mut dcomplex = if binary {
        core::ptr::null_mut()
    } else {
        port_array(count)
    };
    let planes = [(); 4].map(|_| port_array(count));
    let last = spin_limit(CGlobals::SpinP_switch);
    let mut buf = [0; fp_bsize as usize];
    let mut path = [0; YOUSO10 as usize];
    for occupied in [true, false] {
        let set = if occupied { c"homo" } else { c"lumo" };
        for k in 0..CGlobals::MO_Nkpoint {
            let wave = [1, 2, 3].map(|j| *(*CGlobals::MO_kpoint.offset(k as isize)).offset(j));
            for spin in 0..=last {
                let sizes = if occupied {
                    CGlobals::Bulk_Num_HOMOs
                } else {
                    CGlobals::Bulk_Num_LUMOs
                };
                for orb in 0..*sizes.offset(k as isize) {
                    let bank = if occupied {
                        CGlobals::HOMOs_Coef
                    } else {
                        CGlobals::LUMOs_Coef
                    };
                    let coeff =
                        *(*(*bank.offset(k as isize)).offset(spin as isize)).offset(orb as isize);
                    collect(wave, coeff, planes);
                    // Only the root owns the receive values of MPI_Reduce.
                    if rank == Host_ID {
                        if !binary {
                            for gn in 0..count {
                                (*combined.add(gn)).r = *planes[0].add(gn);
                                (*combined.add(gn)).i = *planes[1].add(gn);
                            }
                        }
                        for (part, plane) in [(c"r", planes[0]), (c"i", planes[1])] {
                            sprintf(
                                path.as_mut_ptr(),
                                c"%s%s.%s%i_%i_%i_%s%s".as_ptr(),
                                (&raw mut CGlobals::filepath).cast::<c_char>(),
                                (&raw mut CGlobals::filename).cast::<c_char>(),
                                set.as_ptr(),
                                k,
                                spin,
                                orb,
                                part.as_ptr(),
                                extension,
                            );
                            let mode = if binary {
                                c"wb".as_ptr()
                            } else {
                                (&raw mut CGlobals::write_mode)
                                    .cast::<c_char>()
                                    .cast_const()
                            };
                            let fp = fopen(path.as_ptr(), mode);
                            if fp.is_null() {
                                printf(c"Failure of saving MOs\n".as_ptr());
                                continue;
                            }
                            if binary {
                                setvbuf(fp, buf.as_mut_ptr(), _IOFBF, buf.len());
                            }
                            title(fp, (**coeff).r);
                            if binary || CGlobals::OutData_bin_flag == 1 {
                                let n = CGlobals::Ngrid1 * CGlobals::Ngrid2 * CGlobals::Ngrid3;
                                fwrite(plane.cast(), size_of::<f64>(), n as usize, fp);
                            } else if CGlobals::OutData_bin_flag == 0 {
                                Print_CubeCData_MO(fp, combined, part.as_ptr().cast_mut());
                            }
                            if !binary {
                                fsync(fileno(fp));
                            }
                            fclose(fp);
                        }
                    }
                    MPI_Barrier(CGlobals::mpi_comm_level1);
                }
            }
        }
    }
    if !binary {
        port_free(combined.cast());
    }
    for plane in planes {
        port_free(plane.cast());
    }
}
