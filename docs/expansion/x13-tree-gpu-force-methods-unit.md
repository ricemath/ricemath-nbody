# X13: tree force methods, GPU force methods and unit types

## Search result (2026-12-15)

`PLAN.md` (the "Later, not in 0.1" list) names "tree or GPU force methods for large `n`, units".
`src/` was searched by name and by behaviour. It holds no tree, no multipole method, no GPU or tiled
force kernel and no unit type. The one force field is the direct pair sum in `src/gravity.rs`. No
recorded decision drops tree methods or units. The repository holds no ADR file.
`docs/sverif/expansion.md` candidates 12 (tree) and 13 (units) list both as later siblings.

| Item of the task | State |
|---|---|
| Tree force methods | To build (Barnes-Hut, two fast multipole methods) |
| GPU force methods | Left out (kernel on a GPU); tiled all-pairs on the CPU: to build; direct pair sum: already present |
| Unit types | To build (N-body units and conversion with a caller-given `G`); constant tables and typed quantities: left out |

## Already present

| Item | File and symbol | Note |
|---|---|---|
| Direct all-pairs acceleration | `src/gravity.rs`, `accelerations` | `n (n - 1) / 2` pairs, Plummer softening, not tiled |
| Direct all-pairs energy | `src/gravity.rs`, `energy` | `G` times the energy |

The unit rule is design point N2 of `PLAN.md`: the crate is unit-neutral and takes `mu = G m`. That is
a convention, not a unit type. The `simd` kernels (`src/simd/mod.rs`, `weights` and `pair`) serve the
batch functions, not the force sum.

## Built

`src/tree.rs`, public path `ricemath_nbody::tree`; tests `tests/gravity_tree_bh86.rs`; reference `tools/oracle/gen_tree.py` (mpmath direct sum).

```rust
pub struct TreeNode<T> { /* private; TreeNode::EMPTY makes the work slice */ }
pub struct TreeWork<'a, T> { pub nodes: &'a mut [TreeNode<T>], pub order: &'a mut [usize] }

pub fn accelerations_tree_bh86<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    softening: T,
    theta: T,
    work: TreeWork<'_, T>,
    acc: &mut [[T; 3]],
) -> Result<(), Error>;
```

`accelerations_tree_bh86`: Barnes and Hut 1986, Nature 324:446; read: none; locator missing. It is
written from the textbook opening rule (owner answer).

## To build

Common conventions for all items below:

* Float type: generic `T: Float` (`f32` and `f64`, design point N1).
* `no_std`, no allocation: the caller gives the work memory and the output slices. All roots go through
  the `Float` trait (`libm`). No dependency except `libm`. No `unsafe`.
* Error type: `crate::Error` (`InvalidInput`, `NoValue`, design point N3), inputs checked in argument order.
* Fixtures: a new generator `tools/oracle/gen_<module>.py` writes `tests/data/<module>.tsv`, as
  `tools/oracle/gen_hybrid.py` does for `tests/data/hybrid.tsv`. No value is typed by hand. The reference
  of a force method is the direct pair sum in mpmath. A spec goes in `spec/`.
* Citations: no paper below was read (offline). Each is `read: none`, locator `missing`. A row adds the
  paper to `PROVENANCE.md` and reads it before it writes the method. No N-body package code is read.

### Tree force methods (module `tree`, `src/tree.rs`)

The node count is not `n`, so design point N4 (work slices of length `n`) does not cover the node slice.
`HybridWork` in `src/hybrid.rs` is the precedent for a struct of caller work slices.

```rust
pub struct TreeNode<T> { /* cell centre, half width, mu, centre of mass, child and body indices */ }
pub struct TreeWork<'a, T> { pub nodes: &'a mut [TreeNode<T>], pub order: &'a mut [usize] }

/// Salmon-Warren: the cell is opened by a bound on the absolute force error `tolerance`.
pub fn accelerations_tree_sw94<T: Float>(mu: &[T], pos: &[[T; 3]], softening: T, tolerance: T,
    work: TreeWork<'_, T>, acc: &mut [[T; 3]]) -> Result<(), Error>;
```

`accelerations_tree_bh86` is built (see "Built"). A node slice that is too small is `InvalidInput { name: "nodes", .. }`. `theta` and `tolerance` are finite;
the row states their ranges from the paper. Coincident bodies need a depth limit.

| Function | Published source |
|---|---|
| `accelerations_tree_sw94` | J. K. Salmon and M. S. Warren, error analysis of treecodes ("Skeletons from the treecode closet", 1994) |

The two differ in the opening rule: Barnes-Hut has no error bound.

### Fast multipole methods (module `fmm`, `src/fmm.rs`)

The two published methods differ in the expansion basis, the traversal and momentum conservation, so both
are listed. Each is a large row (more than one function row) after the tree build.

