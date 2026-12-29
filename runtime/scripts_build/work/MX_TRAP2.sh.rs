//! Rust port of `work/MX_TRAP2.sh` (byte-identical copy `work/work4.0/MX_TRAP2.sh`):
//! the BoltzTraP2 variant of MX_TRAP. From an OpenMX `.out` file it builds
//! `$File_Name/$File_Name.MXenergy` and `$File_Name.MXstructure` (read by the
//! bundled BoltzTraP2 loaders) next to a copy of the `.out` file.
//!
//! The original's own processing is implemented natively through
//! `Port_MX_TRAP` and `Port_shell`; only the `ls -c *out` and final `ls`
//! listings call the external `ls`. Original statements are referenced by
//! their line numbers.
//!
//! Concurrency: the eight background loops run concurrently with their output
//! written in launch order; every other `cmd &` runs in launch order, except
//! one pair. In the collinear-spin branch the original races
//! `rm $File_Name.energyup &` against `touch $File_Name.energyup &`
//! (lines 751-752) and never removes `.energyup` afterwards. When its `rm`
//! runs first, the empty `.energyup` stays, line 2277
//! `cp $File_Name.energy* .../$File_Name.energy` receives two sources and a
//! non-directory target and fails, and one broken line is left in `.MXenergy`.
//! When its `touch` runs first, no `.energyup` remains and the copy works. Both
//! happen in the original; the port runs `touch` first, for the usable result.
#![allow(
    non_snake_case,
    non_camel_case_types,
    unused_variables,
    unused_assignments
)]

use crate::Port_MX_TRAP::*;
use crate::Port_shell::*;
use std::process::Stdio;

