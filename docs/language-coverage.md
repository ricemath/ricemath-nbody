# Language coverage

Each language folder of this library should have each function of the C header, so that a user of any
language gets the same functions. When a language does not have a function, the reason is in the table
below. Functions that are not written yet are in `tools/language_gaps/LANGUAGE.txt`, one sorted list
for each language. A language with no gap has no file. Each list only becomes shorter.
`tools/check_language_functions.py` checks this page and the lists.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.
The command only takes lines away that the sources prove.

| language | function | reason |
| --- | --- | --- |
<<<<<<< HEAD
| ada | tree_node_align | The tree uses typed `Tree.Node_Array` storage; C opaque-node allocation geometry does not apply to the Ada record. |
| ada | tree_node_size | The tree uses typed `Tree.Node_Array` storage; C opaque-node allocation geometry does not apply to the Ada record. |
| excel | henon_units_hm86_propagate | The spreadsheet uncertainty contract returns one scalar value, standard deviation and note; this call returns three measured unit records and their gradients. |
| excel | henon_units_hm86_u | The spreadsheet uncertainty contract returns one scalar value, standard deviation and note; this call returns three measured unit records. |
| excel | tree_node_align | WebAssembly owns the opaque tree workspace; a worksheet has no addressable node allocation. |
| excel | tree_node_size | WebAssembly owns the opaque tree workspace; a worksheet has no addressable node allocation. |
| excel-xll | henon_units_hm86_propagate | The spreadsheet uncertainty contract returns one scalar value, standard deviation and note; this call returns three measured unit records and their gradients. |
| excel-xll | henon_units_hm86_u | The spreadsheet uncertainty contract returns one scalar value, standard deviation and note; this call returns three measured unit records. |
=======
| go | c99 | the name is HybridC99 |
| go | dll98 | the name is HybridDLL98 |
| go | tree_node_align | the tree cells are a Go slice of TreeNode[T] that the runtime allocates and aligns; the Go cell layout is not the C layout, so the C alignment value has no use for a Go caller |
| go | tree_node_size | the tree cells are a Go slice of TreeNode[T] that the caller makes with make; the Go cell size is not the C cell size, so the C size value has no use for a Go caller |
| perl | tree_node_align | the module makes the tree work memory inside the call, so a Perl caller never places cells and needs no alignment value |
>>>>>>> 3daba3a4e5ebaff102583270345c6ba432d90841
