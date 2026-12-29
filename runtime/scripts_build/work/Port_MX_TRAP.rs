//! Rust-only building blocks shared by the ports of `work/MX_TRAP.sh` and
//! `work/MX_TRAP2.sh`: their sed and awk programs and the pipelines that both
//! scripts contain. The shell and the tools themselves are in `Port_shell`.
//! Only the display listings (`ls -c *out` and the final `ls`) call the
//! external `ls` product.
//!
//! The eight `for ... done &` loops of a branch run concurrently in worker
//! threads, as in the original; their files are disjoint and their output is
//! captured and written in launch order. Every other background job
//! (`cmd &`) runs in launch order, so `wait` is a no-op; see the script ports
//! for the races this resolves.
#![allow(non_snake_case, non_camel_case_types)]

use crate::Port_shell::*;
use std::process::Stdio;

// ---------------------------------------------------------------------------
// sed programs of the scripts
// ---------------------------------------------------------------------------

/// `sed 's/[\t ]\+/\t/g'`
pub fn Port_sed_squeeze(Port_data: &[u8]) -> Port_Bytes {
    Port_sed_lines(Port_data, &mut |_, Port_line| {
        let mut Port_new = Vec::with_capacity(Port_line.len());
        let mut Port_in_run = false;
        for &Port_c in Port_line {
            if Port_c == b' ' || Port_c == b'\t' {
                if !Port_in_run {
                    Port_new.push(b'\t');
                    Port_in_run = true;
                }
            } else {
                Port_new.push(Port_c);
                Port_in_run = false;
            }
        }
        Some(Port_new)
    })
}

/// `sed 's/^[ \t]*//'` and `sed -e 's/^[ ]*//g'`: remove the leading bytes that
/// the bracket expression (`Port_set`) holds.
pub fn Port_sed_lstrip(Port_data: &[u8], Port_set: &[u8]) -> Port_Bytes {
    Port_sed_lines(Port_data, &mut |_, Port_line| {
        let Port_k = Port_line
            .iter()
            .take_while(|Port_c| Port_set.contains(Port_c))
            .count();
        Some(Port_line[Port_k..].to_vec())
    })
}

/// `sed -e 's/\(^.*\)/\U\1/'`
pub fn Port_sed_upper(Port_data: &[u8]) -> Port_Bytes {
    if !Port_data.is_ascii() {
        // Its upper case follows the locale.
        Port_outside(b"sed \\U on a byte that is not ASCII");
    }
    Port_data.to_ascii_uppercase()
}

/// `sed '1,2d'`
pub fn Port_sed_delete_1_2(Port_data: &[u8]) -> Port_Bytes {
    Port_sed_lines(Port_data, &mut |Port_n, Port_line| {
        if Port_n <= 2 {
            None
        } else {
            Some(Port_line.to_vec())
        }
    })
}

/// Replacement text of a GNU sed `s` command whose pattern matched the empty
/// string at the beginning of the line.
fn Port_sed_replacement(Port_text: &[u8]) -> Port_Bytes {
    let mut Port_out = Vec::new();
    let mut Port_bytes = Port_text.iter();
    while let Some(&Port_c) = Port_bytes.next() {
        let Port_escaped = (Port_c == b'\\').then(|| Port_bytes.next()).flatten();
        match (Port_c, Port_escaped) {
            (b'&', _) => {}
            (b'\\', Some(b'n')) => Port_out.push(b'\n'),
            (b'\\', Some(&Port_e @ (b'\\' | b'&' | b'/'))) => Port_out.push(Port_e),
            (b'\\' | b'/' | b'\n', _) => {
                Port_outside(&Port_cat(&[b"the sed replacement ", Port_text]))
            }
            _ => Port_out.push(Port_c),
        }
    }
    Port_out
}

/// `sed '1s/^/TEXT/'`
fn Port_sed_prefix_first(Port_data: &[u8], Port_text: &[u8]) -> Port_Bytes {
    let Port_rep = Port_sed_replacement(Port_text);
    Port_sed_lines(Port_data, &mut |Port_n, Port_line| {
        if Port_n == 1 {
            Some(Port_cat(&[&Port_rep, Port_line]))
        } else {
            Some(Port_line.to_vec())
        }
    })
}

// ---------------------------------------------------------------------------
// awk programs of the scripts
// ---------------------------------------------------------------------------

/// The fields of each record, as awk splits them with its default `FS`.
fn Port_records(Port_data: &[u8]) -> Vec<Vec<Port_Bytes>> {
    let (Port_records, _) = Port_lines(Port_data);
    Port_records
        .iter()
        .map(|Port_record| Port_split(Port_record, Port_is_ifs))
        .collect()
}

/// `$N` of an awk record: the empty string beyond the last field.
fn Port_field(Port_fields: &[Port_Bytes], Port_n: usize) -> &[u8] {
    Port_fields
        .get(Port_n - 1)
        .map_or(b"", |Port_f| &Port_f[..])
}

// Port_awk_format represents the scripts' OFMT = "%.14f" by its fixed precision.
const OFMT: Option<usize> = Some(14);

/// `awk '{ OFMT = "%.14f"}{print $1*2}'`
pub fn Port_awk_times2(Port_data: &[u8]) -> Port_Bytes {
    let mut Port_out = Vec::new();
    for Port_fields in Port_records(Port_data) {
        let (Port_v, _) = Port_awk_number(Port_field(&Port_fields, 1));
        Port_out.extend_from_slice(Port_awk_format(Port_v * 2.0, OFMT).as_bytes());
        Port_out.push(b'\n');
    }
    Port_out
}

/// `awk '{ OFMT = "%.14f"}{print $A*c, $B*c, $C*c}'` with c = 1.889725989.
pub fn Port_awk_scale3(Port_data: &[u8], Port_first: usize) -> Port_Bytes {
    let Port_c: f64 = 1.889725989;
    let mut Port_out = Vec::new();
    for Port_fields in Port_records(Port_data) {
        let mut Port_parts = Vec::new();
        for Port_k in 0..3 {
            let (Port_v, _) = Port_awk_number(Port_field(&Port_fields, Port_first + Port_k));
            Port_parts.push(Port_awk_format(Port_v * Port_c, OFMT));
        }
        Port_out.extend_from_slice(Port_parts.join(" ").as_bytes());
        Port_out.push(b'\n');
    }
    Port_out
}

/// `awk '{ OFMT = "%.14f"}{print $1, $2, $3}'`
pub fn Port_awk_fields3(Port_data: &[u8]) -> Port_Bytes {
    let mut Port_out = Vec::new();
    for Port_fields in Port_records(Port_data) {
        for (Port_k, Port_end) in [(1, b' '), (2, b' '), (3, b'\n')] {
            Port_out.extend_from_slice(Port_field(&Port_fields, Port_k));
            Port_out.push(Port_end);
        }
    }
    Port_out
}

