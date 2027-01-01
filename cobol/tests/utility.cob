      *> Given reference positions and forces, check the vector call and
      *> its algebraic result; ABI helpers must return usable geometry.
       identification division.
       program-id. utility-checks.
       environment division.
       input-output section.
       file-control.
           select rows-file assign to "tests/data/tree.tsv"
               organization line sequential.
       data division.
       file section.
       fd rows-file.
       01 row-text pic x(2048).
       working-storage section.
       copy RMDETAIL.
       copy RMUTILITY.
       01 fields.
          05 part pic x(80) occurs 7.
       01 want comp-2 occurs 3.
       01 diff comp-2.
       01 bound comp-2.
       01 i binary-long.
       01 rows binary-long value 0.
       01 finished pic 9 value 0.
       01 bad binary-long value 0.
       linkage section.
       01 version-text pic x(1).
       procedure division.
           open input rows-file
           perform until finished = 1
               read rows-file at end move 1 to finished
               not at end
                   if row-text(1:1) not = "#"
                       perform check-row
                   end-if
               end-read
           end-perform
           close rows-file
           call static "rm_nbody_tree_node_size"
               returning RM-TREE-NODE-SIZE
           call static "rm_nbody_tree_node_align"
               returning RM-TREE-NODE-ALIGN
           if RM-TREE-NODE-ALIGN = 0 or RM-TREE-NODE-SIZE = 0
               add 1 to bad
           else
               if function mod(RM-TREE-NODE-SIZE,
                       RM-TREE-NODE-ALIGN) not = 0 add 1 to bad end-if
           end-if
           call static "rm_nbody_version" returning RM-VERSION-POINTER
           if RM-VERSION-POINTER = null
               add 1 to bad
           else
               set address of version-text to RM-VERSION-POINTER
               if version-text = low-values add 1 to bad end-if
           end-if
           if rows = 0 add 1 to bad end-if
           display "utility: " rows " rows, " bad " failures"
           if bad not = 0 move 1 to return-code end-if
           goback.
       check-row.
           unstring row-text delimited by x"09"
               into part(1) part(2) part(3) part(4)
                    part(5) part(6) part(7)
           end-unstring
           perform varying i from 1 by 1 until i > 3
               compute RM-A(i) = function numval(part(i + 1))
               compute RM-B(i) = function numval(part(i + 4))
           end-perform
           call static "rm_nbody_cross" using by reference
               RM-VECTOR-A RM-VECTOR-B RM-VECTOR-OUT RM-DETAIL
               returning RM-UTILITY-ST
           if RM-UTILITY-ST not = 0 add 1 to bad end-if
           compute want(1) = RM-A(2)*RM-B(3) - RM-A(3)*RM-B(2)
           compute want(2) = RM-A(3)*RM-B(1) - RM-A(1)*RM-B(3)
           compute want(3) = RM-A(1)*RM-B(2) - RM-A(2)*RM-B(1)
           perform varying i from 1 by 1 until i > 3
               compute diff = function abs(RM-OUT(i) - want(i))
               compute bound = 1.0E-12 *
                   function max(1, function abs(want(i)))
               if diff > bound add 1 to bad end-if
           end-perform
           add 1 to rows.
