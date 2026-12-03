Implement the fixture replay through the Perl public API with exact status, detail, and bits.
Read the repository plan and existing replay protocols before writing the two test files.
Keep edits within the named Perl paths, plus this required worker record.
Run focused Perl checks and the configured gate; record replay counts and prove timing.
Existing merged replay files need logical-to-C status translation; the new regression test failed on the missing helper as expected. Added translation and explicit kind comparison; building the native reference and C library for focused replay.
- 2026-12-03T17:32:49Z launcher: no commit for 61 s; 154 s elapsed. Files changed so far: docs/worker-notes/demand-c45fd3f55ec648ef927c15d02ffa322e.md, perl/t/10-replay.t, perl/t/lib/Replay.pm, python/ricemath_nbody/__init__.pyi, python/ricemath_nbody/_functions.py, python/tests/test_replay.py.
The first formatting command lacked PERL5LIB and produced empty output; restored the files from the initial checkout revision and reapplied the changes. Native generation produced 8265 replay rows; focused replay and Perl lint are now running with the configured Perl environment.
