// The optional entry points select the historical profile of the shared implementation.
pub use super::Occupation_Number_LDA_U::Calc_dSxyz;
use super::Occupation_Number_LDA_U::Port_occupation::Profile;
pub use super::Occupation_Number_LDA_U::NULL;
pub use super::Occupation_Number_LDA_U::{
    _IO_lock_t, __off64_t, __off_t, __uint16_t, __uint32_t, __uint64_t, dcomplex, fp_bsize,
    ompi_status_public_t, size_t, EXX_t, Host_ID, MPI_Comm, MPI_Datatype, MPI_Op, MPI_Request,
    MPI_Status, SCF_Enhance_OP, Supported_MaxL, Type_DS_VNA, Type_Orbs_Grid, _IOFBF, _IO_FILE,
    FILE,
};
use super::Occupation_Number_LDA_U::{Port_apply_occupation, Port_collinear, Port_spinors};

unsafe extern "C" fn make_v_eff(SCF_iter: i32, SucceedReadingDMfile: i32, dUele: f64) {
    Port_collinear(PORT_PROFILE)
}

unsafe extern "C" fn make_NC_v_eff(
    SCF_iter: i32,
    SucceedReadingDMfile: i32,
    dUele: f64,
    ECE: *mut f64,
) {
    // The diagnostic variant exits on the first local atom. Empty ranks
    // must join that finalization before the potential reductions.
    if let Profile::Diagnostic(stop) = PORT_PROFILE {
        if CGlobals::atomnum > 0 && CGlobals::Matomnum == 0 && matches!(CGlobals::Hub_Type, 1 | 2) {
            stop(CGlobals::Hub_Type);
        }
    }
    Port_spinors(ECE, PORT_PROFILE)
}

pub unsafe extern "C" fn Occupation_Number_LDA_U(
    SCF_iter: i32,
    SucceedReadingDMfile: i32,
    dUele: f64,
    ECE: *mut f64,
    mode: *mut core::ffi::c_char,
) {
    Port_apply_occupation(
        SCF_iter,
        SucceedReadingDMfile,
        dUele,
        ECE,
        mode,
        make_v_eff,
        make_NC_v_eff,
    )
}
