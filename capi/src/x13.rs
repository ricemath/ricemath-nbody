//! C exports of the tree force, the tiled force and the Henon units. The declarations are in
//! `capi/include/ricemath_nbody_x13.h`.
//!
//! Argument positions used in the status code, in order:
//! tiled: `mu mu_len pos pos_len softening tile acc acc_len`.
//! tree: `mu mu_len pos pos_len softening theta nodes nodes_len order order_len acc acc_len`.
//! henon units: `total_mass virial_radius g out`.
//! to henon: `mu mu_len pos pos_len vel vel_len out`.
//! to physical and from physical: `length mass time pos pos_len vel vel_len`.

use super::{Fault, R, RmNbodyErrorDetail, V, W, finish, nn, ov, put, run, sl, slm};
use core::mem::{align_of, size_of};
use ricemath_nbody::Float;
use ricemath_nbody::gravity_tiled::accelerations_tiled_nhp07;
use ricemath_nbody::tree::{TreeNode, TreeWork, accelerations_tree_bh86};
use ricemath_nbody::units::{UnitSystem, henon_units_hm86, to_henon_hm86};

const TILED: &[&str] = &[
    "mu",
    "mu_len",
    "pos",
    "pos_len",
    "softening",
    "tile",
    "acc",
    "acc_len",
];
const TREE: &[&str] = &[
    "mu",
    "mu_len",
    "pos",
    "pos_len",
    "softening",
    "theta",
    "nodes",
    "nodes_len",
    "order",
    "order_len",
    "acc",
    "acc_len",
];
const HENON: &[&str] = &["total_mass", "virial_radius", "g", "out"];
const TO_HENON: &[&str] = &["mu", "mu_len", "pos", "pos_len", "vel", "vel_len", "out"];
const SCALE: &[&str] = &["length", "mass", "time", "pos", "pos_len", "vel", "vel_len"];

fn fault(kind: i32, k: i32, field: &'static str, reason: &'static str) -> Fault {
    Fault {
        code: super::at(kind, k),
        field,
        reason,
    }
}

fn invalid(k: i32, field: &'static str, reason: &'static str) -> Fault {
    fault(super::RM_NBODY_INVALID_INPUT, k, field, reason)
}

/// Address and byte length of `n` values. The byte length saturates.
fn mem<T>(p: *const T, n: usize) -> (*const u8, usize) {
    (p.cast(), n.saturating_mul(size_of::<T>()))
}

fn disjoint(a: (*const u8, usize), b: (*const u8, usize), k: i32, field: &'static str) -> R {
    ov(a.0, a.1, b.0, b.1, k, field)
}

/// A count that can be a pointer offset.
fn offset_count(n: usize, k: i32, field: &'static str) -> R {
    if isize::try_from(n).is_ok() {
        Ok(())
    } else {
        Err(invalid(k, field, "the count is too large"))
    }
}

fn write_cells<T: Float>(nodes: *mut TreeNode<T>, n: usize) {
    let mut i = 0;
    while i < n {
        let slot = nodes.wrapping_add(i);
        // SAFETY: `i < n`, and the caller gave `n` writable cells of this type.
        unsafe { slot.write(TreeNode::EMPTY) };
        i += 1;
    }
}

fn write_order(order: *mut usize, n: usize) {
    let mut i = 0;
    while i < n {
        let slot = order.wrapping_add(i);
        // SAFETY: `i < n`, and the caller gave `n` writable `usize` slots.
        unsafe { slot.write(0) };
        i += 1;
    }
}

fn tiled<T: Float>(
    mu: *const T,
    mu_len: usize,
    pos: V<T>,
    pos_len: usize,
    softening: T,
    tile: usize,
    acc: W<T>,
    acc_len: usize,
) -> R {
    nn(mu, 0, "mu")?;
    nn(pos, 2, "pos")?;
    nn(acc, 6, "acc")?;
    let acc_m = mem(acc, acc_len);
    disjoint(mem(mu, mu_len), acc_m, 6, "acc")?;
    disjoint(mem(pos, pos_len), acc_m, 6, "acc")?;
    // SAFETY: non-null, and `acc` does not overlap `mu` or `pos`.
    let mu_s = unsafe { sl(mu, mu_len) };
    // SAFETY: as above.
    let pos_s = unsafe { sl(pos, pos_len) };
    // SAFETY: as above; `acc` is writable.
    let acc_s = unsafe { slm(acc, acc_len) };
    run(
        || accelerations_tiled_nhp07(mu_s, pos_s, softening, tile, acc_s),
        TILED,
    )
}