/// `awk '/<Atoms.UnitVectors/,/Atoms.UnitVectors>/'`
pub fn Port_awk_unit_vectors(Port_data: &[u8]) -> Port_Bytes {
    let Port_start = Port_compile(b"<Atoms.UnitVectors");
    let Port_stop = Port_compile(b"Atoms.UnitVectors>");
    let mut Port_out = Vec::new();
    let mut Port_in_range = false;
    for Port_record in Port_lines(Port_data).0 {
        if !Port_in_range {
            if Port_start.Port_search(Port_record) {
                Port_out.extend_from_slice(Port_record);
                Port_out.push(b'\n');
                if !Port_stop.Port_search(Port_record) {
                    Port_in_range = true;
                }
            }
        } else {
            Port_out.extend_from_slice(Port_record);
            Port_out.push(b'\n');
            if Port_stop.Port_search(Port_record) {
                Port_in_range = false;
            }
        }
    }
    Port_out
}

/// `awk '{s=($0<0)?-1:1;print int($0*s*1000+0.5)/1000/s;}'`
pub fn Port_awk_round3(Port_data: &[u8]) -> Port_Bytes {
    let mut Port_out = Vec::new();
    for Port_record in Port_lines(Port_data).0 {
        let (Port_v, Port_strnum) = Port_awk_number(Port_record);
        let Port_negative = if Port_strnum {
            Port_v < 0.0
        } else {
            // string comparison of $0 with "0"
            Port_record < &b"0"[..]
        };
        let s: f64 = if Port_negative { -1.0 } else { 1.0 };
        let Port_r = (Port_v * s * 1000.0 + 0.5).trunc() / 1000.0 / s;
        Port_out.extend_from_slice(Port_awk_format(Port_r, None).as_bytes());
        Port_out.push(b'\n');
    }
    Port_out
}

// ---------------------------------------------------------------------------
// Building blocks shared by both scripts (identical original processing)
// ---------------------------------------------------------------------------

/// `` `expr ...` `` assignment: the substitution of expr's output.
pub fn Port_expr_subst(Port_sh: &Port_Sh, Port_words: &[Port_W]) -> Port_Bytes {
    let Port_args = Port_sh.Port_argv(Port_words);
    Port_subst(&Port_expr(Port_sh, &Port_args).Port_data)
}

/// `` `expr $X OPERATOR N` ``
pub fn Port_expr_of(Port_sh: &Port_Sh, Port_x: &[u8], Port_op: &[u8], Port_n: &[u8]) -> Port_Bytes {
    Port_expr_subst(
        Port_sh,
        &[Port_W::U(Port_x), Port_W::Q(Port_op), Port_W::U(Port_n)],
    )
}

/// The operands of `head -n COUNT` and `tail -n COUNT`.
pub fn Port_count(Port_n: &[u8]) -> [Port_Bytes; 2] {
    [b"-n".to_vec(), Port_n.to_vec()]
}

/// `cut -f FIELD` of a pipe.
pub fn Port_cut_field(Port_sh: &Port_Sh, Port_data: &[u8], Port_field: &[u8]) -> Port_Out {
    Port_cut(
        Port_sh,
        &[b"-f".to_vec(), Port_field.to_vec()],
        Some(Port_data),
    )
}

/// `grep PATTERN $FILE`
pub fn Port_grep_file(Port_sh: &Port_Sh, Port_pattern: &[u8], Port_file: &[u8]) -> Port_Out {
    let Port_args = Port_sh.Port_argv(&[Port_W::Q(Port_pattern), Port_W::U(Port_file)]);
    Port_grep(Port_sh, &Port_args, None)
}

/// `grep "kloop="$X$ -A $N $FILE` (or `-B`), or the same without a file on a pipe.
fn Port_grep_k(
    Port_sh: &Port_Sh,
    Port_x: &[u8],
    Port_context: [&[u8]; 2],
    Port_file: &[u8],
    Port_stdin: Option<&[u8]>,
) -> Port_Bytes {
    let Port_args = Port_sh.Port_argv(&[
        Port_W::U(&Port_cat(&[b"kloop=", Port_x, b"$"])),
        Port_W::Q(Port_context[0]),
        Port_W::U(Port_context[1]),
        Port_W::U(Port_file),
    ]);
    Port_grep(Port_sh, &Port_args, Port_stdin).Port_data
}

/// `$(grep PAT -B 2 FILE | head -n 1 | sed 's/[\t ]\+/\t/g' | cut -f 2)`
fn Port_band_count(Port_sh: &Port_Sh, Port_x: &[u8], Port_file: &[u8]) -> Port_Bytes {
    let Port_g = Port_grep_k(Port_sh, Port_x, [b"-B", b"2"], Port_file, None);
    let Port_h = Port_head(Port_sh, &Port_count(b"1"), Some(&Port_g));
    let Port_s = Port_sed_squeeze(&Port_h.Port_data);
    Port_subst(&Port_cut_field(Port_sh, &Port_s, b"2").Port_data)
}

