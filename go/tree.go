package nbody

import (
	"cmp"
	"slices"
)

const treeMaxDepth = 64 // coincident bodies stop splitting here

// TreeNode is one octree cell in caller memory; its content on entry does not matter.
type TreeNode[T Float] struct {
	center, com             [3]T
	half, mu                T
	start, end, child, next int
	depth                   int
}

// TreeWork is the work memory of a tree force call. len(Order) is the body count n;
// 8n nodes serve separated bodies, a close pair needs up to 64 more.
type TreeWork[T Float] struct {
	Nodes []TreeNode[T]
	Order []int // body indices, sorted by cell
}

func octant[T Float](p, center [3]T) int {
	o := 0
	for c := 2; c >= 0; c-- {
		o = o<<1 | choose(p[c] >= center[c], 1, 0)
	}
	return o
}

// treeRoot returns the smallest cube around the middle of the bounding box.
func treeRoot[T Float](pos [][3]T) TreeNode[T] {
	node := TreeNode[T]{end: len(pos), child: -1, next: -1}
	lo, hi := pos[0], pos[0]
	for _, p := range pos {
		for c, x := range p {
			lo[c], hi[c] = fmin(lo[c], x), fmax(hi[c], x)
		}
	}
	for c := range node.center {
		node.center[c] = T(lo[c]*0.5) + T(hi[c]*0.5)
		node.half = fmax(node.half, T(hi[c]*0.5)-T(lo[c]*0.5))
	}
	return node
}

// weigh sets the mass and the center of mass of a cell and reports whether it must be split.
func (node *TreeNode[T]) weigh(mu []T, pos [][3]T, order []int) bool {
	var total T
	var moment [3]T
	spread := false
	for _, i := range order[node.start:node.end] {
		spread = spread || pos[i] != pos[order[node.start]]
		total += mu[i]
		for c, x := range Sub(pos[i], node.center) {
			moment[c] += T(mu[i] * x)
		}
	}
	node.mu, node.com = total, node.center
	if total > 0 {
		for c, s := range moment {
			node.com[c] += s / total
		}
	}
	return spread && node.depth < treeMaxDepth
}

// split appends the children of a cell at used and returns the new count of cells.
func (node *TreeNode[T]) split(pos [][3]T, work TreeWork[T], used int) (int, error) {
	half, first := T(node.half*0.5), used
	key := func(i int) int { return octant(pos[i], node.center) }
	bodies := work.Order[node.start:node.end]
	slices.SortFunc(bodies, func(a, b int) int { return cmp.Compare(key(a), key(b)) })
	for begin, end := 0, 0; begin < len(bodies); begin, used = end, used+1 {
		o := key(bodies[begin])
		for end < len(bodies) && key(bodies[end]) == o {
			end++
		}
		if used >= len(work.Nodes) {
			return 0, &InvalidInputError{"nodes", "too small for the tree"}
		}
		child := TreeNode[T]{half: half, start: node.start + begin, end: node.start + end, child: -1, next: used + 1, depth: node.depth + 1}
		for bit, p := range node.center {
			child.center[bit] = p + choose(o&(1<<bit) == 0, -half, half)
		}
		work.Nodes[used] = child
	}
	work.Nodes[used-1].next = node.next
	node.child = first
	return used, nil
}

// buildTree builds the tree breadth first. Each child links to the next cell of the walk.
func buildTree[T Float](mu []T, pos [][3]T, work TreeWork[T]) (err error) {
	for k := range work.Order {
		work.Order[k] = k
	}
	if len(work.Nodes) == 0 {
		return &InvalidInputError{"nodes", "too small for the tree"}
	}
	work.Nodes[0] = treeRoot(pos)
	for at, used := 0, 1; at < used && err == nil; at++ {
		if node := &work.Nodes[at]; node.weigh(mu, pos, work.Order) {
			used, err = node.split(pos, work, used)
		}
	}
	return err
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
	for at := 0; at >= 0; {
		node := &work.Nodes[at]
		d := Sub(node.com, pos[i])
		switch {
		case (k < node.start || k >= node.end) && node.half+node.half < T(theta*sqrt(Dot(d, d))):
			pull(&a, node.mu, d, e2)
			at = node.next
		case node.child >= 0:
			at = node.child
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
	if err := buildTree(mu, pos, work); err != nil {
		return err
	}
	for k, i := range work.Order {
		if acc[i] = walkTree(mu, pos, work, i, k, softening*softening, theta); !finiteVector(acc[i]) {
			return &NoValueError{"coincident bodies with softening 0, or not finite"}
		}
	}
	return nil
}