fn tree_ptrs<T>(mu: *const T, pos: V<T>, nodes: *mut u8, order: *mut usize, acc: W<T>) -> R {
    nn(mu, 0, "mu")?;
    nn(pos, 2, "pos")?;
    nn(nodes, 6, "nodes")?;
    nn(order, 8, "order")?;
    nn(acc, 10, "acc")
}

/// The arguments of a tree call, as the C function gives them.
#[derive(Clone, Copy)]
struct TreeArgs<T> {
    mu: *const T,
    mu_len: usize,
    pos: V<T>,
    pos_len: usize,
    softening: T,
    theta: T,
    nodes: *mut u8,
    nodes_len: usize,
    order: *mut usize,
    order_len: usize,
    acc: W<T>,
    acc_len: usize,
}

fn tree_overlap<T>(a: &TreeArgs<T>, node_bytes: usize) -> R {
    let mu_m = mem(a.mu, a.mu_len);
    let pos_m = mem(a.pos, a.pos_len);
    let nodes_m = (a.nodes.cast_const(), node_bytes);
    let order_m = mem(a.order.cast_const(), a.order_len);
    let acc_m = mem(a.acc.cast_const(), a.acc_len);
    disjoint(mu_m, nodes_m, 6, "nodes")?;
    disjoint(pos_m, nodes_m, 6, "nodes")?;
    disjoint(mu_m, order_m, 8, "order")?;
    disjoint(pos_m, order_m, 8, "order")?;
    disjoint(nodes_m, order_m, 8, "order")?;
    disjoint(mu_m, acc_m, 10, "acc")?;
    disjoint(pos_m, acc_m, 10, "acc")?;
    disjoint(nodes_m, acc_m, 10, "acc")?;
    disjoint(order_m, acc_m, 10, "acc")
}

fn tree<T: Float>(a: &TreeArgs<T>) -> R {
    let TreeArgs {
        mu,
        mu_len,
        pos,
        pos_len,
        softening,
        theta,
        nodes,
        nodes_len,
        order,
        order_len,
        acc,
        acc_len,
    } = *a;
    tree_ptrs(mu, pos, nodes, order, acc)?;
    offset_count(nodes_len, 7, "nodes_len")?;
    offset_count(order_len, 9, "order_len")?;
    let Some(node_bytes) = nodes_len.checked_mul(size_of::<TreeNode<T>>()) else {
        return Err(invalid(7, "nodes_len", "the cell count is too large"));
    };
    let node_ptr = nodes.cast::<TreeNode<T>>();
    if node_ptr.align_offset(align_of::<TreeNode<T>>()) != 0 {
        return Err(invalid(6, "nodes", "the pointer is not aligned"));
    }
    tree_overlap(a, node_bytes)?;
    write_cells(node_ptr, nodes_len);
    write_order(order, order_len);
    // SAFETY: non-null, aligned, and every cell was written as `TreeNode::EMPTY`.
    let nodes_s = unsafe { slm(node_ptr, nodes_len) };
    // SAFETY: non-null, and every slot was written as 0. No changed array overlaps another.
    let order_s = unsafe { slm(order, order_len) };
    // SAFETY: non-null inputs, valid for their counts.
    let mu_s = unsafe { sl(mu, mu_len) };
    // SAFETY: as above.
    let pos_s = unsafe { sl(pos, pos_len) };
    // SAFETY: as above; `acc` is writable and does not overlap another array.
    let acc_s = unsafe { slm(acc, acc_len) };
    let work = TreeWork {
        nodes: nodes_s,
        order: order_s,
    };
    run(
        move || accelerations_tree_bh86(mu_s, pos_s, softening, theta, work, acc_s),
        TREE,
    )
}

fn write3<T>(out: *mut T, value: [T; 3]) {
    // SAFETY: `out` was checked non-null and is valid for three values.
    unsafe { put(out.cast::<[T; 3]>(), value) };
}

fn henon<T: Float>(total_mass: T, virial_radius: T, g: T, out: *mut T) -> R {
    nn(out, 3, "out")?;
    run(|| henon_units_hm86(total_mass, virial_radius, g), HENON)
        .map(|unit| write3(out, [unit.length, unit.mass, unit.time]))
}