/// Eigenvalue columns of a branch: the `cut -f` field and how many lines its
/// `> test3` (`>>` after the first) stands below `> TEST1`.
pub type Port_Columns<'a> = &'a [(&'a [u8], u32)];

/// One k point of the original: the names in background loop N end in `_N`,
/// those of the `kloop = max` block have no suffix.
struct Port_Block<'a> {
    Port_sh: &'a Port_Sh,
    Port_suffix: &'a [u8],
    /// `paste -d ' '` instead of the default TAB.
    Port_space: bool,
    /// Lines of `> TEST1` and `> test4`; the others follow at fixed distances.
    Port_lines: [u32; 2],
}

/// The files of a block in the order in which it removes them; `eigen` and
/// `eigen2` of the last block stay until the end of the branch.
const PORT_BLOCK_FILES: [&[u8]; 10] = [
    b"test3", b"test4", b"test5", b"TEST1", b"TEST2", b"TEST3", b"TEST4", b"TEST5", b"eigen",
    b"eigen2",
];

impl Port_Block<'_> {
    fn Port_remove(&self, Port_stems: &[&[u8]]) {
        for Port_stem in Port_stems {
            Port_rm(self.Port_sh, "", &[self.Port_name(Port_stem)]);
        }
    }

    fn Port_name(&self, Port_stem: &[u8]) -> Port_Bytes {
        Port_cat(&[Port_stem, self.Port_suffix])
    }

    /// `COMMAND > STEM`
    fn Port_to(&self, Port_line: u32, Port_stem: &[u8], Port_command: impl FnOnce() -> Port_Out) {
        let Port_name = self.Port_name(Port_stem);
        Port_redirect(self.Port_sh, Port_line, &Port_name, false, Port_command);
    }

    fn Port_paste(&self, Port_stems: &[&[u8]]) -> Port_Out {
        let mut Port_args = Vec::new();
        if self.Port_space {
            Port_args.extend([b"-d".to_vec(), b" ".to_vec()]);
        }
        Port_args.extend(Port_stems.iter().map(|Port_stem| self.Port_name(Port_stem)));
        Port_paste(self.Port_sh, &Port_args)
    }

    /// `grep PAT -A 1 FILE | tail -n 1 | sed 's/[\t ]\+/\t/g' | cut -f 3 > TEST1`,
    /// fields 5 and 7 to TEST2 and TEST3, and `paste TEST1 TEST2 TEST3 > TEST4`.
    fn Port_k_vector(&self, Port_x: &[u8], Port_file: &[u8], Port_paste_distance: u32) {
        let Port_sh = self.Port_sh;
        for (Port_distance, Port_column, Port_stem) in [
            (0, &b"3"[..], &b"TEST1"[..]),
            (1, b"5", b"TEST2"),
            (2, b"7", b"TEST3"),
        ] {
            let Port_g = Port_grep_k(Port_sh, Port_x, [b"-A", b"1"], Port_file, None);
            let Port_t = Port_tail(Port_sh, &Port_count(b"1"), Some(&Port_g));
            let Port_s = Port_sed_squeeze(&Port_t.Port_data);
            self.Port_to(self.Port_lines[0] + Port_distance, Port_stem, || {
                Port_cut_field(Port_sh, &Port_s, Port_column)
            });
        }
        self.Port_to(self.Port_lines[0] + Port_paste_distance, b"TEST4", || {
            self.Port_paste(&[b"TEST1", b"TEST2", b"TEST3"])
        });
    }

    /// `ROWS | sed 's/[\t ]\+/\t/g' | cut -fF | awk '{ OFMT = "%.14f"}{print $1*2}' > test3`
    /// for each column.
    fn Port_eigenvalues(&self, Port_columns: Port_Columns, Port_rows: impl Fn() -> Port_Bytes) {
        for (Port_index, (Port_column, Port_distance)) in Port_columns.iter().enumerate() {
            let Port_c = Port_cut_field(self.Port_sh, &Port_sed_squeeze(&Port_rows()), Port_column);
            Port_redirect(
                self.Port_sh,
                self.Port_lines[0] + Port_distance,
                &self.Port_name(b"test3"),
                Port_index > 0,
                || Port_Out::Port_ok(Port_awk_times2(&Port_c.Port_data)),
            );
        }
    }

    /// From `sort -n test3 > test4` to `cat test5 DAMMY >> ENERGY`; `Port_show`
    /// is the `cat FILE |` or `more FILE |` of the count.
    fn Port_energies(
        &self,
        Port_show: impl Fn(&[u8]) -> Port_Bytes,
        Port_dammy: &[u8],
        Port_energy: &[u8],
    ) {
        let Port_sh = self.Port_sh;
        let Port_line = self.Port_lines[1];
        self.Port_to(Port_line, b"test4", || {
            Port_sort_n(Port_sh, &self.Port_name(b"test3"))
        });
        let Port_shown = Port_show(&self.Port_name(b"test4"));
        self.Port_to(Port_line + 1, b"eigen", || {
            Port_wc(Port_sh, &[], Some(&Port_shown))
        });
        let Port_squeezed = Port_sed_squeeze(&Port_show(&self.Port_name(b"eigen")));
        self.Port_to(Port_line + 2, b"eigen2", || {
            Port_cut_field(Port_sh, &Port_squeezed, b"2")
        });
        self.Port_to(Port_line + 3, b"TEST5", || {
            self.Port_paste(&[b"TEST4", b"eigen2"])
        });
        self.Port_to(Port_line + 4, b"test5", || {
            Port_cat_files(
                Port_sh,
                &[self.Port_name(b"TEST5"), self.Port_name(b"test4")],
            )
        });
        Port_redirect(Port_sh, Port_line + 8, Port_energy, true, || {
            let Port_test5 = self.Port_name(b"test5");
            let Port_files = Port_sh.Port_argv(&[Port_W::Q(&Port_test5), Port_W::U(Port_dammy)]);
            Port_cat_files(Port_sh, &Port_files)
        });
    }
}

/// Per-block variation of the eight background k-point loops.
pub struct Port_Body<'a> {
    /// Echo label (`Non-colliner`, `Colliner_upspin`, ...).
    pub Port_label: &'a [u8],
    pub Port_columns: Port_Columns<'a>,
    /// `paste -d ' '` instead of the default TAB.
    pub Port_space: bool,
    /// Accumulated energy file stem (`energyso` or `energy`).
    pub Port_energy: &'a [u8],
    /// Empty companion file stem (`energysodammy` or `energydammy`).
    pub Port_dammy: &'a [u8],
    /// Every loop touches `TEST1_N` ... `test5_N`, not the first alone.
    pub Port_touch_all: bool,
    /// Lines of `> TEST1_N` and `> test4_N` of the eight loops.
    pub Port_lines: &'a [[u32; 2]; 8],
}

/// `kloopmax=$(grep kloop $outputfile | tail -n 1 | cut -c 10-20)`
fn Port_kloopmax(Port_sh: &Port_Sh, outputfile: &[u8]) -> Port_Bytes {
    let Port_g = Port_grep_file(Port_sh, b"kloop", outputfile);
    let Port_t = Port_tail(Port_sh, &Port_count(b"1"), Some(&Port_g.Port_data));
    Port_subst(
        &Port_cut(
            Port_sh,
            &[b"-c".to_vec(), b"10-20".to_vec()],
            Some(&Port_t.Port_data),
        )
        .Port_data,
    )
}

/// The last k point is handled separately in each collinear branch.
pub fn Port_collinear_points(
    Port_sh: &Port_Sh,
    outputfile: &[u8],
) -> (Port_Bytes, Port_Bytes, Port_Bytes) {
    let kloopmax = Port_kloopmax(Port_sh, outputfile);
    let kloooopmax = Port_expr_of(Port_sh, &kloopmax, b"-", b"1");
    let kloooooopmax = Port_expr_of(Port_sh, &kloopmax, b"+", b"1");
    (kloopmax, kloooopmax, kloooooopmax)
}

/// Lines 45-734 of both scripts. Only the paste delimiter and messages differ.
pub fn Port_nc(
    Port_sh: &Port_Sh,
    File_Name: &[u8],
    outputfile: &[u8],
    Port_space: bool,
    Port_message: &[u8],
    Port_epilogue: &Port_Epilogue,
) {
    let Port_f = |Port_suffix: &[u8]| Port_cat(&[File_Name, Port_suffix]);
    let Port_u = |Port_word: &[u8]| Port_sh.Port_argv(&[Port_W::U(Port_word)]);
    let kloopmax = Port_kloopmax(Port_sh, outputfile);
    let Port_parity = Port_expr_of(Port_sh, &kloopmax, b"%", b"2");
    let Port_parity_args =
        Port_sh.Port_argv(&[Port_W::U(&Port_parity), Port_W::Q(b"=="), Port_W::Q(b"0")]);
    let kloopmaxpositive = if Port_sh.Port_test(47, &Port_parity_args) == 0 {
        Port_expr_of(Port_sh, &kloopmax, b"/", b"2")
    } else {
        Port_expr_subst(
            Port_sh,
            &[
                Port_W::Q(b"("),
                Port_W::U(&kloopmax),
                Port_W::Q(b"-"),
                Port_W::Q(b"1"),
                Port_W::Q(b")"),
                Port_W::Q(b"/"),
                Port_W::Q(b"2"),
            ],
        )
    };
    let total_kpoints = Port_expr_of(Port_sh, &kloopmaxpositive, b"+", b"1");
    Port_rm(Port_sh, "", &Port_u(&Port_f(b".energyso")));
    Port_touch(Port_sh, &Port_u(&Port_f(b".energyso")));
    Port_touch(Port_sh, &Port_u(&Port_f(b".energysodammy")));
    let Port_body = Port_Body {
        Port_label: b"Non-colliner",
        Port_columns: &[(b"3", 16)],
        Port_space,
        Port_energy: b"energyso",
        Port_dammy: b"energysodammy",
        Port_touch_all: false,
        Port_lines: &PORT_NC_LINES,
    };
    Port_loops(
        Port_sh,
        &Port_body,
        false,
        File_Name,
        outputfile,
        &kloopmaxpositive,
        None,
    );
    let Port_energy = Port_f(b".energyso");
    Port_join_energies(Port_sh, 609, &Port_energy, &Port_energy);
    Port_energy_header(Port_sh, &Port_energy, &total_kpoints);
    Port_sh.Port_print(&Port_echo(&[b"-e".to_vec(), Port_message.to_vec()]));
    Port_rm_loop_files(
        Port_sh,
        File_Name,
        &[b".energysodammy_", b".energyso_", b".out"],
    );
    Port_struct_intrans(Port_sh, Port_epilogue, File_Name, outputfile);
    Port_rm(Port_sh, "", &Port_u(&Port_f(b".energysodammy")));
}

