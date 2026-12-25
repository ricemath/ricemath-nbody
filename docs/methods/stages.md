# Method notes: kick and drift stages (src/stages.rs)

The two stages are the exact flows of the two parts of the split Hamiltonian `H = T(v) + V(x)`. With `x' = v` (the part `T`) the velocity is constant, so the exact flow over a time `h` is `x(h) = x(0) + h v`. With `v' = a(x)` (the part `V`) the position is constant, so the exact flow is `v(h) = v(0) + h a`. Each flow is a definition of the stage; both are written for every body and every axis.

## kick
Calculates `v <- v + h a` for each body and each of the three parts. Equation: `v_i = v_i + h a_i`. Units: `h` in time, `a` in length per time squared, `v` in length per time. Steps: one product and one sum for each part, in the order of the slices; the two slices are zipped, so a shorter slice ends the loop. No check, no error. Range: any values.

## drift
Calculates `x <- x + h v` for each body and each part. Equation: `x_i = x_i + h v_i`. Units: `h` in time, `v` in length per time. Steps as for `kick`. No check, no error.
