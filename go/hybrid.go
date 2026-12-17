package nbody

// MaxLevels is the largest number of shell levels of HybridDLL98.
const MaxLevels uint8 = 8

// HybridWork is the work memory of the hybrid integrators, one entry per body.
// Contents before a call are ignored and are unspecified after it.
// Q holds heliocentric positions (entry 0: centre of mass) in L, V barycentric velocities in L/t,
// Close the encounter flags of HybridC99.
type HybridWork[T Float] struct {
	Q, V  [][3]T
	Close []bool
}

// Shells holds the shell parameters of HybridDLL98: Levels in 0..MaxLevels (0 gives no switching),
// Substeps at least 1 (sub-steps of one level inside a step of the level above), and Ratio in (0,1).
type Shells[T Float] struct {
	Levels, Substeps uint8
	Ratio            T
}

// hybridPlanets holds the non-central bodies in heliocentric variables.
type hybridPlanets[T Float] struct {
	mu0       T
	mu, rCrit []T
	q, v      [][3]T
	close     []bool
}

func farFactor[T Float](r, rc T) (T, error) {
	w, err := ChangeoverWeight(r, rc)
	if err != nil {
		return 0, err
	}
	d, err := ChangeoverWeightDerivative(r, rc)
	if err != nil {
		return 0, err
	}
	return w - r*d, nil
}

func (p *hybridPlanets[T]) kickPairs(h T, only bool, factor func(r, rc T) (T, error)) error {
	for i := range p.mu {
		for j := i + 1; j < len(p.mu); j++ {
			if only && (!p.close[i] || !p.close[j]) {
				continue
			}
			d := Sub(p.q[j], p.q[i])
			r := sqrt(Dot(d, d))
			rc := choose(p.rCrit[i] > p.rCrit[j], p.rCrit[i], p.rCrit[j])
			w, err := factor(r, rc)
			if err != nil {
				return err
			}
			if w == 0 {
				continue
			}
			a := Scale(h*w/(r*r*r), d)
			p.v[i] = Add(p.v[i], Scale(p.mu[j], a))
			p.v[j] = Sub(p.v[j], Scale(p.mu[i], a))
		}
	}
	return nil
}

func (p *hybridPlanets[T]) sunDrift(h T) {
	var mom [3]T
	for i, m := range p.mu {
		mom = Add(mom, Scale(m, p.v[i]))
	}
	shift := Scale(h/p.mu0, mom)
	for i := range p.q {
		p.q[i] = Add(p.q[i], shift)
	}
}

// flag marks the bodies of pairs that come within shrink*r_crit during step h.
func (p *hybridPlanets[T]) flag(h, shrink T) (bool, error) {
	clear(p.close)
	sign := choose(h < 0, T(-1), T(1))
	found := false
	for i := range p.q {
		for j := i + 1; j < len(p.q); j++ {
			c, err := LinearClosestApproach(p.q[i], Scale(sign, p.v[i]), p.q[j], Scale(sign, p.v[j]), abs(h))
			if err != nil {
				return false, err
			}
			if c[1] < shrink*choose(p.rCrit[i] > p.rCrit[j], p.rCrit[i], p.rCrit[j]) {
				found = true
				p.close[i], p.close[j] = true, true
			}
		}
	}
	return found, nil
}

func (p *hybridPlanets[T]) keplerUnflagged(h T) error {
	for i := range p.q {
		if !p.close[i] {
			s, err := KeplerDrift(p.mu0, p.q[i], p.v[i], h)
			if err != nil {
				return err
			}
			p.q[i], p.v[i] = s[0], s[1]
		}
	}
	return nil
}

func (p *hybridPlanets[T]) driftFlagged(h T) {
	for i := range p.q {
		if p.close[i] {
			p.q[i] = Add(p.q[i], Scale(h, p.v[i]))
		}
	}
}

func (p *hybridPlanets[T]) kickFlagged(h T) error {
	for i := range p.q {
		if p.close[i] {
			r := sqrt(Dot(p.q[i], p.q[i]))
			p.v[i] = Sub(p.v[i], Scale(h*p.mu0/(r*r*r), p.q[i]))
		}
	}
	return p.kickPairs(h, true, func(r, rc T) (T, error) {
		f, err := farFactor(r, rc)
		return 1 - f, err
	})
}