/// The loops of the non-collinear branch, at the same place in both scripts.
pub const PORT_NC_LINES: [[u32; 2]; 8] = [
    [136, 156],
    [195, 215],
    [255, 275],
    [316, 336],
    [377, 397],
    [438, 458],
    [499, 519],
    [560, 580],
];

/// `cat X | ...` or (`Port_more_flag`) `more X | ...` source of the count
/// pipeline. `more` looks at its standard input, which is that of the script
/// in the background loops too: of a list `A & B & ...` bash gives /dev/null
/// to `A` alone, and the first loop uses `cat`.
fn Port_source(Port_sh: &Port_Sh, Port_more_flag: bool, Port_name: &[u8]) -> Port_Bytes {
    if !Port_more_flag {
        return Port_cat_files(Port_sh, &[Port_name.to_vec()]).Port_data;
    }
    let Port_stdin = Port_sh.Port_rest_of_stdin();
    Port_more(Port_sh, Port_name, Port_stdin.as_deref()).Port_data
}

/// One original background loop `for iN in `seq A B`; do ... done &` over
/// k points, chunk `Port_n` (file suffix `_N`, output copy `.outN`).
fn Port_chunk(
    Port_sh: &Port_Sh,
    Port_body: &Port_Body,
    Port_n: usize,
    Port_more_flag: bool,
    File_Name: &[u8],
    Port_from: &[u8],
    Port_to: &[u8],
) {
    let Port_suffix = Port_cat(&[b"_", Port_n.to_string().as_bytes()]);
    let Port_block = Port_Block {
        Port_sh,
        Port_suffix: &Port_suffix,
        Port_space: Port_body.Port_space,
        Port_lines: Port_body.Port_lines[Port_n - 1],
    };
    let Port_f = |Port_stem: &[u8]| Port_block.Port_name(Port_stem);
    let Port_out_copy = Port_cat(&[File_Name, b".out", Port_n.to_string().as_bytes()]);
    let Port_seq_out = Port_seq(
        Port_sh,
        &Port_sh.Port_argv(&[Port_W::U(Port_from), Port_W::U(Port_to)]),
    );
    let Port_points = Port_split(&Port_seq_out.Port_data, Port_is_ifs);
    let Port_begin = |Port_point: &[u8]| {
        // touch eigen_N & touch eigen2_N & [touch TEST1_N & ... touch test5_N &] wait
        let mut Port_touch_list = vec![Port_f(b"eigen"), Port_f(b"eigen2")];
        if Port_n == 1 || Port_body.Port_touch_all {
            for Port_stem in [
                &b"TEST1"[..],
                b"TEST2",
                b"TEST3",
                b"TEST4",
                b"test3",
                b"test4",
                b"test5",
            ] {
                Port_touch_list.push(Port_f(Port_stem));
            }
        }
        for Port_t in &Port_touch_list {
            Port_touch(Port_sh, std::slice::from_ref(Port_t));
        }
        Port_sh.Port_print(&Port_echo(&[Port_cat(&[
            Port_body.Port_label,
            b"::kloop kx ky kz:",
            Port_point,
            b"/",
            Port_to,
        ])]));
        Port_block.Port_k_vector(Port_point, &Port_out_copy, 5);
    };
    let Port_finish = || {
        let Port_dammy = Port_cat(&[File_Name, b".", Port_body.Port_dammy, &Port_suffix]);
        let Port_energy = Port_cat(&[File_Name, b".", Port_body.Port_energy, &Port_suffix]);
        Port_block.Port_energies(
            |Port_name| Port_source(Port_sh, Port_more_flag, Port_name),
            &Port_dammy,
            &Port_energy,
        );
        Port_block.Port_remove(&PORT_BLOCK_FILES);
        Port_rm(Port_sh, "", &Port_sh.Port_argv(&[Port_W::U(&Port_dammy)]));
        Port_touch(Port_sh, &Port_sh.Port_argv(&[Port_W::U(&Port_dammy)]));
    };

    // The eight subshells bind distinct variables. Only the names change in this pipeline.
    macro_rules! Port_kloop {
        ($i:ident, $j:ident, $ei:ident, $k:ident, $P:ident) => {
            for $i in Port_points {
                Port_begin(&$i);
                let $j = Port_expr_of(Port_sh, &$i, b"+", b"1");
                let $ei = Port_band_count(Port_sh, &$j, &Port_out_copy);
                let $k = Port_expr_of(Port_sh, &$ei, b"+", b"1");
                let $P = Port_expr_of(Port_sh, &$ei, b"+", b"4");
                let Port_ei = Port_sh.Port_argv(&[Port_W::Q(b"-n"), Port_W::U(&$ei)]);
                Port_block.Port_eigenvalues(Port_body.Port_columns, || {
                    let Port_g1 = Port_grep_k(Port_sh, &$i, [b"-A", &$P], &Port_out_copy, None);
                    let Port_g2 = Port_grep_k(Port_sh, &$j, [b"-B", &$k], b"", Some(&Port_g1));
                    Port_head(Port_sh, &Port_ei, Some(&Port_g2)).Port_data
                });
                Port_finish();
            }
        };
    }
    match Port_n {
        1 => Port_kloop!(i, j, ei, k, P),
        2 => Port_kloop!(i2, j2, ei2, k2, P2),
        3 => Port_kloop!(i3, j3, ei3, k3, P3),
        4 => Port_kloop!(i4, j4, ei4, k4, P4),
        5 => Port_kloop!(i5, j5, ei5, k5, P5),
        6 => Port_kloop!(i6, j6, ei6, k6, P6),
        7 => Port_kloop!(i7, j7, ei7, k7, P7),
        8 => Port_kloop!(i8, j8, ei8, k8, P8),
        _ => unreachable!(),
    }
}

/// `#####kloop = max####` block of the collinear branches.
pub struct Port_Last<'a> {
    pub Port_columns: Port_Columns<'a>,
    pub Port_space: bool,
    pub Port_more: bool,
    /// Energy file that receives the last block (`.energyup`, `.energydn`, `.energy`).
    pub Port_energy_file: &'a [u8],
    /// The block ends with `touch $File_Name.energydammy`.
    pub Port_touch_again: bool,
    /// Lines of `> TEST1` and `> test4`.
    pub Port_lines: [u32; 2],
}

