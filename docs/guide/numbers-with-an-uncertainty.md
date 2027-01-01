# Numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-nbody/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-nbody/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-nbody/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-nbody/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-nbody/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-nbody/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-nbody/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-nbody/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-nbody/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-nbody/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-nbody/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-nbody/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-nbody/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-nbody/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-nbody/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-nbody/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-nbody/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-nbody/blob/main/cobol/README.md)

You can use every function of this library with plain numbers. This page is for the case where you also know how far each input can be wrong, and you want the same for the result.

## When to use it

Use it when an input comes from a measurement, for example an orbit size known to 1%. The call then gives the result and its `std_dev`, the standard deviation of the result. Without it you must guess how much a wrong input changes the result.

`std_dev` is one standard deviation of a measured input. It has the unit of the input. For a temperature it is a difference. A `std_dev` of 0 means that the input is exact. If all inputs are exact, the `std_dev` of the result is 0.

The functions are `changeover_weight`, `changeover_weight_derivative`, `mutual_hill_radius`, `hill_radius` and `henon_units_hm86`. Rust also provides the fixed-field forms listed below. Other functions take plain numbers or have a reason in the number-forms index.

## Without uncertainty nothing changes

The plain call stays as it is: same name, same arguments, same types, same error messages and the same result bits. It is no slower. There is no new argument and nothing more to install. If you never use an uncertain number, you can ignore this page.

## How to add an uncertainty

Give one measured number (value, `std_dev`) for each input, in the order of the plain function. The value of the result has the same bits as the plain result. The `std_dev` of the result follows the first-order formula, with the partial derivatives `g[i]` of the result, the standard deviations `u[i]` and a correlation matrix `r`:

variance = sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`

Without a correlation matrix, `r` is the identity: the inputs are independent. The method is first order: it uses the slope at the nominal point. If the slope changes much within 1 `std_dev` of an input, the `std_dev` of the result is only an estimate.

The examples below use `hill_radius` with `a = 1.0 +/- 0.01`, `e = 0.1 +/- 0.01`, `mu_body = 0.001` and `mu_central = 1.0` (the last two exact). In each language the plain call comes first.

The `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` types are shared by the ricemath libraries: they come from `ricemath-core` (`ricemath_core::measured`), so a measured value goes from one library into another with no conversion. This is a Rust API change for release 0.2.0; `UncertainError` stays in this library.

### Rust

```rust
use ricemath_nbody::hill_radius;
use ricemath_nbody::timescales::hill_radius_u;
use ricemath_nbody::uncertain::Measured;
use std::io::Write as _;
let mut out = std::io::stdout();
// Plain call.
let plain = hill_radius(1.0_f64, 0.1, 1e-3, 1.0)?;
// Uncertain call: one Measured (value, std_dev) for each input, in the same order.
let measured = hill_radius_u(
    Measured::new(1.0, 0.01)?,
    Measured::new(0.1, 0.01)?,
    Measured::exact(1e-3),
    Measured::exact(1.0),
)?;
writeln!(out, "{plain}")?;
writeln!(out, "{} {}", measured.value, measured.std_dev)?;
```

<!-- example: plain-and-uncertain -->
```text
0.06240251469155712
0.06240251469155712 0.0009328221913913372
```

### Python

```py
import pyrmathnbody as nb

