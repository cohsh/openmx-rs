// Original source: source/ADenBand.c, compiled without -DSIGMAEK.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn input_open(fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_close() -> ::core::ffi::c_int;
    fn input_int(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        defval: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_string(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_char,
        defval: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn input_doublev(
        key: *const ::core::ffi::c_char,
        nret: ::core::ffi::c_int,
        ret: *mut ::core::ffi::c_double,
        defval: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_int;
    fn input_intv(
        key: *const ::core::ffi::c_char,
        nret: ::core::ffi::c_int,
        ret: *mut ::core::ffi::c_int,
        defval: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_find(key: *const ::core::ffi::c_char) -> *mut FILE;
    fn input_last(key: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_string2int(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        nvals: ::core::ffi::c_int,
        strval: *mut *mut ::core::ffi::c_char,
        ivals: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn kgrid_dist(
        x1: ::core::ffi::c_double,
        x2: ::core::ffi::c_double,
        y1: ::core::ffi::c_double,
        y2: ::core::ffi::c_double,
        z1: ::core::ffi::c_double,
        z2: ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn name_Nband(
        fname1: *mut ::core::ffi::c_char,
        fname2: *mut ::core::ffi::c_char,
        l: ::core::ffi::c_int,
    );
    fn EulerAngle_Spin(
        quickcalc_flag: ::core::ffi::c_int,
        Re11: ::core::ffi::c_double,
        Re22: ::core::ffi::c_double,
        Re12: ::core::ffi::c_double,
        Im12: ::core::ffi::c_double,
        Re21: ::core::ffi::c_double,
        Im21: ::core::ffi::c_double,
        Nup: *mut ::core::ffi::c_double,
        Ndown: *mut ::core::ffi::c_double,
        t: *mut ::core::ffi::c_double,
        p: *mut ::core::ffi::c_double,
    );
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type kSpin = Option<unsafe extern "C" fn() -> ::core::ffi::c_int>;
#[inline]
unsafe extern "C" fn __bswap_16(mut __bsx: __uint16_t) -> __uint16_t {
    return (__bsx as ::core::ffi::c_int >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
        as __uint16_t;
}
#[inline]
unsafe extern "C" fn __bswap_32(mut __bsx: __uint32_t) -> __uint32_t {
    return (__bsx & 0xff000000 as __uint32_t) >> 24 as ::core::ffi::c_int
        | (__bsx & 0xff0000 as __uint32_t) >> 8 as ::core::ffi::c_int
        | (__bsx & 0xff00 as __uint32_t) << 8 as ::core::ffi::c_int
        | (__bsx & 0xff as __uint32_t) << 24 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn __bswap_64(mut __bsx: __uint64_t) -> __uint64_t {
    return ((__bsx as ::core::ffi::c_ulonglong & 0xff00000000000000 as ::core::ffi::c_ulonglong)
        >> 56 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff000000000000 as ::core::ffi::c_ulonglong)
            >> 40 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff0000000000 as ::core::ffi::c_ulonglong)
            >> 24 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff00000000 as ::core::ffi::c_ulonglong)
            >> 8 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff000000 as ::core::ffi::c_ulonglong)
            << 8 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff0000 as ::core::ffi::c_ulonglong)
            << 24 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff00 as ::core::ffi::c_ulonglong)
            << 40 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff as ::core::ffi::c_ulonglong)
            << 56 as ::core::ffi::c_int) as __uint64_t;
}
#[inline]
unsafe extern "C" fn __uint16_identity(mut __x: __uint16_t) -> __uint16_t {
    return __x;
}
#[inline]
unsafe extern "C" fn __uint32_identity(mut __x: __uint32_t) -> __uint32_t {
    return __x;
}
#[inline]
unsafe extern "C" fn __uint64_identity(mut __x: __uint64_t) -> __uint64_t {
    return __x;
}
pub const BohrR: ::core::ffi::c_double = 0.529177249f64;

#[no_mangle]
pub unsafe extern "C" fn D2Hex(mut i: ::core::ffi::c_int) -> ::core::ffi::c_char {
    if i < 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_char;
    } else if i < 10 as ::core::ffi::c_int {
        return (i + 48 as ::core::ffi::c_int) as ::core::ffi::c_char;
    } else if i < 16 as ::core::ffi::c_int {
        return (i + 55 as ::core::ffi::c_int) as ::core::ffi::c_char;
    } else {
        return 0 as ::core::ffi::c_char;
    };
}
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut c: ::core::ffi::c_char = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut d0: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    let mut Atom_Num: ::core::ffi::c_int = 0;
    let mut Data_size: ::core::ffi::c_int = 0;
    let mut l_sum: ::core::ffi::c_int = 0;
    let mut l_max: ::core::ffi::c_int = 0;
    let mut l_min: ::core::ffi::c_int = 0;
    let mut Data_l: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Pxyz: [::core::ffi::c_double; 3] = [0.; 3];
    let mut MulP_VecScale: [::core::ffi::c_double; 3] = [0.; 3];
    let mut Num_EA: ::core::ffi::c_int = 0;
    let mut Num_EB: ::core::ffi::c_int = 0;
    let mut EA: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Extract_Atom: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Data_Reduction: ::core::ffi::c_int = 0;
    let mut line_k: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut line_Nk: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Data_k: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Data_kpath: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Data_E: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Data_atomMulP: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut sum_atomMulP: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Re11: ::core::ffi::c_double = 0.;
    let mut Re22: ::core::ffi::c_double = 0.;
    let mut Re12: ::core::ffi::c_double = 0.;
    let mut Im12: ::core::ffi::c_double = 0.;
    let mut Nup: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Ndw: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Ntheta: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Nphi: [::core::ffi::c_double; 2] = [0.; 2];
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut i_vec2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut r_vec: [::core::ffi::c_double; 20] = [0.; 20];
    let mut fname: [::core::ffi::c_char; 256] = [0; 256];
    let mut fname_1: [::core::ffi::c_char; 256] = [0; 256];
    let mut fname_aMulP: [::core::ffi::c_char; 256] = [0; 256];
    let mut fname_out: [::core::ffi::c_char; 256] = [0; 256];
    let mut fname_plot: [::core::ffi::c_char; 256] = [0; 256];
    let mut iR: ::core::ffi::c_int = 0;
    let mut iG: ::core::ffi::c_int = 0;
    let mut iB: ::core::ffi::c_int = 0;
    let mut ColorCode: [::core::ffi::c_char; 7] = [0; 7];
    let mut BandAden_size: ::core::ffi::c_int = 0;
    let mut ADen_Scale: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
    let mut ADen_Max: ::core::ffi::c_double = 0.;
    let mut ADen_Min: ::core::ffi::c_double = 0.;
    let mut switch_dege: ::core::ffi::c_int = 0;
    let mut BandTotal: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut sum_atomMulP_D: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut line_k_D: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Data_E_D: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    if argc == 1 as ::core::ffi::c_int {
        'port_c_scope_13941: {
            printf(
                b"\nCould not find an input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    sprintf(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        *argv.offset(1 as ::core::ffi::c_int as isize),
    );
    input_open(&raw mut fname as *mut ::core::ffi::c_char);
    input_string(
        b"Filename.atomMulP\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fname_aMulP as *mut ::core::ffi::c_char,
        b"default\0" as *const u8 as *const ::core::ffi::c_char,
    );
    input_string(
        b"Filename.xyzdata\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fname_out as *mut ::core::ffi::c_char,
        b"default\0" as *const u8 as *const ::core::ffi::c_char,
    );
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"FermiSurface\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"CircularSearch\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"BandDispersion\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[3 as ::core::ffi::c_int as usize] =
        b"EigenGrid\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[4 as ::core::ffi::c_int as usize] =
        b"TriMesh\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[5 as ::core::ffi::c_int as usize] =
        b"MulPonly\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    i_vec[3 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
    i_vec[4 as ::core::ffi::c_int as usize] = 5 as ::core::ffi::c_int;
    i_vec[5 as ::core::ffi::c_int as usize] = 6 as ::core::ffi::c_int;
    i = input_string2int(
        b"Calc.Type\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Calc_Type,
        6 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    printf(
        b"\nStart \"%s\" Calculation (%d).  \n\0" as *const u8 as *const ::core::ffi::c_char,
        s_vec[(CGlobals::Calc_Type - 1 as ::core::ffi::c_int) as usize],
        CGlobals::Calc_Type,
    );
    r_vec[0 as ::core::ffi::c_int as usize] = 1.0f64;
    r_vec[1 as ::core::ffi::c_int as usize] = 1.0f64;
    r_vec[2 as ::core::ffi::c_int as usize] = 1.0f64;
    input_doublev(
        b"MulP.Vec.Scale\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut MulP_VecScale as *mut ::core::ffi::c_double,
        &raw mut r_vec as *mut ::core::ffi::c_double,
    );
    input_int(
        b"Num.of.Extract.Atom\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut Num_EA,
        1 as ::core::ffi::c_int,
    );
    if Num_EA > 0 as ::core::ffi::c_int {
        'port_c_scope_13668: {
            i_vec2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((Num_EA + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            Extract_Atom = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((Num_EA + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_13671: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_EA {
                    *i_vec2.offset(i as isize) = i + 1 as ::core::ffi::c_int;
                    i += 1;
                }
            }
            input_intv(
                b"Extract.Atom\0" as *const u8 as *const ::core::ffi::c_char,
                Num_EA,
                Extract_Atom,
                i_vec2,
            );
            free(i_vec2 as *mut ::core::ffi::c_void);
        }
    }
    input_int(
        b"Data.Reduction\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut Data_Reduction,
        1 as ::core::ffi::c_int,
    );
    input_int(
        b"Dege\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut switch_dege,
        0 as ::core::ffi::c_int,
    );
    r_vec[0 as ::core::ffi::c_int as usize] = -2.0f64;
    r_vec[1 as ::core::ffi::c_int as usize] = 1.0f64;
    input_doublev(
        b"Energy.Range\0" as *const u8 as *const ::core::ffi::c_char,
        2 as ::core::ffi::c_int,
        &raw mut CGlobals::E_Range as *mut ::core::ffi::c_double,
        &raw mut r_vec as *mut ::core::ffi::c_double,
    );
    if CGlobals::E_Range[0 as ::core::ffi::c_int as usize]
        > CGlobals::E_Range[1 as ::core::ffi::c_int as usize]
    {
        'port_c_scope_13587: {
            d0 = CGlobals::E_Range[0 as ::core::ffi::c_int as usize];
            CGlobals::E_Range[0 as ::core::ffi::c_int as usize] =
                CGlobals::E_Range[1 as ::core::ffi::c_int as usize];
            CGlobals::E_Range[1 as ::core::ffi::c_int as usize] = d0;
        }
    }
    input_int(
        b"Band.Nkpath\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Band_Nkpath,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::Band_Nkpath > 0 as ::core::ffi::c_int {
        'port_c_scope_13191: {
            CGlobals::Band_N_perpath = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_13193: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    *CGlobals::Band_N_perpath.offset(i as isize) = 0 as ::core::ffi::c_int;
                    i += 1;
                }
            }
            CGlobals::Band_kpath = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_13195: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_13439: {
                        let fresh0 = &raw mut *CGlobals::Band_kpath.offset(i as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_13441: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_13445: {
                                    let fresh1 = &raw mut *(*CGlobals::Band_kpath
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh1 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(4 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_13447: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < 4 as ::core::ffi::c_int {
                                            *(*(*CGlobals::Band_kpath.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize) = 0.0f64;
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Band_kname = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_char>() as size_t)
                    .wrapping_mul((CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut ::core::ffi::c_char;
            'port_c_scope_13197: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_13364: {
                        let fresh2 = &raw mut *CGlobals::Band_kname.offset(i as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut *mut ::core::ffi::c_char;
                        'port_c_scope_13366: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_13370: {
                                    let fresh3 = &raw mut *(*CGlobals::Band_kname
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh3 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                                            .wrapping_mul(16 as size_t),
                                    )
                                        as *mut ::core::ffi::c_char;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            fp = input_find(b"<Band.kpath\0" as *const u8 as *const ::core::ffi::c_char);
            if fp != NULL.cast::<FILE>() {
                'port_c_scope_13200: {
                    'port_c_scope_13211: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::Band_Nkpath {
                            'port_c_scope_13234: {
                                fscanf(
                                    fp,
                                    b"%d %lf %lf %lf %lf %lf %lf %s %s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    CGlobals::Band_N_perpath.offset(i as isize)
                                        as *mut ::core::ffi::c_int,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    *(*CGlobals::Band_kname.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    *(*CGlobals::Band_kname.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                );
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"Band.kpath>\0" as *const u8 as *const ::core::ffi::c_char) == 0
                    {
                        'port_c_scope_13214: {
                            printf(
                                b"Format error near Band.kpath>\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            return -(1 as ::core::ffi::c_int);
                        }
                    }
                }
            } else {
                'port_c_scope_13201: {
                    printf(
                        b"<Band.kpath is necessary.\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    return -(1 as ::core::ffi::c_int);
                }
            }
        }
    }
    input_close();
    if i < 0 as ::core::ffi::c_int {
        exit(0 as ::core::ffi::c_int);
    }
    fp = fopen(
        &raw mut fname_aMulP as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast::<FILE>() {
        'port_c_scope_13134: {
            printf(
                b"\nInput filename is \"%s\"  \n\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_aMulP as *mut ::core::ffi::c_char,
            );
        }
    } else {
        'port_c_scope_13135: {
            printf(
                b"Cannot open MulP File. \"%s\" is not found.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut fname_aMulP as *mut ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    fscanf(
        fp,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut Data_size,
    );
    fscanf(
        fp,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut Atom_Num,
    );
    if CGlobals::Calc_Type == 3 as ::core::ffi::c_int {
        'port_c_scope_13013: {
            fscanf(
                fp,
                b" %lf %lf %lf \0" as *const u8 as *const ::core::ffi::c_char,
                (&raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            fscanf(
                fp,
                b" %lf %lf %lf \0" as *const u8 as *const ::core::ffi::c_char,
                (&raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            fscanf(
                fp,
                b" %lf %lf %lf \0" as *const u8 as *const ::core::ffi::c_char,
                (&raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
        }
    }
    EA = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((Atom_Num + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_8813: {
        i = 0 as ::core::ffi::c_int;
        while i <= Atom_Num {
            *EA.offset(i as isize) = 0 as ::core::ffi::c_int;
            i += 1;
        }
    }
    if Num_EA > 0 as ::core::ffi::c_int {
        'port_c_scope_12857: {
            printf(b"Calculate Atom:\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_12859: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_EA {
                    'port_c_scope_12891: {
                        if *Extract_Atom.offset(i as isize) > 0 as ::core::ffi::c_int
                            && *Extract_Atom.offset(i as isize) <= Atom_Num
                        {
                            'port_c_scope_12894: {
                                *EA.offset(
                                    (*Extract_Atom.offset(i as isize) - 1 as ::core::ffi::c_int)
                                        as isize,
                                ) = 1 as ::core::ffi::c_int;
                                printf(
                                    b"%4d \0" as *const u8 as *const ::core::ffi::c_char,
                                    *Extract_Atom.offset(i as isize),
                                );
                            }
                        } else {
                            'port_c_scope_12895: {
                                printf(
                                    b"%4d is illegal value.\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    *Extract_Atom.offset(i as isize),
                                );
                                printf(
                                    b"AtomNum %4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    Atom_Num,
                                );
                            }
                        }
                    }
                    i += 1;
                }
            }
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"MulP Scale:(%10.6lf %10.6lf %10.6lf)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                MulP_VecScale[0 as ::core::ffi::c_int as usize],
                MulP_VecScale[1 as ::core::ffi::c_int as usize],
                MulP_VecScale[2 as ::core::ffi::c_int as usize],
            );
        }
    }
    Data_k = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((Data_size + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_8816: {
        j = 0 as ::core::ffi::c_int;
        while j <= Data_size {
            'port_c_scope_12818: {
                let fresh4 = &raw mut *Data_k.offset(j as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            j += 1;
        }
    }
    Data_l = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((Data_size + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    Data_E = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((Data_size + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    Data_atomMulP = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((Data_size + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_8820: {
        j = 0 as ::core::ffi::c_int;
        while j <= Data_size {
            'port_c_scope_12715: {
                let fresh5 = &raw mut *Data_atomMulP.offset(j as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Atom_Num as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_12717: {
                    i = 0 as ::core::ffi::c_int;
                    while i < Atom_Num {
                        'port_c_scope_12721: {
                            let fresh6 =
                                &raw mut *(*Data_atomMulP.offset(j as isize)).offset(i as isize);
                            *fresh6 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(4 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    line_k = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((Data_size + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_8822: {
        j = 0 as ::core::ffi::c_int;
        while j < Data_size {
            'port_c_scope_12566: {
                'port_c_scope_12567: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        fscanf(
                            fp,
                            b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                            (*Data_k.offset(j as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_double,
                        );
                        i += 1;
                    }
                }
                fscanf(
                    fp,
                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                    Data_l.offset(j as isize) as *mut ::core::ffi::c_int,
                );
                fscanf(
                    fp,
                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                    Data_E.offset(j as isize) as *mut ::core::ffi::c_double,
                );
                'port_c_scope_12570: {
                    i = 0 as ::core::ffi::c_int;
                    while i < Atom_Num {
                        'port_c_scope_12594: {
                            'port_c_scope_12595: {
                                k = 0 as ::core::ffi::c_int;
                                while k < 4 as ::core::ffi::c_int {
                                    fscanf(
                                        fp,
                                        b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                        (*(*Data_atomMulP.offset(j as isize)).offset(i as isize))
                                            .offset(k as isize)
                                            as *mut ::core::ffi::c_double,
                                    );
                                    k += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                if CGlobals::Calc_Type == 3 as ::core::ffi::c_int {
                    fscanf(
                        fp,
                        b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                        line_k.offset(j as isize) as *mut ::core::ffi::c_double,
                    );
                }
            }
            j += 1;
        }
    }
    fclose(fp);
    line_Nk = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    *line_Nk.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
    'port_c_scope_8826: {
        i = 1 as ::core::ffi::c_int;
        while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
            'port_c_scope_12341: {
                *line_Nk.offset(i as isize) = kgrid_dist(
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize),
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize),
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize),
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(2 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize),
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize))
                    .offset(3 as ::core::ffi::c_int as isize),
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(2 as ::core::ffi::c_int as isize))
                    .offset(3 as ::core::ffi::c_int as isize),
                ) + *line_Nk
                    .offset((i - 1 as ::core::ffi::c_int) as isize);
                printf(
                    b"line_Nk[%d]:%10.6lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                    i,
                    *line_Nk.offset(i as isize),
                );
                printf(
                    b"%10.6lf-%10.6lf,%10.6lf-%10.6lf,%10.6lf-%10.6lf\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize),
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize),
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize),
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(2 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize),
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize))
                    .offset(3 as ::core::ffi::c_int as isize),
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(2 as ::core::ffi::c_int as isize))
                    .offset(3 as ::core::ffi::c_int as isize),
                );
            }
            i += 1;
        }
    }
    l_max = *Data_l.offset(0 as ::core::ffi::c_int as isize);
    l_min = *Data_l.offset(0 as ::core::ffi::c_int as isize);
    'port_c_scope_8829: {
        j = 0 as ::core::ffi::c_int;
        while j < Data_size {
            'port_c_scope_12277: {
                if l_min > *Data_l.offset(j as isize) {
                    l_min = *Data_l.offset(j as isize);
                }
                if l_max < *Data_l.offset(j as isize) {
                    l_max = *Data_l.offset(j as isize);
                }
            }
            j += 1;
        }
    }
    CGlobals::l_cal = l_max - l_min + 1 as ::core::ffi::c_int;
    if CGlobals::l_cal < 1 as ::core::ffi::c_int {
        CGlobals::l_cal = 1 as ::core::ffi::c_int;
    }
    printf(
        b"l_min:%4d   l_max:%4d   l_cal:%4d \n\0" as *const u8 as *const ::core::ffi::c_char,
        l_min,
        l_max,
        CGlobals::l_cal,
    );
    BandTotal = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::l_cal as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_8834: {
        l = 0 as ::core::ffi::c_int;
        while l < CGlobals::l_cal {
            *BandTotal.offset(l as isize) = 0.0f64 as ::core::ffi::c_int;
            l += 1;
        }
    }
    sum_atomMulP = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((Data_size + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_8836: {
        j = 0 as ::core::ffi::c_int;
        while j <= Data_size {
            'port_c_scope_12174: {
                let fresh7 = &raw mut *sum_atomMulP.offset(j as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(7 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            j += 1;
        }
    }
    'port_c_scope_8837: {
        j = 0 as ::core::ffi::c_int;
        while j < Data_size {
            'port_c_scope_12085: {
                *(*sum_atomMulP.offset(j as isize)).offset(0 as ::core::ffi::c_int as isize) =
                    0.0f64;
                *(*sum_atomMulP.offset(j as isize)).offset(1 as ::core::ffi::c_int as isize) =
                    0.0f64;
                *(*sum_atomMulP.offset(j as isize)).offset(2 as ::core::ffi::c_int as isize) =
                    0.0f64;
                *(*sum_atomMulP.offset(j as isize)).offset(3 as ::core::ffi::c_int as isize) =
                    0.0f64;
                *(*sum_atomMulP.offset(j as isize)).offset(4 as ::core::ffi::c_int as isize) =
                    0.0f64;
                *(*sum_atomMulP.offset(j as isize)).offset(5 as ::core::ffi::c_int as isize) =
                    0.0f64;
                *(*sum_atomMulP.offset(j as isize)).offset(6 as ::core::ffi::c_int as isize) =
                    0.0f64;
            }
            j += 1;
        }
    }
    strcpy(
        &raw mut fname_1 as *mut ::core::ffi::c_char,
        &raw mut fname_out as *mut ::core::ffi::c_char,
    );
    strcat(
        &raw mut fname_1 as *mut ::core::ffi::c_char,
        b".MulPop\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fp1 = fopen(
        &raw mut fname_1 as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    fprintf(
        fp1,
        b"# kx[Ang-1]   ky[Ang-1]   kz[Ang-1]   Eig[eV]     Num_Ele     Spin_x      Spin_y      Spin_z  \n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    'port_c_scope_8842: {
        l = l_min;
        while l <= l_max {
            'port_c_scope_11157: {
                strcpy(
                    &raw mut fname_1 as *mut ::core::ffi::c_char,
                    &raw mut fname_out as *mut ::core::ffi::c_char,
                );
                strcat(
                    &raw mut fname_1 as *mut ::core::ffi::c_char,
                    b".MulPop\0" as *const u8 as *const ::core::ffi::c_char,
                );
                name_Nband(
                    &raw mut fname_1 as *mut ::core::ffi::c_char,
                    b"_\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    l,
                );
                fp = fopen(
                    &raw mut fname_1 as *mut ::core::ffi::c_char,
                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                fprintf(
                    fp,
                    b"# kx[Ang-1]   ky[Ang-1]   kz[Ang-1]   Eig[eV]     Num_Ele     Spin_x      Spin_y      Spin_z  \n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                k = 0 as ::core::ffi::c_int;
                'port_c_scope_11164: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Data_size {
                        'port_c_scope_11186: {
                            if *Data_l.offset(j as isize) == l {
                                'port_c_scope_11189: {
                                    k += 1;
                                    *(*sum_atomMulP.offset(j as isize))
                                        .offset(0 as ::core::ffi::c_int as isize) = *(*Data_k
                                        .offset(j as isize))
                                    .offset(0 as ::core::ffi::c_int as isize);
                                    *(*sum_atomMulP.offset(j as isize))
                                        .offset(1 as ::core::ffi::c_int as isize) = *(*Data_k
                                        .offset(j as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                                    *(*sum_atomMulP.offset(j as isize))
                                        .offset(2 as ::core::ffi::c_int as isize) = *(*Data_k
                                        .offset(j as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                                    *(*sum_atomMulP.offset(j as isize))
                                        .offset(3 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int as ::core::ffi::c_double;
                                    *(*sum_atomMulP.offset(j as isize))
                                        .offset(4 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int as ::core::ffi::c_double;
                                    *(*sum_atomMulP.offset(j as isize))
                                        .offset(5 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int as ::core::ffi::c_double;
                                    *(*sum_atomMulP.offset(j as isize))
                                        .offset(6 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int as ::core::ffi::c_double;
                                    'port_c_scope_11198: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < Atom_Num {
                                            'port_c_scope_11767: {
                                                if *EA.offset(i as isize) == 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_11770: {
                                                        *(*sum_atomMulP.offset(j as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ) += *(*(*Data_atomMulP
                                                            .offset(j as isize))
                                                        .offset(i as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize);
                                                        *(*sum_atomMulP.offset(j as isize))
                                                            .offset(
                                                                4 as ::core::ffi::c_int as isize,
                                                            ) += *(*(*Data_atomMulP
                                                            .offset(j as isize))
                                                        .offset(i as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                                        *(*sum_atomMulP.offset(j as isize))
                                                            .offset(
                                                                5 as ::core::ffi::c_int as isize,
                                                            ) += *(*(*Data_atomMulP
                                                            .offset(j as isize))
                                                        .offset(i as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                                        *(*sum_atomMulP.offset(j as isize))
                                                            .offset(
                                                                6 as ::core::ffi::c_int as isize,
                                                            ) += *(*(*Data_atomMulP
                                                            .offset(j as isize))
                                                        .offset(i as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize);
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                    if k % Data_Reduction == 0 as ::core::ffi::c_int
                                        || Data_Reduction == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_11201: {
                                            Re11 = *(*sum_atomMulP.offset(j as isize))
                                                .offset(3 as ::core::ffi::c_int as isize);
                                            Re22 = *(*sum_atomMulP.offset(j as isize))
                                                .offset(4 as ::core::ffi::c_int as isize);
                                            Re12 = *(*sum_atomMulP.offset(j as isize))
                                                .offset(5 as ::core::ffi::c_int as isize);
                                            Im12 = *(*sum_atomMulP.offset(j as isize))
                                                .offset(6 as ::core::ffi::c_int as isize);
                                            EulerAngle_Spin(
                                                1 as ::core::ffi::c_int,
                                                Re11,
                                                Re22,
                                                Re12,
                                                Im12,
                                                Re12,
                                                -Im12,
                                                &raw mut Nup as *mut ::core::ffi::c_double,
                                                &raw mut Ndw as *mut ::core::ffi::c_double,
                                                &raw mut Ntheta as *mut ::core::ffi::c_double,
                                                &raw mut Nphi as *mut ::core::ffi::c_double,
                                            );
                                            fprintf(
                                                fp,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*sum_atomMulP.offset(j as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                    / BohrR,
                                            );
                                            fprintf(
                                                fp1,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*sum_atomMulP.offset(j as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                    / BohrR,
                                            );
                                            fprintf(
                                                fp,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*sum_atomMulP.offset(j as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                    / BohrR,
                                            );
                                            fprintf(
                                                fp1,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*sum_atomMulP.offset(j as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                    / BohrR,
                                            );
                                            fprintf(
                                                fp,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*sum_atomMulP.offset(j as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    / BohrR,
                                            );
                                            fprintf(
                                                fp1,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*sum_atomMulP.offset(j as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    / BohrR,
                                            );
                                            fprintf(
                                                fp,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *Data_E.offset(j as isize),
                                            );
                                            fprintf(
                                                fp1,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *Data_E.offset(j as isize),
                                            );
                                            fprintf(
                                                fp,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                Nup[0 as ::core::ffi::c_int as usize]
                                                    + Ndw[0 as ::core::ffi::c_int as usize],
                                            );
                                            fprintf(
                                                fp,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                (Nup[0 as ::core::ffi::c_int as usize]
                                                    - Ndw[0 as ::core::ffi::c_int as usize])
                                                    * sin(Ntheta[0 as ::core::ffi::c_int as usize])
                                                    * cos(Nphi[0 as ::core::ffi::c_int as usize])
                                                    * MulP_VecScale
                                                        [0 as ::core::ffi::c_int as usize],
                                            );
                                            fprintf(
                                                fp,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                (Nup[0 as ::core::ffi::c_int as usize]
                                                    - Ndw[0 as ::core::ffi::c_int as usize])
                                                    * sin(Ntheta[0 as ::core::ffi::c_int as usize])
                                                    * sin(Nphi[0 as ::core::ffi::c_int as usize])
                                                    * MulP_VecScale
                                                        [1 as ::core::ffi::c_int as usize],
                                            );
                                            fprintf(
                                                fp,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                (Nup[0 as ::core::ffi::c_int as usize]
                                                    - Ndw[0 as ::core::ffi::c_int as usize])
                                                    * cos(Ntheta[0 as ::core::ffi::c_int as usize])
                                                    * MulP_VecScale
                                                        [2 as ::core::ffi::c_int as usize],
                                            );
                                            fprintf(
                                                fp1,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                Nup[0 as ::core::ffi::c_int as usize]
                                                    + Ndw[0 as ::core::ffi::c_int as usize],
                                            );
                                            fprintf(
                                                fp1,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                (Nup[0 as ::core::ffi::c_int as usize]
                                                    - Ndw[0 as ::core::ffi::c_int as usize])
                                                    * sin(Ntheta[0 as ::core::ffi::c_int as usize])
                                                    * cos(Nphi[0 as ::core::ffi::c_int as usize])
                                                    * MulP_VecScale
                                                        [0 as ::core::ffi::c_int as usize],
                                            );
                                            fprintf(
                                                fp1,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                (Nup[0 as ::core::ffi::c_int as usize]
                                                    - Ndw[0 as ::core::ffi::c_int as usize])
                                                    * sin(Ntheta[0 as ::core::ffi::c_int as usize])
                                                    * sin(Nphi[0 as ::core::ffi::c_int as usize])
                                                    * MulP_VecScale
                                                        [1 as ::core::ffi::c_int as usize],
                                            );
                                            fprintf(
                                                fp1,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                (Nup[0 as ::core::ffi::c_int as usize]
                                                    - Ndw[0 as ::core::ffi::c_int as usize])
                                                    * cos(Ntheta[0 as ::core::ffi::c_int as usize])
                                                    * MulP_VecScale
                                                        [2 as ::core::ffi::c_int as usize],
                                            );
                                            if CGlobals::Calc_Type == 3 as ::core::ffi::c_int {
                                                'port_c_scope_11241: {
                                                    fprintf(
                                                        fp,
                                                        b"%10.6lf  \0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        *line_k.offset(j as isize),
                                                    );
                                                    fprintf(
                                                        fp1,
                                                        b"%10.6lf  \0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        *line_k.offset(j as isize),
                                                    );
                                                }
                                            }
                                            fprintf(
                                                fp,
                                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                            );
                                            fprintf(
                                                fp1,
                                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                        j += 1;
                    }
                }
                *BandTotal.offset((l - l_min) as isize) = k;
                fclose(fp);
            }
            l += 1;
        }
    }
    fclose(fp1);
    if CGlobals::Calc_Type == 3 as ::core::ffi::c_int && switch_dege == 1 as ::core::ffi::c_int {
        'port_c_scope_10343: {
            sum_atomMulP_D = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((Data_size + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_10351: {
                j = 0 as ::core::ffi::c_int;
                while j <= Data_size {
                    'port_c_scope_11103: {
                        let fresh8 = &raw mut *sum_atomMulP_D.offset(j as isize);
                        *fresh8 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(7 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    j += 1;
                }
            }
            line_k_D = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((Data_size + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            Data_E_D = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((Data_size + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            strcpy(
                &raw mut fname_1 as *mut ::core::ffi::c_char,
                &raw mut fname_out as *mut ::core::ffi::c_char,
            );
            strcat(
                &raw mut fname_1 as *mut ::core::ffi::c_char,
                b".MulPop_D\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fp1 = fopen(
                &raw mut fname_1 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            fprintf(
                fp1,
                b"# kx[Ang-1]   ky[Ang-1]   kz[Ang-1]   Eig[eV]     Num_Ele     Spin_x      Spin_y      Spin_z      line-k  \n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            BandAden_size = 0 as ::core::ffi::c_int;
            'port_c_scope_10359: {
                l = l_min;
                while l <= l_max {
                    'port_c_scope_10369: {
                        if *BandTotal.offset((l - l_min) as isize)
                            == *BandTotal.offset((l - l_min + 1 as ::core::ffi::c_int) as isize)
                        {
                            'port_c_scope_10372: {
                                'port_c_scope_10373: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < Data_size {
                                        'port_c_scope_10377: {
                                            if *Data_l.offset(j as isize) == l {
                                                'port_c_scope_10380: {
                                                    'port_c_scope_10381: {
                                                        j1 = 0 as ::core::ffi::c_int;
                                                        while j1 < Data_size {
                                                            'port_c_scope_10385: {
                                                                if *Data_l.offset(j1 as isize)
                                                                    == l + 1 as ::core::ffi::c_int
                                                                    && *line_k.offset(j as isize)
                                                                        == *line_k
                                                                            .offset(j1 as isize)
                                                                    && *(*sum_atomMulP
                                                                        .offset(j as isize))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) == *(*sum_atomMulP
                                                                        .offset(j1 as isize))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    && *(*sum_atomMulP
                                                                        .offset(j as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) == *(*sum_atomMulP
                                                                        .offset(j1 as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    && *(*sum_atomMulP
                                                                        .offset(j as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) == *(*sum_atomMulP
                                                                        .offset(j1 as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                {
                                                                    'port_c_scope_10388: {
                                                                        *(*sum_atomMulP_D
                                                                            .offset(
                                                                                BandAden_size
                                                                                    as isize,
                                                                            ))
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = *(*sum_atomMulP
                                                                            .offset(j as isize))
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        *(*sum_atomMulP_D
                                                                            .offset(
                                                                                BandAden_size
                                                                                    as isize,
                                                                            ))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = *(*sum_atomMulP
                                                                            .offset(j as isize))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        *(*sum_atomMulP_D
                                                                            .offset(
                                                                                BandAden_size
                                                                                    as isize,
                                                                            ))
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = *(*sum_atomMulP
                                                                            .offset(j as isize))
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        *(*sum_atomMulP_D
                                                                            .offset(
                                                                                BandAden_size
                                                                                    as isize,
                                                                            ))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = *(*sum_atomMulP
                                                                            .offset(j as isize))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) + *(*sum_atomMulP
                                                                            .offset(j1 as isize))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        *(*sum_atomMulP_D
                                                                            .offset(
                                                                                BandAden_size
                                                                                    as isize,
                                                                            ))
                                                                        .offset(
                                                                            4 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = *(*sum_atomMulP
                                                                            .offset(j as isize))
                                                                        .offset(
                                                                            4 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) + *(*sum_atomMulP
                                                                            .offset(j1 as isize))
                                                                        .offset(
                                                                            4 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        *(*sum_atomMulP_D
                                                                            .offset(
                                                                                BandAden_size
                                                                                    as isize,
                                                                            ))
                                                                        .offset(
                                                                            5 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = *(*sum_atomMulP
                                                                            .offset(j as isize))
                                                                        .offset(
                                                                            5 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) + *(*sum_atomMulP
                                                                            .offset(j1 as isize))
                                                                        .offset(
                                                                            5 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        *(*sum_atomMulP_D
                                                                            .offset(
                                                                                BandAden_size
                                                                                    as isize,
                                                                            ))
                                                                        .offset(
                                                                            6 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) = *(*sum_atomMulP
                                                                            .offset(j as isize))
                                                                        .offset(
                                                                            6 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) + *(*sum_atomMulP
                                                                            .offset(j1 as isize))
                                                                        .offset(
                                                                            6 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        *line_k_D.offset(
                                                                            BandAden_size as isize,
                                                                        ) = *line_k
                                                                            .offset(j as isize);
                                                                        *Data_E_D.offset(
                                                                            BandAden_size as isize,
                                                                        ) = *Data_E
                                                                            .offset(j as isize);
                                                                        Re11 = *(*sum_atomMulP_D
                                                                            .offset(
                                                                                BandAden_size
                                                                                    as isize,
                                                                            ))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        Re22 = *(*sum_atomMulP_D
                                                                            .offset(
                                                                                BandAden_size
                                                                                    as isize,
                                                                            ))
                                                                        .offset(
                                                                            4 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        Re12 = *(*sum_atomMulP_D
                                                                            .offset(
                                                                                BandAden_size
                                                                                    as isize,
                                                                            ))
                                                                        .offset(
                                                                            5 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        Im12 = *(*sum_atomMulP_D
                                                                            .offset(
                                                                                BandAden_size
                                                                                    as isize,
                                                                            ))
                                                                        .offset(
                                                                            6 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        EulerAngle_Spin(
                                                                            1 as ::core::ffi::c_int,
                                                                            Re11,
                                                                            Re22,
                                                                            Re12,
                                                                            Im12,
                                                                            Re12,
                                                                            -Im12,
                                                                            &raw mut Nup as *mut ::core::ffi::c_double,
                                                                            &raw mut Ndw as *mut ::core::ffi::c_double,
                                                                            &raw mut Ntheta as *mut ::core::ffi::c_double,
                                                                            &raw mut Nphi as *mut ::core::ffi::c_double,
                                                                        );
                                                                        fprintf(
                                                                            fp1,
                                                                            b"%10.6lf  \0" as *const u8 as *const ::core::ffi::c_char,
                                                                            *(*sum_atomMulP_D.offset(BandAden_size as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize) / BohrR,
                                                                        );
                                                                        fprintf(
                                                                            fp1,
                                                                            b"%10.6lf  \0" as *const u8 as *const ::core::ffi::c_char,
                                                                            *(*sum_atomMulP_D.offset(BandAden_size as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize) / BohrR,
                                                                        );
                                                                        fprintf(
                                                                            fp1,
                                                                            b"%10.6lf  \0" as *const u8 as *const ::core::ffi::c_char,
                                                                            *(*sum_atomMulP_D.offset(BandAden_size as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize) / BohrR,
                                                                        );
                                                                        fprintf(
                                                                            fp1,
                                                                            b"%10.6lf  \0" as *const u8 as *const ::core::ffi::c_char,
                                                                            *Data_E_D.offset(BandAden_size as isize),
                                                                        );
                                                                        fprintf(
                                                                            fp1,
                                                                            b"%10.6lf  \0" as *const u8 as *const ::core::ffi::c_char,
                                                                            Nup[0 as ::core::ffi::c_int as usize]
                                                                                + Ndw[0 as ::core::ffi::c_int as usize],
                                                                        );
                                                                        fprintf(
                                                                            fp1,
                                                                            b"%10.6lf  \0" as *const u8 as *const ::core::ffi::c_char,
                                                                            (Nup[0 as ::core::ffi::c_int as usize]
                                                                                - Ndw[0 as ::core::ffi::c_int as usize])
                                                                                * sin(Ntheta[0 as ::core::ffi::c_int as usize])
                                                                                * cos(Nphi[0 as ::core::ffi::c_int as usize])
                                                                                * MulP_VecScale[0 as ::core::ffi::c_int as usize],
                                                                        );
                                                                        fprintf(
                                                                            fp1,
                                                                            b"%10.6lf  \0" as *const u8 as *const ::core::ffi::c_char,
                                                                            (Nup[0 as ::core::ffi::c_int as usize]
                                                                                - Ndw[0 as ::core::ffi::c_int as usize])
                                                                                * sin(Ntheta[0 as ::core::ffi::c_int as usize])
                                                                                * sin(Nphi[0 as ::core::ffi::c_int as usize])
                                                                                * MulP_VecScale[1 as ::core::ffi::c_int as usize],
                                                                        );
                                                                        fprintf(
                                                                            fp1,
                                                                            b"%10.6lf  \0" as *const u8 as *const ::core::ffi::c_char,
                                                                            (Nup[0 as ::core::ffi::c_int as usize]
                                                                                - Ndw[0 as ::core::ffi::c_int as usize])
                                                                                * cos(Ntheta[0 as ::core::ffi::c_int as usize])
                                                                                * MulP_VecScale[2 as ::core::ffi::c_int as usize],
                                                                        );
                                                                        fprintf(
                                                                            fp1,
                                                                            b"%10.6lf  \n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                            *line_k_D.offset(BandAden_size as isize),
                                                                        );
                                                                        BandAden_size += 1;
                                                                    }
                                                                }
                                                            }
                                                            j1 += 1;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                            }
                        }
                    }
                    l += 2 as ::core::ffi::c_int;
                }
            }
            fclose(fp1);
        }
    } else {
        'port_c_scope_10344: {
            BandAden_size = Data_size;
        }
    }
    if CGlobals::Calc_Type == 3 as ::core::ffi::c_int {
        'port_c_scope_9223: {
            strcpy(
                &raw mut fname_plot as *mut ::core::ffi::c_char,
                &raw mut fname_out as *mut ::core::ffi::c_char,
            );
            strcat(
                &raw mut fname_plot as *mut ::core::ffi::c_char,
                b".GNUADenB\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fp1 = fopen(
                &raw mut fname_plot as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            fprintf(
                fp1,
                b"se para\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b"se si ra 1\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b"se yl 'E-E_F (eV)'\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b"se xtics (\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_9231: {
                i = 1 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_10246: {
                        fprintf(
                            fp1,
                            b"\"%s\" %lf, \0" as *const u8 as *const ::core::ffi::c_char,
                            *(*CGlobals::Band_kname.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *line_Nk.offset((i - 1 as ::core::ffi::c_int) as isize),
                        );
                    }
                    i += 1;
                }
            }
            fprintf(
                fp1,
                b"\"%s\"  %lf)\n\0" as *const u8 as *const ::core::ffi::c_char,
                *(*CGlobals::Band_kname.offset(CGlobals::Band_Nkpath as isize))
                    .offset(2 as ::core::ffi::c_int as isize),
                *line_Nk.offset(CGlobals::Band_Nkpath as isize),
            );
            fprintf(
                fp1,
                b"se xra [%10.6lf:%10.6lf]\n\0" as *const u8 as *const ::core::ffi::c_char,
                *line_Nk.offset(0 as ::core::ffi::c_int as isize),
                *line_Nk.offset(CGlobals::Band_Nkpath as isize),
            );
            fprintf(
                fp1,
                b"se yra [%10.6lf:%10.6lf]\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::E_Range[0 as ::core::ffi::c_int as usize],
                CGlobals::E_Range[1 as ::core::ffi::c_int as usize],
            );
            fprintf(
                fp1,
                b"se tra [%10.6lf:%10.6lf]\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::E_Range[0 as ::core::ffi::c_int as usize],
                CGlobals::E_Range[1 as ::core::ffi::c_int as usize],
            );
            'port_c_scope_9236: {
                i = 1 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath {
                    fprintf(
                        fp1,
                        b"const%d = %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                        i,
                        *line_Nk.offset(i as isize),
                    );
                    i += 1;
                }
            }
            'port_c_scope_9237: {
                i = 1 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath {
                    'port_c_scope_10101: {
                        if i == 1 as ::core::ffi::c_int {
                            'port_c_scope_10104: {
                                fprintf(
                                    fp1,
                                    b"pl const%d,t lc -1 \n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    i,
                                );
                            }
                        } else {
                            'port_c_scope_10105: {
                                fprintf(
                                    fp1,
                                    b"repl const%d,t lc -1\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    i,
                                );
                            }
                        }
                    }
                    i += 1;
                }
            }
            fprintf(
                fp1,
                b"PointStyle = 7 \n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_9239: {
                i = 0 as ::core::ffi::c_int;
                while i < 100 as ::core::ffi::c_int {
                    'port_c_scope_9291: {
                        iR = (2.55f64
                            * (100 as ::core::ffi::c_int - (i + ADen_Scale))
                                as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                        iG = 255 as ::core::ffi::c_int;
                        iB = (2.55f64
                            * (100 as ::core::ffi::c_int - (i + ADen_Scale))
                                as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                        ColorCode[0 as ::core::ffi::c_int as usize] =
                            D2Hex(iR / 16 as ::core::ffi::c_int);
                        ColorCode[1 as ::core::ffi::c_int as usize] =
                            D2Hex(iR % 16 as ::core::ffi::c_int);
                        ColorCode[2 as ::core::ffi::c_int as usize] =
                            D2Hex(iG / 16 as ::core::ffi::c_int);
                        ColorCode[3 as ::core::ffi::c_int as usize] =
                            D2Hex(iG % 16 as ::core::ffi::c_int);
                        ColorCode[4 as ::core::ffi::c_int as usize] =
                            D2Hex(iB / 16 as ::core::ffi::c_int);
                        ColorCode[5 as ::core::ffi::c_int as usize] =
                            D2Hex(iB % 16 as ::core::ffi::c_int);
                        ColorCode[6 as ::core::ffi::c_int as usize] =
                            '\0' as i32 as ::core::ffi::c_char;
                        strcpy(
                            &raw mut fname_1 as *mut ::core::ffi::c_char,
                            &raw mut fname_out as *mut ::core::ffi::c_char,
                        );
                        strcat(
                            &raw mut fname_1 as *mut ::core::ffi::c_char,
                            b".ADenBand\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        if switch_dege == 0 as ::core::ffi::c_int {
                            'port_c_scope_9778: {
                                if i + ADen_Scale < 9 as ::core::ffi::c_int {
                                    'port_c_scope_9903: {
                                        name_Nband(
                                            &raw mut fname_1 as *mut ::core::ffi::c_char,
                                            b"_00\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            i + ADen_Scale,
                                        );
                                    }
                                } else if i + ADen_Scale < 99 as ::core::ffi::c_int {
                                    'port_c_scope_9906: {
                                        name_Nband(
                                            &raw mut fname_1 as *mut ::core::ffi::c_char,
                                            b"_0\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            i + ADen_Scale,
                                        );
                                    }
                                }
                                d0 = i as ::core::ffi::c_double * 0.01f64;
                                d1 = (i as ::core::ffi::c_double
                                    + ADen_Scale as ::core::ffi::c_double)
                                    * 0.01f64;
                            }
                        } else if switch_dege == 1 as ::core::ffi::c_int {
                            'port_c_scope_9781: {
                                strcat(
                                    &raw mut fname_1 as *mut ::core::ffi::c_char,
                                    b"D\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                                if 2 as ::core::ffi::c_int * (i + ADen_Scale)
                                    < 9 as ::core::ffi::c_int
                                {
                                    'port_c_scope_9809: {
                                        name_Nband(
                                            &raw mut fname_1 as *mut ::core::ffi::c_char,
                                            b"_00\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            2 as ::core::ffi::c_int * (i + ADen_Scale),
                                        );
                                    }
                                } else if 2 as ::core::ffi::c_int * (i + ADen_Scale)
                                    < 99 as ::core::ffi::c_int
                                {
                                    'port_c_scope_9812: {
                                        name_Nband(
                                            &raw mut fname_1 as *mut ::core::ffi::c_char,
                                            b"_0\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            2 as ::core::ffi::c_int * (i + ADen_Scale),
                                        );
                                    }
                                }
                                d0 = i as ::core::ffi::c_double * 0.02f64;
                                d1 = (i as ::core::ffi::c_double
                                    + ADen_Scale as ::core::ffi::c_double)
                                    * 0.02f64;
                            }
                        }
                        fp = fopen(
                            &raw mut fname_1 as *mut ::core::ffi::c_char,
                            b"w\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        fprintf(
                            fp,
                            b"# k-line     Eig[eV]     Num_Ele     Spin_x      Spin_y      Spin_z  \n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        k = 0 as ::core::ffi::c_int;
                        'port_c_scope_9308: {
                            j = 0 as ::core::ffi::c_int;
                            while j < BandAden_size {
                                'port_c_scope_9341: {
                                    if switch_dege == 0 as ::core::ffi::c_int {
                                        'port_c_scope_9640: {
                                            Re11 = *(*sum_atomMulP.offset(j as isize))
                                                .offset(3 as ::core::ffi::c_int as isize);
                                            Re22 = *(*sum_atomMulP.offset(j as isize))
                                                .offset(4 as ::core::ffi::c_int as isize);
                                            Re12 = *(*sum_atomMulP.offset(j as isize))
                                                .offset(5 as ::core::ffi::c_int as isize);
                                            Im12 = *(*sum_atomMulP.offset(j as isize))
                                                .offset(6 as ::core::ffi::c_int as isize);
                                        }
                                    } else if switch_dege == 1 as ::core::ffi::c_int {
                                        'port_c_scope_9643: {
                                            Re11 = *(*sum_atomMulP_D.offset(j as isize))
                                                .offset(3 as ::core::ffi::c_int as isize);
                                            Re22 = *(*sum_atomMulP_D.offset(j as isize))
                                                .offset(4 as ::core::ffi::c_int as isize);
                                            Re12 = *(*sum_atomMulP_D.offset(j as isize))
                                                .offset(5 as ::core::ffi::c_int as isize);
                                            Im12 = *(*sum_atomMulP_D.offset(j as isize))
                                                .offset(6 as ::core::ffi::c_int as isize);
                                        }
                                    }
                                    EulerAngle_Spin(
                                        1 as ::core::ffi::c_int,
                                        Re11,
                                        Re22,
                                        Re12,
                                        Im12,
                                        Re12,
                                        -Im12,
                                        &raw mut Nup as *mut ::core::ffi::c_double,
                                        &raw mut Ndw as *mut ::core::ffi::c_double,
                                        &raw mut Ntheta as *mut ::core::ffi::c_double,
                                        &raw mut Nphi as *mut ::core::ffi::c_double,
                                    );
                                    if Nup[0 as ::core::ffi::c_int as usize]
                                        + Ndw[0 as ::core::ffi::c_int as usize]
                                        > d0
                                        && Nup[0 as ::core::ffi::c_int as usize]
                                            + Ndw[0 as ::core::ffi::c_int as usize]
                                            <= d1
                                    {
                                        'port_c_scope_9346: {
                                            k += 1;
                                            if switch_dege == 0 as ::core::ffi::c_int {
                                                'port_c_scope_9507: {
                                                    fprintf(
                                                        fp,
                                                        b"%10.6lf  \0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        *line_k.offset(j as isize),
                                                    );
                                                    fprintf(
                                                        fp,
                                                        b"%10.6lf  \0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        *Data_E.offset(j as isize),
                                                    );
                                                }
                                            } else if switch_dege == 1 as ::core::ffi::c_int {
                                                'port_c_scope_9510: {
                                                    fprintf(
                                                        fp,
                                                        b"%10.6lf  \0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        *line_k_D.offset(j as isize),
                                                    );
                                                    fprintf(
                                                        fp,
                                                        b"%10.6lf  \0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        *Data_E_D.offset(j as isize),
                                                    );
                                                }
                                            }
                                            fprintf(
                                                fp,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                Nup[0 as ::core::ffi::c_int as usize]
                                                    + Ndw[0 as ::core::ffi::c_int as usize],
                                            );
                                            fprintf(
                                                fp,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                (Nup[0 as ::core::ffi::c_int as usize]
                                                    - Ndw[0 as ::core::ffi::c_int as usize])
                                                    * sin(Ntheta[0 as ::core::ffi::c_int as usize])
                                                    * cos(Nphi[0 as ::core::ffi::c_int as usize])
                                                    * MulP_VecScale
                                                        [0 as ::core::ffi::c_int as usize],
                                            );
                                            fprintf(
                                                fp,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                (Nup[0 as ::core::ffi::c_int as usize]
                                                    - Ndw[0 as ::core::ffi::c_int as usize])
                                                    * sin(Ntheta[0 as ::core::ffi::c_int as usize])
                                                    * sin(Nphi[0 as ::core::ffi::c_int as usize])
                                                    * MulP_VecScale
                                                        [1 as ::core::ffi::c_int as usize],
                                            );
                                            fprintf(
                                                fp,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                (Nup[0 as ::core::ffi::c_int as usize]
                                                    - Ndw[0 as ::core::ffi::c_int as usize])
                                                    * cos(Ntheta[0 as ::core::ffi::c_int as usize])
                                                    * MulP_VecScale
                                                        [2 as ::core::ffi::c_int as usize],
                                            );
                                            fprintf(
                                                fp,
                                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                        fclose(fp);
                        if k > 0 as ::core::ffi::c_int {
                            'port_c_scope_9312: {
                                fprintf(
                                    fp1,
                                    b"rep \"%s\" w d lc rgb \"#%s\"\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut fname_1 as *mut ::core::ffi::c_char,
                                    &raw mut ColorCode as *mut ::core::ffi::c_char,
                                );
                            }
                        }
                    }
                    i += ADen_Scale;
                }
            }
            fprintf(
                fp1,
                b"se ter pdf enh col\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b"se out \"%s_BandADen.pdf\" \n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_out as *mut ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b"unse key\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(fp1, b"rep\n\0" as *const u8 as *const ::core::ffi::c_char);
            fclose(fp1);
        }
    }
    free(Extract_Atom as *mut ::core::ffi::c_void);
    free(EA as *mut ::core::ffi::c_void);
    free(BandTotal as *mut ::core::ffi::c_void);
    'port_c_scope_8849: {
        j = 0 as ::core::ffi::c_int;
        while j <= Data_size {
            'port_c_scope_9181: {
                free(*sum_atomMulP.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(sum_atomMulP as *mut ::core::ffi::c_void);
    if switch_dege == 1 as ::core::ffi::c_int {
        'port_c_scope_9118: {
            'port_c_scope_9119: {
                j = 0 as ::core::ffi::c_int;
                while j <= Data_size {
                    'port_c_scope_9147: {
                        free(*sum_atomMulP_D.offset(j as isize) as *mut ::core::ffi::c_void);
                    }
                    j += 1;
                }
            }
            free(sum_atomMulP_D as *mut ::core::ffi::c_void);
            free(line_k_D as *mut ::core::ffi::c_void);
            free(Data_E_D as *mut ::core::ffi::c_void);
        }
    }
    'port_c_scope_8852: {
        j = 0 as ::core::ffi::c_int;
        while j <= Data_size {
            free(*Data_k.offset(j as isize) as *mut ::core::ffi::c_void);
            j += 1;
        }
    }
    free(Data_k as *mut ::core::ffi::c_void);
    free(Data_l as *mut ::core::ffi::c_void);
    free(Data_E as *mut ::core::ffi::c_void);
    'port_c_scope_8856: {
        j = 0 as ::core::ffi::c_int;
        while j <= Data_size {
            'port_c_scope_9024: {
                'port_c_scope_9025: {
                    i = 0 as ::core::ffi::c_int;
                    while i < Atom_Num {
                        'port_c_scope_9040: {
                            free(*(*Data_atomMulP.offset(j as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*Data_atomMulP.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(Data_atomMulP as *mut ::core::ffi::c_void);
    free(line_k as *mut ::core::ffi::c_void);
    free(line_Nk as *mut ::core::ffi::c_void);
    free(CGlobals::Band_N_perpath as *mut ::core::ffi::c_void);
    if CGlobals::Band_Nkpath > 0 as ::core::ffi::c_int {
        'port_c_scope_8865: {
            'port_c_scope_8866: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_8941: {
                        'port_c_scope_8942: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_8957: {
                                    free(
                                        *(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::Band_kpath.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Band_kpath as *mut ::core::ffi::c_void);
            'port_c_scope_8868: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_8880: {
                        'port_c_scope_8881: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_8897: {
                                    free(
                                        *(*CGlobals::Band_kname.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::Band_kname.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Band_kname as *mut ::core::ffi::c_void);
        }
    }
    return 0 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::kSpin;
    unsafe extern "C" {
        pub(super) static mut fname: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname_wf: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname_out: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut mode: kSpin;
    }
    unsafe extern "C" {
        pub(super) static mut TNO_MAX: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ClaOrb_MAX: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ClaOrb: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut An2Spe: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut OrbSym: [[::core::ffi::c_char; 2]; 5];
    }
    unsafe extern "C" {
        pub(super) static mut k_CNT1: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut k_CNT: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut E_Range: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut EIGEN: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_VecScale: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut MulP_dw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_up: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Data_MulP: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Nband: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Spin_Dege: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut switch_Eigen_Newton: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut plane_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k2_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_domain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k2_domain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut kRange_3mesh: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut kRange_domain: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut l_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_min: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_cal: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_Nkpath: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_N_perpath: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kpath: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kname: *mut *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Catomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Latomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ratomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Valence_Electrons: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_NumOrbs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut natn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atv: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut atv_ijk: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHks: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dipole_moment_core: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut version: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut order_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cc_vec: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpo: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPmo: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dipole_moment_background: [::core::ffi::c_double; 4];
    }
}

#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