/// The original script body; returns its exit status.
pub fn Port_main() -> i32 {
    let mut Port_shell = Port_Sh::Port_new();
    let (outputfile, File_Name, Path) = match Port_prologue(&mut Port_shell, b"-e", false) {
        Ok(Port_v) => Port_v,
        Err(Port_status) => return Port_status,
    };
    let Port_sh = &mut Port_shell;
    let spinpolarization_swich = Port_spin_switch(Port_sh, &outputfile);
    if Port_spin_is(Port_sh, &spinpolarization_swich, 27, &[b"NC"]) {
        Port_sh.Port_print(&Port_echo(&[
            b"scf.SpinPolarization is Non-colliner".to_vec()
        ]));
    } else {
        Port_sh.Port_print(&Port_echo(&[b"scf.SpinPolarization is colliner".to_vec()]));
    }
    let Port_f = |Port_suffix: &[u8]| Port_cat(&[&File_Name, Port_suffix]);
    if Port_spin_is(Port_sh, &spinpolarization_swich, 39, &[b"NC"]) {
        Port_sh.Port_print(&Port_echo(&[
            b"Please wait. Generating .MXenergy file ...".to_vec()
        ]));
        let Port_epilogue = Port_Epilogue {
            Port_upper_unit: false,
            Port_struct_message: b".MXstructure file for BoltzTraP2 has been generated.\\n",
            Port_electron_first: false,
            Port_tmax_gap: b"                 ",
            Port_intrans_message: None,
            Port_lines: [660, 687, 696, 672, 710],
        };
        Port_nc(
            Port_sh,
            &File_Name,
            &outputfile,
            true,
            b".MXenergy file for BoltzTraP2 has been generated.\\n",
            &Port_epilogue,
        );
    } else {
        let Port_spin = Port_collinear_spin(Port_sh, &spinpolarization_swich);
        Port_collinear(Port_sh, &File_Name, &outputfile, Port_spin);
    }
    // ###added for BoltzTraP2 (lines 2269-2334)
    let Port_dir = Port_cat(&[&Path, b"/", &File_Name]);
    let Port_btp2 = Port_cat(&[&Port_dir, b"/", &File_Name, b"_BTP2"]);
    let Port_cd_dir = Port_sh.Port_argv(&[Port_W::U(&Port_dir)]);
    Port_sh.Port_cd(2270, &Port_cd_dir);
    Port_mkdir(Port_sh, &Port_sh.Port_argv(&[Port_W::U(&Port_btp2)]));
    Port_cp(
        Port_sh,
        &Port_sh.Port_argv(&[Port_W::U(&outputfile), Port_W::U(&Port_btp2)]),
    );
    Port_cp(
        Port_sh,
        &Port_sh.Port_argv(&[
            Port_W::U(&Port_f(b".energy*")),
            Port_W::U(&Port_cat(&[&Port_btp2, b"/", &File_Name, b".energy"])),
        ]),
    );
    Port_cp(
        Port_sh,
        &Port_sh.Port_argv(&[
            Port_W::U(&Port_f(b".struct")),
            Port_W::U(&Port_cat(&[&Port_btp2, b"/", &File_Name, b".MXstructure"])),
        ]),
    );
    Port_cp(
        Port_sh,
        &Port_sh.Port_argv(&[Port_W::U(&Port_f(b".intrans")), Port_W::U(&Port_btp2)]),
    );
    let Port_cd_btp2 = Port_sh.Port_argv(&[Port_W::U(&Port_btp2)]);
    Port_sh.Port_cd(2281, &Port_cd_btp2);
    // ###structurefile###
    let Port_out = Port_f(b".out");
    let Port_g1 = Port_grep(
        Port_sh,
        &Port_sh.Port_argv(&[
            Port_W::Q(b"<Atoms.SpeciesAndCoordinates"),
            Port_W::Q(b"-A"),
            Port_W::Q(b"50000"),
            Port_W::U(&Port_out),
        ]),
        None,
    );
    let Port_g2 = Port_grep(
        Port_sh,
        &[
            b"Atoms.SpeciesAndCoordinates>".to_vec(),
            b"-B".to_vec(),
            b"50000".to_vec(),
        ],
        Some(&Port_g1.Port_data),
    );
    let Port_g3 = Port_grep(
        Port_sh,
        &[b"-v".to_vec(), b"<Atoms.SpeciesAndCoordinates".to_vec()],
        Some(&Port_g2.Port_data),
    );
    let Port_g4 = Port_grep(
        Port_sh,
        &[b"-v".to_vec(), b"Atoms.SpeciesAndCoordinates>".to_vec()],
        Some(&Port_g3.Port_data),
    );
    let Port_s = Port_sed_squeeze(&Port_sed_lstrip(&Port_g4.Port_data, b" "));
    let Port_c = Port_cut_field(Port_sh, &Port_s, b"2-5");
    Port_redirect(Port_sh, 2284, b"atom_structure", false, || {
        Port_Out::Port_ok(Port_expand_t1(&Port_c.Port_data))
    });
    let Port_counts = Port_wc(Port_sh, &[b"atom_structure".to_vec()], None);
    Port_redirect(Port_sh, 2286, b"atom_structure_2", false, || {
        Port_cut_field(Port_sh, &Port_sed_squeeze(&Port_counts.Port_data), b"2")
    });
    Port_redirect(Port_sh, 2288, b"STU2", false, || {
        Port_cat_files(
            Port_sh,
            &[b"atom_structure_2".to_vec(), b"atom_structure".to_vec()],
        )
    });
    Port_rm(Port_sh, "", &[b"atom_structure".to_vec()]);
    Port_rm(Port_sh, "", &[b"atom_structure_2".to_vec()]);
    let Port_mxs = Port_f(b".MXstructure");
    let Port_stu1 = Port_head(
        Port_sh,
        &Port_sh.Port_argv(&[Port_W::Q(b"-n"), Port_W::Q(b"4"), Port_W::U(&Port_mxs)]),
        None,
    );
    Port_redirect(Port_sh, 2293, b"STU1", false, || Port_stu1);
    Port_redirect(Port_sh, 2295, &Port_mxs, false, || {
        Port_cat_files(Port_sh, &[b"STU1".to_vec(), b"STU2".to_vec()])
    });
    Port_rm(Port_sh, "", &[b"STU1".to_vec()]);
    Port_rm(Port_sh, "", &[b"STU2".to_vec()]);
    // ###energyfile###
    let Port_energy = Port_f(b".energy");
    let Port_en1 = Port_head(
        Port_sh,
        &Port_sh.Port_argv(&[Port_W::Q(b"-n"), Port_W::Q(b"1"), Port_W::U(&Port_energy)]),
        None,
    );
    Port_redirect(Port_sh, 2300, b"EN1", false, || Port_en1);
    let Port_h2 = Port_head(
        Port_sh,
        &Port_sh.Port_argv(&[Port_W::Q(b"-n"), Port_W::Q(b"2"), Port_W::U(&Port_energy)]),
        None,
    );
    Port_redirect(Port_sh, 2301, b"EN2_1", false, || {
        Port_tail(Port_sh, &Port_count(b"1"), Some(&Port_h2.Port_data))
    });
    Port_redirect(Port_sh, 2302, b"EN2_2", false, || {
        Port_Out::Port_ok(Port_echo(&[b"1".to_vec()]))
    });
    let Port_intrans = Port_cat_files(
        Port_sh,
        &Port_sh.Port_argv(&[Port_W::U(&Port_f(b".intrans"))]),
    );
    let Port_h3 = Port_head(Port_sh, &Port_count(b"3"), Some(&Port_intrans.Port_data));
    let Port_t3 = Port_tail(Port_sh, &Port_count(b"1"), Some(&Port_h3.Port_data));
    let Port_s3 = Port_sed_squeeze(&Port_sed_lstrip(&Port_t3.Port_data, b" "));
    Port_redirect(Port_sh, 2303, b"EN2_3", false, || {
        Port_cut_field(Port_sh, &Port_s3, b"1")
    });
    let spinpolarization_swich = Port_spin_switch(Port_sh, &outputfile);
    let Port_values: [&[u8]; 6] = [b"NC", b"nc", b"Nc", b"on", b"On", b"ON"];
    // paste -d ' ' EN2_1 EN2_2 EN2_3 LAST > EN2
    let Port_en2 = |Port_line: u32, Port_last: &[u8]| {
        Port_redirect(Port_sh, Port_line, b"EN2", false, || {
            Port_paste(
                Port_sh,
                &[
                    b"-d".to_vec(),
                    b" ".to_vec(),
                    b"EN2_1".to_vec(),
                    b"EN2_2".to_vec(),
                    b"EN2_3".to_vec(),
                    Port_last.to_vec(),
                ],
            )
        });
    };
    if Port_spin_is(Port_sh, &spinpolarization_swich, 2306, &Port_values) {
        Port_en2(2307, b"EN2_2");
    } else {
        Port_redirect(Port_sh, 2309, b"EN2_4", false, || {
            Port_Out::Port_ok(Port_echo(&[b"0".to_vec()]))
        });
        Port_en2(2310, b"EN2_4");
        Port_rm(Port_sh, "", &[b"EN2_4".to_vec()]);
    }
    Port_redirect(Port_sh, 2316, b"EN3", false, || {
        Port_Out::Port_ok(
            Port_read_operand(Port_sh, "sed", &Port_energy, None)
                .map(|Port_d| Port_sed_delete_1_2(&Port_d))
                .unwrap_or_default(),
        )
    });
    Port_redirect(Port_sh, 2318, &Port_f(b".MXenergy"), false, || {
        Port_cat_files(
            Port_sh,
            &[b"EN1".to_vec(), b"EN2".to_vec(), b"EN3".to_vec()],
        )
    });
    Port_rm(Port_sh, "", &Port_sh.Port_argv(&[Port_W::U(b"EN*")]));
    Port_sh.Port_cd(2322, &Port_cd_dir);
    Port_rm(
        Port_sh,
        "",
        &Port_sh.Port_argv(&[
            Port_W::U(b"*.energy*"),
            Port_W::U(b"*.struct"),
            Port_W::U(b"*.out"),
            Port_W::U(b"*.intrans"),
        ]),
    );
    Port_sh.Port_cd(2324, &Port_cd_btp2);
    Port_cp(
        Port_sh,
        &Port_sh.Port_argv(&[Port_W::U(b"*"), Port_W::U(&Port_dir)]),
    );
    Port_rm(
        Port_sh,
        "",
        &Port_sh.Port_argv(&[Port_W::U(&Port_cat(&[&Port_dir, b"/*.intrans"]))]),
    );
    for Port_pattern in [&b"/*.MXstructure"[..], b"/*.MXenergy"] {
        let Port_files = Port_sh.Port_argv(&[Port_W::U(&Port_cat(&[&Port_dir, Port_pattern]))]);
        Port_sed_in_place(Port_sh, &Port_files, &|Port_d: &[u8]| {
            Port_sed_replace_all(Port_d, b"BoltzTrap", b"BoltzTrap2")
        });
    }
    Port_rm(Port_sh, "-r", &Port_sh.Port_argv(&[Port_W::U(&Port_btp2)]));
    Port_sh.Port_cd(2332, &Port_cd_dir);
    Port_sh.Port_print(&Port_sh.Port_pwd_out());
    Port_rm(
        Port_sh,
        "",
        &Port_sh.Port_argv(&[Port_W::U(&Port_cat(&[&Port_dir, b"/*.energy*"]))]),
    );
    Port_sh.Port_run(2335, &[b"ls".to_vec()], Stdio::inherit());
    // exit 0
    0
}

