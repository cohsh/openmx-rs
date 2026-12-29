! Test-only real Fortran caller. Both the original implementation and the
! Rust library are called through their public compiler module interfaces.
subroutine Port_f08_call(Port_fcomm, Port_bytes, Port_nt, Port_length, Port_ierr) &
    bind(C, name="Port_f08_call")
  use iso_c_binding, only: c_int, c_char, c_size_t
  use mpi_f08, only: MPI_Comm
  use openmx_api_f08, only: openmx_run
  implicit none
  integer(c_int), value :: Port_fcomm, Port_nt
  character(kind=c_char), intent(in) :: Port_bytes(*)
  integer(c_size_t), value :: Port_length
  integer(c_int), intent(out) :: Port_ierr
  type(MPI_Comm) :: Port_comm
  character(len=:), allocatable :: Port_input_file
  integer(c_size_t) :: Port_i

  Port_comm%MPI_VAL = Port_fcomm
  allocate(character(len=Port_length) :: Port_input_file)
  do Port_i = 1, Port_length
    Port_input_file(Port_i:Port_i) = Port_bytes(Port_i)
  end do
  Port_ierr = openmx_run(Port_comm, Port_input_file, Port_nt)
  deallocate(Port_input_file)
end subroutine Port_f08_call