pub fn Port_last_k(
    Port_sh: &Port_Sh,
    Port_last: &Port_Last,
    File_Name: &[u8],
    outputfile: &[u8],
    kloopmax: &[u8],
    kloooopmax: &[u8],
) {
    let Port_block = Port_Block {
        Port_sh,
        Port_suffix: b"",
        Port_space: Port_last.Port_space,
        Port_lines: Port_last.Port_lines,
    };
    let Port_dammy = Port_cat(&[File_Name, b".energydammy"]);
    Port_touch(Port_sh, &Port_sh.Port_argv(&[Port_W::U(&Port_dammy)]));
    Port_block.Port_k_vector(kloopmax, outputfile, 4);
    let ei = Port_band_count(Port_sh, kloooopmax, outputfile);
    let U = Port_expr_of(Port_sh, &ei, b"+", b"2");
    let Port_ei = Port_sh.Port_argv(&[Port_W::Q(b"-n"), Port_W::U(&ei)]);
    // grep "kloop="$kloopmax$ -A $U $outputfile | tail -n $ei | ...
    Port_block.Port_eigenvalues(Port_last.Port_columns, || {
        let Port_g = Port_grep_k(Port_sh, kloopmax, [b"-A", &U], outputfile, None);
        Port_tail(Port_sh, &Port_ei, Some(&Port_g)).Port_data
    });
    Port_block.Port_energies(
        |Port_name| Port_source(Port_sh, Port_last.Port_more, Port_name),
        &Port_dammy,
        Port_last.Port_energy_file,
    );
    Port_block.Port_remove(&PORT_BLOCK_FILES[..8]);
    Port_rm(Port_sh, "", &Port_sh.Port_argv(&[Port_W::U(&Port_dammy)]));
    if Port_last.Port_touch_again {
        Port_touch(Port_sh, &Port_sh.Port_argv(&[Port_W::U(&Port_dammy)]));
    }
}

/// `$File_Name.STEM1` to `$File_Name.STEM8`: the files of the eight background
/// loops of a branch.
fn Port_eight<'a>(
    File_Name: &'a [u8],
    Port_stem: &'a [u8],
) -> impl Iterator<Item = Port_Bytes> + 'a {
    (b'1'..=b'8').map(move |Port_n| Port_cat(&[File_Name, Port_stem, &[Port_n]]))
}

/// The files that a branch makes for its background loops: `touch` for the
/// dummy file and the energy file of each, and `cp $outputfile` for `.outN`.
fn Port_make_loop_files(
    Port_sh: &Port_Sh,
    File_Name: &[u8],
    outputfile: &[u8],
    Port_body: &Port_Body,
) {
    for Port_stem in [Port_body.Port_dammy, Port_body.Port_energy] {
        let Port_prefix = Port_cat(&[b".", Port_stem, b"_"]);
        for Port_name in Port_eight(File_Name, &Port_prefix) {
            Port_touch(Port_sh, &Port_sh.Port_argv(&[Port_W::U(&Port_name)]));
        }
    }
    for Port_name in Port_eight(File_Name, b".out") {
        Port_cp(
            Port_sh,
            &Port_sh.Port_argv(&[Port_W::U(outputfile), Port_W::U(&Port_name)]),
        );
    }
}

/// `rm $File_Name.STEM1` to `rm $File_Name.STEM8` for every stem.
pub fn Port_rm_loop_files(Port_sh: &Port_Sh, File_Name: &[u8], Port_stems: &[&[u8]]) {
    for Port_stem in Port_stems {
        for Port_name in Port_eight(File_Name, Port_stem) {
            Port_rm(Port_sh, "", &Port_sh.Port_argv(&[Port_W::U(&Port_name)]));
        }
    }
}

/// `cat F.energy_1 ... F.energy_8 > TARGET`, where `F.energy` is `Port_stem`.
pub fn Port_join_energies(Port_sh: &Port_Sh, Port_line: u32, Port_stem: &[u8], Port_target: &[u8]) {
    Port_redirect(Port_sh, Port_line, Port_target, false, || {
        let Port_parts: Vec<Port_Bytes> = Port_eight(Port_stem, b"_")
            .flat_map(|Port_part| Port_sh.Port_argv(&[Port_W::U(&Port_part)]))
            .collect();
        Port_cat_files(Port_sh, &Port_parts)
    });
}

pub fn Port_energy_header(Port_sh: &Port_Sh, Port_file: &[u8], Port_count: &[u8]) {
    Port_sed_i_prefix(Port_sh, Port_file, Port_count);
    Port_sed_i_prefix(Port_sh, Port_file, b"Energy file of BoltzTrap for OpenMX");
}

/// `sed -i "1s/^/TEXT\n/" FILE`
fn Port_sed_i_prefix(Port_sh: &Port_Sh, Port_file: &[u8], Port_text: &[u8]) {
    let Port_files = Port_sh.Port_argv(&[Port_W::U(Port_file)]);
    let Port_t = Port_cat(&[Port_text, b"\\n"]);
    Port_sed_in_place(Port_sh, &Port_files, &|Port_d: &[u8]| {
        Port_sed_prefix_first(Port_d, &Port_t)
    });
}

/// Variation of the `.struct`/`.intrans` epilogue between the branches.
pub struct Port_Epilogue<'a> {
    /// `| sed -e 's/\(^.*\)/\U\1/' | cat` on the unit and comparison with
    /// `ANG`/`ang` (non-spin branch) instead of `Ang`/`ang`.
    pub Port_upper_unit: bool,
    /// `echo -e "1"` (MX_TRAP.sh) or `echo "1"` (MX_TRAP2.sh); same bytes.
    pub Port_struct_message: &'a [u8],
    /// Electron_number is computed before the temperature block (non-spin).
    pub Port_electron_first: bool,
    /// Spaces between the temperatures and `# Tmax` in the original line.
    pub Port_tmax_gap: &'a [u8],
    /// Final `.intrans` message (`None` where the original line is commented out).
    pub Port_intrans_message: Option<&'a [u8]>,
    /// Original line numbers: the tests of the unit, of `commentoutswitch` and
    /// of `tempswich`, the first `>> .struct` and the first `> .intrans_`.
    pub Port_lines: [u32; 5],
}

/// `$(grep Atoms.UnitVectors.Unit $File_Name.out | sed ... | cut -f 2 [| sed upper | cat])`
fn Port_lattice_unit(Port_sh: &Port_Sh, File_Name: &[u8], Port_upper: bool) -> Port_Bytes {
    let Port_g = Port_grep_file(
        Port_sh,
        b"Atoms.UnitVectors.Unit",
        &Port_cat(&[File_Name, b".out"]),
    );
    let Port_s = Port_sed_lstrip(&Port_sed_squeeze(&Port_g.Port_data), b" \t");
    let mut Port_c = Port_cut_field(Port_sh, &Port_s, b"2").Port_data;
    if Port_upper {
        Port_c = Port_sed_upper(&Port_c);
    }
    Port_subst(&Port_c)
}