/// Lines 741-2266: collinear spin (`Port_spin`) or non-spin branch.
fn Port_collinear(Port_sh: &Port_Sh, File_Name: &[u8], outputfile: &[u8], Port_spin: bool) {
    let Port_f = |Port_suffix: &[u8]| Port_cat(&[File_Name, Port_suffix]);
    let Port_u = |Port_word: &[u8]| Port_sh.Port_argv(&[Port_W::U(Port_word)]);
    let Port_message: &[u8] = if Port_spin {
        b"Please wait. Generating .energyup file ..."
    } else {
        b"Please wait. Generating .MXenergy file ..."
    };
    Port_sh.Port_print(&Port_echo(&[Port_message.to_vec()]));
    let (kloopmax, kloooopmax, kloooooopmax) = Port_collinear_points(Port_sh, outputfile);
    if Port_spin {
        // rm  $File_Name.energyup & / touch $File_Name.energyup &, touch
        // first. The test-only `port-test-probes` build runs rm first, the
        // other order that the original shows, so that such runs are compared.
        let Port_files = Port_u(&Port_f(b".energyup"));
        if cfg!(feature = "port-test-probes") {
            Port_rm(Port_sh, "", &Port_files);
            Port_touch(Port_sh, &Port_files);
        } else {
            Port_touch(Port_sh, &Port_files);
            Port_rm(Port_sh, "", &Port_files);
        }
    } else {
        Port_rm(Port_sh, "", &Port_u(&Port_f(b".energy")));
        Port_touch(Port_sh, &Port_u(&Port_f(b".energy")));
    }
    let Port_body = Port_Body {
        Port_label: if Port_spin { b"Colliner" } else { b"Nospin" },
        Port_columns: if Port_spin {
            &[(b"3", 13), (b"4", 15)]
        } else {
            &[(b"3", 13)]
        },
        Port_space: true,
        Port_energy: b"energy",
        Port_dammy: b"energydammy",
        Port_touch_all: true,
        Port_lines: if Port_spin {
            &[
                [824, 843],
                [891, 910],
                [957, 976],
                [1022, 1041],
                [1087, 1106],
                [1153, 1172],
                [1219, 1238],
                [1284, 1302],
            ]
        } else {
            &[
                [1608, 1624],
                [1672, 1688],
                [1735, 1751],
                [1797, 1813],
                [1859, 1875],
                [1922, 1938],
                [1985, 2001],
                [2047, 2063],
            ]
        },
    };
    Port_loops(
        Port_sh,
        &Port_body,
        false,
        File_Name,
        outputfile,
        &kloopmax,
        Some(&kloooopmax),
    );
    let Port_energy = Port_f(b".energy");
    let Port_join_line = if Port_spin { 1329 } else { 2090 };
    Port_join_energies(Port_sh, Port_join_line, &Port_energy, &Port_energy);
    let Port_last = Port_Last {
        Port_columns: if Port_spin {
            &[(b"3", 7), (b"4", 9)]
        } else {
            &[(b"3", 7)]
        },
        Port_space: true,
        Port_more: false,
        Port_energy_file: &Port_energy,
        Port_touch_again: !Port_spin,
        Port_lines: if Port_spin {
            [1334, 1346]
        } else {
            [2095, 2105]
        },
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
    let Port_done: &[u8] = if Port_spin {
        b".energy_upspin+downspin file for BoltzTraP2 has been generated.\\n"
    } else {
        b".MXenergy file for BoltzTraP2 has been generated.\\n"
    };
    Port_sh.Port_print(&Port_echo(&[b"-e".to_vec(), Port_done.to_vec()]));
    let Port_epilogue = Port_Epilogue {
        Port_upper_unit: !Port_spin,
        Port_struct_message: b".MXstructure file for BoltzTraP2 has been generated.\\n",
        Port_electron_first: !Port_spin,
        Port_tmax_gap: if Port_spin {
            b"              "
        } else {
            b"                  "
        },
        Port_intrans_message: None,
        Port_lines: if Port_spin {
            [1417, 1445, 1454, 1431, 1469]
        } else {
            [2146, 2177, 2186, 2160, 2199]
        },
    };
    Port_struct_intrans(Port_sh, &Port_epilogue, File_Name, outputfile);
    Port_rm_loop_files(Port_sh, File_Name, &[b".out", b".energy_"]);
    if !Port_spin {
        Port_rm(Port_sh, "", &Port_u(&Port_f(b".energydammy")));
    }
    Port_rm_loop_files(Port_sh, File_Name, &[b".energydammy_"]);
    Port_rm(Port_sh, "", &[b"eigen".to_vec()]);
    Port_rm(Port_sh, "", &[b"eigen2".to_vec()]);
}
