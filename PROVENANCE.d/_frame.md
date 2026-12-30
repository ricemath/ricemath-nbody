# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| Microsoft Excel C API reference (public documentation on Microsoft Learn) | public reference | interoperability facts only; no text copied | not read in this row (offline) | used for interoperability facts only; no documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. |
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64 vector forms) and the float model of the stated operations (float32 and float64 scalars) |
| scipy (`scipy.integrate.solve_ivp`) | 1.18.1 | BSD-3-Clause | documentation | route X values of the integrators; source not read |
| Yoshida, H., Construction of higher order symplectic integrators (1990) | as published | paper (cite, no text copied) | text | the triple-jump construction; not read for the seed (`read: none`); the weights are computed from their closed form and the order is checked by the generator |
| Rein, H. and Spiegel, D. S., IAS15 (2015) | as published | paper (cite, no text copied) | text | named by the plan row ASTRO-4; not read; its method is not in release 0.1 |
<!-- parts -->

The oracle packages live in a separate Python environment (owner approval 2026-11-30). The seed session
CALLED mpmath, numpy and scipy for values only; it did not READ their source to write the Rust code. The
Rust code is written new from the mathematical relations (the Newtonian pair force with Plummer
softening and its potential, the kick and drift flows of the split Hamiltonian, the triple-jump
composition `w1 = 1 / (2 - 2^(1/(p+1)))`, `w0 = -2^(1/(p+1)) w1`, the conserved quantities, the
definition of Jacobi coordinates). No upstream code is ported.

REBOUND (GPL-3.0, the plan's note): its code, tests and documentation code were not read and may not be
read (`AGENTS.md`). No code of another N-body package was read or copied, and no such package was
installed where the fixtures were made. There is no independent N-body package among the validation
routes of the seed.

Do not read (owner rule, see `AGENTS.md`): REBOUND, Numerical Recipes (any edition, also its code), GSL and
any other GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of an N-body package while writing this repository. Nothing was downloaded.

Owner decision of 2026-12-25 about sources: use only public academic papers, government publications and open
source works whose licence fits MIT OR Apache-2.0. A paid standard (ISO, IEC, ASTM and others), a draft or a
copy of one, and code with a conflicting licence are not read or used. The register of works and functions is in
`docs/bibliography/`; the formula is published in the cited work, and this repository does not copy its text,
tables or figures. No function of the checked modules names a paid standard as its only source, so no gap
carries the reason "only a paid standard; closed by the owner's decision of 2026-12-25".