nb.hill_radius(1.0, 0.1, 1e-3, 1.0)  # plain call
nb.hill_radius(U(1.0, 0.01), U(0.1, 0.01), 1e-3, 1.0)  # U(value, std_dev): uncertain call
```

### R

```r
nbody_hill_radius(1, 0.1, 1e-3, 1)                       # plain call
nbody_hill_radius(u(1, 0.01), u(0.1, 0.01), 1e-3, 1)     # uncertain call, u(value, std_dev)
```

### JavaScript

The inputs count as independent. A plain number is an exact input.

```js
const plain = m.f64.hillRadius(1, 0.1, 0.001, 1);
const measured = m.f64.hillRadius({ value: 1, stdDev: 0.01 }, { value: 0.1, stdDev: 0.01 }, 0.001, 1);
console.log(measured.value, measured.stdDev);
```

### Perl

The inputs count as independent. A plain number is an exact input.

```perl
my $plain    = hill_radius( 1, 0.1, 0.001, 1 );
my $measured = hill_radius( { value => 1, std_dev => 0.01 }, { value => 0.1, std_dev => 0.01 }, 0.001, 1 );
printf "%.6g %.6g\n", $measured->{value}, $measured->{std_dev};
```

### MATLAB and Octave

The inputs count as independent. A plain number is an exact input.

```matlab
plain = ricemath.nbody.hill_radius(1, 0.1, 0.001, 1);
measured = ricemath.nbody.hill_radius(struct('value', 1, 'std_dev', 0.01), struct('value', 0.1, 'std_dev', 0.01), 0.001, 1);
fprintf('%.6g %.6g\n', measured.value, measured.std_dev);
```

### Java

```java
double plain = NBody.hillRadius(1.0, 0.1, 1e-3, 1.0);
Uncertain u = NBody.hillRadius(new Measured(1.0, 0.01), new Measured(0.1, 0.01),
    Measured.exact(1e-3), Measured.exact(1.0));
System.out.println(u.value() + " +/- " + u.stdDev());
```

### C# and .NET

```csharp
double plain = NBody.HillRadius(1.0, 0.1, 1e-3, 1.0);
MeasuredResult u = NBody.HillRadius(new Measured(1.0, 0.01), new Measured(0.1, 0.01),
    Measured.Exact(1e-3), Measured.Exact(1.0));
Console.WriteLine($"{u.Value} +/- {u.StdDev}");
```

`u.Warnings` holds the near_limit warnings, and `u.IsAvailable` tests an output that is unavailable.

### Go

In Go the uncertain function ends with `U`.

```go
plain, err := nbody.HillRadius(1.0, 0.1, 1e-3, 1.0)
u, err := nbody.HillRadiusU(nbody.Measured[float64]{Value: 1.0, StdDev: 0.01},
	nbody.Measured[float64]{Value: 0.1, StdDev: 0.01}, nbody.Exact(1e-3), nbody.Exact(1.0))
```

### Ada

```ada
Plain : constant E.Result := E.Changeover_Weight (0.5, 1.0);
Meas  : constant E.Result_U := E.Changeover_Weight ((0.5, 0.01), (1.0, 0.02));
```

### Fortran

```fortran
call rm_hill_radius(1.0d0, 0.2d0, 0.0003d0, 1.3d0, radius, status)
call rm_hill_radius(measured(1.0d0, 0.01d0), measured(0.2d0, 0.02d0), &
                    measured(0.0003d0, 1.0d-5), measured(1.3d0, 0.03d0), out, status)
