// Original source: source/MTRAN_EigenChannel.c.
// /**********************************************************************
//   MTRAN_EigenChannel.c:
//
//   TRAN_Calc_EChannel.c is a subroutine to calculate the Eigen Channel
//    See PRB 76, 115117 (2007).
//   It is made by modifing TRAN_Calc_OneTransmission.c.
//
//    input: SigmaL, SigmaR, G_CC^R(w)
//    assuming z= w+i delta
//
//    Gamma(z) = i (Sigma_R(z) - Sigma_R^+(z))
//
//    A(z) = G_CC_R(z) Gamma(z) G_CC_R^+(z)
//
//   Log of MTRAN_EigenChannel.c:
//
//      xx/Xxx/2015 Released by M. Kawamura
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn TRAN_Calc_CentGreen(
        w: dcomplex,
        nc: ::core::ffi::c_int,
        sigmaL: *mut dcomplex,
        sigmaR: *mut dcomplex,
        HCC: *mut dcomplex,
        SCC: *mut dcomplex,
        GC: *mut dcomplex,
    );
    fn TRAN_Calc_SelfEnergy(
        w: dcomplex,
        ne: ::core::ffi::c_int,
        gr: *mut dcomplex,
        nc: ::core::ffi::c_int,
        hce: *mut dcomplex,
        sce: *mut dcomplex,
        sigma: *mut dcomplex,
    );
    fn TRAN_Calc_SurfGreen_direct(
        w: dcomplex,
        n: ::core::ffi::c_int,
        h00: *mut dcomplex,
        h01: *mut dcomplex,
        s00: *mut dcomplex,
        s01: *mut dcomplex,
        iteration_max: ::core::ffi::c_int,
        eps: ::core::ffi::c_double,
        gr: *mut dcomplex,
    );
    fn TRAN_Distribute_Node_Idx(
        Start: ::core::ffi::c_int,
        End: ::core::ffi::c_int,
        numprocs: ::core::ffi::c_int,
        eachiwmax: ::core::ffi::c_int,
        Idxlist: *mut *mut ::core::ffi::c_int,
    );
    fn TRAN_Calc_OrtSpace(
        NUM_c: ::core::ffi::c_int,
        SCC: *mut dcomplex,
        rtS: *mut dcomplex,
        rtSinv: *mut dcomplex,
    ) -> ::core::ffi::c_int;
    fn TRAN_Calc_Linewidth(
        NUM_c: ::core::ffi::c_int,
        SigmaL_R: *mut dcomplex,
        SigmaR_R: *mut dcomplex,
    );
    fn TRAN_Calc_MatTrans(
        NUM_c: ::core::ffi::c_int,
        SigmaL_R: *mut dcomplex,
        GC_R: *mut dcomplex,
        trans1: *mut ::core::ffi::c_char,
        trans2: *mut ::core::ffi::c_char,
    );
    fn TRAN_Calc_LowdinOrt(
        NUM_c: ::core::ffi::c_int,
        SigmaL_R: *mut dcomplex,
        SigmaR_R: *mut dcomplex,
        NUM_cs: ::core::ffi::c_int,
        rtS: *mut dcomplex,
        rtSinv: *mut dcomplex,
        ALbar: *mut dcomplex,
        GamRbar: *mut dcomplex,
    );
    fn TRAN_Calc_Diagonalize(
        NUM_cs: ::core::ffi::c_int,
        ALbar: *mut dcomplex,
        eval: *mut ::core::ffi::c_double,
        lscale: ::core::ffi::c_int,
    );
    fn TRAN_Calc_ChannelLCAO(
        NUM_c: ::core::ffi::c_int,
        NUM_cs: ::core::ffi::c_int,
        rtSinv: *mut dcomplex,
        ALbar: *mut dcomplex,
        GamRbar: *mut dcomplex,
        eval: *mut ::core::ffi::c_double,
        GC_R: *mut dcomplex,
        TRAN_Channel_Num: ::core::ffi::c_int,
        EChannel: *mut *mut dcomplex,
        eigentrans: *mut ::core::ffi::c_double,
    );
    fn TRAN_Output_ChannelLCAO(
        myid0: ::core::ffi::c_int,
        kloop: ::core::ffi::c_int,
        iw: ::core::ffi::c_int,
        ispin: ::core::ffi::c_int,
        NUM_c: ::core::ffi::c_int,
        TRAN_Channel_kpoint: *mut ::core::ffi::c_double,
        TRAN_Channel_energy: ::core::ffi::c_double,
        eval: *mut ::core::ffi::c_double,
        GC_R: *mut dcomplex,
        eigentrans_sum: *mut *mut ::core::ffi::c_double,
    );
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type MPI_Comm = *mut ompi_communicator_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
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
#[no_mangle]
pub unsafe extern "C" fn MTRAN_EigenChannel(
    mut comm1: MPI_Comm,
    mut numprocs: ::core::ffi::c_int,
    mut myid: ::core::ffi::c_int,
    mut myid0: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut ChemP_e: *mut ::core::ffi::c_double,
    mut NUM_c: ::core::ffi::c_int,
    mut NUM_e: *mut ::core::ffi::c_int,
    mut H00_e: *mut *mut *mut dcomplex,
    mut S00_e: *mut *mut dcomplex,
    mut H01_e: *mut *mut *mut dcomplex,
    mut S01_e: *mut *mut dcomplex,
    mut HCC: *mut *mut dcomplex,
    mut HCL: *mut *mut dcomplex,
    mut HCR: *mut *mut dcomplex,
    mut SCC: *mut dcomplex,
    mut SCL: *mut dcomplex,
    mut SCR: *mut dcomplex,
    mut tran_surfgreen_iteration_max: ::core::ffi::c_double,
    mut tran_surfgreen_eps: ::core::ffi::c_double,
    mut tran_transmission_energyrange: *mut ::core::ffi::c_double,
    mut TRAN_Channel_Nenergy: ::core::ffi::c_int,
    mut TRAN_Channel_energy: *mut ::core::ffi::c_double,
    mut TRAN_Channel_Num: ::core::ffi::c_int,
    mut kloop: ::core::ffi::c_int,
    mut TRAN_Channel_kpoint: *mut ::core::ffi::c_double,
    mut EChannel: *mut *mut *mut *mut dcomplex,
    mut eigentrans: *mut *mut *mut ::core::ffi::c_double,
    mut eigentrans_sum: *mut *mut ::core::ffi::c_double,
) {
    let mut w: dcomplex = dcomplex { r: 0., i: 0. };
    let mut GRL: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GRR: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GC_R: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut SigmaL_R: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut SigmaR_R: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut rtS: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut rtSinv: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ALbar: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GamRbar: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut iw: ::core::ffi::c_int = 0;
    let mut ispin: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    let mut iwIdx: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut Miw: ::core::ffi::c_int = 0;
    let mut Miwmax: ::core::ffi::c_int = 0;
    let mut NUM_cs: ::core::ffi::c_int = 0;
    GRL = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(*NUM_e.offset(0 as ::core::ffi::c_int as isize) as size_t)
            .wrapping_mul(*NUM_e.offset(0 as ::core::ffi::c_int as isize) as size_t),
    ) as *mut dcomplex;
    GRR = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(*NUM_e.offset(1 as ::core::ffi::c_int as isize) as size_t)
            .wrapping_mul(*NUM_e.offset(1 as ::core::ffi::c_int as isize) as size_t),
    ) as *mut dcomplex;
    GC_R = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    SigmaL_R = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    SigmaR_R = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    rtS = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    rtSinv = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    iwIdx = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(numprocs as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    Miwmax = TRAN_Channel_Nenergy / numprocs + 1 as ::core::ffi::c_int;
    'port_c_scope_9038: {
        iw = 0 as ::core::ffi::c_int;
        while iw < numprocs {
            'port_c_scope_9670: {
                let fresh0 = &raw mut *iwIdx.offset(iw as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(Miwmax as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            iw += 1;
        }
    }
    TRAN_Distribute_Node_Idx(
        0 as ::core::ffi::c_int,
        TRAN_Channel_Nenergy - 1 as ::core::ffi::c_int,
        numprocs,
        Miwmax,
        iwIdx,
    );
    NUM_cs = TRAN_Calc_OrtSpace(NUM_c, SCC, rtS, rtSinv);
    printf(
        b"  myid0 = %3d, #k : %4d, N_{ort} / N_{nonort} : %d / %d \n\0" as *const u8
            as *const ::core::ffi::c_char,
        myid0,
        kloop,
        NUM_cs,
        NUM_c,
    );
    ALbar = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_cs as size_t)
            .wrapping_mul(NUM_cs as size_t),
    ) as *mut dcomplex;
    GamRbar = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_cs as size_t)
            .wrapping_mul(NUM_cs as size_t),
    ) as *mut dcomplex;
    eval = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(NUM_c as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_9045: {
        Miw = 0 as ::core::ffi::c_int;
        while Miw < Miwmax {
            'port_c_scope_9163: {
                iw = *(*iwIdx.offset(myid as isize)).offset(Miw as isize);
                if iw >= 0 as ::core::ffi::c_int {
                    'port_c_scope_9167: {
                        w.r = *TRAN_Channel_energy.offset(iw as isize)
                            + *ChemP_e.offset(0 as ::core::ffi::c_int as isize);
                        w.i =
                            *tran_transmission_energyrange.offset(2 as ::core::ffi::c_int as isize);
                        'port_c_scope_9170: {
                            ispin = 0 as ::core::ffi::c_int;
                            while ispin <= SpinP_switch {
                                'port_c_scope_9174: {
                                    iside = 0 as ::core::ffi::c_int;
                                    TRAN_Calc_SurfGreen_direct(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        *(*H00_e.offset(iside as isize)).offset(ispin as isize),
                                        *(*H01_e.offset(iside as isize)).offset(ispin as isize),
                                        *S00_e.offset(iside as isize),
                                        *S01_e.offset(iside as isize),
                                        tran_surfgreen_iteration_max as ::core::ffi::c_int,
                                        tran_surfgreen_eps,
                                        GRL,
                                    );
                                    TRAN_Calc_SelfEnergy(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        GRL,
                                        NUM_c,
                                        *HCL.offset(ispin as isize),
                                        SCL,
                                        SigmaL_R,
                                    );
                                    iside = 1 as ::core::ffi::c_int;
                                    TRAN_Calc_SurfGreen_direct(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        *(*H00_e.offset(iside as isize)).offset(ispin as isize),
                                        *(*H01_e.offset(iside as isize)).offset(ispin as isize),
                                        *S00_e.offset(iside as isize),
                                        *S01_e.offset(iside as isize),
                                        tran_surfgreen_iteration_max as ::core::ffi::c_int,
                                        tran_surfgreen_eps,
                                        GRR,
                                    );
                                    TRAN_Calc_SelfEnergy(
                                        w,
                                        *NUM_e.offset(iside as isize),
                                        GRR,
                                        NUM_c,
                                        *HCR.offset(ispin as isize),
                                        SCR,
                                        SigmaR_R,
                                    );
                                    TRAN_Calc_CentGreen(
                                        w,
                                        NUM_c,
                                        SigmaL_R,
                                        SigmaR_R,
                                        *HCC.offset(ispin as isize),
                                        SCC,
                                        GC_R,
                                    );
                                    TRAN_Calc_Linewidth(NUM_c, SigmaL_R, SigmaR_R);
                                    TRAN_Calc_MatTrans(
                                        NUM_c,
                                        SigmaL_R,
                                        GC_R,
                                        b"N\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                        b"C\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                    );
                                    TRAN_Calc_LowdinOrt(
                                        NUM_c, SigmaL_R, SigmaR_R, NUM_cs, rtS, rtSinv, ALbar,
                                        GamRbar,
                                    );
                                    TRAN_Calc_Diagonalize(
                                        NUM_cs,
                                        ALbar,
                                        eval,
                                        1 as ::core::ffi::c_int,
                                    );
                                    TRAN_Calc_MatTrans(
                                        NUM_cs,
                                        GamRbar,
                                        ALbar,
                                        b"C\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                        b"N\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                    );
                                    TRAN_Calc_Diagonalize(
                                        NUM_cs,
                                        GamRbar,
                                        eval,
                                        0 as ::core::ffi::c_int,
                                    );
                                    TRAN_Calc_ChannelLCAO(
                                        NUM_c,
                                        NUM_cs,
                                        rtSinv,
                                        ALbar,
                                        GamRbar,
                                        eval,
                                        GC_R,
                                        TRAN_Channel_Num,
                                        *(*EChannel.offset(iw as isize)).offset(ispin as isize),
                                        *(*eigentrans.offset(iw as isize)).offset(ispin as isize),
                                    );
                                    TRAN_Output_ChannelLCAO(
                                        myid0,
                                        kloop,
                                        iw,
                                        ispin,
                                        NUM_c,
                                        TRAN_Channel_kpoint,
                                        *TRAN_Channel_energy.offset(iw as isize),
                                        eval,
                                        GC_R,
                                        eigentrans_sum,
                                    );
                                }
                                ispin += 1;
                            }
                        }
                    }
                }
            }
            Miw += 1;
        }
    }
    free(GC_R as *mut ::core::ffi::c_void);
    free(SigmaR_R as *mut ::core::ffi::c_void);
    free(SigmaL_R as *mut ::core::ffi::c_void);
    free(GRR as *mut ::core::ffi::c_void);
    free(GRL as *mut ::core::ffi::c_void);
    free(rtS as *mut ::core::ffi::c_void);
    free(rtSinv as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
    free(ALbar as *mut ::core::ffi::c_void);
    free(GamRbar as *mut ::core::ffi::c_void);
    'port_c_scope_9056: {
        iw = 0 as ::core::ffi::c_int;
        while iw < numprocs {
            'port_c_scope_9069: {
                free(*iwIdx.offset(iw as isize) as *mut ::core::ffi::c_void);
            }
            iw += 1;
        }
    }
    free(iwIdx as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn MTRAN_EigenChannel_NC(
    mut comm1: MPI_Comm,
    mut numprocs: ::core::ffi::c_int,
    mut myid: ::core::ffi::c_int,
    mut myid0: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut ChemP_e: *mut ::core::ffi::c_double,
    mut NUM_c: ::core::ffi::c_int,
    mut NUM_e: *mut ::core::ffi::c_int,
    mut H00_e: *mut *mut dcomplex,
    mut S00_e: *mut *mut dcomplex,
    mut H01_e: *mut *mut dcomplex,
    mut S01_e: *mut *mut dcomplex,
    mut HCC: *mut dcomplex,
    mut HCL: *mut dcomplex,
    mut HCR: *mut dcomplex,
    mut SCC: *mut dcomplex,
    mut SCL: *mut dcomplex,
    mut SCR: *mut dcomplex,
    mut tran_surfgreen_iteration_max: ::core::ffi::c_double,
    mut tran_surfgreen_eps: ::core::ffi::c_double,
    mut tran_transmission_energyrange: *mut ::core::ffi::c_double,
    mut TRAN_Channel_Nenergy: ::core::ffi::c_int,
    mut TRAN_Channel_energy: *mut ::core::ffi::c_double,
    mut TRAN_Channel_Num: ::core::ffi::c_int,
    mut kloop: ::core::ffi::c_int,
    mut TRAN_Channel_kpoint: *mut ::core::ffi::c_double,
    mut EChannel: *mut *mut *mut dcomplex,
    mut eigentrans: *mut *mut ::core::ffi::c_double,
    mut eigentrans_sum: *mut *mut ::core::ffi::c_double,
) {
    let mut w: dcomplex = dcomplex { r: 0., i: 0. };
    let mut GRL: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GRR: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GC_R: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut SigmaL_R: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut SigmaR_R: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut rtS: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut rtSinv: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ALbar: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GamRbar: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut iw: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    let mut iwIdx: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut Miw: ::core::ffi::c_int = 0;
    let mut Miwmax: ::core::ffi::c_int = 0;
    let mut NUM_cs: ::core::ffi::c_int = 0;
    GRL = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(*NUM_e.offset(0 as ::core::ffi::c_int as isize) as size_t)
            .wrapping_mul(*NUM_e.offset(0 as ::core::ffi::c_int as isize) as size_t),
    ) as *mut dcomplex;
    GRR = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(*NUM_e.offset(1 as ::core::ffi::c_int as isize) as size_t)
            .wrapping_mul(*NUM_e.offset(1 as ::core::ffi::c_int as isize) as size_t),
    ) as *mut dcomplex;
    GC_R = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    SigmaL_R = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    SigmaR_R = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    rtS = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    rtSinv = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_c as size_t)
            .wrapping_mul(NUM_c as size_t),
    ) as *mut dcomplex;
    iwIdx = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(numprocs as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    Miwmax = TRAN_Channel_Nenergy / numprocs + 1 as ::core::ffi::c_int;
    'port_c_scope_9885: {
        iw = 0 as ::core::ffi::c_int;
        while iw < numprocs {
            'port_c_scope_10450: {
                let fresh1 = &raw mut *iwIdx.offset(iw as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(Miwmax as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            iw += 1;
        }
    }
    TRAN_Distribute_Node_Idx(
        0 as ::core::ffi::c_int,
        TRAN_Channel_Nenergy - 1 as ::core::ffi::c_int,
        numprocs,
        Miwmax,
        iwIdx,
    );
    NUM_cs = TRAN_Calc_OrtSpace(NUM_c, SCC, rtS, rtSinv);
    printf(
        b"  myid0 = %3d, #k : %4d, N_{ort} / N_{nonort} : %d / %d \n\0" as *const u8
            as *const ::core::ffi::c_char,
        myid0,
        kloop,
        NUM_cs,
        NUM_c,
    );
    ALbar = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_cs as size_t)
            .wrapping_mul(NUM_cs as size_t),
    ) as *mut dcomplex;
    GamRbar = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(NUM_cs as size_t)
            .wrapping_mul(NUM_cs as size_t),
    ) as *mut dcomplex;
    eval = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(NUM_c as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_9892: {
        Miw = 0 as ::core::ffi::c_int;
        while Miw < Miwmax {
            'port_c_scope_10009: {
                iw = *(*iwIdx.offset(myid as isize)).offset(Miw as isize);
                if iw >= 0 as ::core::ffi::c_int {
                    'port_c_scope_10013: {
                        w.r = *TRAN_Channel_energy.offset(iw as isize)
                            + *ChemP_e.offset(0 as ::core::ffi::c_int as isize);
                        w.i =
                            *tran_transmission_energyrange.offset(2 as ::core::ffi::c_int as isize);
                        iside = 0 as ::core::ffi::c_int;
                        TRAN_Calc_SurfGreen_direct(
                            w,
                            *NUM_e.offset(iside as isize),
                            *H00_e.offset(iside as isize),
                            *H01_e.offset(iside as isize),
                            *S00_e.offset(iside as isize),
                            *S01_e.offset(iside as isize),
                            tran_surfgreen_iteration_max as ::core::ffi::c_int,
                            tran_surfgreen_eps,
                            GRL,
                        );
                        TRAN_Calc_SelfEnergy(
                            w,
                            *NUM_e.offset(iside as isize),
                            GRL,
                            NUM_c,
                            HCL,
                            SCL,
                            SigmaL_R,
                        );
                        iside = 1 as ::core::ffi::c_int;
                        TRAN_Calc_SurfGreen_direct(
                            w,
                            *NUM_e.offset(iside as isize),
                            *H00_e.offset(iside as isize),
                            *H01_e.offset(iside as isize),
                            *S00_e.offset(iside as isize),
                            *S01_e.offset(iside as isize),
                            tran_surfgreen_iteration_max as ::core::ffi::c_int,
                            tran_surfgreen_eps,
                            GRR,
                        );
                        TRAN_Calc_SelfEnergy(
                            w,
                            *NUM_e.offset(iside as isize),
                            GRR,
                            NUM_c,
                            HCR,
                            SCR,
                            SigmaR_R,
                        );
                        TRAN_Calc_CentGreen(w, NUM_c, SigmaL_R, SigmaR_R, HCC, SCC, GC_R);
                        TRAN_Calc_Linewidth(NUM_c, SigmaL_R, SigmaR_R);
                        TRAN_Calc_MatTrans(
                            NUM_c,
                            SigmaL_R,
                            GC_R,
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"C\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                        );
                        TRAN_Calc_LowdinOrt(
                            NUM_c, SigmaL_R, SigmaR_R, NUM_cs, rtS, rtSinv, ALbar, GamRbar,
                        );
                        TRAN_Calc_Diagonalize(NUM_cs, ALbar, eval, 1 as ::core::ffi::c_int);
                        TRAN_Calc_MatTrans(
                            NUM_cs,
                            GamRbar,
                            ALbar,
                            b"C\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                        );
                        TRAN_Calc_Diagonalize(NUM_cs, GamRbar, eval, 0 as ::core::ffi::c_int);
                        TRAN_Calc_ChannelLCAO(
                            NUM_c,
                            NUM_cs,
                            rtSinv,
                            ALbar,
                            GamRbar,
                            eval,
                            GC_R,
                            TRAN_Channel_Num,
                            *EChannel.offset(iw as isize),
                            *eigentrans.offset(iw as isize),
                        );
                        TRAN_Output_ChannelLCAO(
                            myid0,
                            kloop,
                            iw,
                            0 as ::core::ffi::c_int,
                            NUM_c,
                            TRAN_Channel_kpoint,
                            *TRAN_Channel_energy.offset(iw as isize),
                            eval,
                            GC_R,
                            eigentrans_sum,
                        );
                    }
                }
            }
            Miw += 1;
        }
    }
    free(GC_R as *mut ::core::ffi::c_void);
    free(SigmaR_R as *mut ::core::ffi::c_void);
    free(SigmaL_R as *mut ::core::ffi::c_void);
    free(GRR as *mut ::core::ffi::c_void);
    free(GRL as *mut ::core::ffi::c_void);
    free(rtS as *mut ::core::ffi::c_void);
    free(rtSinv as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
    free(ALbar as *mut ::core::ffi::c_void);
    free(GamRbar as *mut ::core::ffi::c_void);
    'port_c_scope_9903: {
        iw = 0 as ::core::ffi::c_int;
        while iw < numprocs {
            'port_c_scope_9915: {
                free(*iwIdx.offset(iw as isize) as *mut ::core::ffi::c_void);
            }
            iw += 1;
        }
    }
    free(iwIdx as *mut ::core::ffi::c_void);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}

#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
