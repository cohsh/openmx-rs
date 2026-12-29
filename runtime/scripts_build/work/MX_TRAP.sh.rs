//! Rust port of `work/MX_TRAP.sh` (byte-identical copy `work/work4.0/MX_TRAP.sh`):
//! converts an OpenMX `.out` file into the BoltzTraP input files `.energyso`
//! (non-collinear), `.energyup`/`.energydn` (collinear spin) or `.energy`
//! (non-spin), `.struct` and `.intrans` in the directory `$File_Name`.
//!
//! The original's own processing (control flow, every text pipeline, file
//! operations, messages and diagnostics) is implemented natively through
//! `Port_MX_TRAP` and `Port_shell`; only the `ls -c *out` listing calls the
//! external `ls`. Original statements are referenced by their line numbers in
//! the script.
//!
//! Concurrency: the eight `for ... done &` loops run concurrently and their
//! output is written in launch order, one of the original's interleavings
//! (the original's `kloop kx ky kz` lines interleave nondeterministically).
//! Every other `cmd &` runs in launch order (`wait` is a no-op). The pairs
//! `rm $File_Name.energyup &` / `touch $File_Name.energyup &` (lines 751-752)
//! and `.energydn` (1388-1389) race in the original: the launch order used
//! here prints the `rm: cannot remove` diagnostic and leaves the file, which
//! `cat ... >` overwrites later in both schedules.
//!
//! The collinear loops of chunks 2-8 and the last k point use `more` (lines
//! 871ff., 1322). Into a pipe, util-linux 2.39.3 `more` first copies what is
//! left of its standard input and then writes a `::::::::::::::` banner before
//! the file, unless standard input is a terminal. These loops have the standard
//! input of the script (see `Port_source`), so their blocks of `.energyup`/
//! `.energydn`/`.energy` and that of the last k point carry the banner lines
//! and a count three larger when the script does not read a terminal. Lines
//! after the answer go to the first `more` that runs, in the original as here.
#![allow(
    non_snake_case,
    non_camel_case_types,
    unused_variables,
    unused_assignments
)]

use crate::Port_MX_TRAP::*;
use crate::Port_shell::*;

