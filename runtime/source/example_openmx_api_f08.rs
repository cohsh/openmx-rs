//! Original source: source/example_openmx_api_f08.f90.
//!
//! Minimal external Fortran 2008 example released by T. Ozaki,
//! 15/April/2026: split MPI_COMM_WORLD and call the OpenMX API.
#![allow(clippy::needless_late_init, clippy::eq_op)] // Original declarations and lower bounds.
use crate::openmx_api_f08::{openmx_run, MPI_Comm};
use crate::port_gfortran::{output_unit, Port_stop_numeric, Port_write};

// The installed Open MPI mpi_f08 module and the original compiler tree both
// represent MPI_COMM_WORLD by MPI_VAL=0. Other MPI/compiler ABIs are unverified.
const MPI_COMM_WORLD: MPI_Comm = MPI_Comm { MPI_VAL: 0 };

unsafe extern "C" {
    #[link_name = "port_MPI_Init_f08"]
    fn MPI_Init(ierr: *mut ::core::ffi::c_int);
    #[link_name = "mpi_comm_rank_f08_"]
    fn MPI_Comm_rank(
        comm: *const MPI_Comm,
        rank: *mut ::core::ffi::c_int,
        ierr: *mut ::core::ffi::c_int,
    );
    #[link_name = "mpi_comm_size_f08_"]
    fn MPI_Comm_size(
        comm: *const MPI_Comm,
        size: *mut ::core::ffi::c_int,
        ierr: *mut ::core::ffi::c_int,
    );
    #[link_name = "mpi_comm_split_f08_"]
    fn MPI_Comm_split(
        comm: *const MPI_Comm,
        color: *const ::core::ffi::c_int,
        key: *const ::core::ffi::c_int,
        newcomm: *mut MPI_Comm,
        ierr: *mut ::core::ffi::c_int,
    );
    #[link_name = "mpi_barrier_f08_"]
    fn MPI_Barrier(comm: *const MPI_Comm, ierr: *mut ::core::ffi::c_int);
    #[link_name = "mpi_comm_free_f08_"]
    fn MPI_Comm_free(comm: *mut MPI_Comm, ierr: *mut ::core::ffi::c_int);
    #[link_name = "mpi_finalize_f08_"]
    fn MPI_Finalize(ierr: *mut ::core::ffi::c_int);
    fn omp_get_max_threads() -> ::core::ffi::c_int;
    #[link_name = "_gfortran_set_args"]
    fn Port_set_args(Port_argc: ::core::ffi::c_int, Port_argv: *mut *mut ::core::ffi::c_char);
    #[link_name = "_gfortran_set_options"]
    fn Port_set_options(Port_count: ::core::ffi::c_int, Port_options: *const ::core::ffi::c_int);
}

fn Port_assign(Port_target: &mut [::core::ffi::c_char; 256], Port_value: &[u8]) {
    Port_target.fill(b' ' as ::core::ffi::c_char);
    for (Port_target, Port_value) in Port_target.iter_mut().zip(Port_value) {
        *Port_target = *Port_value as ::core::ffi::c_char;
    }
}

fn Port_trim(Port_value: &[::core::ffi::c_char]) -> Vec<::core::ffi::c_char> {
    Port_value[..crate::openmx_api_f08::Port_len_trim(Port_value) as usize].to_vec()
}

/// # Safety
/// The process owns MPI initialization/finalization, the original files and
/// the reached raw OpenMX global state on this thread. GNU Fortran/Open MPI
/// ABI compatibility and the original API's input domain are required.
pub unsafe fn example_openmx_api_f08() {
    let mut world_rank: ::core::ffi::c_int = 0;
    let mut world_size: ::core::ffi::c_int = 0;
    let mut color: ::core::ffi::c_int;
    let mut sub_rank: ::core::ffi::c_int = 0;
    let mut sub_size: ::core::ffi::c_int = 0;
    let nsplit: ::core::ffi::c_int;
    let nth_max: ::core::ffi::c_int;
    let nth: ::core::ffi::c_int;
    let mut ierr: ::core::ffi::c_int = 0;
    let openmx_ierr: ::core::ffi::c_int;
    let mut omx_input_files = [[b' ' as ::core::ffi::c_char; 256]; 100];
    let mut subcomm = MPI_Comm { MPI_VAL: 0 };

    MPI_Init(&raw mut ierr);
    MPI_Comm_rank(&MPI_COMM_WORLD, &raw mut world_rank, &raw mut ierr);
    MPI_Comm_size(&MPI_COMM_WORLD, &raw mut world_size, &raw mut ierr);
    nth_max = omp_get_max_threads();
    nth = 1;
    if nth_max < nth {
        MPI_Finalize(&raw mut ierr);
        Port_stop_numeric(1);
    }
    nsplit = 2;
    Port_assign(&mut omx_input_files[1 - 1], b"./Methane.dat");
    Port_assign(&mut omx_input_files[2 - 1], b"./Cdia.dat");
    if nsplit > world_size {
        if world_rank == 0 {
            Port_write!(
                output_unit,
                Some("(A,I0,A,I0,A)");
                "Error: Nsplit = ",
                nsplit,
                " is larger than the number of MPI processes = ",
                world_size,
                "."
            );
        }
        MPI_Finalize(&raw mut ierr);
        Port_stop_numeric(1);
    }
    color = (world_rank * nsplit) / world_size;
    MPI_Comm_split(
        &MPI_COMM_WORLD,
        &raw const color,
        &raw const world_rank,
        &raw mut subcomm,
        &raw mut ierr,
    );
    MPI_Comm_rank(&raw const subcomm, &raw mut sub_rank, &raw mut ierr);
    MPI_Comm_size(&raw const subcomm, &raw mut sub_size, &raw mut ierr);
    let Port_input_file = Port_trim(&omx_input_files[(color + 1 - 1) as usize]);
    openmx_ierr = openmx_run(&subcomm, &Port_input_file, &nth);
    drop(Port_input_file);
    MPI_Barrier(&MPI_COMM_WORLD, &raw mut ierr);
    MPI_Comm_free(&raw mut subcomm, &raw mut ierr);
    MPI_Finalize(&raw mut ierr);
    if openmx_ierr != 0 {
        Port_stop_numeric(1);
    }
}

/// # Safety
/// Process arguments remain live until process exit; all program work and
/// MPI ownership stay on this thread. These are the original compiler's
/// runtime setup calls, separate from the original program's named locals.
pub unsafe fn Port_main(
    Port_argc: ::core::ffi::c_int,
    Port_argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let Port_options = [2116, 4095, 0, 1, 1, 0, 31];
    Port_set_args(Port_argc, Port_argv);
    Port_set_options(7, Port_options.as_ptr());
    example_openmx_api_f08();
    0
}
