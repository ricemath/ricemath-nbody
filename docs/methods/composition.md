# Method notes: composition methods (src/composition.rs)

All six functions call one private routine that checks the inputs (`InvalidInput`), returns early when `dt = 0` or `steps = 0`, and then for each step does: a drift by `w_1 dt / 2`; for each weight `w_k`: recompute the acceleration, kick by `w_k dt`, then drift by `(w_k + w_{k+1}) dt / 2` (the last drift is `w_n dt / 2`). Adjacent half drifts of the symmetric product `S(w_1 h) ... S(w_n h)` of kick-drift-kick steps are merged.

Order rule. Let `S(h)` be a symmetric method of even order `p` with error `c h^(p+1)`. The product `S(w_1 h) S(w_0 h) S(w_1 h)` has leading error `(2 w_1^(p+1) + w_0^(p+1)) c h^(p+1)` and sum of weights `2 w_1 + w_0`. Setting `2 w_1 + w_0 = 1` and `2 w_1^(p+1) + w_0^(p+1) = 0` gives `w_1 = 1 / (2 - 2^(1/(p+1)))`, `w_0 = -2^(1/(p+1)) w_1`; the product is symmetric and has order `p + 2`. The constants of the code are these values rounded once from a 60 digit computation.

## yoshida4
The triple jump with `p = 2`: `w_1 = 1 / (2 - 2^(1/3)) = 1.3512...`, `w_0 = -2^(1/3) w_1 = -1.7024...`. Weights in the code: `[w_1, w_0, w_1]`. Order 4.

## triple_jump6
The triple jump applied to the weights of `yoshida4` with `p = 4`: `v_1 = 1 / (2 - 2^(1/5))`, `v_0 = -2^(1/5) v_1`; the nine weights are `v_1 * (w_1, w_0, w_1)`, `v_0 * (w_1, w_0, w_1)`, `v_1 * (w_1, w_0, w_1)`. Order 6.

## triple_jump8
The triple jump applied again with `p = 6` to the weights of `triple_jump6` (27 weights): `u_1 = 1 / (2 - 2^(1/7))`, `u_0 = -2^(1/7) u_1`. Order 8.

## suzuki4
The fractal composition with five stages: `p = 1 / (4 - 4^(1/3))` for four stages and `q = 1 - 4 p` for the middle one: weights `[p, p, q, p, p]`. Derivation: for even order `p0 = 2` the conditions `4 s + q = 1` and `4 s^(p0+1) + q^(p0+1) = 0` give `s = 1 / (4 - 4^(1/3))`. Order 4.

## suzuki6
The same fractal with `p0 = 4` applied to `suzuki4`: `t = 1 / (4 - 4^(1/5))`, `t_mid = 1 - 4 t`. The 25 weights are the products of `(t, t, t_mid, t, t)` with the five weights of `suzuki4`; they take four distinct values `A = t s`, `B = t q`, `C = t_mid s`, `D = t_mid q` in the order given in the code. Order 6.

## yoshida6
Seven stages with the weights `w_3, w_2, w_1, w_0, w_1, w_2, w_3`, where the digits of `w_1, w_2, w_3` are the values of solution A of the paper, kept as printed, and `w_0 = 1 - 2 (w_1 + w_2 + w_3)`. The order conditions hold to about 1e-14. The digits are not derived here (they come from solving order conditions that this note does not write out) and nobody on the project read the paper, so the function stays in the gap list.
