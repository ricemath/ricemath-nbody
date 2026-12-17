//! The Barnes-Hut tree field: an octree of monopole cells with a geometric opening angle.
//!
//! Citation: Barnes and Hut 1986, Nature 324:446; read: none; locator missing. The method is
//! written from the textbook opening rule, not from the paper: a cell of side `s` whose
//! center of mass is at distance `d` from a body acts as one point mass when `s < theta d`,
//! and is opened otherwise. A cell that holds the body is always opened.
//!
//! The tree uses only caller memory and no recursion. A cell is split until it holds one
//! body, all its bodies are at one position, or it is at depth 64; the bodies of an unsplit
//! cell are summed one by one.

use crate::error::{Error, check_len, check_mu, check_softening, check_vectors};
use crate::float::Float;
use crate::vector::{dot, sub};

const MAX_DEPTH: u8 = 64;
const NONE: usize = usize::MAX;

/// One cell of the octree, in caller memory.
///
/// # Usage
///
/// Make the node slice of a [`TreeWork`] from [`TreeNode::EMPTY`]; the fields are private.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::tree::TreeNode;
/// let nodes = [TreeNode::<f64>::EMPTY; 16];
/// assert_eq!(nodes.len(), 16);
/// ```
///
/// # See also
///
/// [`accelerations_tree_bh86`]: the function that fills the cells.
///
/// # Units
///
/// Lengths in `L`, cell mass as `mu = G m` in `L^3/t^2`.
///
/// # Domain
///
/// Any content is valid on input; a call overwrites the cells that it uses.
///
/// Citation: Barnes and Hut 1986, Nature 324:446; read: none; locator missing.
#[derive(Clone, Copy, Debug)]
pub struct TreeNode<T> {
    center: [T; 3],
    half: T,
    mu: T,
    com: [T; 3],
    start: usize,
    end: usize,
    child: usize,
    next: usize,
    depth: u8,
}

impl<T: Float> TreeNode<T> {
    /// An unused cell. It has no units and is valid for every work slice.
    ///
    /// Citation: Barnes and Hut 1986, Nature 324:446; read: none; locator missing.
    ///
    /// ```
    /// let node = ricemath_nbody::tree::TreeNode::<f32>::EMPTY;
    /// let _nodes = [node; 4];
    /// ```
    pub const EMPTY: Self = Self {
        center: [T::ZERO; 3],
        half: T::ZERO,
        mu: T::ZERO,
        com: [T::ZERO; 3],
        start: 0,
        end: 0,
        child: NONE,
        next: NONE,
        depth: 0,
    };
}

/// The caller work memory of a tree force call.
///
/// # Usage
///
/// Pass to [`accelerations_tree_bh86`]. `order` has one entry per body. `nodes` holds every
/// cell; `8 n` cells serve well separated bodies, close pairs need up to 64 more each.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::tree::{TreeNode, TreeWork};
/// let mut nodes = [TreeNode::<f64>::EMPTY; 16];
/// let mut order = [0; 2];
/// let work = TreeWork { nodes: &mut nodes, order: &mut order };
/// assert_eq!(work.order.len(), 2);
/// ```
///
/// # See also
///
/// [`TreeNode`]: one cell.
///
/// # Units
///
/// Indices and cells only; the units are those of the call.
///
/// # Domain
///
/// `order.len()` equals the number of bodies; `nodes` is large enough for the tree.
///
/// Citation: Barnes and Hut 1986, Nature 324:446; read: none; locator missing.
#[derive(Debug)]
pub struct TreeWork<'a, T> {
    /// The cells of the tree.
    pub nodes: &'a mut [TreeNode<T>],
    /// Body indices, sorted by cell.
    pub order: &'a mut [usize],
}

fn too_small() -> Error {
    Error::InvalidInput {
        name: "nodes",
        reason: "too small for the tree",
    }
}

fn octant<T: Float>(p: [T; 3], center: [T; 3]) -> u8 {
    let [x, y, z] = p;
    let [cx, cy, cz] = center;
    u8::from(x >= cx) | (u8::from(y >= cy) << 1) | (u8::from(z >= cz) << 2)
}

