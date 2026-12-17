//! The Barnes-Hut tree field: an octree of monopole cells with a geometric opening angle.
//!
//! Citation: Barnes and Hut 1986, Nature 324:446; read: none; locator missing. A cell of side
//! `s` with its center of mass at distance `d` from a body acts as one point mass when
//! `s < theta d`; a cell that holds the body is always opened. The tree uses caller memory and
//! no recursion. A cell is split until its bodies are at one position or it is at depth 64.

use crate::error::{Error, check_len, check_mu, check_softening, check_vectors};
use crate::float::Float;
use crate::vector::{dot, sub};

const MAX_DEPTH: u8 = 64;
const NONE: usize = usize::MAX;

/// One cell of the octree, in caller memory; make the slice from [`TreeNode::EMPTY`].
///
/// Units: lengths in `L`, cell mass `mu = G m` in `L^3/t^2`. Valid range: any content; a call
/// overwrites the cells that it uses.
///
/// Citation: Barnes and Hut 1986, Nature 324:446; read: none; locator missing.
///
/// ```
/// let nodes = [ricemath_nbody::tree::TreeNode::<f64>::EMPTY; 16];
/// assert_eq!(nodes.len(), 16);
/// ```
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
    /// An unused cell. No units; valid in every work slice.
    ///
    /// Citation: Barnes and Hut 1986, Nature 324:446; read: none; locator missing.
    ///
    /// ```
    /// let _node = ricemath_nbody::tree::TreeNode::<f32>::EMPTY;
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
/// Units: none. Valid range: `order.len()` is the number of bodies `n`; `8 n` nodes serve well
/// separated bodies, and close pairs need up to 64 more each.
///
/// Citation: Barnes and Hut 1986, Nature 324:446; read: none; locator missing.
///
/// ```
/// use ricemath_nbody::tree::{TreeNode, TreeWork};
/// let (mut nodes, mut order) = ([TreeNode::<f64>::EMPTY; 16], [0; 2]);
/// let work = TreeWork { nodes: &mut nodes, order: &mut order };
/// assert_eq!(work.order.len(), 2);
/// ```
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

/// The root cell: a cube around the first body that holds all bodies.
fn root<T: Float>(pos: &[[T; 3]]) -> TreeNode<T> {
    let mut node = TreeNode::EMPTY;
    node.center = pos.first().copied().unwrap_or(node.center);
    for &p in pos {
        for x in sub(p, node.center) {
            if x.abs() > node.half {
                node.half = x.abs();
            }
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

/// Appends the children of a cell at `used`; returns the new count of cells.
fn split<T: Float>(
    node: &mut TreeNode<T>,
    pos: &[[T; 3]],
    work: &mut TreeWork<'_, T>,
    mut used: usize,
) -> Result<usize, Error> {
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
            *c = p + if o & (1 << bit) == 0 { -half } else { half };
        }
        *work.nodes.get_mut(used).ok_or_else(too_small)? = child;
        used += 1;
    }
    if let Some(last) = work.nodes.get_mut(used - 1) {
        last.next = node.next;
    }
    node.child = first;
    Ok(used)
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
            used = split(&mut node, pos, work, used)?;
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

/// The acceleration of body `i`, at place `k` of `order`, from one walk of the tree.
fn walk<T: Float>(
    (mu, pos): (&[T], &[[T; 3]]),
    work: &TreeWork<'_, T>,
    (i, k): (usize, usize),
    (e2, theta): (T, T),
) -> Result<[T; 3], Error> {
    let p = pos.get(i).copied().unwrap_or([T::ZERO; 3]);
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
    if a.iter().all(|x| x.is_finite()) {
        Ok(a)
    } else {
        Err(Error::NoValue {
            reason: "an acceleration is not finite",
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
        if let Some(out) = acc.get_mut(i) {
            *out = walk((mu, pos), &work, (i, k), (e2, theta))?;
        }
    }
    Ok(())
}