```rust
pub struct FmmWork<'a, T> {
    pub tree: TreeWork<'a, T>,
    pub multipole: &'a mut [T],
    pub local: &'a mut [T],
}

/// Spherical-harmonic expansions of order `order`, cell interaction lists.
pub fn accelerations_fmm_cgr99<T: Float>(mu: &[T], pos: &[[T; 3]], softening: T, order: u8,
    work: FmmWork<'_, T>, acc: &mut [[T; 3]]) -> Result<(), Error>;

/// Cartesian Taylor expansions, dual-tree walk, mutual (momentum-conserving) cell interactions.
pub fn accelerations_fmm_d02<T: Float>(mu: &[T], pos: &[[T; 3]], softening: T, theta: T,
    work: FmmWork<'_, T>, acc: &mut [[T; 3]]) -> Result<(), Error>;
```

| Function | Published source |
|---|---|
| `accelerations_fmm_cgr99` | H. Cheng, L. Greengard and V. Rokhlin, a fast adaptive multipole algorithm in three dimensions (1999); the method starts with Greengard and Rokhlin (1987) |
| `accelerations_fmm_d02` | W. Dehnen, a hierarchical O(N) force calculation algorithm (2002) |

The harmonic expansion holds for the unsoftened `1/r` kernel. The `cgr99` row must decide from the paper
how softening applies (for example, only `softening = 0` for far cells).

### Tiled all-pairs on the CPU (module `gravity_tiled`, `src/gravity_tiled.rs`)

```rust
/// The pair sum in blocks of `tile` bodies, each body summed over all sources.
pub fn accelerations_tiled_nhp07<T: Float>(mu: &[T], pos: &[[T; 3]], softening: T, tile: usize,
    acc: &mut [[T; 3]]) -> Result<(), Error>;
```

Source: L. Nyland, M. Harris and J. Prins, "Fast N-Body Simulation with CUDA", GPU Gems 3 (2007). Only the
tile scheme is used; no code from the book or its samples is copied. The sum order differs from
`accelerations`, so the bits differ: the row states its own order and tolerance. Its gain on a CPU is not
measured; the row measures it. A tile of 0 is `InvalidInput`.

### Unit types (module `units`, `src/units.rs`)

N-body (Henon) units: `G = 1`, total mass 1, total energy `-1/4`.

```rust
/// The physical size of one length unit, mass unit and time unit of a system.
pub struct UnitSystem<T> { pub length: T, pub mass: T, pub time: T }

/// From the physical total mass, the virial radius and the caller's `G`:
/// `time = sqrt(length^3 / (g mass))`.
pub fn henon_units_hm86<T: Float>(total_mass: T, virial_radius: T, g: T)
    -> Result<UnitSystem<T>, Error>;

/// Shift to the center-of-mass frame and scale to total mass 1 and total energy -1/4.
pub fn to_henon_hm86<T: Float>(mu: &mut [T], pos: &mut [[T; 3]], vel: &mut [[T; 3]])
    -> Result<UnitSystem<T>, Error>;

impl<T: Float> UnitSystem<T> {
    /// Unit system to the caller's units.
    pub fn to_physical(&self, pos: &mut [[T; 3]], vel: &mut [[T; 3]]) -> Result<(), Error>;
}
```

Sources: M. Henon (1971), the origin of the units; D. C. Heggie and R. D. Mathieu, "Standardised units and
time scales" (1986), the convention. `to_henon_hm86` needs a bound system (energy below 0), else
`NoValue`. Its inputs are `mu = G m`, so its result is the system for `G = 1`. `spec/` states which
unit each field holds.

## Left out

| Item | Reason | Evidence |
|---|---|---|
| GPU force kernel (CUDA, OpenCL, Metal, Vulkan, `wgpu`) | It cannot be built in the `no_std` crate: it needs a driver, a host runtime and a kernel toolchain, so a further dependency or `unsafe` foreign calls. No crate convention allows either for a GPU. | `AGENTS.md` section 1 rule 4 (dependency `libm` only, owner decision 2026-11-28); `AGENTS.md` section 3 rule 4 and `src/lib.rs` (`forbid(unsafe_code)`; the `simd` exception covers only `src/simd/`); `PLAN.md` owner rules (`no_std`, no allocation) |
| Tables of physical constants and unit sets (`G` in SI and astronomical units, solar mass, parsec) | The data terms need an owner check first. The caller gives `g`, so the functions above do not need a table. | `docs/sverif/expansion.md` candidate 13 and "Licence checks"; `PLAN.md` design point N2 |
| Typed quantities (a length, time or mass type on each argument) | All functions take plain slices of `T` and convert no units. Typed arguments would change the public API and all bindings. | `PLAN.md` design points N2 and N4 |
| Code of GPL or CeCILL N-body packages as a source | Licence. The published papers above are the only method sources. | `AGENTS.md` section 1 rules 2 and 3; `PROVENANCE.md` ("Do not read") |

A separate crate or repository for a GPU kernel is an owner choice. It is not part of this crate.
