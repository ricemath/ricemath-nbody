# The register of sources and methods

Every public function of the checked modules shows where its method comes from and how it works inside.
The statement must be true, so a gap stays visible until it is closed.

Files:

- `works.toml`: one table for each work, named `[first-author-and-year]`, for example `[yoshida1990]`.
  Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`;
  when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`;
  `checked` = where the publication data were checked and the date, or `"no"`.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]` (`["Type::*"]` covers
  the plain accessors of a type). Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`; `refs` = a list
  of `{ work, locator, read, via, role }`; `note`.
  - `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`.
  - `role` is `formula`, `algorithm`, `constants`, `range` or `see-also`.
  - `kind` is `published`, `textbook`, `derived` (this repository derives it), `definition`, `algorithm`,
    `constants` or `same-as` (a bulk, `_u`, `_into` or typed form; `of` = the plain function; no refs).
- `docs/methods/<module>.md`: one section for each function that is not same-as: what it calculates, the
  equation with symbols and units, the steps that the code does, the valid range and errors, and the
  derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt` holds the names at the start; the gap list may only get shorter.

A function is complete when it is `definition` or `derived` (the definition or a full derivation from stated
starting equations is in its section), or another kind with one ref that has a locator and `read` direct or
via, or same-as a complete function. Fitted coefficients cannot be derived. A work that nobody read has
`read = "none"` and `locator = "missing"`.

Generated files (do not edit by hand): `works.bib`, `docs/pages/bibliography.md`, the `# References` part of
each function's rustdoc, the `Sources` line of each function in `docs/pages/functions.md` and the `Sources`
line of `README.md`. Run `python3 -I tools/bibliography.py --write` to make them and `--check` to test them.
