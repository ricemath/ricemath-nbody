Implement the fixture replay through the Perl public API with exact status, detail, and bits.
Read the repository plan and existing replay protocols before writing the two test files.
Keep edits within the named Perl paths, plus this required worker record.
Run focused Perl checks and the configured gate; record replay counts and prove timing.
Existing merged replay files need logical-to-C status translation; the new regression test failed on the missing helper as expected. Added translation and explicit kind comparison; building the native reference and C library for focused replay.