/// The original script body; returns its exit status.
pub fn Port_main() -> i32 {
    let mut Port_shell = Port_Sh::Port_new();
    let (outputfile, File_Name, Path) = match Port_prologue(&mut Port_shell, b"-e", true) {
        Ok(Port_v) => Port_v,
        Err(Port_status) => return Port_status,
    };
    let Port_sh = &Port_shell;
    // 25: spinpolarization_swich=$(grep scf.SpinPolarization $outputfile | ...)
    let spinpolarization_swich = Port_spin_switch(Port_sh, &outputfile);
    // 27-35
    if Port_spin_is(Port_sh, &spinpolarization_swich, 27, &[b"NC"]) {
        Port_sh.Port_print(&Port_echo(&[
            b"-e".to_vec(),
            b"scf.SpinPolarization is Non-colliner".to_vec(),
        ]));
    } else {
        Port_sh.Port_print(&Port_echo(&[
            b"-e".to_vec(),
            b"scf.SpinPolarization is colliner".to_vec(),
        ]));
    }
    let Port_f = |Port_suffix: &[u8]| Port_cat(&[&File_Name, Port_suffix]);
    let Port_u = |Port_word: &[u8]| Port_sh.Port_argv(&[Port_W::U(Port_word)]);
    if Port_spin_is(Port_sh, &spinpolarization_swich, 39, &[b"NC"]) {
        // ####Start:::Non-colliner######
        Port_sh.Port_print(&Port_echo(&[
            b"-e".to_vec(),
            b"Please wait. Generating .energy file ...".to_vec(),
        ]));
        let Port_epilogue = Port_Epilogue {
            Port_upper_unit: false,
            Port_struct_message: b".struct file for BoltzTraP has been generated.\\n",
            Port_electron_first: false,
            Port_tmax_gap: b"                 ",
            Port_intrans_message: Some(b".intrans file for BoltzTraP has been generated\\n"),
            Port_lines: [660, 687, 696, 672, 710],
        };
        Port_nc(
            Port_sh,
            &File_Name,
            &outputfile,
            false,
            b".energy file for BoltzTraP has been generated.\\n",
            &Port_epilogue,
        );
    } else {
        // ####Start::Colliner #####
        let Port_spin = Port_collinear_spin(Port_sh, &spinpolarization_swich);
        if Port_spin {
            // ###Up spin####
            Port_spin_half(Port_sh, &File_Name, &outputfile, Port_Half::Port_Up);
            // ###Down spin####
            Port_spin_half(Port_sh, &File_Name, &outputfile, Port_Half::Port_Down);
            // 1992-2076
            let Port_epilogue = Port_Epilogue {
                Port_upper_unit: false,
                Port_struct_message: b".struct file for BoltzTraP has been generated.\\n",
                Port_electron_first: false,
                Port_tmax_gap: b"              ",
                Port_intrans_message: Some(b".intrans file for BoltzTraP has been generated.\\n"),
                Port_lines: [2001, 2029, 2038, 2015, 2053],
            };
            Port_struct_intrans(Port_sh, &Port_epilogue, &File_Name, &outputfile);
            // 2077-2107
            Port_rm_loop_files(
                Port_sh,
                &File_Name,
                &[b".out", b".energy_", b".energydammy_"],
            );
            Port_rm(Port_sh, "", &[b"eigen".to_vec()]);
            Port_rm(Port_sh, "", &[b"eigen2".to_vec()]);
        } else {
            // ##Start::  Average band (up down spin) ###
            Port_sh.Port_print(&Port_echo(&[
                b"-e".to_vec(),
                b"Please wait. Generating .energy file ...".to_vec(),
            ]));
            let (kloopmax, kloooopmax, kloooooopmax) = Port_collinear_points(Port_sh, &outputfile);
            Port_rm(Port_sh, "", &Port_u(&Port_f(b".energy")));
            Port_touch(Port_sh, &Port_u(&Port_f(b".energy")));
            let Port_body = Port_Body {
                Port_label: b"Nospin",
                Port_columns: &[(b"3", 13)],
                Port_space: false,
                Port_energy: b"energy",
                Port_dammy: b"energydammy",
                Port_touch_all: true,
                Port_lines: &[
                    [2192, 2208],
                    [2256, 2272],
                    [2319, 2335],
                    [2381, 2397],
                    [2443, 2459],
                    [2506, 2522],
                    [2569, 2585],
                    [2631, 2647],
                ],
            };
            Port_loops(
                Port_sh,
                &Port_body,
                true,
                &File_Name,
                &outputfile,
                &kloopmax,
                Some(&kloooopmax),
            );
            let Port_energy = Port_f(b".energy");
            Port_join_energies(Port_sh, 2674, &Port_energy, &Port_energy);
            let Port_last = Port_Last {
                Port_columns: &[(b"3", 7)],
                Port_space: false,
                Port_more: true,
                Port_energy_file: &Port_energy,
                Port_touch_again: true,
                Port_lines: [2679, 2689],
            };
            Port_last_k(
                Port_sh,
                &Port_last,
                &File_Name,
                &outputfile,
                &kloopmax,
                &kloooopmax,
            );
            Port_energy_header(Port_sh, Port_last.Port_energy_file, &kloooooopmax);
            Port_sh.Port_print(&Port_echo(&[
                b"-e".to_vec(),
                b".energy file for BoltzTraP has been generated.\\n".to_vec(),
            ]));
            let Port_epilogue = Port_Epilogue {
                Port_upper_unit: true,
                Port_struct_message: b".struct file for BoltzTraP has been generated.\\n",
                Port_electron_first: true,
                Port_tmax_gap: b"                  ",
                Port_intrans_message: Some(b".intrans file for BoltzTraP has been generated.\\n"),
                Port_lines: [2730, 2761, 2770, 2744, 2783],
            };
            Port_struct_intrans(Port_sh, &Port_epilogue, &File_Name, &outputfile);
            Port_rm_loop_files(Port_sh, &File_Name, &[b".out", b".energy_"]);
            Port_rm(Port_sh, "", &Port_u(&Port_f(b".energydammy")));
            Port_rm_loop_files(Port_sh, &File_Name, &[b".energydammy_"]);
            Port_rm(Port_sh, "", &[b"eigen".to_vec()]);
            Port_rm(Port_sh, "", &[b"eigen2".to_vec()]);
        }
    }
    let _ = Path;
    // exit 0
    0
}

