p = 'src/batch.rs'
s = open(p).read()
items = [
    ("changeover_weight", "`r` and `r_crit` use one length unit `L`; each weight has no unit.", "`r` finite and nonnegative, `r_crit` finite and positive"),
    ("changeover_weight_derivative", "`r` and `r_crit` use one length unit `L`; each slope is in `1/L`.", "`r` finite and nonnegative, `r_crit` finite and positive"),
    ("pair_semi_major_axis", "`mu_pair` in `L^3/t^2`; `dr` in `L`; `dv` in `L/t`; each result is in `L`.", "`mu_pair` finite and positive, `dr` finite and nonzero, `dv` finite"),
]
for n, u, d in items:
    m = "/// [`" + n + "`] is the scalar function.\n"
    add = ("///\n/// # Units\n///\n/// " + u + "\n///\n/// # Domain\n///\n/// Each lane follows the scalar function: " + d
           + ".\n///\n/// # Float types\n///\n/// The contract is the same for `f32` and `f64`. Each lane has the bits of the scalar function.\n")
    s = s.replace(m, m + add)
open(p, 'w').write(s)
