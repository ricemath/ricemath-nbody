package nbody

import (
	"cmp"
	"slices"
)

// The Barnes-Hut octree field with monopole cells: no recursion, caller memory only.
// Citation: Barnes and Hut 1986, Nature 324:446; read: none; locator missing.

const treeMaxDepth = 64

// TreeNode is one cell of the octree, in caller memory. Its zero value is an unused cell;
// the content of a work slice on entry does not matter.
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

func treeTooSmall() error { return &InvalidInputError{"nodes", "too small for the tree"} }

func octant[T Float](p, center [3]T) int {
	o := 0
	for c := 2; c >= 0; c-- {
		o <<= 1
		if p[c] >= center[c] {
			o |= 1
		}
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
	first := pos[order[node.start]]
	spread := false
	for _, i := range order[node.start:node.end] {
		m, p := mu[i], pos[i]
		spread = spread || p != first
		total += m
		for c, x := range Sub(p, node.center) {
			moment[c] += T(m * x)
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
	half := T(node.half * 0.5)
	first := used
	key := func(i int) int { return octant(pos[i], node.center) }
	bodies := work.Order[node.start:node.end]
	slices.SortFunc(bodies, func(a, b int) int { return cmp.Compare(key(a), key(b)) })
	for begin := 0; begin < len(bodies); {
		o, end := key(bodies[begin]), begin+1
		for end < len(bodies) && key(bodies[end]) == o {
			end++
		}
		if used >= len(work.Nodes) {
			return 0, treeTooSmall()
		}
		child := TreeNode[T]{half: half, start: node.start + begin, end: node.start + end, child: -1, next: used + 1, depth: node.depth + 1}
		for bit, p := range node.center {
			child.center[bit] = p + choose(o&(1<<bit) == 0, -half, half)
		}
		work.Nodes[used] = child
		used, begin = used+1, end
	}
	work.Nodes[used-1].next = node.next
	node.child = first
	return used, nil
}

// buildTree builds the tree breadth first. Each child links to the next cell of the walk.
func buildTree[T Float](mu []T, pos [][3]T, work TreeWork[T]) error {
	for k := range work.Order {
		work.Order[k] = k
	}
	if len(work.Nodes) == 0 {
		return treeTooSmall()
	}
	work.Nodes[0] = treeRoot(pos)
	used := 1
	for at := 0; at < used; at++ {
		node := work.Nodes[at]
		if node.weigh(mu, pos, work.Order) {
			var err error
			if used, err = node.split(pos, work, used); err != nil {
				return err
			}
		}
		work.Nodes[at] = node
	}
	return nil
}

// pull adds the pull of a point mass at offset d; a zero d2 gives a value that is not finite.
func pull[T Float](a *[3]T, mu T, d [3]T, e2 T) {
	d2 := Dot(d, d) + e2
	f := mu / T(d2*sqrt(d2))
	for c, x := range d {
		a[c] += T(f * x)
	}
}

// walkTree returns the acceleration of body i, at place k of Order, from one walk of the tree.
func walkTree[T Float](mu []T, pos [][3]T, work TreeWork[T], i, k int, e2, theta T) ([3]T, error) {
	p := pos[i]
	var a [3]T
	for at := 0; at >= 0; {
		node := &work.Nodes[at]
		d := Sub(node.com, p)
		switch {
		case (k < node.start || k >= node.end) && node.half+node.half < T(theta*sqrt(Dot(d, d))):
			pull(&a, node.mu, d, e2)
			at = node.next
		case node.child >= 0:
			at = node.child
		default:
			for _, j := range work.Order[node.start:node.end] {
				if j != i {
					pull(&a, mu[j], Sub(pos[j], p), e2)
				}
			}
			at = node.next
		}
	}
	if !isFinite(a[0]) || !isFinite(a[1]) || !isFinite(a[2]) {
		return a, &NoValueError{"coincident bodies with softening 0, or not finite"}
	}
	return a, nil
}

func checkTree[T Float](mu []T, pos [][3]T, softening, theta T, order, acc int) error {
	if err := checkMu(mu); err != nil {
		return err
	}
	if err := checkVectors("pos", pos, len(mu)); err != nil {
		return err
	}
	if err := checkSoftening(softening); err != nil {
		return err
	}
	if err := inputError("theta", "must be finite and at least 0", !isFinite(theta) || theta < 0); err != nil {
		return err
	}
	if err := checkLen("order", order, len(mu)); err != nil {
		return err
	}
	return checkLen("acc", acc, len(mu))
}

// AccelerationsTreeBH86 writes the accelerations of all bodies by the Barnes-Hut tree method
// into acc. A cell of side s with its center of mass at distance d from a body is one point
// mass when s < theta*d; a cell that holds the body is opened. theta = 0 gives the direct sum
// up to rounding. There is no error bound.
//
// mu = G m is in L^3/t^2, pos and softening in L, acc in L/t^2; theta has no unit.
// It checks mu, pos, softening, theta, work.Order, acc, then work.Nodes (too small), returning
// InvalidInputError. NoValueError denotes coincident bodies with softening 0 or a result that
// is not finite. acc is unspecified after it or after a "nodes" error.
// Citation: Barnes and Hut 1986, Nature 324:446; read: none; locator missing.
func AccelerationsTreeBH86[T Float](mu []T, pos [][3]T, softening, theta T, work TreeWork[T], acc [][3]T) error {
	if err := checkTree(mu, pos, softening, theta, len(work.Order), len(acc)); err != nil {
		return err
	}
	if err := buildTree(mu, pos, work); err != nil {
		return err
	}
	e2 := softening * softening
	for k, i := range work.Order {
		a, err := walkTree(mu, pos, work, i, k, e2, theta)
		if err != nil {
			return err
		}
		acc[i] = a
	}
	return nil
}
