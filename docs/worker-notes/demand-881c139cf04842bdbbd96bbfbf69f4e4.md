I will resolve the two Go merge conflicts while preserving both sides' documentation and examples.
I will inspect the project plan, provenance rules, and conflict contents before editing.
I will run focused Go tests and the repository gate, then leave the resolved tree for the launcher.
Git metadata will remain unchanged because the launcher owns the merge commit.
The focused test failed on the conflict marker as expected; resolved both files by preserving the expanded page and cgo notes, restoring the License heading, and combining section-order coverage.
All Go tests passed (2.020 s). The gate rejected inserting a heading inside the required footer; moved License above the intact footer and retained the base license links. A first retry from the repository root failed because the Go module is in go/, then passed from that directory.
The footer correction passes the user-page check; Go formatting and whitespace checks pass. The gate has also passed fixtures, specs, Rust formatting/clippy, and C lint; validation is continuing.
