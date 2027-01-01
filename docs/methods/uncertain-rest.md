# Independent uncertainty for fixed fields

Each form uses the shared `Measured<T>` and `Uncertain<T>` types. Its nominal value is
obtained by calling the plain function in `T`, without recomputing it from the slope samples.
The standard deviation of output j is `sqrt(sum_i (partial f_j / partial x_i * s_i)^2)`.
All input components are independent. Output correlations are not returned; do not use
these marginal errors as independent inputs to a later state evolution. Use caller Monte
Carlo trajectories when correlations must survive several steps.

Precision: slopes use f64. Central differences at widths h and h/2 are Richardson combined;
second-order left and right estimates must agree with each other and with the narrower
central estimate within the stated rounding and curvature allowances. Up to eight widths
are tried, starting at `max(abs(x), s)/1000` and shrinking by four. At a domain boundary,
a consistent one-sided estimate is allowed. A failed or nonfinite slope gives an unavailable
error; an exact input is not varied. These checks are local numerical checks, not a proof
of differentiability for arbitrary functions. A two-standard-deviation domain probe adds
a near-limit warning. The standard deviation rounds once to T and overflow is an error.

No outside source text was read: the independent first-order rule and the central-difference
method are supplied by the task. Each plain method retains its own provenance and errors.

## linear_closest_approach_u

Wraps `encounter::linear_closest_approach`. Outputs are time then distance. Input and output units and the nominal domain are those of the plain function.
The closure rebuilds every scalar and vector component in argument order and samples the plain f64 function. The marginal standard deviations follow the rule above.

## linear_collision_time_u

Wraps `encounter::linear_collision_time`. Outputs are the contact time, or None when the nominal call reports no contact. Input and output units and the nominal domain are those of the plain function.
The closure rebuilds every scalar and vector component in argument order and samples the plain f64 function. The marginal standard deviations follow the rule above.

## merge_pair_u

Wraps `encounter::merge_pair`. Outputs are mass parameter, position xyz, velocity xyz. Input and output units and the nominal domain are those of the plain function.
The closure rebuilds every scalar and vector component in argument order and samples the plain f64 function. The marginal standard deviations follow the rule above.

## kepler_drift_u

Wraps `jacobi::kepler_drift`. Outputs are position xyz then velocity xyz. Input and output units and the nominal domain are those of the plain function.
The closure rebuilds every scalar and vector component in argument order and samples the plain f64 function. The marginal standard deviations follow the rule above.

## pair_semi_major_axis_u

Wraps `timescales::pair_semi_major_axis`. Outputs are semi-major axis. Input and output units and the nominal domain are those of the plain function.
The closure rebuilds every scalar and vector component in argument order and samples the plain f64 function. The marginal standard deviations follow the rule above.

## pair_eccentricity_u

Wraps `timescales::pair_eccentricity`. Outputs are eccentricity. Input and output units and the nominal domain are those of the plain function.
The closure rebuilds every scalar and vector component in argument order and samples the plain f64 function. The marginal standard deviations follow the rule above.

## scale_u

Wraps `vector::scale`. Outputs are vector xyz. Input and output units and the nominal domain are those of the plain function.
The exact partial derivatives are `a_i` in the scalar and `k` in component i. The result is `hypot(a_i s_k, k s_i)`.
