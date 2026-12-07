Recheck the existing SVERIF findings against the merged fixes and record reproducible evidence.
Read the repository plan, provenance rules, verification criteria, and current report first.
Run the focused verification tests and retry skipped oracle checks without changing protected implementation paths.
Update only the permitted verification files and run the declared gate with local temporary/cache folders.
Initial inventory: cgo test enabled; fresh replay covers eight functions; root exports still omit later functions. System Python lacks mpmath; retrying the supplied oracle interpreter and starting the full gate.
