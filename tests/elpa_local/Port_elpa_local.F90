! Reference entries for Port_elpa_units.c. Call through the interfaces shipped with ELPA.
function Port_elpa_allocate(memptr, alignment, bytes) result(error) bind(C, name="Port_elpa_allocate")
  use aligned_mem, only: posix_memalign, c_ptr, c_intptr_t, c_int
  implicit none
  type(c_ptr), intent(inout) :: memptr
  integer(c_intptr_t), value :: alignment, bytes
  integer(c_int) :: error
  error = posix_memalign(memptr, alignment, bytes)
end function

subroutine Port_elpa_release(ptr) bind(C, name="Port_elpa_release")
  use aligned_mem, only: free, c_ptr
  implicit none
  type(c_ptr), value :: ptr
  call free(ptr)
end subroutine

! Read the original parameters in the order of precision_kinds/Port_test_probe.rs.
function Port_elpa_precision(profile, words, capacity) result(n) bind(C, name="Port_elpa_precision")
  use precision
  implicit none
  integer(C_INT), value :: profile, capacity
  integer(C_INT64_T), intent(out) :: words(capacity)
  integer(C_INT) :: n
#include "fortran_constants.F90"
  integer, parameter :: common_values(*) = [ &
    C_FLOAT, C_DOUBLE, C_FLOAT_COMPLEX, C_DOUBLE_COMPLEX, C_INT32_T, C_INT64_T, C_INT, rk8, rk4, ck8, ck4, ik, lik, &
#include "Port_elpa_constants.inc"
  select case (profile)
#define REALCASE 1
  case (0)
#define DOUBLE_PRECISION 1
#include "precision.h"
#undef DOUBLE_PRECISION
  case (1)
#define SINGLE_PRECISION 1
#include "precision.h"
#undef SINGLE_PRECISION
#undef REALCASE
#define COMPLEXCASE 1
  case (2)
#define DOUBLE_PRECISION 1
#include "precision.h"
#undef DOUBLE_PRECISION
  case (3)
#define SINGLE_PRECISION 1
#include "precision.h"
#undef SINGLE_PRECISION
#undef COMPLEXCASE
  case default
    n = 0
  end select
end function
