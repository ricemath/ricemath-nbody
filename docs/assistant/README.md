# Assistant catalog

`functions.json` describes the 44 plain functions exported by `pyrmathnbody`.
The `_f32` variants are listed as forms. `questions.tsv` exercises all groups and all base functions.
The facts come from [the function pages](../pages/functions.md), [the Python API](../python.md),
[the method notes](../methods/), `spec/`, and the function register in `docs/bibliography/`.
`definition` and `derivation` retain that register's distinction. The `yoshida6`
constants cite its `yoshida1990` work key; the register marks that citation as `read: none`
with a missing locator. The catalog does not claim that the paper was read.

Units use any consistent length `L` and time `T`. Mass inputs are gravitational parameters
`mu = G m`. Totals described as multiplied by `G` must be divided by `G` to obtain ordinary
mass-based units. Vector helpers accept arbitrary input units `U`, `V` and scalar unit `S`;
a product's unit is the product of its input units. `1` means a pure number, including indices
and step counts. The correction pair has units `(L, L/T)`.

Returned tuples and lists are JSON arrays, in the order described by `outputs`. For functions
that return `None` and update caller arrays, the example result is an object of those updated
output arrays. Work arrays that do not answer the question are described under inputs.
The checker copies arguments before a call, so repeat checks do not advance an orbit again.

After editing descriptions or example inputs, run:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathnbody --write
PYTHONPATH=python python3 tools/check_assistant.py pyrmathnbody --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathnbody
```

The C library must be built; `RICEMATH_NBODY_LIB` may name its full path as in the Python gate.
The write command executes examples and copies the catalog to `python/pyrmathnbody/assistant.json`.
Maturin includes that package file in the wheel. JSON uses one entry per line to keep both
copies small in the repository. Change descriptions and aliases when search misses a target.

`tests/assistant.mjs` checks missing entries, search ranking, repeated examples and package
resources, including examples through the installed compiled backend. It uses Python's
`importlib.resources.files("pyrmathnbody")` to open the wheel resource. Run it with
`RICEMATH_NBODY_ASSISTANT_PYTHON` naming the installed wheel's Python interpreter.