func (p *hybridPlanets[T]) encounterDrift(h T, n uint32) error {
	outer := 1 / (2 - cbrt(T(2)))
	inner := 1 - 2*outer
	if n > 65535 {
		return &InvalidInputError{"substeps", "must be at most 65535"}
	}
	tau := h / T(n)
	for range n {
		for _, w := range [3]T{outer, inner, outer} {
			p.driftFlagged(T(0.5) * w * tau)
			if err := p.kickFlagged(w * tau); err != nil {
				return err
			}
			p.driftFlagged(T(0.5) * w * tau)
		}
	}
	return nil
}

func (p *hybridPlanets[T]) stepC99(h T, substeps uint32) error {
	half := T(0.5) * h
	if err := p.kickPairs(half, false, farFactor[T]); err != nil {
		return err
	}
	p.sunDrift(half)
	near, err := p.flag(h, 1)
	if err != nil {
		return err
	}
	if err := p.keplerUnflagged(h); err != nil {
		return err
	}
	if near {
		if err := p.encounterDrift(h, substeps); err != nil {
			return err
		}
	}
	p.sunDrift(half)
	return p.kickPairs(half, false, farFactor[T])
}

func (p *hybridPlanets[T]) kickShell(h T, k uint8, s Shells[T]) error {
	outer := T(1)
	for range max(int(k), 1) - 1 {
		outer *= s.Ratio
	}
	own := choose(k == 0, T(1), outer*s.Ratio)
	return p.kickPairs(h, false, func(r, rc T) (T, error) {
		upper, lower := T(1), T(0)
		var err error
		if k != s.Levels {
			if upper, err = farFactor(r, rc*own); err != nil {
				return 0, err
			}
		}
		if k != 0 {
			if lower, err = farFactor(r, rc*outer); err != nil {
				return 0, err
			}
		}
		return upper - lower, nil
	})
}

func (p *hybridPlanets[T]) stepDLL98(h T, k uint8, s Shells[T]) error {
	half := T(0.5) * h
	if err := p.kickShell(half, k, s); err != nil {
		return err
	}
	if k == 0 {
		p.sunDrift(half)
	}
	radius := T(1)
	for range k {
		radius *= s.Ratio
	}
	refine := false
	if k < s.Levels {
		var err error
		if refine, err = p.flag(h, radius); err != nil {
			return err
		}
	}
	if refine {
		subH := h / T(s.Substeps)
		for range s.Substeps {
			if err := p.stepDLL98(subH, k+1, s); err != nil {
				return err
			}
		}
	} else {
		clear(p.close)
		if err := p.keplerUnflagged(h); err != nil {
			return err
		}
	}
	if k == 0 {
		p.sunDrift(half)
	}
	return p.kickShell(half, k, s)
}

func checkHybridInputs[T Float](mu []T, pos, vel [][3]T, rCrit []T, w HybridWork[T], dt T) error {
	if err := checkMu(mu); err != nil {
		return err
	}
	n := len(mu)
	for _, err := range []error{
		inputError("mu", "the first value must be above 0", mu[0] <= 0),
		checkVectors("pos", pos, n), checkVectors("vel", vel, n), checkLen("r_crit", len(rCrit), n),
	} {
		if err != nil {
			return err
		}
	}
	for _, r := range rCrit {
		if !isFinite(r) || r <= 0 {
			return &InvalidInputError{"r_crit", "must be finite and above 0"}
		}
	}
	for _, err := range []error{
		checkLen("q", len(w.Q), n), checkLen("v", len(w.V), n),
		checkLen("close", len(w.Close), n), checkFinite("dt", dt),
	} {
		if err != nil {
			return err
		}
	}
	return nil
}

