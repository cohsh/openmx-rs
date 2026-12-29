//! Port of `work/calc_RCP.sh` (and its byte-identical copy
//! `work/work4.0/calc_RCP.sh`), the bash workflow that prepares and runs the
//! density-matrix export of OpenMX for the external FLPQ program twice
//! (`flpq` and the energy-window `flpq_ew`) and finally FLPQViewer.
//!
//! The script's own processing is implemented here: the variable settings,
//! `NAMEDIR=$PWD`, every `cd`/`mkdir`/`cp` with bash's unquoted-expansion
//! word splitting and globbing, the quoted here-documents appended to
//! `INPUT.dat`, the GNU `sed -i 's/^MD\.Type[[:space:]]\+.*/MD.type    nomd/'`
//! edit, the output redirections and every diagnostic. `mpirun` (with the
//! `openmx` and `flpq` executables it starts) and `conda` are external
//! products and are executed with the same argument words, working directory,
//! standard output file and the `PWD`/`OLDPWD` values bash passes. As in the
//! original, the tilde of `"~/program/..."` stays literal (it is quoted when
//! assigned and not expanded in the expansion result).
#![allow(non_snake_case, non_camel_case_types)]

use crate::Port_shell::*;
use std::os::unix::ffi::OsStrExt;
use std::process::Stdio;

/// `sed -i 's/^MD\.Type[[:space:]]\+.*/MD.type    nomd/'` on one file's bytes:
/// in the C locale a line beginning with `MD.Type` and a `[[:space:]]` byte
/// is replaced as a whole.
fn Port_MD_Type_nomd(Port_data: &[u8]) -> Port_Bytes {
    Port_sed_lines(Port_data, &mut |_, Port_line| {
        Some(match Port_line.strip_prefix(b"MD.Type") {
            Some([Port_c, ..]) if Port_isspace(*Port_c) => b"MD.type    nomd".to_vec(),
            _ => Port_line.to_vec(),
        })
    })
}

/// Line numbers of one `### For flpq ###` block of the original.
struct Port_block {
    Port_dir: &'static [u8],
    Port_heredoc: &'static [u8],
    Port_cd1: u32,
    Port_cd2: u32,
    Port_heredoc_line: u32,
    Port_run_o: u32,
    Port_cd3: u32,
    Port_cd4: u32,
    Port_run_f: u32,
}

