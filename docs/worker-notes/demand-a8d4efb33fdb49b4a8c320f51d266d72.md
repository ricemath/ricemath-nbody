# Worker notes: NBODY-CPAN-PUBLISH-WORKFLOW

- Plan: add .github/workflows/cpan.yml (test + tag-gated publish), docs/perl.md Install section, README.md language line, a repo-only check in perl/t/00-dist.t.
- 00-dist.t requires every on-disk file under perl/ to be in perl/MANIFEST, so new perl files must be listed there.
- Run perl tests and tools/gate.sh at the end.
- Started editing next.
- Done: cpan.yml written; docs/perl.md Install rewritten; README Perl line; 00-dist.t cpan.yml checks added.
- prove 00-dist.t passes. perlcritic clean on 00-dist.t. 20-docs.t fails on examples: FFI::Platypus::Buffer is missing here (environment), not from my edits.
- perltidy diff not run (pipe refused). Running tools/gate.sh next.