fn changed_three<T>(
    mu: *mut T,
    mu_len: usize,
    pos: W<T>,
    pos_len: usize,
    vel: W<T>,
    vel_len: usize,
    out: *mut T,
) -> R {
    nn(mu, 0, "mu")?;
    nn(pos, 2, "pos")?;
    nn(vel, 4, "vel")?;
    nn(out, 6, "out")?;
    let mu_m = mem(mu, mu_len);
    let pos_m = mem(pos, pos_len);
    let vel_m = mem(vel, vel_len);
    let out_m = mem(out, 3);
    disjoint(mu_m, pos_m, 2, "pos")?;
    disjoint(mu_m, vel_m, 4, "vel")?;
    disjoint(pos_m, vel_m, 4, "vel")?;
    disjoint(mu_m, out_m, 6, "out")?;
    disjoint(pos_m, out_m, 6, "out")?;
    disjoint(vel_m, out_m, 6, "out")
}

fn to_henon<T: Float>(
    mu: *mut T,
    mu_len: usize,
    pos: W<T>,
    pos_len: usize,
    vel: W<T>,
    vel_len: usize,
    out: *mut T,
) -> R {
    changed_three(mu, mu_len, pos, pos_len, vel, vel_len, out)?;
    // SAFETY: non-null, and no changed array overlaps another array.
    let mu_s = unsafe { slm(mu, mu_len) };
    // SAFETY: as above.
    let pos_s = unsafe { slm(pos, pos_len) };
    // SAFETY: as above.
    let vel_s = unsafe { slm(vel, vel_len) };
    run(|| to_henon_hm86(mu_s, pos_s, vel_s), TO_HENON)
        .map(|unit| write3(out, [unit.length, unit.mass, unit.time]))
}

fn scale_ptrs<T>(pos: W<T>, vel: W<T>) -> R {
    nn(pos, 3, "pos")?;
    nn(vel, 5, "vel")
}

fn scale<T: Float>(
    length: T,
    mass: T,
    time: T,
    pos: W<T>,
    pos_len: usize,
    vel: W<T>,
    vel_len: usize,
    to_caller: bool,
) -> R {
    scale_ptrs(pos, vel)?;
    disjoint(mem(pos, pos_len), mem(vel, vel_len), 5, "vel")?;
    // SAFETY: non-null, and `pos` does not overlap `vel`.
    let pos_s = unsafe { slm(pos, pos_len) };
    // SAFETY: as above.
    let vel_s = unsafe { slm(vel, vel_len) };
    let unit = UnitSystem { length, mass, time };
    run(
        || {
            if to_caller {
                unit.to_physical(pos_s, vel_s)
            } else {
                unit.from_physical(pos_s, vel_s)
            }
        },
        SCALE,
    )
}