/// `$(grep Chemical $outputfile | tail -n 1 | sed | cut -f 6| awk ... $1*2)`
pub fn Port_chemical_potential(Port_sh: &Port_Sh, outputfile: &[u8]) -> Port_Bytes {
    let Port_g = Port_grep_file(Port_sh, b"Chemical", outputfile);
    let Port_t = Port_tail(Port_sh, &Port_count(b"1"), Some(&Port_g.Port_data));
    let Port_c = Port_cut_field(Port_sh, &Port_sed_squeeze(&Port_t.Port_data), b"6");
    Port_subst(&Port_awk_times2(&Port_c.Port_data))
}

/// `$(grep "Number of States" $outputfile | sed | cut -f 6 | awk 'int(...)')`
fn Port_electron_number(Port_sh: &Port_Sh, outputfile: &[u8]) -> Port_Bytes {
    let Port_g = Port_grep_file(Port_sh, b"Number of States", outputfile);
    let Port_c = Port_cut_field(Port_sh, &Port_sed_squeeze(&Port_g.Port_data), b"6");
    Port_subst(&Port_awk_round3(&Port_c.Port_data))
}

/// The `####20170829_added####` temperature block.
fn Port_electronic_temperature(
    Port_sh: &Port_Sh,
    File_Name: &[u8],
    Port_lines: [u32; 5],
) -> Port_Bytes {
    let [_, Port_comment_line, Port_temperature_line, _, _] = Port_lines;
    // `COMMAND > damm`, `$(echo $?)` and `rm damm`, three lines above the test
    let Port_switch = |Port_test_line: u32, Port_command: &dyn Fn() -> Port_Out| {
        let Port_status = Port_redirect(Port_sh, Port_test_line - 3, b"damm", false, Port_command);
        Port_rm(Port_sh, "", &[b"damm".to_vec()]);
        Port_status.to_string().into_bytes()
    };
    let Port_is_0 = |Port_test_line: u32, Port_switch: &[u8]| {
        let Port_args =
            Port_sh.Port_argv(&[Port_W::U(Port_switch), Port_W::Q(b"="), Port_W::Q(b"0")]);
        Port_sh.Port_test(Port_test_line, &Port_args) == 0
    };
    let Port_out_name = Port_cat(&[File_Name, b".out"]);
    let Port_temperature = || Port_grep_file(Port_sh, b"scf.ElectronicTemperature", &Port_out_name);
    let Port_s = Port_sed_lstrip(&Port_sed_squeeze(&Port_temperature().Port_data), b" \t");
    let Port_c = Port_cut_field(Port_sh, &Port_s, b"1");
    let commentoutswitch = Port_switch(Port_comment_line, &|| {
        Port_grep(Port_sh, &[b"#".to_vec()], Some(&Port_c.Port_data))
    });
    if Port_is_0(Port_comment_line, &commentoutswitch) {
        return b"300".to_vec();
    }
    let tempswich = Port_switch(Port_temperature_line, &Port_temperature);
    if Port_is_0(Port_temperature_line, &tempswich) {
        let Port_s3 = Port_sed_lstrip(&Port_sed_squeeze(&Port_temperature().Port_data), b" \t");
        return Port_subst(&Port_cut_field(Port_sh, &Port_s3, b"2").Port_data);
    }
    b"300".to_vec()
}

/// `.struct` and `.intrans` generation shared by all branches.
pub fn Port_struct_intrans(
    Port_sh: &Port_Sh,
    Port_e: &Port_Epilogue,
    File_Name: &[u8],
    outputfile: &[u8],
) {
    let [Port_unit_line, _, _, Port_struct_line, Port_intrans_line] = Port_e.Port_lines;
    let Port_struct = Port_cat(&[File_Name, b".struct"]);
    Port_touch(Port_sh, &Port_sh.Port_argv(&[Port_W::U(&Port_struct)]));
    let LatticeUnit = Port_lattice_unit(Port_sh, File_Name, Port_e.Port_upper_unit);
    // if grep 'a1 =' $outputfile >/dev/null; then
    let Port_a1 = Port_grep_file(Port_sh, b"a1 =", outputfile);
    let (Port_line, Port_vectors) = if Port_a1.Port_status == 0 {
        let Port_g = Port_grep(
            Port_sh,
            &Port_sh.Port_argv(&[
                Port_W::Q(b"a1 = "),
                Port_W::Q(b"-A"),
                Port_W::Q(b"2"),
                Port_W::U(outputfile),
            ]),
            None,
        );
        let Port_s = Port_sed_squeeze(&Port_sed_lstrip(&Port_g.Port_data, b" "));
        let Port_h = Port_head(Port_sh, &Port_count(b"3"), Some(&Port_s));
        (Port_unit_line - 4, Port_awk_scale3(&Port_h.Port_data, 3))
    } else {
        let Port_ang: &[u8] = if Port_e.Port_upper_unit {
            b"ANG"
        } else {
            b"Ang"
        };
        let Port_test = Port_sh.Port_argv(&[
            Port_W::U(&LatticeUnit),
            Port_W::Q(b"="),
            Port_W::Q(Port_ang),
            Port_W::Q(b"-o"),
            Port_W::U(&LatticeUnit),
            Port_W::Q(b"="),
            Port_W::Q(b"ang"),
        ]);
        let Port_is_ang = Port_sh.Port_test(Port_unit_line, &Port_test) == 0;
        let Port_input = Port_awk_input(Port_sh, &Port_sh.Port_argv(&[Port_W::U(outputfile)]));
        let Port_range = Port_awk_unit_vectors(&Port_input.Port_data);
        let Port_nonblank = Port_grep(Port_sh, &[b"\\S".to_vec()], Some(&Port_range));
        let Port_t = Port_tail(Port_sh, &Port_count(b"4"), Some(&Port_nonblank.Port_data));
        let Port_h = Port_head(Port_sh, &Port_count(b"3"), Some(&Port_t.Port_data));
        if Port_is_ang {
            (Port_unit_line + 2, Port_awk_scale3(&Port_h.Port_data, 1))
        } else {
            (Port_unit_line + 5, Port_awk_fields3(&Port_h.Port_data))
        }
    };
    Port_redirect(Port_sh, Port_line, &Port_struct, false, || {
        Port_Out::Port_ok(Port_vectors)
    });
    for (Port_line, Port_text) in [
        (Port_struct_line, &b"1"[..]),
        (Port_struct_line + 1, b"1 0 0 0 1 0 0 0 1"),
    ] {
        Port_redirect(Port_sh, Port_line, &Port_struct, true, || {
            Port_Out::Port_ok(Port_echo(&[Port_text.to_vec()]))
        });
    }
    Port_sed_i_prefix(
        Port_sh,
        &Port_struct,
        b"Structure file of BoltzTrap for OpenMX",
    );
    Port_sh.Port_print(&Port_echo(&[
        b"-e".to_vec(),
        Port_e.Port_struct_message.to_vec(),
    ]));
    let Port_intrans = Port_cat(&[File_Name, b".intrans"]);
    let Port_intrans_ = Port_cat(&[File_Name, b".intrans_"]);
    Port_touch(Port_sh, &Port_sh.Port_argv(&[Port_W::U(&Port_intrans)]));
    Port_touch(Port_sh, &Port_sh.Port_argv(&[Port_W::U(&Port_intrans_)]));
    let Chemicalpotential = Port_chemical_potential(Port_sh, outputfile);
    let (Electron_number, ElectronicTemperature) = if Port_e.Port_electron_first {
        let Port_n = Port_electron_number(Port_sh, outputfile);
        (
            Port_n,
            Port_electronic_temperature(Port_sh, File_Name, Port_e.Port_lines),
        )
    } else {
        let Port_t = Port_electronic_temperature(Port_sh, File_Name, Port_e.Port_lines);
        (Port_electron_number(Port_sh, outputfile), Port_t)
    };
    let Port_texts: Vec<Port_Bytes> = vec![
        b"GENE                      # Format of DOS\\n".to_vec(),
        b"0 0 0 0.0                 # iskip (not presently used) idebug setgap shiftgap\\n".to_vec(),
        Port_cat(&[
            &Chemicalpotential,
            b" 0.0005 0.4 ",
            &Electron_number,
            b"   # Fermilevel (Ry), energygrid, energy span around Fermilevel, number of electrons\\n",
        ]),
        b"CALC                    # CALC (calculate expansion coeff), NOCALC read from file\\n".to_vec(),
        b"10                         # lpfac, number of latt-points per k-point\\n".to_vec(),
        b"BOLTZ                     # run mode (only BOLTZ is supported)\\n".to_vec(),
        b".30                       # (efcut) energy range of chemical potential\\n".to_vec(),
        Port_cat(&[
            &ElectronicTemperature,
            b" ",
            &ElectronicTemperature,
            Port_e.Port_tmax_gap,
            b"# Tmax, temperature grid\\n",
        ]),
        b"-1.                       # energyrange of bands given individual DOS output sig_xxx and dos_xxx (xxx is band number)\\n".to_vec(),
        b"HISTO\\n".to_vec(),
        b"0 0 0 0 0\\n".to_vec(),
        b"1\\n".to_vec(),
        b"0\\n".to_vec(),
    ];
    // A comment and an empty line stand before the last three.
    let Port_distances = (0..10).chain(12..15);
    for (Port_distance, Port_text) in Port_distances.zip(Port_texts) {
        Port_redirect(
            Port_sh,
            Port_intrans_line + Port_distance,
            &Port_intrans_,
            Port_distance > 0,
            || Port_Out::Port_ok(Port_echo(&[b"-e".to_vec(), Port_text])),
        );
    }
    Port_redirect(
        Port_sh,
        Port_intrans_line + 18,
        &Port_intrans,
        false,
        || {
            Port_grep(
                Port_sh,
                &Port_sh.Port_argv(&[
                    Port_W::Q(b"-v"),
                    Port_W::Q(b"^\\s*$"),
                    Port_W::U(&Port_intrans_),
                ]),
                None,
            )
        },
    );
    Port_rm(
        Port_sh,
        "",
        &Port_sh.Port_argv(&[Port_W::U(&Port_intrans_)]),
    );
    if let Some(Port_msg) = Port_e.Port_intrans_message {
        Port_sh.Port_print(&Port_echo(&[b"-e".to_vec(), Port_msg.to_vec()]));
    }
    Port_sh.Port_print(&Port_echo(&[
        b"-e".to_vec(),
        b"Conversion has been finished.\\n".to_vec(),
    ]));
    Port_sh.Port_print(&Port_echo(&[
        b"-e".to_vec(),
        Port_cat(&[b"Directory is ", File_Name, b"\\n"]),
    ]));
}

