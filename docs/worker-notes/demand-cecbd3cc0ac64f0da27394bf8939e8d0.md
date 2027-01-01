I will repair the retained Python type-check findings in the independent verification helpers.
I will preserve the existing numerical methods and generated reference values.
I will run focused lint, generator checks and the relevant Rust tests; the factory runs the whole gate.
Reproduced all 23 reported pyright errors before editing. The first qualified annotations exposed mpmath export aliases; checking direct public type imports next.