pub fn Port_main() -> i32 {
    let mut Port_sh = Port_Sh::Port_new();

    // ### Apps, input, output info ###
    let PATH_OPENMX: &[u8] = b"~/program/OpenMX/source";
    let PATH_FLPQ: &[u8] = b"~/program/FLPQ/source";
    let PATH_FLPQV: &[u8] = b"~/program/FLPQViewer";
    let EXE_O = Port_cat(&[PATH_OPENMX, b"/openmx"]);
    let EXE_F = Port_cat(&[PATH_FLPQ, b"/flpq"]);

    let INP_O: &[u8] = b"INPUT.dat";
    let LOG_O: &[u8] = b"RESULT.std";
    let INP_F: &[u8] = b"flpq.inp";
    let LOG_F: &[u8] = b"flpq.log";

    let RUN_O: &[u8] = b"mpirun -np 4";
    let RUN_F: &[u8] = b"mpirun -np 4";

    // ### Workflow ###
    let NAMEDIR = Port_sh.Port_pwd.clone();
    let OMP_NUM_THREADS = std::env::var_os("OMP_NUM_THREADS")
        .map(|Port_v| Port_v.as_bytes().to_vec())
        .unwrap_or_default();

    let Port_blocks = [
        // ### For flpq ###
        Port_block {
            Port_dir: b"flpq",
            Port_heredoc: b"DM.export   on\n",
            Port_cd1: 31,
            Port_cd2: 34,
            Port_heredoc_line: 36,
            Port_run_o: 41,
            Port_cd3: 43,
            Port_cd4: 45,
            Port_run_f: 46,
        },
        // ### For flpq_ew ###
        Port_block {
            Port_dir: b"flpq_ew",
            Port_heredoc:
                b"DM.export   window\nDM.specify.energy.range   on\nDM.energy.range  -3.0  0.0\n",
            Port_cd1: 51,
            Port_cd2: 54,
            Port_heredoc_line: 56,
            Port_run_o: 63,
            Port_cd3: 65,
            Port_cd4: 67,
            Port_run_f: 68,
        },
    ];
    for Port_b in &Port_blocks {
        let Port_sub = Port_cat(&[&NAMEDIR, b"/", Port_b.Port_dir]);
        // cd ${NAMEDIR}
        Port_sh.Port_cd(Port_b.Port_cd1, &Port_sh.Port_argv(&[Port_W::U(&NAMEDIR)]));
        // mkdir ${NAMEDIR}/flpq
        Port_mkdir(&Port_sh, &Port_sh.Port_argv(&[Port_W::U(&Port_sub)]));
        // cp ${INP_O}\# ${NAMEDIR}/flpq/${INP_O}
        let Port_args = Port_sh.Port_argv(&[
            Port_W::Q(&Port_cat(&[INP_O, b"#"])),
            Port_W::U(&Port_cat(&[&Port_sub, b"/", INP_O])),
        ]);
        Port_cp(&Port_sh, &Port_args);
        // cd ${NAMEDIR}/flpq
        Port_sh.Port_cd(Port_b.Port_cd2, &Port_sh.Port_argv(&[Port_W::U(&Port_sub)]));

        // cat << 'EOF' >> ${INP_O}
        Port_redirect(&Port_sh, Port_b.Port_heredoc_line, INP_O, true, || {
            Port_Out::Port_ok(Port_b.Port_heredoc.to_vec())
        });
        // sed -i 's/^MD\.Type[[:space:]]\+.*/MD.type    nomd/' ${INP_O}
        Port_sed_in_place(&Port_sh, &[INP_O.to_vec()], &Port_MD_Type_nomd);

        // $RUN_O $EXE_O $INP_O -nt ${OMP_NUM_THREADS} > $LOG_O
        let Port_args = Port_sh.Port_argv(&[
            Port_W::U(RUN_O),
            Port_W::U(&EXE_O),
            Port_W::U(INP_O),
            Port_W::Q(b"-nt"),
            Port_W::U(&OMP_NUM_THREADS),
        ]);
        Port_sh.Port_run_to(Port_b.Port_run_o, &Port_args, LOG_O);

        // cd ${NAMEDIR}
        Port_sh.Port_cd(Port_b.Port_cd3, &Port_sh.Port_argv(&[Port_W::U(&NAMEDIR)]));
        // cp ${INP_F} ${NAMEDIR}/flpq/${INP_F}
        let Port_args = Port_sh.Port_argv(&[
            Port_W::U(INP_F),
            Port_W::U(&Port_cat(&[&Port_sub, b"/", INP_F])),
        ]);
        Port_cp(&Port_sh, &Port_args);
        // cd ${NAMEDIR}/flpq
        Port_sh.Port_cd(Port_b.Port_cd4, &Port_sh.Port_argv(&[Port_W::U(&Port_sub)]));
        // $RUN_F $EXE_F $INP_F > $LOG_F
        let Port_args = Port_sh.Port_argv(&[Port_W::U(RUN_F), Port_W::U(&EXE_F), Port_W::U(INP_F)]);
        Port_sh.Port_run_to(Port_b.Port_run_f, &Port_args, LOG_F);
    }

    // conda run -n flpqv_env python3 ${PATH_FLPQV}/flpqv/main_flpqv.py chempot.toml
    let Port_args = Port_sh.Port_argv(&[
        Port_W::Q(b"conda"),
        Port_W::Q(b"run"),
        Port_W::Q(b"-n"),
        Port_W::Q(b"flpqv_env"),
        Port_W::Q(b"python3"),
        Port_W::U(&Port_cat(&[PATH_FLPQV, b"/flpqv/main_flpqv.py"])),
        Port_W::Q(b"chempot.toml"),
    ]);
    Port_sh.Port_run(70, &Port_args, Stdio::inherit())
}

#[cfg(test)]
mod Port_tests {
    use super::*;

    #[test]
    fn Port_MD_Type_line_is_replaced() {
        assert_eq!(
            Port_MD_Type_nomd(b"MD.Type  Opt # x\nMD.TypeX\n MD.Type a\nMD.Type\nMD.Type\t"),
            b"MD.type    nomd\nMD.TypeX\n MD.Type a\nMD.Type\nMD.type    nomd"
        );
    }
}
