package nbody

import (
	"cmp"
	"slices"
)

const treeMaxDepth = 64 // coincident bodies stop splitting here

// TreeNode is one octree cell in caller memory; its content on entry does not matter.
// The cells are in depth-first order: the subtree of a cell ends before the cell next.
type TreeNode[T Float] struct {
	com              [3]T
	half, mu         T
	start, end, next int
}

// TreeWork is the work memory of a tree force call. len(Order) is the body count n;
// 8n nodes serve separated bodies, a close pair needs up to 64 more.
type TreeWork[T Float] struct {
	Nodes []TreeNode[T]
	Order []int // body indices, sorted by cell
}

// rootCube returns the smallest cube around the middle of the bounding box.
func rootCube[T Float](pos [][3]T) (center [3]T, half T) {
	lo, hi := pos[0], pos[0]
	for _, p := range pos {
		for c, x := range p {
			lo[c], hi[c] = fmin(lo[c], x), fmax(hi[c], x)
		}
	}
	for c := range center {
		center[c] = T(lo[c]*0.5) + T(hi[c]*0.5)
		half = fmax(half, T(hi[c]*0.5)-T(lo[c]*0.5))
	}
	return center, half
}

// buildTree fills the cell at, and its subtree, with the bodies Order[start:end] of the cube
// (center, half). It returns the index after the subtree.
func buildTree[T Float](mu []T, pos [][3]T, work TreeWork[T], at, start, end int, center [3]T, half T, depth int) (int, error) {
	if at >= len(work.Nodes) {
		return 0, &InvalidInputError{"nodes", "too small for the tree"}
	}
	bodies := work.Order[start:end]
	var total T
	var moment [3]T
	first, spread := pos[bodies[0]], false
	for _, i := range bodies {
		spread = spread || pos[i] != first
		total += mu[i]
		for c, x := range Sub(pos[i], center) {
			moment[c] += T(mu[i] * x)
		}
	}
	com := center
	if total > 0 {
		for c, s := range moment {
			com[c] += s / total
		}
	}
	next := at + 1
	if spread && depth < treeMaxDepth {
		key := func(i int) (o int) {
			for c, x := range pos[i] {
				o |= choose(x >= center[c], 1<<c, 0)
			}
			return o
		}
		slices.SortFunc(bodies, func(a, b int) int { return cmp.Compare(key(a), key(b)) })
		for begin, stop := 0, 0; begin < len(bodies); begin = stop {
			o := key(bodies[begin])
			for stop < len(bodies) && key(bodies[stop]) == o {
				stop++
			}
			sub := center
			for c := range sub {
				sub[c] += choose(o&(1<<c) == 0, -half, half) * 0.5
			}
			var err error
			if next, err = buildTree(mu, pos, work, next, start+begin, start+stop, sub, half*0.5, depth+1); err != nil {
				return 0, err
			}
		}
	}
	work.Nodes[at] = TreeNode[T]{com, half, total, start, end, next}
	return next, nil
}

// pull adds the pull of a point mass at offset d; a zero d2 gives a value that is not finite.
func pull[T Float](a *[3]T, mu T, d [3]T, e2 T) {
	d2 := Dot(d, d) + e2
	f := mu / T(d2*sqrt(d2))
	for c, x := range d {
		a[c] += T(f * x)
	}
}

func finiteVector[T Float](a [3]T) bool { return isFinite(a[0]) && isFinite(a[1]) && isFinite(a[2]) }

// walkTree returns the acceleration of body i, at place k of Order, from one walk of the tree.
func walkTree[T Float](mu []T, pos [][3]T, work TreeWork[T], i, k int, e2, theta T) (a [3]T) {
	for at := 0; at < work.Nodes[0].next; {
		node := &work.Nodes[at]
		d := Sub(node.com, pos[i])
		switch {
		case (k < node.start || k >= node.end) && node.half+node.half < T(theta*sqrt(Dot(d, d))):
			pull(&a, node.mu, d, e2)
			at = node.next
		case node.next > at+1:
			at++
		default:
			for _, j := range work.Order[node.start:node.end] {
				if j != i {
					pull(&a, mu[j], Sub(pos[j], pos[i]), e2)
				}
			}
			at = node.next
		}
	}
	return a
}

// AccelerationsTreeBH86 writes the accelerations of all bodies into acc by the Barnes-Hut tree
// method. A cell of side s with its center of mass at distance d from a body is one point mass
// when s < theta*d; a cell that holds the body is opened. theta = 0 gives the direct sum up to
// rounding. There is no error bound.
//
// mu = G m is in L^3/t^2, pos and softening in L, acc in L/t^2; theta has no unit.
// It checks mu, pos, softening, theta, work.Order, acc, then work.Nodes (too small), returning
// InvalidInputError. NoValueError denotes coincident bodies with softening 0 or a result that
// is not finite. acc is unspecified after it or after a "nodes" error.
// Citation: Barnes and Hut 1986, Nature 324:446; read: none; locator missing.
func AccelerationsTreeBH86[T Float](mu []T, pos [][3]T, softening, theta T, work TreeWork[T], acc [][3]T) error {
	err := cmp.Or(checkMu(mu), checkVectors("pos", pos, len(mu)), checkSoftening(softening),
		inputError("theta", "must be finite and at least 0", !isFinite(theta) || theta < 0),
		checkLen("order", len(work.Order), len(mu)), checkLen("acc", len(acc), len(mu)))
	if err != nil {
		return err
	}
	for k := range work.Order {
		work.Order[k] = k
	}
	center, half := rootCube(pos)
	if _, err := buildTree(mu, pos, work, 0, 0, len(pos), center, half, 0); err != nil {
		return err
	}
	for k, i := range work.Order {
		if acc[i] = walkTree(mu, pos, work, i, k, softening*softening, theta); !finiteVector(acc[i]) {
			return &NoValueError{"coincident bodies with softening 0, or not finite"}
		}
	}
	return nil
}
