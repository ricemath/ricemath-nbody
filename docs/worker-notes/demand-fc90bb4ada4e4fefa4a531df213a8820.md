# Deconflict X12 branch with dev-001

- Task: resolve the one conflict in docs/expansion/x12-hybrid-encounter-switching-i.md.
- Plan: read both sides, keep the intent of both, remove all markers. No commit (the launcher commits).
- Why: the merge of origin/dev-001 stopped on this file only.
- Done: kept both sections (Ada and Perl, then Go), removed markers; Go hybrid tests pass. Stopping.