func runHybrid[T Float](mu []T, pos, vel [][3]T, rCrit []T, w HybridWork[T], dt T, steps uint32,
	step func(*hybridPlanets[T]) error,
) error {
	if steps == 0 || dt == 0 {
		return nil
	}
	var total T
	var com, comV [3]T
	for i, m := range mu {
		total += m
		com = Add(com, Scale(m, pos[i]))
		comV = Add(comV, Scale(m, vel[i]))
	}
	com, comV = Scale(1/total, com), Scale(1/total, comV)
	mu0 := mu[0]
	q, v := w.Q[1:], w.V[1:]
	for i := range q {
		q[i] = Sub(pos[i+1], pos[0])
		v[i] = Sub(vel[i+1], comV)
	}
	w.Q[0], w.V[0] = com, comV
	p := &hybridPlanets[T]{mu0: mu0, mu: mu[1:], rCrit: rCrit[1:], q: q, v: v, close: w.Close[1:]}
	for range steps {
		if err := step(p); err != nil {
			return err
		}
		w.Q[0] = Add(w.Q[0], Scale(dt, w.V[0]))
	}
	var mq, mv [3]T
	for i, m := range p.mu {
		mq = Add(mq, Scale(m, p.q[i]))
		mv = Add(mv, Scale(m, p.v[i]))
	}
	origin := Sub(w.Q[0], Scale(1/total, mq))
	pos[0] = origin
	vel[0] = Sub(w.V[0], Scale(1/mu0, mv))
	for i := range p.q {
		pos[i+1] = Add(origin, p.q[i])
		vel[i+1] = Add(w.V[0], p.v[i])
	}
	for i := range pos {
		if checkVectors("", pos[i:i+1], 1) != nil || checkVectors("", vel[i:i+1], 1) != nil {
			return &NoValueError{"the hybrid step has no finite value"}
		}
	}
	return nil
}

// HybridC99 advances a system with a changeover-function hybrid integrator (Chambers 1999 kind).
// Body 0 is the dominant central body; each step is far pair kick, central momentum drift, Kepler drift or
// encounter integration, central momentum drift, far pair kick. Bodies of a pair that comes within the
// pair's critical radius during the step take substeps fixed order-4 triple-jump steps.
// mu uses L^3/t^2, pos and rCrit L (rCrit[0] unused), vel L/t, dt t.
// InvalidInputError checks mu (first above 0), pos, vel, rCrit, work lengths, dt, then substeps in 1..65535.
// NoValueError means a singularity, Kepler non-convergence or a nonfinite result.
func HybridC99[T Float](mu []T, pos, vel [][3]T, rCrit []T, work HybridWork[T], dt T, steps, substeps uint32) error {
	if err := checkHybridInputs(mu, pos, vel, rCrit, work, dt); err != nil {
		return err
	}
	if substeps == 0 || substeps > 65535 {
		return &InvalidInputError{"substeps", "must be in 1 ..= 65535"}
	}
	return runHybrid(mu, pos, vel, rCrit, work, dt, steps, func(p *hybridPlanets[T]) error {
		return p.stepC99(dt, substeps)
	})
}

// HybridDLL98 advances a system with nested multiple time steps (Duncan, Levison and Lee 1998 kind).
// Level k kicks with the pair force between shells rCrit*ratio^k and rCrit*ratio^(k-1); a step of level k
// splits into shells.Substeps steps of level k+1 when some pair comes within rCrit*ratio^k.
// Units as HybridC99. InvalidInputError as HybridC99 up to dt, then levels (at most MaxLevels),
// substeps (at least 1) and ratio in (0,1). NoValueError as HybridC99.
func HybridDLL98[T Float](mu []T, pos, vel [][3]T, rCrit []T, work HybridWork[T], dt T, steps uint32, shells Shells[T]) error {
	if err := checkHybridInputs(mu, pos, vel, rCrit, work, dt); err != nil {
		return err
	}
	if shells.Levels > MaxLevels {
		return &InvalidInputError{"levels", "must be at most 8"}
	}
	if shells.Substeps == 0 {
		return &InvalidInputError{"substeps", "must be at least 1"}
	}
	if isNaN(shells.Ratio) || shells.Ratio <= 0 || shells.Ratio >= 1 {
		return &InvalidInputError{"ratio", "must be above 0 and below 1"}
	}
	return runHybrid(mu, pos, vel, rCrit, work, dt, steps, func(p *hybridPlanets[T]) error {
		return p.stepDLL98(dt, 0, shells)
	})
}
