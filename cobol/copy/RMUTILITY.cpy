      *> Vector and ABI helper calls. Arrays contain three doubles.
      *> CALL STATIC "rm_nbody_cross" USING BY REFERENCE RM-VECTOR-A
      *>   RM-VECTOR-B RM-VECTOR-OUT RM-DETAIL RETURNING RM-UTILITY-ST
      *> CALL STATIC "rm_nbody_tree_node_size"
      *>   RETURNING RM-TREE-NODE-SIZE
      *> CALL STATIC "rm_nbody_tree_node_align"
      *>   RETURNING RM-TREE-NODE-ALIGN
      *> CALL STATIC "rm_nbody_version" RETURNING RM-VERSION-POINTER
       01 RM-VECTOR-A.
          05 RM-A COMP-2 OCCURS 3.
       01 RM-VECTOR-B.
          05 RM-B COMP-2 OCCURS 3.
       01 RM-VECTOR-OUT.
          05 RM-OUT COMP-2 OCCURS 3.
       01 RM-UTILITY-ST BINARY-LONG.
       01 RM-TREE-NODE-SIZE BINARY-DOUBLE UNSIGNED.
       01 RM-TREE-NODE-ALIGN BINARY-DOUBLE UNSIGNED.
       01 RM-VERSION-POINTER USAGE POINTER.