/// The common prologue up to the spin-polarization test; returns
/// (outputfile, File_Name, Path) or the exit status of the `.out` check.
pub fn Port_prologue(
    Port_sh: &mut Port_Sh,
    Port_echo_e_list: &[u8],
    Port_name_echo_e: bool,
) -> Result<(Port_Bytes, Port_Bytes, Port_Bytes), i32> {
    Port_sh.Port_print(&Port_echo(&[
        Port_echo_e_list.to_vec(),
        b"=========================Outputfile List==========================\\n".to_vec(),
    ]));
    let Port_ls = Port_sh.Port_argv(&[Port_W::Q(b"ls"), Port_W::Q(b"-c"), Port_W::U(b"*out")]);
    Port_sh.Port_run(6, &Port_ls, Stdio::inherit());
    Port_sh.Port_print(&Port_echo(&[
        Port_echo_e_list.to_vec(),
        b"==================================================================\\n".to_vec(),
    ]));
    Port_sh.Port_print(&Port_echo(&[
        b"-n".to_vec(),
        b"Please enter the outputfile name ; Outputfile name = ".to_vec(),
    ]));
    let outputfile = Port_sh.Port_read();
    // if [ `echo $outputfile|grep .out` ] ; then
    let Port_echoed = Port_echo(&Port_sh.Port_argv(&[Port_W::U(&outputfile)]));
    let Port_check =
        Port_subst(&Port_grep(Port_sh, &[b".out".to_vec()], Some(&Port_echoed)).Port_data);
    let Port_test_args = Port_sh.Port_argv(&[Port_W::U(&Port_check)]);
    if Port_sh.Port_test(13, &Port_test_args) != 0 {
        Port_sh.Port_print(&Port_echo(&[b"Enter the .out file!!".to_vec()]));
        return Err(1);
    }
    // File_Name=$(echo [-e] "$outputfile" |  cut -d "." -f 1)
    let mut Port_echo_args = Vec::new();
    if Port_name_echo_e {
        Port_echo_args.push(b"-e".to_vec());
    }
    Port_echo_args.push(outputfile.clone());
    let Port_named = Port_echo(&Port_echo_args);
    let File_Name = Port_subst(
        &Port_cut(
            Port_sh,
            &[b"-d".to_vec(), b".".to_vec(), b"-f".to_vec(), b"1".to_vec()],
            Some(&Port_named),
        )
        .Port_data,
    );
    let Path = Port_subst(&Port_sh.Port_pwd_out());
    Port_sh.Port_print(&Port_echo(&[b"-n".to_vec(), File_Name.clone()]));
    Port_mkdir(Port_sh, &Port_sh.Port_argv(&[Port_W::U(&File_Name)]));
    Port_cp(
        Port_sh,
        &Port_sh.Port_argv(&[Port_W::U(&outputfile), Port_W::U(&File_Name)]),
    );
    let Port_cd_args = Port_sh.Port_argv(&[Port_W::U(&Port_cat(&[&Path, b"/", &File_Name]))]);
    Port_sh.Port_cd(22, &Port_cd_args);
    Port_rm(
        Port_sh,
        "",
        &Port_sh.Port_argv(&[Port_W::U(&Port_cat(&[&File_Name, b".energy"]))]),
    );
    Ok((outputfile, File_Name, Path))
}

/// `$(grep scf.SpinPolarization $outputfile | sed -e 's/^[ ]*//g' | sed ... | cut -f 2 | sed -e 's/\(^.*\)/\U\1/' | cat )`
pub fn Port_spin_switch(Port_sh: &Port_Sh, outputfile: &[u8]) -> Port_Bytes {
    let Port_g = Port_grep_file(Port_sh, b"scf.SpinPolarization", outputfile);
    let Port_s = Port_sed_squeeze(&Port_sed_lstrip(&Port_g.Port_data, b" "));
    let Port_c = Port_cut_field(Port_sh, &Port_s, b"2");
    Port_subst(&Port_sed_upper(&Port_c.Port_data))
}

