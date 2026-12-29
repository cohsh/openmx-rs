// Original source: source/MulPCalc.c, compiled without -DSIGMAEK.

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
    fn fputs(__s: *const ::core::ffi::c_char, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn puts(__s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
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
    let mut switch_deg: ::core::ffi::c_int = 0;
    let mut Num_EB: ::core::ffi::c_int = 0;
    let mut EA: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Extract_Atom: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Data_Reduction: ::core::ffi::c_int = 0;
    let mut line_k: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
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
    let mut fl_data: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut fname: [::core::ffi::c_char; 256] = [0; 256];
    let mut fname_1: [::core::ffi::c_char; 256] = [0; 256];
    let mut fname_aMulP: [::core::ffi::c_char; 256] = [0; 256];
    let mut fname_out: [::core::ffi::c_char; 256] = [0; 256];
    if argc == 1 as ::core::ffi::c_int {
        'port_c_scope_13444: {
            printf(
                b"\nCould not find an input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return 0 as ::core::ffi::c_int;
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
        b"GridCalc\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[4 as ::core::ffi::c_int as usize] =
        b"FermiLoop\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[5 as ::core::ffi::c_int as usize] =
        b"MulPOnly\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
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
        'port_c_scope_13172: {
            i_vec2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((Num_EA + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            Extract_Atom = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((Num_EA + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_13175: {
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
    let mut sw: ::core::ffi::c_int = if i < 0 as ::core::ffi::c_int {
        0 as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    };
    let mut fname_out0: [::core::ffi::c_char; 256] = [0; 256];
    let mut k_CNT: [::core::ffi::c_double; 3] = [0.; 3];
    let mut plane_3mesh: ::core::ffi::c_int = 0;
    let mut Band_Nkpath: ::core::ffi::c_int = 0;
    input_string(
        b"Filename.outdata\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fname_out0 as *mut ::core::ffi::c_char,
        b"default\0" as *const u8 as *const ::core::ffi::c_char,
    );
    r_vec[0 as ::core::ffi::c_int as usize] = 0.0f64;
    r_vec[1 as ::core::ffi::c_int as usize] = 0.0f64;
    r_vec[2 as ::core::ffi::c_int as usize] = 0.0f64;
    input_doublev(
        b"Search.kCentral\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut k_CNT as *mut ::core::ffi::c_double,
        &raw mut r_vec as *mut ::core::ffi::c_double,
    );
    input_int(
        b"Calc.Type.3mesh\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut plane_3mesh,
        1 as ::core::ffi::c_int,
    );
    r_vec[0 as ::core::ffi::c_int as usize] = -0.5f64;
    r_vec[1 as ::core::ffi::c_int as usize] = 0.5f64;
    input_doublev(
        b"Energy.Range\0" as *const u8 as *const ::core::ffi::c_char,
        2 as ::core::ffi::c_int,
        &raw mut CGlobals::E_Range as *mut ::core::ffi::c_double,
        &raw mut r_vec as *mut ::core::ffi::c_double,
    );
    if CGlobals::E_Range[0 as ::core::ffi::c_int as usize]
        > CGlobals::E_Range[1 as ::core::ffi::c_int as usize]
    {
        'port_c_scope_13051: {
            d0 = CGlobals::E_Range[0 as ::core::ffi::c_int as usize];
            CGlobals::E_Range[0 as ::core::ffi::c_int as usize] =
                CGlobals::E_Range[1 as ::core::ffi::c_int as usize];
            CGlobals::E_Range[1 as ::core::ffi::c_int as usize] = d0;
        }
    }
    input_int(
        b"Band.Nkpath\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut Band_Nkpath,
        0 as ::core::ffi::c_int,
    );
    if Band_Nkpath > 0 as ::core::ffi::c_int {
        'port_c_scope_12656: {
            CGlobals::Band_N_perpath = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_12658: {
                i = 0 as ::core::ffi::c_int;
                while i < Band_Nkpath + 1 as ::core::ffi::c_int {
                    *CGlobals::Band_N_perpath.offset(i as isize) = 0 as ::core::ffi::c_int;
                    i += 1;
                }
            }
            CGlobals::Band_kpath = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_12660: {
                i = 0 as ::core::ffi::c_int;
                while i < Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_12903: {
                        let fresh0 = &raw mut *CGlobals::Band_kpath.offset(i as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_12905: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_12909: {
                                    let fresh1 = &raw mut *(*CGlobals::Band_kpath
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh1 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(4 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_12911: {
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
                    .wrapping_mul((Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut ::core::ffi::c_char;
            'port_c_scope_12662: {
                i = 0 as ::core::ffi::c_int;
                while i < Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_12828: {
                        let fresh2 = &raw mut *CGlobals::Band_kname.offset(i as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut *mut ::core::ffi::c_char;
                        'port_c_scope_12830: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_12834: {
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
                'port_c_scope_12665: {
                    'port_c_scope_12676: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= Band_Nkpath {
                            'port_c_scope_12698: {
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
                        'port_c_scope_12679: {
                            printf(
                                b"Format error near Band.kpath>\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            return -(1 as ::core::ffi::c_int);
                        }
                    }
                }
            } else {
                'port_c_scope_12666: {
                    printf(
                        b"<Band.kpath is necessary.\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    return -(1 as ::core::ffi::c_int);
                }
            }
        }
    }
    input_close();
    if sw == 0 {
        'port_c_scope_12638: {
            return 0 as ::core::ffi::c_int;
        }
    }
    if CGlobals::Calc_Type == 1 as ::core::ffi::c_int {
        'port_c_scope_12609: {
            puts(
                b"\"FermiSurface\" is not supported in this version of MulPCalc.\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 0 as ::core::ffi::c_int;
        }
    } else if CGlobals::Calc_Type == 2 as ::core::ffi::c_int {
        'port_c_scope_12612: {
            puts(
                b"\"CircularSearch\" is not supported in this version of MulPCalc.\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    fp = fopen(
        &raw mut fname_aMulP as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast::<FILE>() {
        'port_c_scope_12569: {
            printf(
                b"\nInput filename is \"%s\"  \n\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_aMulP as *mut ::core::ffi::c_char,
            );
        }
    } else {
        'port_c_scope_12570: {
            printf(
                b"Cannot open MulP File. \"%s\" is not found.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut fname_aMulP as *mut ::core::ffi::c_char,
            );
            return 0 as ::core::ffi::c_int;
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
    let mut line_Nk: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    if CGlobals::Calc_Type == 3 as ::core::ffi::c_int {
        'port_c_scope_12225: {
            fscanf(
                fp,
                b"%lf%lf%lf\0" as *const u8 as *const ::core::ffi::c_char,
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
                b"%lf%lf%lf\0" as *const u8 as *const ::core::ffi::c_char,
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
                b"%lf%lf%lf\0" as *const u8 as *const ::core::ffi::c_char,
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
            line_Nk = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            *line_Nk.offset(0 as ::core::ffi::c_int as isize) =
                0 as ::core::ffi::c_int as ::core::ffi::c_double;
            'port_c_scope_12231: {
                i = 1 as ::core::ffi::c_int;
                while i < Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_12235: {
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
                            b"line_Nk[%d]:%10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                            i,
                            *line_Nk.offset(i as isize),
                        );
                        printf(
                            b"(%9.6f, %9.6f, %9.6f ) -> (%9.6f, %9.6f, %9.6f )\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *(*(*CGlobals::Band_kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*CGlobals::Band_kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                            *(*(*CGlobals::Band_kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize),
                            *(*(*CGlobals::Band_kpath.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*CGlobals::Band_kpath.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                            *(*(*CGlobals::Band_kpath.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    EA = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((Atom_Num + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_8779: {
        i = 0 as ::core::ffi::c_int;
        while i <= Atom_Num {
            *EA.offset(i as isize) = 0 as ::core::ffi::c_int;
            i += 1;
        }
    }
    if Num_EA > 0 as ::core::ffi::c_int {
        'port_c_scope_12069: {
            printf(b"Calculate Atom:\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_12071: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_EA {
                    'port_c_scope_12104: {
                        if *Extract_Atom.offset(i as isize) > 0 as ::core::ffi::c_int
                            && *Extract_Atom.offset(i as isize) <= Atom_Num
                        {
                            'port_c_scope_12107: {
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
                            'port_c_scope_12108: {
                                printf(
                                    b"%4d is illegal value.\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    *Extract_Atom.offset(i as isize),
                                );
                                printf(
                                    b"kotaka %4d\n\0" as *const u8 as *const ::core::ffi::c_char,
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
    'port_c_scope_8782: {
        j = 0 as ::core::ffi::c_int;
        while j <= Data_size {
            'port_c_scope_12030: {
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
    'port_c_scope_8786: {
        j = 0 as ::core::ffi::c_int;
        while j <= Data_size {
            'port_c_scope_11927: {
                let fresh5 = &raw mut *Data_atomMulP.offset(j as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Atom_Num as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_11929: {
                    i = 0 as ::core::ffi::c_int;
                    while i < Atom_Num {
                        'port_c_scope_11933: {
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
    'port_c_scope_8788: {
        j = 0 as ::core::ffi::c_int;
        while j < Data_size {
            'port_c_scope_11777: {
                'port_c_scope_11778: {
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
                'port_c_scope_11781: {
                    i = 0 as ::core::ffi::c_int;
                    while i < Atom_Num {
                        'port_c_scope_11806: {
                            'port_c_scope_11807: {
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
    l_max = *Data_l.offset(0 as ::core::ffi::c_int as isize);
    l_min = *Data_l.offset(0 as ::core::ffi::c_int as isize);
    'port_c_scope_8792: {
        j = 0 as ::core::ffi::c_int;
        while j < Data_size {
            'port_c_scope_11708: {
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
    sum_atomMulP = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((Data_size + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_8794: {
        j = 0 as ::core::ffi::c_int;
        while j <= Data_size {
            'port_c_scope_11666: {
                let fresh7 = &raw mut *sum_atomMulP.offset(j as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(7 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            j += 1;
        }
    }
    'port_c_scope_8795: {
        j = 0 as ::core::ffi::c_int;
        while j < Data_size {
            'port_c_scope_11577: {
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
    k = 0 as ::core::ffi::c_int;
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
    fputs(
        b"# kx[/Ang.]   ky[/Ang.]   kz[/Ang.]   Eig[eV]     Num_Ele     N_{alpha}   N_{beta}    Spin_x      Spin_y      Spin_z\0"
            as *const u8 as *const ::core::ffi::c_char,
        fp1,
    );
    if CGlobals::Calc_Type == 3 as ::core::ffi::c_int {
        'port_c_scope_11527: {
            fputs(
                b"      k1D[/Ang.]\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
        }
    }
    fputs(b"\n\0" as *const u8 as *const ::core::ffi::c_char, fp1);
    'port_c_scope_8803: {
        l = l_min;
        while l <= l_max {
            'port_c_scope_10551: {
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
                fputs(
                    b"# kx[/Ang.]   ky[/Ang.]   kz[/Ang.]   Eig[eV]     Num_Ele     N_{alpha}   N_{beta}    Spin_x      Spin_y      Spin_z\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    fp,
                );
                if CGlobals::Calc_Type == 3 as ::core::ffi::c_int {
                    'port_c_scope_11453: {
                        fputs(
                            b"      k1D[/Ang.]\0" as *const u8 as *const ::core::ffi::c_char,
                            fp,
                        );
                    }
                }
                fputs(b"\n\0" as *const u8 as *const ::core::ffi::c_char, fp);
                'port_c_scope_10559: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Data_size {
                        'port_c_scope_10584: {
                            if *Data_l.offset(j as isize) == l {
                                'port_c_scope_10587: {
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
                                    'port_c_scope_10596: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < Atom_Num {
                                            'port_c_scope_11218: {
                                                if *EA.offset(i as isize) == 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_11221: {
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
                                        'port_c_scope_10599: {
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
                                                Re11,
                                            );
                                            fprintf(
                                                fp,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                Re22,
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
                                                Re11,
                                            );
                                            fprintf(
                                                fp1,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                Re22,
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
                                                'port_c_scope_10643: {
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
                fclose(fp);
                if CGlobals::Calc_Type == 3 as ::core::ffi::c_int {
                    'port_c_scope_10563: {
                        fputs(b"\n\0" as *const u8 as *const ::core::ffi::c_char, fp1);
                    }
                }
            }
            l += 1;
        }
    }
    fclose(fp1);
    if CGlobals::Calc_Type == 5 as ::core::ffi::c_int {
        'port_c_scope_8975: {
            let mut fname_gp: [::core::ffi::c_char; 256] = [0; 256];
            strcpy(
                &raw mut fname_gp as *mut ::core::ffi::c_char,
                &raw mut fname_out as *mut ::core::ffi::c_char,
            );
            strcat(
                &raw mut fname_gp as *mut ::core::ffi::c_char,
                b".plotexample\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fp1 = fopen(
                &raw mut fname_gp as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            fputs(
                b"Bohr2Ang=1./0.529177249\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            if plane_3mesh == 1 as ::core::ffi::c_int {
                'port_c_scope_10411: {
                    fprintf(
                        fp1,
                        b"xc=%f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        k_CNT[0 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp1,
                        b"yc=%f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        k_CNT[1 as ::core::ffi::c_int as usize],
                    );
                }
            } else if plane_3mesh == 2 as ::core::ffi::c_int {
                'port_c_scope_10414: {
                    fprintf(
                        fp1,
                        b"xc=%f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        k_CNT[1 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp1,
                        b"yc=%f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        k_CNT[2 as ::core::ffi::c_int as usize],
                    );
                }
            } else if plane_3mesh == 3 as ::core::ffi::c_int {
                'port_c_scope_10417: {
                    fprintf(
                        fp1,
                        b"xc=%f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        k_CNT[2 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp1,
                        b"yc=%f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        k_CNT[0 as ::core::ffi::c_int as usize],
                    );
                }
            }
            fputs(
                b"tics=0.2\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"linewidth=3\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"set size ratio -1\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"set encoding iso\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"set xlabel 'k_x (/\\305)'\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"set ylabel 'k_y (/\\305)'\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"#set xtics tics\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"#set ytics tics\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"set label 1 center at first xc, yc '+' front\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"#set label 2 center at first xc, yc-0.1 '{/Symbol G}' front\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                fp1,
            );
            'port_c_scope_10155: {
                l = l_min;
                while l <= l_max {
                    'port_c_scope_10223: {
                        if l > l_min {
                            'port_c_scope_10317: {
                                fputs(b"re\0" as *const u8 as *const ::core::ffi::c_char, fp1);
                            }
                        }
                        if plane_3mesh == 1 as ::core::ffi::c_int {
                            'port_c_scope_10227: {
                                fprintf(
                                    fp1,
                                    b"plot '%s.FermiSurf_%d' using ($1*Bohr2Ang):($2*Bohr2Ang) with lines notitle linewidth linewidth\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut fname_out0 as *mut ::core::ffi::c_char,
                                    l,
                                );
                                fprintf(
                                    fp1,
                                    b"#replot '%s.MulPop_%d' using 1:2:8:9 with vectors notitle linewidth linewidth\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut fname_out as *mut ::core::ffi::c_char,
                                    l,
                                );
                            }
                        } else if plane_3mesh == 2 as ::core::ffi::c_int {
                            'port_c_scope_10230: {
                                fprintf(
                                    fp1,
                                    b"plot '%s.FermiSurf_%d' using ($2*Bohr2Ang):($3*Bohr2Ang) with lines notitle linewidth linewidth\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut fname_out0 as *mut ::core::ffi::c_char,
                                    l,
                                );
                                fprintf(
                                    fp1,
                                    b"#replot '%s.MulPop_%d' using 2:3:9:10 with vectors notitle linewidth linewidth\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut fname_out as *mut ::core::ffi::c_char,
                                    l,
                                );
                            }
                        } else if plane_3mesh == 3 as ::core::ffi::c_int {
                            'port_c_scope_10233: {
                                fprintf(
                                    fp1,
                                    b"plot '%s.FermiSurf_%d' using ($3*Bohr2Ang):($1*Bohr2Ang) with lines notitle linewidth linewidth\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut fname_out0 as *mut ::core::ffi::c_char,
                                    l,
                                );
                                fprintf(
                                    fp1,
                                    b"#replot '%s.MulPop_%d' using 3:1:10:8 with vectors notitle linewidth linewidth\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut fname_out as *mut ::core::ffi::c_char,
                                    l,
                                );
                            }
                        }
                    }
                    l += 1;
                }
            }
            if plane_3mesh == 1 as ::core::ffi::c_int {
                'port_c_scope_10172: {
                    fprintf(
                        fp1,
                        b"replot '%s.MulPop' using 1:2:8:9 with vectors notitle linewidth linewidth\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut fname_out as *mut ::core::ffi::c_char,
                    );
                }
            } else if plane_3mesh == 2 as ::core::ffi::c_int {
                'port_c_scope_10175: {
                    fprintf(
                        fp1,
                        b"replot '%s.MulPop' using 2:3:9:10 with vectors notitle linewidth linewidth\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut fname_out as *mut ::core::ffi::c_char,
                    );
                }
            } else if plane_3mesh == 3 as ::core::ffi::c_int {
                'port_c_scope_10178: {
                    fprintf(
                        fp1,
                        b"replot '%s.MulPop' using 3:1:10:8 with vectors notitle linewidth linewidth\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut fname_out as *mut ::core::ffi::c_char,
                    );
                }
            }
            fputs(
                b"pause -1\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fclose(fp1);
        }
    } else if CGlobals::Calc_Type == 3 as ::core::ffi::c_int {
        'port_c_scope_8978: {
            let mut fname_gp: [::core::ffi::c_char; 256] = [0; 256];
            strcpy(
                &raw mut fname_gp as *mut ::core::ffi::c_char,
                &raw mut fname_out as *mut ::core::ffi::c_char,
            );
            strcat(
                &raw mut fname_gp as *mut ::core::ffi::c_char,
                b".plotexample\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fp1 = fopen(
                &raw mut fname_gp as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            fputs(
                b"linewidth=3\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"scale=0.01\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"set nokey\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"set zeroaxis\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"set mytics 5\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"set grid\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"set ylabel 'E-E_F (eV)'\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fprintf(
                fp1,
                b"set xrange [%f:%f]\n\0" as *const u8 as *const ::core::ffi::c_char,
                *line_Nk.offset(0 as ::core::ffi::c_int as isize),
                *line_Nk.offset(Band_Nkpath as isize),
            );
            fprintf(
                fp1,
                b"set yrange [%f:%f]\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::E_Range[0 as ::core::ffi::c_int as usize],
                CGlobals::E_Range[1 as ::core::ffi::c_int as usize],
            );
            'port_c_scope_9636: {
                i = 1 as ::core::ffi::c_int;
                while i <= Band_Nkpath {
                    'port_c_scope_9862: {
                        if i == 1 as ::core::ffi::c_int {
                            'port_c_scope_9987: {
                                fprintf(
                                    fp1,
                                    b"set xtics ('%s' %f\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    *(*CGlobals::Band_kname.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    *line_Nk.offset((i - 1 as ::core::ffi::c_int) as isize),
                                );
                            }
                        }
                        if i == Band_Nkpath {
                            'port_c_scope_9866: {
                                fprintf(
                                    fp1,
                                    b", '%s' %f)\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    *(*CGlobals::Band_kname.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                    *line_Nk.offset(i as isize),
                                );
                            }
                        } else if strcmp(
                            *(*CGlobals::Band_kname.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                            *(*CGlobals::Band_kname.offset((i + 1 as ::core::ffi::c_int) as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                        ) == 0
                        {
                            'port_c_scope_9869: {
                                fprintf(
                                    fp1,
                                    b", '%s' %f\0" as *const u8 as *const ::core::ffi::c_char,
                                    *(*CGlobals::Band_kname
                                        .offset((i + 1 as ::core::ffi::c_int) as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                                    *line_Nk.offset(i as isize),
                                );
                            }
                        } else {
                            'port_c_scope_9870: {
                                fprintf(
                                    fp1,
                                    b", '%s, %s' %f\0" as *const u8 as *const ::core::ffi::c_char,
                                    *(*CGlobals::Band_kname.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                    *(*CGlobals::Band_kname
                                        .offset((i + 1 as ::core::ffi::c_int) as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                                    *line_Nk.offset(i as isize),
                                );
                            }
                        }
                    }
                    i += 1;
                }
            }
            fprintf(
                fp1,
                b"plot '%s.BAND' with lines notitle\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_out0 as *mut ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b"replot '%s.MulPop' using 11:4:($6>=$7 ? ($6-$7)*scale : 0.0) with circles notitle linewidth linewidth\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_out as *mut ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b"replot '%s.MulPop' using 11:4:($6>=$7 ? 0.0 : ($7-$6)*scale) with circles notitle linewidth linewidth\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_out as *mut ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b"#replot '%s.MulPop' using 11:4:($5*scale) with circles notitle linewidth linewidth\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_out as *mut ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b"#replot '%s.MulPop' using 11:4:($6*scale) with circles notitle linewidth linewidth\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_out as *mut ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b"#replot '%s.MulPop' using 11:4:($7*scale) with circles notitle linewidth linewidth\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_out as *mut ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b"#replot '%s.MulPop' using 11:4:8:9 with vectors notitle linewidth linewidth\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_out as *mut ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b"#replot '%s.MulPop' using 11:4:9:10 with vectors notitle linewidth linewidth\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_out as *mut ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b"#replot '%s.MulPop' using 11:4:10:8 with vectors notitle linewidth linewidth\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_out as *mut ::core::ffi::c_char,
            );
            'port_c_scope_9646: {
                l = l_min;
                while l <= l_max {
                    'port_c_scope_9664: {
                        fprintf(
                            fp1,
                            b"#replot '%s.MulPop_%d' using 11:4:($6>=$7 ? ($6-$7)*scale : 0.0) with circles notitle linewidth linewidth\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut fname_out as *mut ::core::ffi::c_char,
                            l,
                        );
                        fprintf(
                            fp1,
                            b"#replot '%s.MulPop_%d' using 11:4:($6>=$7 ? 0.0 : ($7-$6)*scale) with circles notitle linewidth linewidth\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut fname_out as *mut ::core::ffi::c_char,
                            l,
                        );
                        fprintf(
                            fp1,
                            b"#replot '%s.MulPop_%d' using 11:4:($5*scale) with circles notitle linewidth linewidth\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut fname_out as *mut ::core::ffi::c_char,
                            l,
                        );
                        fprintf(
                            fp1,
                            b"#replot '%s.MulPop_%d' using 11:4:($6*scale) with circles notitle linewidth linewidth\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut fname_out as *mut ::core::ffi::c_char,
                            l,
                        );
                        fprintf(
                            fp1,
                            b"#replot '%s.MulPop_%d' using 11:4:($7*scale) with circles notitle linewidth linewidth\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut fname_out as *mut ::core::ffi::c_char,
                            l,
                        );
                        fprintf(
                            fp1,
                            b"#replot '%s.MulPop_%d' using 11:4:8:9 with vectors notitle linewidth linewidth\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut fname_out as *mut ::core::ffi::c_char,
                            l,
                        );
                        fprintf(
                            fp1,
                            b"#replot '%s.MulPop_%d' using 11:4:9:10 with vectors notitle linewidth linewidth\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut fname_out as *mut ::core::ffi::c_char,
                            l,
                        );
                        fprintf(
                            fp1,
                            b"#replot '%s.MulPop_%d' using 11:4:10:8 with vectors notitle linewidth linewidth\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            &raw mut fname_out as *mut ::core::ffi::c_char,
                            l,
                        );
                    }
                    l += 1;
                }
            }
            fputs(
                b"pause -1\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fclose(fp1);
        }
    } else if CGlobals::Calc_Type == 4 as ::core::ffi::c_int {
        'port_c_scope_8981: {
            'port_c_scope_9243: {
                l = l_min;
                while l <= l_max {
                    'port_c_scope_9247: {
                        let mut fname_gp: [::core::ffi::c_char; 256] = [0; 256];
                        strcpy(
                            &raw mut fname_gp as *mut ::core::ffi::c_char,
                            &raw mut fname_out as *mut ::core::ffi::c_char,
                        );
                        name_Nband(
                            &raw mut fname_gp as *mut ::core::ffi::c_char,
                            b".plotexample_\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            l,
                        );
                        fp1 = fopen(
                            &raw mut fname_gp as *mut ::core::ffi::c_char,
                            b"w\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        fputs(
                            b"Bohr2Ang=1./0.529177249\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            fp1,
                        );
                        if plane_3mesh == 1 as ::core::ffi::c_int {
                            'port_c_scope_9479: {
                                fprintf(
                                    fp1,
                                    b"xc=%f*Bohr2Ang\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    CGlobals::k_CNT1[0 as ::core::ffi::c_int as usize],
                                );
                                fprintf(
                                    fp1,
                                    b"yc=%f*Bohr2Ang\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    CGlobals::k_CNT1[1 as ::core::ffi::c_int as usize],
                                );
                            }
                        } else if plane_3mesh == 2 as ::core::ffi::c_int {
                            'port_c_scope_9482: {
                                fprintf(
                                    fp1,
                                    b"xc=%f*Bohr2Ang\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    CGlobals::k_CNT1[1 as ::core::ffi::c_int as usize],
                                );
                                fprintf(
                                    fp1,
                                    b"yc=%f*Bohr2Ang\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    CGlobals::k_CNT1[2 as ::core::ffi::c_int as usize],
                                );
                            }
                        } else if plane_3mesh == 3 as ::core::ffi::c_int {
                            'port_c_scope_9485: {
                                fprintf(
                                    fp1,
                                    b"xc=%f*Bohr2Ang\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    CGlobals::k_CNT1[2 as ::core::ffi::c_int as usize],
                                );
                                fprintf(
                                    fp1,
                                    b"yc=%f*Bohr2Ang\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    CGlobals::k_CNT1[0 as ::core::ffi::c_int as usize],
                                );
                            }
                        }
                        fputs(
                            b"tics=0.2\n\0" as *const u8 as *const ::core::ffi::c_char,
                            fp1,
                        );
                        fputs(
                            b"linewidth=3\n\0" as *const u8 as *const ::core::ffi::c_char,
                            fp1,
                        );
                        fputs(
                            b"set size ratio -1\n\0" as *const u8 as *const ::core::ffi::c_char,
                            fp1,
                        );
                        fputs(
                            b"set encoding iso\n\0" as *const u8 as *const ::core::ffi::c_char,
                            fp1,
                        );
                        fputs(
                            b"set xlabel 'k_x (/\\305)'\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            fp1,
                        );
                        fputs(
                            b"set ylabel 'k_y (/\\305)'\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            fp1,
                        );
                        fputs(
                            b"set cblabel 'eV'\n\0" as *const u8 as *const ::core::ffi::c_char,
                            fp1,
                        );
                        fputs(
                            b"set pm3d map\n\0" as *const u8 as *const ::core::ffi::c_char,
                            fp1,
                        );
                        fputs(
                            b"set palette defined (-2 'blue', -1 'white', 0 'red')\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            fp1,
                        );
                        fputs(
                            b"set pm3d interpolate 5, 5\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            fp1,
                        );
                        fputs(
                            b"#set xtics tics\n\0" as *const u8 as *const ::core::ffi::c_char,
                            fp1,
                        );
                        fputs(
                            b"#set ytics tics\n\0" as *const u8 as *const ::core::ffi::c_char,
                            fp1,
                        );
                        fputs(
                            b"set label 1 center at first xc, yc '+' front\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            fp1,
                        );
                        fputs(
                            b"#set label 2 center at first xc, yc-0.1 '{/Symbol G}' front\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            fp1,
                        );
                        if plane_3mesh == 1 as ::core::ffi::c_int {
                            'port_c_scope_9284: {
                                fprintf(
                                    fp1,
                                    b"splot '%s.EigenMap_%d' using ($1*Bohr2Ang):($2*Bohr2Ang):4 notitle\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut fname_out0 as *mut ::core::ffi::c_char,
                                    l,
                                );
                                fprintf(
                                    fp1,
                                    b"replot '%s.MulPop_%d' using 1:2:3:8:9:10 with vectors notitle linetype -1 linewidth linewidth\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut fname_out as *mut ::core::ffi::c_char,
                                    l,
                                );
                            }
                        } else if plane_3mesh == 2 as ::core::ffi::c_int {
                            'port_c_scope_9287: {
                                fprintf(
                                    fp1,
                                    b"splot '%s.EigenMap_%d' using ($2*Bohr2Ang):($3*Bohr2Ang):4 notitle\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut fname_out0 as *mut ::core::ffi::c_char,
                                    l,
                                );
                                fprintf(
                                    fp1,
                                    b"replot '%s.MulPop_%d' using 2:3:1:9:10:8 with vectors notitle linetype -1 linewidth linewidth\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut fname_out as *mut ::core::ffi::c_char,
                                    l,
                                );
                            }
                        } else if plane_3mesh == 3 as ::core::ffi::c_int {
                            'port_c_scope_9290: {
                                fprintf(
                                    fp1,
                                    b"splot '%s.EigenMap_%d' using ($3*Bohr2Ang):($1*Bohr2Ang):4 notitle\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut fname_out0 as *mut ::core::ffi::c_char,
                                    l,
                                );
                                fprintf(
                                    fp1,
                                    b"replot '%s.MulPop_%d' using 3:1:2:10:8:9 with vectors notitle linetype -1 linewidth linewidth\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut fname_out as *mut ::core::ffi::c_char,
                                    l,
                                );
                            }
                        }
                        fputs(
                            b"pause -1\n\0" as *const u8 as *const ::core::ffi::c_char,
                            fp1,
                        );
                        fclose(fp1);
                    }
                    l += 1;
                }
            }
        }
    } else if CGlobals::Calc_Type == 6 as ::core::ffi::c_int {
        'port_c_scope_8984: {
            let mut fname_gp: [::core::ffi::c_char; 256] = [0; 256];
            strcpy(
                &raw mut fname_gp as *mut ::core::ffi::c_char,
                &raw mut fname_out as *mut ::core::ffi::c_char,
            );
            strcat(
                &raw mut fname_gp as *mut ::core::ffi::c_char,
                b".plotexample\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fp1 = fopen(
                &raw mut fname_gp as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            fputs(
                b"Bohr2Ang=1./0.529177249\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"tics=0.2\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"linewidth=3\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"set size ratio -1\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"set encoding iso\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"set xlabel 'k_x (/\\305)'\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"set ylabel 'k_y (/\\305)'\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"#set xtics tics\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fputs(
                b"#set ytics tics\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            if plane_3mesh == 1 as ::core::ffi::c_int {
                'port_c_scope_9094: {
                    fprintf(
                        fp1,
                        b"plot '%s.MulPop' using 1:2:8:9 with vectors notitle linewidth linewidth\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut fname_out as *mut ::core::ffi::c_char,
                    );
                }
            } else if plane_3mesh == 2 as ::core::ffi::c_int {
                'port_c_scope_9097: {
                    fprintf(
                        fp1,
                        b"plot '%s.MulPop' using 2:3:9:10 with vectors notitle linewidth linewidth\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut fname_out as *mut ::core::ffi::c_char,
                    );
                }
            } else if plane_3mesh == 3 as ::core::ffi::c_int {
                'port_c_scope_9100: {
                    fprintf(
                        fp1,
                        b"plot '%s.MulPop' using 3:1:10:8 with vectors notitle linewidth linewidth\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        &raw mut fname_out as *mut ::core::ffi::c_char,
                    );
                }
            }
            'port_c_scope_8999: {
                l = l_min;
                while l <= l_max {
                    'port_c_scope_9021: {
                        if plane_3mesh == 1 as ::core::ffi::c_int {
                            'port_c_scope_9024: {
                                fprintf(
                                    fp1,
                                    b"#replot '%s.MulPop_%d' using 1:2:8:9 with vectors notitle linewidth linewidth\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut fname_out as *mut ::core::ffi::c_char,
                                    l,
                                );
                            }
                        } else if plane_3mesh == 2 as ::core::ffi::c_int {
                            'port_c_scope_9027: {
                                fprintf(
                                    fp1,
                                    b"#replot '%s.MulPop_%d' using 2:3:9:10 with vectors notitle linewidth linewidth\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut fname_out as *mut ::core::ffi::c_char,
                                    l,
                                );
                            }
                        } else if plane_3mesh == 3 as ::core::ffi::c_int {
                            'port_c_scope_9030: {
                                fprintf(
                                    fp1,
                                    b"#replot '%s.MulPop_%d' using 3:1:10:8 with vectors notitle linewidth linewidth\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut fname_out as *mut ::core::ffi::c_char,
                                    l,
                                );
                            }
                        }
                    }
                    l += 1;
                }
            }
            fputs(
                b"pause -1\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fclose(fp1);
        }
    }
    free(Extract_Atom as *mut ::core::ffi::c_void);
    free(EA as *mut ::core::ffi::c_void);
    'port_c_scope_8808: {
        j = 0 as ::core::ffi::c_int;
        while j <= Data_size {
            'port_c_scope_8940: {
                free(*sum_atomMulP.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(sum_atomMulP as *mut ::core::ffi::c_void);
    'port_c_scope_8810: {
        j = 0 as ::core::ffi::c_int;
        while j <= Data_size {
            free(*Data_k.offset(j as isize) as *mut ::core::ffi::c_void);
            j += 1;
        }
    }
    free(Data_k as *mut ::core::ffi::c_void);
    free(Data_l as *mut ::core::ffi::c_void);
    free(Data_E as *mut ::core::ffi::c_void);
    'port_c_scope_8814: {
        j = 0 as ::core::ffi::c_int;
        while j <= Data_size {
            'port_c_scope_8835: {
                'port_c_scope_8836: {
                    i = 0 as ::core::ffi::c_int;
                    while i < Atom_Num {
                        'port_c_scope_8852: {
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
    return 0;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::kSpin;
    unsafe extern "C" {
        pub(super) static mut fname_out: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname_wf: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname: [::core::ffi::c_char; 256];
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
        pub(super) static mut OrbSym: [[::core::ffi::c_char; 2]; 5];
    }
    unsafe extern "C" {
        pub(super) static mut OrbName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut An2Spe: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut k_CNT: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut k_CNT1: [::core::ffi::c_double; 3];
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
        pub(super) static mut MulP_theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_up: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_dw: ::core::ffi::c_double;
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