/// One export: the doc line, the C name, the float type, the implementation and its arguments.
macro_rules! bind {
    ($(#[doc = $doc:literal])* $name:ident, $t:ty, $call:ident, $($arg:ident: $ty:ty),* $(,)?) => {
        $(#[doc = $doc])*
        ///
        /// # Safety
        /// Each pointer is null or aligned and valid for its length. A changed array does not
        /// overlap another array. `detail` is null or a separate writable record.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty),*, detail: *mut RmNbodyErrorDetail) -> i32 {
            let result = $call::<$t>($($arg),*);
            finish(result, detail)
        }
    };
}

/// One tree export: the arguments go to the implementation as one record.
macro_rules! bind_tree {
    ($(#[doc = $doc:literal])* $name:ident, $t:ty, $($arg:ident: $ty:ty),* $(,)?) => {
        $(#[doc = $doc])*
        ///
        /// # Safety
        /// Each pointer is null or aligned and valid for its length. A changed array does not
        /// overlap another array. `detail` is null or a separate writable record.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty),*, detail: *mut RmNbodyErrorDetail) -> i32 {
            let result = tree::<$t>(&TreeArgs { $($arg),* });
            finish(result, detail)
        }
    };
}

bind!(
    /// Tiled all-pairs accelerations, [`accelerations_tiled_nhp07`]. Lengths count bodies.
    rm_nbody_accelerations_tiled_nhp07, f64, tiled,
    mu: *const f64, mu_len: usize, pos: V<f64>, pos_len: usize, softening: f64, tile: usize,
    acc: W<f64>, acc_len: usize,
);
bind!(
    /// Tiled all-pairs accelerations in `f32`, [`accelerations_tiled_nhp07`].
    rm_nbody_accelerations_tiled_nhp07_f32, f32, tiled,
    mu: *const f32, mu_len: usize, pos: V<f32>, pos_len: usize, softening: f32, tile: usize,
    acc: W<f32>, acc_len: usize,
);
bind_tree!(
    /// Barnes-Hut accelerations, [`accelerations_tree_bh86`]. `nodes_len` counts cells.
    rm_nbody_accelerations_tree_bh86, f64,
    mu: *const f64, mu_len: usize, pos: V<f64>, pos_len: usize, softening: f64, theta: f64,
    nodes: *mut u8, nodes_len: usize, order: *mut usize, order_len: usize, acc: W<f64>, acc_len: usize,
);
bind_tree!(
    /// Barnes-Hut accelerations in `f32`, [`accelerations_tree_bh86`].
    rm_nbody_accelerations_tree_bh86_f32, f32,
    mu: *const f32, mu_len: usize, pos: V<f32>, pos_len: usize, softening: f32, theta: f32,
    nodes: *mut u8, nodes_len: usize, order: *mut usize, order_len: usize, acc: W<f32>, acc_len: usize,
);
bind!(
    /// Henon unit sizes, [`henon_units_hm86`]. `out` holds length, mass and time.
    rm_nbody_henon_units_hm86, f64, henon,
    total_mass: f64, virial_radius: f64, g: f64, out: *mut f64,
);
bind!(
    /// Henon unit sizes in `f32`, [`henon_units_hm86`].
    rm_nbody_henon_units_hm86_f32, f32, henon,
    total_mass: f32, virial_radius: f32, g: f32, out: *mut f32,
);
bind!(
    /// Scale a system to Henon units, [`to_henon_hm86`]. `out` holds length, mass and time.
    rm_nbody_to_henon_hm86, f64, to_henon,
    mu: *mut f64, mu_len: usize, pos: W<f64>, pos_len: usize, vel: W<f64>, vel_len: usize, out: *mut f64,
);
bind!(
    /// Scale a system to Henon units in `f32`, [`to_henon_hm86`].
    rm_nbody_to_henon_hm86_f32, f32, to_henon,
    mu: *mut f32, mu_len: usize, pos: W<f32>, pos_len: usize, vel: W<f32>, vel_len: usize, out: *mut f32,
);
bind!(
    /// Caller units from system units, [`UnitSystem::to_physical`].
    rm_nbody_to_physical, f64, scale_to,
    length: f64, mass: f64, time: f64, pos: W<f64>, pos_len: usize, vel: W<f64>, vel_len: usize,
);
bind!(
    /// Caller units from system units in `f32`, [`UnitSystem::to_physical`].
    rm_nbody_to_physical_f32, f32, scale_to,
    length: f32, mass: f32, time: f32, pos: W<f32>, pos_len: usize, vel: W<f32>, vel_len: usize,
);
bind!(
    /// System units from caller units, [`UnitSystem::from_physical`].
    rm_nbody_from_physical, f64, scale_from,
    length: f64, mass: f64, time: f64, pos: W<f64>, pos_len: usize, vel: W<f64>, vel_len: usize,
);
bind!(
    /// System units from caller units in `f32`, [`UnitSystem::from_physical`].
    rm_nbody_from_physical_f32, f32, scale_from,
    length: f32, mass: f32, time: f32, pos: W<f32>, pos_len: usize, vel: W<f32>, vel_len: usize,
);

fn scale_to<T: Float>(
    length: T,
    mass: T,
    time: T,
    pos: W<T>,
    pos_len: usize,
    vel: W<T>,
    vel_len: usize,
) -> R {
    scale(length, mass, time, pos, pos_len, vel, vel_len, true)
}

fn scale_from<T: Float>(
    length: T,
    mass: T,
    time: T,
    pos: W<T>,
    pos_len: usize,
    vel: W<T>,
    vel_len: usize,
) -> R {
    scale(length, mass, time, pos, pos_len, vel, vel_len, false)
}

/// Bytes of one `f64` tree cell.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_tree_node_size() -> usize {
    size_of::<TreeNode<f64>>()
}

/// Bytes of one `f32` tree cell.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_tree_node_size_f32() -> usize {
    size_of::<TreeNode<f32>>()
}

/// Alignment of one `f64` tree cell.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_tree_node_align() -> usize {
    align_of::<TreeNode<f64>>()
}

/// Alignment of one `f32` tree cell.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_nbody_tree_node_align_f32() -> usize {
    align_of::<TreeNode<f32>>()
}
