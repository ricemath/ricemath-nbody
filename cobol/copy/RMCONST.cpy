      *> Status kinds and detail flags of ricemath_nbody.h (free format).
      *> A status of 0 is success. Any other status holds a kind in its
      *> low byte: kind = MOD(status, 256), or call rm_nbody_error_kind.
       78 RM-OK                     VALUE 0.
       78 RM-INVALID-INPUT          VALUE 1.
       78 RM-NO-VALUE               VALUE 2.
       78 RM-NULL-POINTER           VALUE 3.
       78 RM-PANIC                  VALUE 4.
       78 RM-UNKNOWN-ERROR          VALUE 5.
       78 RM-DETAIL-EXPECTED        VALUE 1.
       78 RM-DETAIL-FOUND           VALUE 2.
       78 RM-DETAIL-INDEX           VALUE 4.
       78 RM-DETAIL-EXPECTED-VALUE  VALUE 8.
       78 RM-DETAIL-FOUND-VALUE     VALUE 16.