/// The root cell: the smallest cube around the middle of the bounding box.
fn root<T: Float>(pos: &[[T; 3]]) -> TreeNode<T> {
    let first = pos.first().copied().unwrap_or([T::ZERO; 3]);
    let (mut lo, mut hi) = (first, first);
    for p in pos {
        for ((l, h), &x) in lo.iter_mut().zip(&mut hi).zip(p) {
            if x < *l {
                *l = x;
            }
            if x > *h {
                *h = x;
            }
        }
    }
    let mut node = TreeNode::EMPTY;
    for ((c, &l), &h) in node.center.iter_mut().zip(&lo).zip(&hi) {
        *c = l * T::HALF + h * T::HALF;
        let half = h * T::HALF - l * T::HALF;
        if half > node.half {
            node.half = half;
        }
    }
    node.end = pos.len();
    node
}

/// Sets the mass and the center of mass of a cell; returns whether it must be split.
fn weigh<T: Float>(node: &mut TreeNode<T>, mu: &[T], pos: &[[T; 3]], order: &[usize]) -> bool {
    let mut total = T::ZERO;
    let mut moment = [T::ZERO; 3];
    let mut first = None;
    let mut spread = false;
    let bodies = order.iter().take(node.end).skip(node.start);
    for &i in bodies {
        let (Some(&m), Some(&p)) = (mu.get(i), pos.get(i)) else {
            continue;
        };
        let q = *first.get_or_insert(p);
        spread |= p.iter().zip(&q).any(|(a, b)| a != b);
        total = total + m;
        for (s, x) in moment.iter_mut().zip(sub(p, node.center)) {
            *s = *s + m * x;
        }
    }
    node.mu = total;
    node.com = node.center;
    if total > T::ZERO {
        for (c, s) in node.com.iter_mut().zip(moment) {
            *c = *c + s / total;
        }
    }
    spread && node.depth < MAX_DEPTH
}

/// Builds the tree breadth first. Each child links to the next cell of the walk.
fn build<T: Float>(mu: &[T], pos: &[[T; 3]], work: &mut TreeWork<'_, T>) -> Result<(), Error> {
    for (k, slot) in work.order.iter_mut().enumerate() {
        *slot = k;
    }
    *work.nodes.first_mut().ok_or_else(too_small)? = root(pos);
    let mut used = 1;
    let mut at = 0;
    while at < used {
        let mut node = *work.nodes.get(at).ok_or_else(too_small)?;
        if weigh(&mut node, mu, pos, work.order) {
            let half = node.half * T::HALF;
            let mut cursor = node.start;
            let first = used;
            for o in 0..8_u8 {
                let begin = cursor;
                for k in begin..node.end {
                    let body = work.order.get(k).and_then(|&i| pos.get(i));
                    if body.is_some_and(|&p| octant(p, node.center) == o) {
                        work.order.swap(k, cursor);
                        cursor += 1;
                    }
                }
                if cursor == begin {
                    continue;
                }
                let mut child = TreeNode {
                    half,
                    start: begin,
                    end: cursor,
                    next: used + 1,
                    depth: node.depth + 1,
                    ..TreeNode::EMPTY
                };
                for (bit, (c, &p)) in child.center.iter_mut().zip(&node.center).enumerate() {
                    *c = if o & (1 << bit) == 0 {
                        p - half
                    } else {
                        p + half
                    };
                }
                *work.nodes.get_mut(used).ok_or_else(too_small)? = child;
                used += 1;
            }
            if let Some(last) = work.nodes.get_mut(used - 1) {
                last.next = node.next;
            }
            node.child = first;
        }
        *work.nodes.get_mut(at).ok_or_else(too_small)? = node;
        at += 1;
    }
    Ok(())
}

/// Adds the pull of a point mass at offset `d`.
fn pull<T: Float>(a: &mut [T; 3], mu: T, d: [T; 3], e2: T) -> Result<(), Error> {
    let d2 = dot(d, d) + e2;
    if d2 > T::ZERO {
        let f = mu / (d2 * d2.sqrt());
        for (s, x) in a.iter_mut().zip(d) {
            *s = *s + f * x;
        }
        Ok(())
    } else {
        Err(Error::NoValue {
            reason: "two bodies at the same position and softening 0",
        })
    }
}

