    block
#include "precision_kinds.F90"
#ifdef REALCASE
      integer, parameter :: kinds(*) = [rk, rck, storage_size(ONE)]
#else
      integer, parameter :: kinds(*) = [rk, rck, ck, storage_size(ONE)]
#endif
      ! TRANSFER keeps both components and the sign of zero. Single precision
      ! uses the low 32 bits of a word, as in the Rust observer.
#ifdef SINGLE_PRECISION
      integer(C_INT64_T), parameter :: bits(*) = &
        ibits(int(transfer([ZERO, ONE, -ONE], [0_C_INT32_T]), C_INT64_T), 0, 32)
#else
      integer(C_INT64_T), parameter :: bits(*) = transfer([ZERO, ONE, -ONE], [0_C_INT64_T])
#endif
      n = size(common_values) + size(kinds) + size(bits)
      if (n <= capacity) words(1:n) = [int(common_values, C_INT64_T), int(kinds, C_INT64_T), bits]
    end block