#[derive(Clone, Copy, PartialEq)]
enum Port_Half {
    Port_Up,
    Port_Down,
}

/// Lines 746-1378 (up spin) and 1383-1990 (down spin).
fn Port_spin_half(Port_sh: &Port_Sh, File_Name: &[u8], outputfile: &[u8], Port_half: Port_Half) {
    let Port_up = Port_half == Port_Half::Port_Up;
    let Port_f = |Port_suffix: &[u8]| Port_cat(&[File_Name, Port_suffix]);
    let Port_u = |Port_word: &[u8]| Port_sh.Port_argv(&[Port_W::U(Port_word)]);
    let Port_target: &[u8] = if Port_up { b".energyup" } else { b".energydn" };
    let Port_message: &[u8] = if Port_up {
        b"Please wait. Generating .energyup file ..."
    } else {
        b"Please wait. Generating .energydn file ..."
    };
    Port_sh.Port_print(&Port_echo(&[b"-e".to_vec(), Port_message.to_vec()]));
    let (kloopmax, kloooopmax, kloooooopmax) = Port_collinear_points(Port_sh, outputfile);
    // rm  $File_Name.energyup & / touch $File_Name.energyup & (launch order)
    Port_rm(Port_sh, "", &Port_u(&Port_f(Port_target)));
    Port_touch(Port_sh, &Port_u(&Port_f(Port_target)));
    let Port_body = Port_Body {
        Port_label: if Port_up {
            b"Colliner_upspin"
        } else {
            b"Colliner_donwspin"
        },
        Port_columns: if Port_up {
            &[(b"3", 13)]
        } else {
            &[(b"4", 13)]
        },
        Port_space: false,
        Port_energy: b"energy",
        Port_dammy: b"energydammy",
        Port_touch_all: true,
        Port_lines: if Port_up {
            &[
                [824, 840],
                [888, 904],
                [951, 967],
                [1013, 1029],
                [1075, 1091],
                [1138, 1154],
                [1201, 1217],
                [1263, 1279],
            ]
        } else {
            &[
                [1461, 1477],
                [1525, 1541],
                [1588, 1604],
                [1650, 1666],
                [1712, 1728],
                [1775, 1791],
                [1838, 1854],
                [1900, 1916],
            ]
        },
    };
    Port_loops(
        Port_sh,
        &Port_body,
        true,
        File_Name,
        outputfile,
        &kloopmax,
        Some(&kloooopmax),
    );
    Port_join_energies(
        Port_sh,
        if Port_up { 1306 } else { 1943 },
        &Port_f(b".energy"),
        &Port_f(Port_target),
    );
    let Port_last = Port_Last {
        Port_columns: if Port_up { &[(b"3", 7)] } else { &[(b"4", 7)] },
        Port_space: false,
        Port_more: true,
        Port_energy_file: &Port_f(Port_target),
        Port_touch_again: Port_up,
        Port_lines: if Port_up { [1311, 1321] } else { [1948, 1958] },
    };
    Port_last_k(
        Port_sh,
        &Port_last,
        File_Name,
        outputfile,
        &kloopmax,
        &kloooopmax,
    );
    Port_energy_header(Port_sh, Port_last.Port_energy_file, &kloooooopmax);
    let Port_done: &[u8] = if Port_up {
        b".energyup file for BoltzTraP has been generated.\\n"
    } else {
        b".energydn file for BoltzTraP has been generated.\\n"
    };
    Port_sh.Port_print(&Port_echo(&[b"-e".to_vec(), Port_done.to_vec()]));
    if Port_up {
        // 1350-1378
        Port_rm_loop_files(
            Port_sh,
            File_Name,
            &[b".out", b".energy_", b".energydammy_"],
        );
        Port_rm(Port_sh, "", &[b"eigen".to_vec()]);
        Port_rm(Port_sh, "", &[b"eigen2".to_vec()]);
    }
}