/// Both scripts test these spellings in the same order on line 743.
pub fn Port_collinear_spin(Port_sh: &Port_Sh, spinpolarization_swich: &[u8]) -> bool {
    Port_spin_is(Port_sh, spinpolarization_swich, 743, &[b"on", b"ON", b"On"])
}

/// The scripts' unquoted comparisons, including the order of the `-o` alternatives.
pub fn Port_spin_is(
    Port_sh: &Port_Sh,
    spinpolarization_swich: &[u8],
    Port_line: u32,
    Port_values: &[&[u8]],
) -> bool {
    let mut Port_words: Vec<Port_W> = Vec::new();
    for (Port_index, Port_value) in Port_values.iter().enumerate() {
        if Port_index > 0 {
            Port_words.push(Port_W::Q(b"-o"));
        }
        Port_words.push(Port_W::U(spinpolarization_swich));
        Port_words.push(Port_W::Q(b"="));
        Port_words.push(Port_W::Q(Port_value));
    }
    Port_sh.Port_test(Port_line, &Port_sh.Port_argv(&Port_words)) == 0
}

/// The seven cuts and the inclusive seq bounds in launch order.
/// The eighth loop ends at kloopmaxpositive (NC) or kloooopmax (collinear).
fn Port_parallel(
    Port_sh: &Port_Sh,
    Port_total: &[u8],
    Port_last: Option<&[u8]>,
) -> [(Port_Bytes, Port_Bytes); 8] {
    let Amari = Port_expr_of(Port_sh, Port_total, b"%", b"8");
    let Amari_2 = Port_expr_of(Port_sh, Port_total, b"-", &Amari);
    let Port_part = |Port_m: u8| {
        Port_expr_subst(
            Port_sh,
            &[
                Port_W::Q(b"("),
                Port_W::U(&Amari_2),
                Port_W::Q(b"/"),
                Port_W::Q(b"8"),
                Port_W::Q(b")"),
                Port_W::Q(b"*"),
                Port_W::Q(&[Port_m]),
            ],
        )
    };
    // Keep the eighth expr lazy: the NC branch only evaluates the first seven.
    let mut Port_parts = (b'1'..=b'8').map(Port_part);
    let Port_cuts: [_; 7] = std::array::from_fn(|_| Port_parts.next().unwrap());
    let [Parallel_1, Parallel_2, Parallel_3, Parallel_4, Parallel_5, Parallel_6, Parallel_7] =
        Port_cuts;
    if Port_last.is_some() {
        // Both scripts evaluate this expr (including its diagnostics) but never read its value.
        let Parallel_8 = Port_parts.next().unwrap();
        drop(Parallel_8);
    }
    let Port_next = |Port_value: &[u8]| Port_expr_of(Port_sh, Port_value, b"+", b"1");
    let Port_ends: [&[u8]; 7] = [
        &Parallel_1,
        &Parallel_2,
        &Parallel_3,
        &Parallel_4,
        &Parallel_5,
        &Parallel_6,
        &Parallel_7,
    ];
    let [Parallel_1_, Parallel_2_, Parallel_3_, Parallel_4_, Parallel_5_, Parallel_6_, Parallel_7_] =
        Port_ends.map(Port_next);
    [
        (b"0".to_vec(), Parallel_1),
        (Parallel_1_, Parallel_2),
        (Parallel_2_, Parallel_3),
        (Parallel_3_, Parallel_4),
        (Parallel_4_, Parallel_5),
        (Parallel_5_, Parallel_6),
        (Parallel_6_, Parallel_7),
        (Parallel_7_, Port_last.unwrap_or(Port_total).to_vec()),
    ]
}

/// The eight background loops of one branch. As in the original they run
/// concurrently (their files are disjoint); each loop's standard output and
/// error are captured and written in launch order once all have finished,
/// which is one of the original's possible interleavings.
pub fn Port_loops(
    Port_sh: &Port_Sh,
    Port_body: &Port_Body,
    Port_more_from_chunk_2: bool,
    File_Name: &[u8],
    outputfile: &[u8],
    Port_total: &[u8],
    Port_last: Option<&[u8]>,
) {
    Port_make_loop_files(Port_sh, File_Name, outputfile, Port_body);
    let Port_ranges = Port_parallel(Port_sh, Port_total, Port_last);
    let Port_outputs: Vec<[Port_Bytes; 2]> = std::thread::scope(|Port_scope| {
        let Port_workers: Vec<_> = Port_ranges
            .iter()
            .enumerate()
            .map(|(Port_index, (Port_from, Port_to))| {
                let Port_n = Port_index + 1;
                std::thread::Builder::new()
                    .name(format!("MX_TRAP-loop-{Port_n}"))
                    .spawn_scoped(Port_scope, move || {
                        Port_capture(|| {
                            Port_chunk(
                                Port_sh,
                                Port_body,
                                Port_n,
                                Port_more_from_chunk_2 && Port_n > 1,
                                File_Name,
                                Port_from,
                                Port_to,
                            )
                        })
                    })
                    .expect("cannot start a background-loop thread")
            })
            .collect();
        Port_workers
            .into_iter()
            .map(|Port_w| Port_w.join().expect("background loop panicked"))
            .collect()
    });
    for [Port_out, Port_err] in Port_outputs {
        Port_sh.Port_print(&Port_out);
        Port_sh.Port_eprint(&Port_err);
    }
}

#[cfg(test)]
mod Port_tests {
    use super::*;

    #[test]
    fn Port_parallel_bounds_with_remainder() {
        let Port_sh = Port_Sh::Port_new();
        for (Port_last, Port_end) in [(None, "19"), (Some(&b"18"[..]), "18")] {
            let Port_ranges = Port_parallel(&Port_sh, b"19", Port_last);
            let Port_expected = [
                ("0", "2"),
                ("3", "4"),
                ("5", "6"),
                ("7", "8"),
                ("9", "10"),
                ("11", "12"),
                ("13", "14"),
                ("15", Port_end),
            ];
            let Port_bounds = Port_ranges.into_iter().zip(Port_expected);
            for ((Port_from, Port_to), (Port_a, Port_b)) in Port_bounds {
                assert_eq!(Port_from, Port_a.as_bytes());
                assert_eq!(Port_to, Port_b.as_bytes());
            }
        }
    }

    #[test]
    fn Port_awk_round3_matches_gawk() {
        assert_eq!(
            Port_awk_round3(b"27.99999999999968\n\n-27.9995\n27.0005\n"),
            b"28\n0\n-28\n27.001\n"
        );
    }

    #[test]
    fn Port_sed_programs() {
        assert_eq!(Port_sed_squeeze(b" \t a  b\t\t c \n"), b"\ta\tb\tc\t\n");
        assert_eq!(Port_sed_lstrip(b" \ta \nb", b" \t"), b"a \nb");
        assert_eq!(Port_sed_lstrip(b" \ta \nb", b" "), b"\ta \nb");
        assert_eq!(Port_sed_upper(b"On\n"), b"ON\n");
        assert_eq!(Port_sed_delete_1_2(b"1\n2\n3\n4"), b"3\n4");
        assert_eq!(Port_sed_prefix_first(b"a\nb\n", b"T\\n"), b"T\na\nb\n");
    }
}
