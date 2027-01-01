# Method notes: close encounters (src/encounter.rs)

Common checks: each vector is finite (`InvalidInput`), scalars are finite and in the range named below. Relative position `dr = r2 - r1`, relative velocity `dv = v2 - v1`. Motion is straight and uniform (the linear model).

## closest_pair
Finds the pair of bodies with the smallest distance. Definition: the minimum over `i < j` of `|x_j - x_i|`. Steps: check at least two bodies and finite vectors; for each pair compare the squared distance `d.d`, keep the first smallest (a tie keeps the earlier pair); take one square root at the end. Result `(i, j, distance)`. `NoValue` if the distance is not finite.

## linear_closest_approach
Finds when and how near two bodies pass over the time `0 <= t <= dt`, with straight motion. Derivation: the distance squared `D(t) = |dr + t dv|^2 = |dr|^2 + 2 t dr.dv + t^2 w` with `w = dv.dv` is a parabola. For `w > 0` its minimum is at `t* = -dr.dv / w`. Restricted to `[0, dt]`, the minimum is at `t*` clamped to the ends, because a parabola with `w > 0` falls then rises. For `w = 0` the distance is constant and `t = 0` is returned. Steps: clamp `t`; if `t` is strictly inside `(0, dt)` the distance is `|dr x dv| / |dv|` (the identity `|dr|^2 - (dr.dv)^2 / w = |dr x dv|^2 / w`), otherwise the length of `dr + t dv`. Errors: `dt < 0` is `InvalidInput`; a nonfinite result is `NoValue`. Result `[t, distance]`.

## linear_collision_time
Finds the first time `t` in `[0, dt]` when the distance equals `radius_sum`, with straight motion. Derivation: `|dr + t dv|^2 = R^2` gives `a t^2 + 2 b t + c = 0` with `a = dv.dv`, `b = dr.dv`, `c = |dr|^2 - R^2`. The roots are `t = (-b +- sqrt(b^2 - a c)) / a`. The earlier root is `t = c / (-b + sqrt(b^2 - a c))` (multiply by the conjugate), which has no cancellation when `b < 0`. Steps: `c = (d - R)(d + R)` with `d = |dr|`; if `c <= 0` the bodies touch already, answer `Some(0)`; if `b >= 0` (moving apart) or `a = 0`, answer `None`; if `b^2 - a c < 0` answer `None`; else compute `t` and return it when `t <= dt`, otherwise `None`. Errors: negative `radius_sum` or `dt` is `InvalidInput`; a nonfinite `t` is `NoValue`.

## merge_pair
Merges two bodies into one that keeps mass and momentum. Derivation: with `mu = mu1 + mu2`, conservation of the mass parameter gives `mu`; conservation of `sum mu v` gives `v = (mu1 v1 + mu2 v2) / mu = v1 + w (v2 - v1)` with `w = mu2 / mu`; the same weights give the centre position `r = r1 + w (r2 - r1)`. Steps as written. Errors: negative masses `InvalidInput`; `mu` zero or not finite `NoValue`. Result `(mu, r, v)`.

## changeover_weight
The weight of a smooth switch between 0 and 1 over the distance range `0.1 r_crit` to `r_crit`. Derivation: let `y = (r - 0.1 r_crit) / (0.9 r_crit)`. Take the lowest-degree polynomial `p` with `p(0) = 0`, `p(1) = 1` and `p' = p'' = 0` at both ends. The conditions at 0 give `p = y^3 q(y)` with `q` of degree 2; `p(1) = 1`, `p'(1) = 0`, `p''(1) = 0` give `q = 10 - 15 y + 6 y^2`. So `p = y^3 (10 + y (6 y - 15))`. Steps: `y <= 0` gives 0, `y >= 1` gives 1, otherwise the polynomial. Errors: `r < 0` and `r_crit <= 0` are `InvalidInput`. The range `0.1` to `1` is the choice of this library; the work named for the changeover idea is see-also only and was not read.

## changeover_weight_derivative
The derivative of the weight with respect to `r`. Derivation: `p'(y) = 30 y^2 - 60 y^3 + 30 y^4 = 30 y^2 (1 - y)^2`, and `dy/dr = 1 / (0.9 r_crit)`. Steps: 0 outside `(0, 1)` for `y`; inside, the expression divided by `0.9 r_crit`. Same errors as `changeover_weight`.

## mutual_hill_radius
Defines the mutual Hill radius of two bodies around a central body: `R_H = ((mu1 + mu2) / (3 mu_c))^(1/3) (a1 + a2) / 2`. It is a definition of a length measure (the mean semi-major axis times the cube root of the mass ratio over three). Steps: check `a1, a2 > 0`, `mu1, mu2 >= 0`, `mu_c > 0`; the ratio, one cube root, one product. `NoValue` for a nonfinite result.

### First-order uncertainty at the changeover clamps

Outside the open ramp, the nominal weight is constant (0 or 1), and its radial derivative is constant 0. Both partial derivatives with respect to `r` and `r_crit` are therefore zero on those open branches. The `_u` and `_propagate` forms keep that zero gradient even if the input uncertainties reach a seam. A near-limit warning still reports this situation: a zero first-order standard deviation does not bound nonlinear variation of samples that cross the seam. Inside the ramp, the polynomial gradient is used. This follows by differentiating the piecewise formula above; no additional source was read.