```

### Excel

```excel
=NBODY.HILL_RADIUS(1,0.2,0.0003,1.3)
=NBODY.HILL_RADIUS_U(1,0.2,0.0003,1.3,0.01,0.02,0.00001,0.03)
```

### COBOL and C

The uncertain calls have names with the ending `-U` in COBOL and are in the header `ricemath_nbody_uncertain.h` in C. The plain header does not change.

## How a warning looks

A warning is not a failure. When the nominal value plus or minus 2 standard deviations of an input leaves its range, you get the full result and a `near_limit` warning that names the input. A nominal value outside the range is an error, as in the plain call.

In Rust the warning is a field of the result. Here `e = 0.99` is within 2 standard deviations of its limit 1:

<!-- example: warning -->
```text
0.0006933612743506353 +/- 0.0006933612743506347 (warning: near_limit: e)
```

In Python it is a `NearLimitWarning`, in R a warning of class `nbody_near_limit`, in Perl text in `warnings` and a `carp`, in MATLAB the identifier `ricemath:nbody:near_limit`, in Java `u.warnings()`, in Fortran and COBOL a note, and in Excel the note cell with the text `near_limit: e`.

## Near a corner

A corner is a place where the formula changes, such as the edge of a switch. When the nominal point is within 2 standard deviations of it, the call gives the result with the `near_limit` warning. It uses the slope of the side that gives the larger `std_dev`, and the step of the value across the corner is added. Near a corner you get the larger `+/-`.

## An output that is unavailable

If the step of the value across a corner is large, no `+/-` is right. That output is unavailable, with the reason; the other outputs are normal. A function with one output then gives an error. What to do: move the nominal value away from the corner, or reduce the `std_dev` of the input that decides the branch.

A `std_dev` that is negative, infinite or NaN is an error that names `std_dev`.

## Linked inputs

If two inputs are linked (for example both come from one instrument), give the correlation matrix. The `_propagate` form of each function takes arrays of values and standard deviations and an optional correlation matrix, and also gives the gradient. In JavaScript, Perl and MATLAB the inputs count as independent: use the gradient with your own correlation matrix.

---
---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-nbody/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Fixed-field Rust forms

These forms accept independent measured components and return marginal standard deviations.
Use caller Monte Carlo for a state whose correlations must be retained across calls.
`linear_collision_time_u` returns `None` when the nominal paths do not collide.
The arrays from `merge_pair_u` hold mass, position xyz, velocity xyz; those from
`kepler_drift_u` hold position xyz, velocity xyz. Closest approach holds time, distance.

Precision: the nominal value keeps the plain bits. The vector forms and invariant sums and means use analytic derivatives; the other forms use
checked central differences in f64 and round once to the result type.
An undefined slope gives an error, including circular-orbit eccentricity with uncertain
components. See [the method](../methods/uncertain-rest.md) for step widths and limitations,
and [the vector derivatives](../methods/uncertain-rest-3.md) for the analytic forms.

| Rust form | Plain function | Units |
|---|---|---|
| `encounter::linear_closest_approach_u` | `linear_closest_approach` | Same units as each plain output field |
| `encounter::linear_collision_time_u` | `linear_collision_time` | Same units as each plain output field |
| `encounter::merge_pair_u` | `merge_pair` | Same units as each plain output field |
| `jacobi::kepler_drift_u` | `kepler_drift` | Same units as each plain output field |
| `timescales::pair_semi_major_axis_u` | `pair_semi_major_axis` | Same units as each plain output field |
| `timescales::pair_eccentricity_u` | `pair_eccentricity` | Same units as each plain output field |
| `vector::scale_u` | `scale` | Same units as each plain output field |
| `vector::add_u` | `add` | Same units as each plain output field |
| `vector::sub_u` | `sub` | Same units as each plain output field |
| `vector::dot_u` | `dot` | Same units as each plain output field |
| `vector::cross_u` | `cross` | Same units as each plain output field |
| `vector::norm_u` | `norm` | Same units as each plain output field |
| `invariants::momentum_u` | `momentum` | Marginal standard deviations; units follow `momentum` |
| `invariants::angular_momentum_u` | `angular_momentum` | Marginal standard deviations; units follow `angular_momentum` |
| `invariants::center_of_mass_u` | `center_of_mass` | Marginal standard deviations; units follow `center_of_mass` |
| `invariants::moment_of_inertia_u` | `moment_of_inertia` | Marginal standard deviations; units follow `moment_of_inertia` |
| `invariants::moment_of_inertia_rate_u` | `moment_of_inertia_rate` | Marginal standard deviations; units follow `moment_of_inertia_rate` |

The invariant forms take caller-owned work slices for the nominal masses, positions and
velocities. Work lengths must match the corresponding measured input lengths. They return
marginal errors for independent inputs; do not reuse them as independent state errors.
See [the invariant derivation](../methods/invariants.md#independent-uncertainty-forms).
