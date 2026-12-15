# Worker notes: NBODY-CPAN-PUBLISH-WORKFLOW

- Plan: add .github/workflows/cpan.yml (test + tag-gated publish), docs/perl.md Install section, README.md language line, a repo-only check in perl/t/00-dist.t.
- 00-dist.t requires every on-disk file under perl/ to be in perl/MANIFEST, so new perl files must be listed there.
- Run perl tests and tools/gate.sh at the end.
- Started editing next.
