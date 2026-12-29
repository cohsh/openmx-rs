! Public Fortran declarations for the Rust implementation of openmx_run.
! Original interface: source/openmx_api_f08.f90, T. Ozaki, 15/April/2026.
! Compile to produce the compiler-specific .mod file; no procedure body or
! OpenMX calculation is supplied by this declaration-only module.
module openmx_api_f08
  use mpi_f08, only: MPI_Comm
  implicit none
  private
  public :: openmx_run
  interface
    module integer function openmx_run(comm, input_file, nt) result(ierr)
      type(MPI_Comm), intent(in) :: comm
      character(len=*), intent(in) :: input_file
      integer, intent(in) :: nt
    end function openmx_run
  end interface
end module openmx_api_f08