/// The accelerations of all bodies by the Barnes-Hut tree method, written into `acc`.
///
/// # Usage
///
/// Use in place of [`crate::accelerations`] for a large number of bodies. A cell of side `s`
/// at distance `d` (body to center of mass) acts as one point mass when `s < theta d`; a
/// cell that holds the body is always opened. `theta = 0` opens every cell and gives the
/// direct sum, up to rounding. There is no bound on the error.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"mu"` (empty, or a value that is not finite or
/// is below 0); `"pos"`; `"softening"`; `"theta"` (not finite or below 0); `"order"` (a
/// length other than `mu.len()`); `"acc"` (the same); then `"nodes"` (too small).
/// [`Error::NoValue`]: two bodies at the same position with softening 0, or an acceleration
/// that is not finite. On these and on `"nodes"`, `acc` holds an unspecified value.
///
/// # Examples
///
/// ```
/// use ricemath_nbody::tree::{TreeNode, TreeWork, accelerations_tree_bh86};
/// let mu = [1.0_f64, 0.0];
/// let pos = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
/// let mut nodes = [TreeNode::EMPTY; 16];
/// let mut order = [0; 2];
/// let mut acc = [[0.0; 3]; 2];
/// let work = TreeWork { nodes: &mut nodes, order: &mut order };
/// accelerations_tree_bh86(&mu, &pos, 0.0, 0.5, work, &mut acc).unwrap();
/// assert_eq!(acc[1], [-0.25, 0.0, 0.0]);
/// ```
///
/// # See also
///
/// [`crate::accelerations`]: the direct pair sum.
///
/// # Units
///
/// `mu = G m` in `L^3/t^2`; `pos` and `softening` in `L`; `theta` has no unit (radian-like
/// size over distance); `acc` is written in `L/t^2`.
///
/// # Domain
///
/// `mu` is nonempty, finite and nonnegative; `pos` is finite, one entry per body;
/// `softening` and `theta` are finite and nonnegative. Values of `theta` up to about 1 are
/// the usual choice; larger values are accepted and are less accurate.
///
/// # Float types
///
/// The contract is the same for `f32` and `f64`. Rounding errors scale with `T::EPSILON`, and
/// squares of large `f32` inputs reach infinity sooner.
///
/// Citation: Barnes and Hut 1986, Nature 324:446; read: none; locator missing.
pub fn accelerations_tree_bh86<T: Float>(
    mu: &[T],
    pos: &[[T; 3]],
    softening: T,
    theta: T,
    mut work: TreeWork<'_, T>,
    acc: &mut [[T; 3]],
) -> Result<(), Error> {
    check_mu(mu)?;
    let n = mu.len();
    check_vectors("pos", pos, n)?;
    check_softening(softening)?;
    if !(theta.is_finite() && theta >= T::ZERO) {
        return Err(Error::InvalidInput {
            name: "theta",
            reason: "must be finite and at least 0",
        });
    }
    check_len("order", work.order.len(), n)?;
    check_len("acc", acc.len(), n)?;
    build(mu, pos, &mut work)?;
    let e2 = softening * softening;
    for (k, &i) in work.order.iter().enumerate() {
        let (Some(&p), Some(out)) = (pos.get(i), acc.get_mut(i)) else {
            continue;
        };
        let mut a = [T::ZERO; 3];
        let mut at = 0;
        while let Some(node) = work.nodes.get(at) {
            let d = sub(node.com, p);
            let inside = node.start <= k && k < node.end;
            if !inside && node.half + node.half < theta * dot(d, d).sqrt() {
                pull(&mut a, node.mu, d, e2)?;
                at = node.next;
            } else if node.child != NONE {
                at = node.child;
            } else {
                for &j in work.order.iter().take(node.end).skip(node.start) {
                    if let (true, Some(&m), Some(&q)) = (j != i, mu.get(j), pos.get(j)) {
                        pull(&mut a, m, sub(q, p), e2)?;
                    }
                }
                at = node.next;
            }
        }
        if !a.iter().all(|x| x.is_finite()) {
            return Err(Error::NoValue {
                reason: "an acceleration is not finite",
            });
        }
        *out = a;
    }
    Ok(())
}
