//! Replays `tests/data/*.tsv` through the exported C functions for the 16 later functions:
//! `changeover_weight`, `changeover_weight_derivative`, `mutual_hill_radius`, `linear_collision_time`,
//! `merge_pair`, `moment_of_inertia`, `moment_of_inertia_rate`, `inertia_tensor`, `kepler_drift`,
//! `pair_semi_major_axis`, `pair_eccentricity`, `min_pair_period`, `wisdom_holman`,
//! `leapfrog_kdk_compensated`, suzuki4 and suzuki6.
//! Each value row meets its route tolerance (`k eps scale` against the oracle column); each error
//! row gives the C status of its column and the core field name in the error detail.

#[cfg(test)]
mod tests {
    use ricemath_nbody::Float;
    use ricemath_nbody_capi::{RM_NBODY_INVALID_INPUT, RM_NBODY_NO_VALUE, RmNbodyErrorDetail, *};

    type Det = *mut RmNbodyErrorDetail;
    type V3<T> = [T; 3];

    /// The C functions of one float type.
    trait Api: Float {
        fn cw(r: Self, rc: Self, o: &mut Self, d: Det) -> i32;
        fn cwd(r: Self, rc: Self, o: &mut Self, d: Det) -> i32;
        fn mhr(a: [Self; 5], o: &mut Self, d: Det) -> i32;
        fn lct(b: [&V3<Self>; 4], rs: Self, dt: Self, p: &mut usize, o: &mut Self, d: Det) -> i32;
        fn merge(
            m1: Self,
            b1: [&V3<Self>; 2],
            m2: Self,
            b2: [&V3<Self>; 2],
            o: &mut [Self; 7],
            d: Det,
        ) -> i32;
        fn moi(mu: &[Self], pos: &[V3<Self>], o: &mut Self, d: Det) -> i32;
        fn moir(mu: &[Self], pos: &[V3<Self>], vel: &[V3<Self>], o: &mut Self, d: Det) -> i32;
        fn tensor(mu: &[Self], pos: &[V3<Self>], o: &mut [Self; 9], d: Det) -> i32;
        fn sma(mu: Self, dr: &V3<Self>, dv: &V3<Self>, o: &mut Self, d: Det) -> i32;
        fn ecc(mu: Self, dr: &V3<Self>, dv: &V3<Self>, o: &mut Self, d: Det) -> i32;
        fn mpp(mu: &[Self], pos: &[V3<Self>], vel: &[V3<Self>], o: &mut Self, d: Det) -> i32;
        fn kd(gm: Self, pos: &V3<Self>, vel: &V3<Self>, dt: Self, o: &mut [Self; 6], d: Det)
        -> i32;
        fn wh(mu: &[Self], w: &mut [Vec<V3<Self>>; 5], dt: Self, steps: u32, d: Det) -> i32;
        fn lkc(mu: &[Self], w: &mut [Vec<V3<Self>>; 5], s: [Self; 2], steps: u32, d: Det) -> i32;
        fn s4(mu: &[Self], w: &mut [Vec<V3<Self>>; 3], s: [Self; 2], steps: u32, d: Det) -> i32;
        fn s6(mu: &[Self], w: &mut [Vec<V3<Self>>; 3], s: [Self; 2], steps: u32, d: Det) -> i32;
    }

    macro_rules! api {
    ($t:ty, $sfx:tt) => {
        impl Api for $t {
            fn cw(r: $t, rc: $t, o: &mut $t, d: Det) -> i32 {
                api!(@c $sfx, rm_nbody_changeover_weight, rm_nbody_changeover_weight_f32, (r, rc, o, d))
            }
            fn cwd(r: $t, rc: $t, o: &mut $t, d: Det) -> i32 {
                api!(@c $sfx, rm_nbody_changeover_weight_derivative, rm_nbody_changeover_weight_derivative_f32, (r, rc, o, d))
            }
            fn mhr(a: [$t; 5], o: &mut $t, d: Det) -> i32 {
                api!(@c $sfx, rm_nbody_mutual_hill_radius, rm_nbody_mutual_hill_radius_f32, (a[0], a[1], a[2], a[3], a[4], o, d))
            }
            fn lct(b: [&V3<$t>; 4], rs: $t, dt: $t, p: &mut usize, o: &mut $t, d: Det) -> i32 {
                let a = (core::ptr::from_ref(b[0]), core::ptr::from_ref(b[1]), core::ptr::from_ref(b[2]), core::ptr::from_ref(b[3]));
                api!(@c $sfx, rm_nbody_linear_collision_time, rm_nbody_linear_collision_time_f32, (a.0, a.1, a.2, a.3, rs, dt, p, o, d))
            }
            fn merge(m1: $t, b1: [&V3<$t>; 2], m2: $t, b2: [&V3<$t>; 2], o: &mut [$t; 7], d: Det) -> i32 {
                api!(@c $sfx, rm_nbody_merge_pair, rm_nbody_merge_pair_f32, (m1, core::ptr::from_ref(b1[0]), core::ptr::from_ref(b1[1]), m2, core::ptr::from_ref(b2[0]), core::ptr::from_ref(b2[1]), o.as_mut_ptr(), d))
            }
            fn moi(mu: &[$t], pos: &[V3<$t>], o: &mut $t, d: Det) -> i32 {
                api!(@c $sfx, rm_nbody_moment_of_inertia, rm_nbody_moment_of_inertia_f32, (mu.as_ptr(), mu.len(), pos.as_ptr().cast(), pos.len(), o, d))
            }
            fn moir(mu: &[$t], pos: &[V3<$t>], vel: &[V3<$t>], o: &mut $t, d: Det) -> i32 {
                api!(@c $sfx, rm_nbody_moment_of_inertia_rate, rm_nbody_moment_of_inertia_rate_f32, (mu.as_ptr(), mu.len(), pos.as_ptr().cast(), pos.len(), vel.as_ptr().cast(), vel.len(), o, d))
            }
            fn tensor(mu: &[$t], pos: &[V3<$t>], o: &mut [$t; 9], d: Det) -> i32 {
                api!(@c $sfx, rm_nbody_inertia_tensor, rm_nbody_inertia_tensor_f32, (mu.as_ptr(), mu.len(), pos.as_ptr().cast(), pos.len(), o.as_mut_ptr(), d))
            }
            fn sma(mu: $t, dr: &V3<$t>, dv: &V3<$t>, o: &mut $t, d: Det) -> i32 {
                api!(@c $sfx, rm_nbody_pair_semi_major_axis, rm_nbody_pair_semi_major_axis_f32, (mu, core::ptr::from_ref(dr), core::ptr::from_ref(dv), o, d))
            }
            fn ecc(mu: $t, dr: &V3<$t>, dv: &V3<$t>, o: &mut $t, d: Det) -> i32 {
                api!(@c $sfx, rm_nbody_pair_eccentricity, rm_nbody_pair_eccentricity_f32, (mu, core::ptr::from_ref(dr), core::ptr::from_ref(dv), o, d))
            }
            fn mpp(mu: &[$t], pos: &[V3<$t>], vel: &[V3<$t>], o: &mut $t, d: Det) -> i32 {
                api!(@c $sfx, rm_nbody_min_pair_period, rm_nbody_min_pair_period_f32, (mu.as_ptr(), mu.len(), pos.as_ptr().cast(), pos.len(), vel.as_ptr().cast(), vel.len(), o, d))
            }
            fn kd(gm: $t, pos: &V3<$t>, vel: &V3<$t>, dt: $t, o: &mut [$t; 6], d: Det) -> i32 {
                api!(@c $sfx, rm_nbody_kepler_drift, rm_nbody_kepler_drift_f32, (gm, core::ptr::from_ref(pos), core::ptr::from_ref(vel), dt, o.as_mut_ptr(), d))
            }
            fn wh(mu: &[$t], w: &mut [Vec<V3<$t>>; 5], dt: $t, steps: u32, d: Det) -> i32 {
                let [p, v, a, jp, jv] = w.each_mut().map(|x| (x.as_mut_ptr(), x.len()));
                api!(@c $sfx, rm_nbody_wisdom_holman, rm_nbody_wisdom_holman_f32, (mu.as_ptr(), mu.len(), p.0, p.1, v.0, v.1, a.0, a.1, jp.0, jp.1, jv.0, jv.1, dt, steps, d))
            }
            fn lkc(mu: &[$t], w: &mut [Vec<V3<$t>>; 5], s: [$t; 2], steps: u32, d: Det) -> i32 {
                let [p, v, a, pc, vc] = w.each_mut().map(|x| (x.as_mut_ptr(), x.len()));
                api!(@c $sfx, rm_nbody_leapfrog_kdk_compensated, rm_nbody_leapfrog_kdk_compensated_f32, (mu.as_ptr(), mu.len(), p.0, p.1, v.0, v.1, a.0, a.1, pc.0, pc.1, vc.0, vc.1, s[0], s[1], steps, d))
            }
            fn s4(mu: &[$t], w: &mut [Vec<V3<$t>>; 3], s: [$t; 2], steps: u32, d: Det) -> i32 {
                let [p, v, a] = w.each_mut().map(|x| (x.as_mut_ptr(), x.len()));
                api!(@c $sfx, rm_nbody_suzuki4, rm_nbody_suzuki4_f32, (mu.as_ptr(), mu.len(), p.0, p.1, v.0, v.1, a.0, a.1, s[0], s[1], steps, d))
            }
            fn s6(mu: &[$t], w: &mut [Vec<V3<$t>>; 3], s: [$t; 2], steps: u32, d: Det) -> i32 {
                let [p, v, a] = w.each_mut().map(|x| (x.as_mut_ptr(), x.len()));
                api!(@c $sfx, rm_nbody_suzuki6, rm_nbody_suzuki6_f32, (mu.as_ptr(), mu.len(), p.0, p.1, v.0, v.1, a.0, a.1, s[0], s[1], steps, d))
            }
        }
    };
    (@c 64, $f64:ident, $f32:ident, ($($a:expr),*)) => {
        // SAFETY: every pointer comes from a live slice, array or reference of the stated length; writable ones are separate.
        unsafe { $f64($($a),*) }
    };
    (@c 32, $f64:ident, $f32:ident, ($($a:expr),*)) => {
        // SAFETY: every pointer comes from a live slice, array or reference of the stated length; writable ones are separate.
        unsafe { $f32($($a),*) }
    };
}

    api!(f64, 64);
    api!(f32, 32);

    fn num<T: Float>(s: &str) -> T {
        T::from_f64(s.parse().unwrap_or_else(|_| panic!("bad number {s:?}")))
    }

    fn nums<T: Float>(s: &str) -> Vec<T> {
        if s == "-" || s.is_empty() {
            Vec::new()
        } else {
            s.split(',').map(num).collect()
        }
    }

    fn vecs<T: Float>(s: &str, sep: char) -> Vec<V3<T>> {
        if s == "-" {
            return Vec::new();
        }
        s.split(sep)
            .map(|v| {
                let n: Vec<T> = nums(v);
                [n[0], n[1], n[2]]
            })
            .collect()
    }

    fn f(s: &str) -> f64 {
        s.parse().unwrap_or_else(|_| panic!("bad number {s:?}"))
    }

    fn zero_detail() -> RmNbodyErrorDetail {
        RmNbodyErrorDetail {
            code: -1,
            set: 9,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [7; 32],
            reason: [7; 128],
        }
    }

    fn field_of(d: &RmNbodyErrorDetail) -> String {
        let bytes: Vec<u8> = d
            .field
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| c.to_ne_bytes()[0])
            .collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// Checks one status code and detail against the `error` column.
    fn check_error(label: &str, column: &str, code: i32, d: &RmNbodyErrorDetail) {
        assert_eq!(
            rm_nbody_error_kind(code),
            if column == "NoValue" {
                RM_NBODY_NO_VALUE
            } else {
                RM_NBODY_INVALID_INPUT
            },
            "{label}: code {code}"
        );
        assert_eq!(d.code, code, "{label}: detail code");
        if let Some(name) = column.strip_prefix("InvalidInput:") {
            assert_eq!(field_of(d), name, "{label}: detail field");
        }
    }

    /// Runs `call` with a detail record; checks the detail, then returns the code.
    fn run(label: &str, column: &str, call: &mut dyn FnMut(Det) -> i32) -> bool {
        let mut d = zero_detail();
        let code = call(&raw mut d);
        let null_code = call(core::ptr::null_mut());
        assert_eq!(code, null_code, "{label}: code with null detail");
        if column == "-" {
            assert_eq!(code, 0, "{label}: expected success, detail {d:?}");
            true
        } else {
            check_error(label, column, code, &d);
            false
        }
    }

    fn within<T: Float>(label: &str, y: T, o: f64, k: f64, scale: f64) {
        let y = y.to_f64();
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!(
            y.is_finite() && (y - o).abs() <= bound,
            "{label}: {y} vs {o}, bound {bound}"
        );
    }

    /// Checks an independent X reference using the bounds of the fixture family.
    fn cross_check<T: Float>(label: &str, y: T, x: &str, o: f64, k: f64, scale: f64, family: &str) {
        if x == "-" {
            return;
        }
        let x = f(x);
        let roundoff = k * T::EPSILON.to_f64() * scale;
        let bound = match family {
            "inertia" => (k * T::EPSILON.to_f64()).max(1e-12) * scale,
            "split" => roundoff + (x - o).abs(),
            "conic" => roundoff + 0.05 * scale,
            _ => roundoff,
        };
        assert!(
            (y.to_f64() - x).abs() <= bound,
            "{label}: X {x}, got {y}, bound {bound}"
        );
    }

    fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
        text.lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
            .map(|l| l.split('\t').collect())
    }

    #[derive(Default, Debug)]
    struct Tally(std::collections::BTreeMap<String, (usize, usize, usize)>);

    impl Tally {
        fn add(&mut self, function: &str, error: &str) {
            let e = self.0.entry(function.to_string()).or_default();
            match error {
                "-" => e.0 += 1,
                "NoValue" => e.2 += 1,
                _ => {
                    assert!(error.starts_with("InvalidInput:"), "unknown error {error}");
                    e.1 += 1;
                }
            }
        }
    }

    fn changeover<T: Api>(text: &str, t: &mut Tally) {
        for r in rows(text) {
            let a: Vec<T> = nums(r[2]);
            let mut out = T::from_f64(-123.0);
            let label = format!("{} {}", r[0], r[1]);
            let ok = run(&label, r[3], &mut |d| match r[0] {
                "changeover_weight" => T::cw(a[0], a[1], &mut out, d),
                "changeover_weight_derivative" => T::cwd(a[0], a[1], &mut out, d),
                _ => T::mhr([a[0], a[1], a[2], a[3], a[4]], &mut out, d),
            });
            if ok {
                within(&label, out, f(r[4]), f(r[6]), f(r[5]));
                cross_check(&label, out, r[7], f(r[4]), f(r[6]), f(r[5]), "changeover");
            }
            t.add(r[0], r[3]);
        }
    }

    fn collision<T: Api>(text: &str, t: &mut Tally) {
        for r in rows(text) {
            let a: Vec<T> = nums(r[2]);
            let v = |i: usize| [a[i], a[i + 1], a[i + 2]];
            let label = format!("{} {}", r[0], r[1]);
            let ok = if r[0] == "linear_collision_time" {
                let (mut present, mut out) = (7_usize, T::from_f64(-123.0));
                let (b0, b1, b2, b3) = (v(0), v(3), v(6), v(9));
                let ok = run(&label, r[3], &mut |d| {
                    T::lct(
                        [&b0, &b1, &b2, &b3],
                        a[12],
                        a[13],
                        &mut present,
                        &mut out,
                        d,
                    )
                });
                if ok {
                    if r[4] == "none" {
                        assert_eq!(present, 0, "{label}");
                    } else {
                        assert_eq!(present, 1, "{label}");
                        let o = f(r[4]);
                        within(&label, out, o, 4.0, o.abs().max(1.0));
                    }
                }
                ok
            } else {
                let mut out = [T::from_f64(-123.0); 7];
                let (r1, v1, r2, v2) = (v(1), v(4), v(8), v(11));
                let ok = run(&label, r[3], &mut |d| {
                    T::merge(a[0], [&r1, &v1], a[7], [&r2, &v2], &mut out, d)
                });
                if ok {
                    within(&label, out[0], f(r[4]), 4.0, f(r[4]).abs().max(1.0));
                }
                ok
            };
            assert_eq!(ok, r[3] == "-", "{label}");
            t.add(r[0], r[3]);
        }
    }

    fn inertia<T: Api>(text: &str, t: &mut Tally) {
        for r in rows(text) {
            let mu: Vec<T> = nums(r[2]);
            let mut pos: Vec<V3<T>> = regroup(r[3]);
            let mut vel: Vec<V3<T>> = regroup(r[4]);
            if r[1] == "short_pos" {
                pos.pop();
            }
            if r[1] == "short_vel" {
                vel.pop();
            }
            let label = format!("{} {}", r[0], r[1]);
            let mut out = [T::from_f64(-123.0); 9];
            let ok = run(&label, r[5], &mut |d| match r[0] {
                "moment_of_inertia" => T::moi(&mu, &pos, &mut out[0], d),
                "moment_of_inertia_rate" => T::moir(&mu, &pos, &vel, &mut out[0], d),
                _ => T::tensor(&mu, &pos, &mut out, d),
            });
            if ok {
                let o: Vec<f64> = r[6].split(',').map(f).collect();
                let s: Vec<f64> = r[7].split(',').map(f).collect();
                let k = r[8].parse::<f64>().unwrap_or(16.0);
                assert_eq!(o.len(), s.len(), "{label}");
                let x: Vec<&str> = r[9].split(',').collect();
                assert_eq!(o.len(), x.len(), "{label}: X components");
                for (((y, o), s), x) in out.iter().zip(&o).zip(&s).zip(x) {
                    within(&label, *y, *o, k, *s);
                    cross_check(&label, *y, x, *o, k, *s, "inertia");
                }
            }
            t.add(r[0], r[5]);
        }
    }

    fn kepler<T: Api>(text: &str, t: &mut Tally) {
        let mut done = std::collections::BTreeSet::new();
        for r in rows(text) {
            let a: Vec<T> = nums(r[2]);
            let label = format!("{} {}", r[0], r[1]);
            let mut out = [T::from_f64(-123.0); 6];
            let ok = run(&label, r[5], &mut |d| {
                T::kd(
                    a[0],
                    &[a[1], a[2], a[3]],
                    &[a[4], a[5], a[6]],
                    a[7],
                    &mut out,
                    d,
                )
            });
            if ok {
                let i: usize = r[4].parse().unwrap_or(99);
                within(&format!("{label} [{i}]"), out[i], f(r[6]), f(r[8]), f(r[7]));
                cross_check(&label, out[i], r[9], f(r[6]), f(r[8]), f(r[7]), "conic");
            }
            if done.insert(format!("{}:{}:{}", r[1], r[4], r[5])) || ok {
                t.add(r[0], r[5]);
            }
        }
    }

    fn pair<T: Api>(text: &str, t: &mut Tally) {
        for r in rows(text) {
            let mu: Vec<T> = nums(r[2]);
            let (pos, vel): (Vec<V3<T>>, Vec<V3<T>>) = (vecs(r[3], ';'), vecs(r[4], ';'));
            let label = format!("{} {}", r[0], r[1]);
            let mut out = T::from_f64(-123.0);
            let ok = run(&label, r[5], &mut |d| match r[0] {
                "pair_semi_major_axis" => T::sma(mu[0], &pos[0], &vel[0], &mut out, d),
                "pair_eccentricity" => T::ecc(mu[0], &pos[0], &vel[0], &mut out, d),
                _ => T::mpp(&mu, &pos, &vel, &mut out, d),
            });
            if ok {
                within(&label, out, f(r[6]), f(r[8]), f(r[7]));
                cross_check(&label, out, r[9], f(r[6]), f(r[8]), f(r[7]), "conic");
            }
            t.add(r[0], r[5]);
        }
    }

    fn body_system<T: Float>(values: &str) -> (Vec<T>, Vec<V3<T>>, Vec<V3<T>>) {
        let b: Vec<T> = nums(values);
        let (mut mu, mut p, mut v) = (Vec::new(), Vec::new(), Vec::new());
        for c in b.chunks_exact(7) {
            mu.push(c[0]);
            p.push([c[1], c[2], c[3]]);
            v.push([c[4], c[5], c[6]]);
        }
        (mu, p, v)
    }

    fn systems_tsv(name: &str) -> String {
        let src = if name == "circular" { "kepler" } else { name };
        let line = include_str!("../../tests/fixtures/systems.tsv")
            .lines()
            .find(|l| l.split('\t').next() == Some(src))
            .unwrap_or_else(|| panic!("no system {name}"));
        line.split('\t').nth(2).unwrap_or("-").to_string()
    }

    fn output<T: Float>(p: &[V3<T>], v: &[V3<T>]) -> Vec<T> {
        p.iter()
            .zip(v)
            .flat_map(|(p, v)| p.iter().chain(v))
            .copied()
            .collect()
    }

    fn leapfrog<T: Api>(text: &str, t: &mut Tally) {
        let mut done = std::collections::BTreeSet::new();
        for r in rows(text) {
            let args: Vec<&str> = r[2].split(',').collect();
            let (mu, p, v) = fresh::<T>(r[3]);
            let n = mu.len();
            let mut w = [
                p,
                v,
                vec![[T::NAN; 3]; n],
                vec![[T::ZERO; 3]; n],
                vec![[T::ZERO; 3]; n],
            ];
            for (i, name) in ["pos", "vel", "acc", "pos_c", "vel_c"]
                .into_iter()
                .enumerate()
            {
                if r[1] == format!("short_{name}") {
                    w[i].pop();
                }
                if r[1] == format!("nan_{name}") {
                    w[i][0][1] = T::NAN;
                }
                if r[1] == format!("inf_{name}") {
                    w[i][0][2] = T::from_f64(f64::INFINITY);
                }
            }
            let label = format!("{} {}", r[0], r[1]);
            let base = w.clone();
            let ok = run(&label, r[5], &mut |d| {
                let mut w = base.clone();
                T::lkc(
                    &mu,
                    &mut w,
                    [num(args[0]), num(args[1])],
                    args[2].parse().unwrap_or(0),
                    d,
                )
            });
            // The writable arrays change on each call: the first call has run, so run once more from fresh state is not needed;
            // the run helper calls twice, so compare only the state of a separate fresh run below.
            if ok {
                let (mu, p, v) = fresh::<T>(r[3]);
                let mut w = [
                    p,
                    v,
                    vec![[T::NAN; 3]; n],
                    vec![[T::ZERO; 3]; n],
                    vec![[T::ZERO; 3]; n],
                ];
                let mut dd = zero_detail();
                assert_eq!(
                    T::lkc(
                        &mu,
                        &mut w,
                        [num(args[0]), num(args[1])],
                        args[2].parse().unwrap_or(0),
                        &raw mut dd
                    ),
                    0
                );
                let y = output(&w[0], &w[1]);
                let i: usize = r[4].parse().unwrap_or(9999);
                within(&format!("{label} [{i}]"), y[i], f(r[6]), f(r[8]), f(r[7]));
                cross_check(&label, y[i], r[9], f(r[6]), f(r[8]), f(r[7]), "split");
            }
            if done.insert(format!("{}:{}", r[1], r[5])) || ok {
                t.add(r[0], r[5]);
            }
        }
    }

    fn fresh<T: Float>(name: &str) -> (Vec<T>, Vec<V3<T>>, Vec<V3<T>>) {
        let (mut mu, p, mut v) = body_system::<T>(&systems_tsv(name));
        if name == "circular" {
            mu[1] = T::ZERO;
            v[1] = [T::ZERO, T::ONE, T::ZERO];
        }
        (mu, p, v)
    }

    fn suzuki<T: Api>(text: &str, t: &mut Tally) {
        let mut done = std::collections::BTreeSet::new();
        for r in rows(text) {
            let args: Vec<&str> = r[2].split(',').collect();
            let prefix = format!("# system\t{}\t", r[3]);
            let values = text
                .lines()
                .find_map(|l| l.strip_prefix(&prefix))
                .unwrap_or("-");
            let (mu, p, v) = body_system::<T>(values);
            let n = mu.len();
            let build = || {
                let mut w = [p.clone(), v.clone(), vec![[T::NAN; 3]; n]];
                for (i, name) in ["pos", "vel", "acc"].into_iter().enumerate() {
                    if r[1] == format!("short_{name}") {
                        w[i].pop();
                    }
                }
                w
            };
            let steps: u32 = args[2].parse().unwrap_or(0);
            let s = [num::<T>(args[0]), num::<T>(args[1])];
            let label = format!("{} {}", r[0], r[1]);
            let call = |w: &mut [Vec<V3<T>>; 3], d: Det| {
                if r[0] == "suzuki4" {
                    T::s4(&mu, w, s, steps, d)
                } else {
                    T::s6(&mu, w, s, steps, d)
                }
            };
            let ok = run(&label, r[5], &mut |d| call(&mut build(), d));
            if ok {
                let mut w = build();
                let mut dd = zero_detail();
                assert_eq!(call(&mut w, &raw mut dd), 0, "{label}");
                let y = output(&w[0], &w[1]);
                let i: usize = r[4].parse().unwrap_or(9999);
                within(&format!("{label} [{i}]"), y[i], f(r[6]), f(r[8]), f(r[7]));
                cross_check(&label, y[i], r[9], f(r[6]), f(r[8]), f(r[7]), "split");
            }
            if done.insert(format!("{}:{}:{}", r[0], r[1], r[5])) || ok {
                t.add(r[0], r[5]);
            }
        }
    }

    /// Builds the failing input of a named `wisdom_holman` error case, as the core test does.
    fn wh_error<T: Api>(case: &str) -> (Vec<T>, [Vec<V3<T>>; 5], T) {
        let mut mu = vec![T::ONE, T::from_f64(0.001)];
        let mut p = vec![[T::ZERO; 3], [T::ONE, T::ZERO, T::ZERO]];
        let mut v = vec![[T::ZERO; 3], [T::ZERO, T::ONE, T::ZERO]];
        let (mut a, mut jp, mut jv) = (p.clone(), p.clone(), p.clone());
        let mut dt = T::from_f64(0.01);
        match case {
            "empty" => mu.clear(),
            "negative_mu" => mu[1] = -T::ONE,
            "nan_mu" => mu[1] = T::NAN,
            "central_zero" => mu[0] = T::ZERO,
            "short_pos" => p.truncate(1),
            "nan_pos" => p[0][0] = T::NAN,
            "short_vel" => v.truncate(1),
            "nan_vel" => v[0][0] = T::NAN,
            "short_acc" => a.truncate(1),
            "nan_dt" => dt = T::NAN,
            "short_jpos" => jp.truncate(1),
            "short_jvel" => jv.truncate(1),
            "collision" => p[1] = p[0],
            "inner_zero" => {
                mu.push(T::ZERO);
                p.push([T::HALF, T::ZERO, T::ZERO]);
                mu[1] = T::ONE;
                for s in [&mut v, &mut a, &mut jp, &mut jv] {
                    s.push([T::ZERO; 3]);
                }
            }
            "overflow" => mu.fill(T::from_f64(if size_of::<T>() == 4 { 3e38 } else { 1e308 })),
            _ => panic!("unknown case {case}"),
        }
        (mu, [p, v, a, jp, jv], dt)
    }

    fn wisdom<T: Api>(text: &str, t: &mut Tally) {
        for r in rows(text) {
            let label = format!("{} {}", r[0], r[1]);
            let ok = if r[7] == "-" {
                let mu: Vec<T> = nums(r[2]);
                let (p, v) = (regroup::<T>(r[3]), regroup::<T>(r[4]));
                let (dt, steps): (T, u32) = (num(r[5]), r[6].parse().unwrap_or(0));
                let mut w = [p.clone(), v.clone(), p.clone(), p.clone(), p.clone()];
                let mut dd = zero_detail();
                let code = T::wh(&mu, &mut w, dt, steps, &raw mut dd);
                assert_eq!(code, 0, "{label}: detail {dd:?}");
                let y = output(&w[0], &w[1]);
                let o: Vec<f64> = r[8].split(',').map(f).collect();
                assert_eq!(y.len(), o.len(), "{label}");
                let x: Vec<&str> = r[11].split(',').collect();
                assert_eq!(y.len(), x.len(), "{label}: X components");
                for ((y, o), x) in y.iter().zip(&o).zip(x) {
                    within(&label, *y, *o, f(r[10]), f(r[9]));
                    cross_check(&label, *y, x, *o, f(r[10]), f(r[9]), "conic");
                }
                true
            } else {
                run(&label, r[7], &mut |d| {
                    let (mu, mut w, dt) = wh_error::<T>(r[1]);
                    T::wh(&mu, &mut w, dt, 1, d)
                })
            };
            assert_eq!(ok, r[7] == "-", "{label}");
            t.add(r[0], r[7]);
        }
    }

    fn regroup<T: Float>(s: &str) -> Vec<V3<T>> {
        nums::<T>(s)
            .chunks_exact(3)
            .map(|c| [c[0], c[1], c[2]])
            .collect()
    }

    fn replay_all<T: Api>(files: [&str; 5], wh_file: &str, lf: &str, sz: &str) -> Tally {
        let mut t = Tally::default();
        changeover::<T>(files[0], &mut t);
        collision::<T>(files[1], &mut t);
        inertia::<T>(files[2], &mut t);
        kepler::<T>(files[3], &mut t);
        pair::<T>(files[4], &mut t);
        wisdom::<T>(wh_file, &mut t);
        leapfrog::<T>(lf, &mut t);
        suzuki::<T>(sz, &mut t);
        t
    }

    const FUNCTIONS: [&str; 16] = [
        "changeover_weight",
        "changeover_weight_derivative",
        "mutual_hill_radius",
        "linear_collision_time",
        "merge_pair",
        "moment_of_inertia",
        "moment_of_inertia_rate",
        "inertia_tensor",
        "kepler_drift",
        "pair_semi_major_axis",
        "pair_eccentricity",
        "min_pair_period",
        "wisdom_holman",
        "leapfrog_kdk_compensated",
        "suzuki4",
        "suzuki6",
    ];

    fn assert_covered(t: &Tally) {
        for name in FUNCTIONS {
            let (ok, _, _) = t.0.get(name).copied().unwrap_or_default();
            assert!(ok > 0, "{name}: no value row replayed: {t:?}");
        }
        // Functions whose fixtures have error rows.
        for name in FUNCTIONS
            .iter()
            .filter(|n| !["linear_collision_time", "merge_pair"].contains(n))
        {
            let (_, bad, _) = t.0.get(*name).copied().unwrap_or_default();
            assert!(bad > 0, "{name}: no error row replayed: {t:?}");
        }
    }

    /// Given tests/data/*.tsv, when the C replay runs in f64, then every row meets its tolerance.
    #[test]
    fn replay_later_functions_f64() {
        let t = replay_all::<f64>(
            [
                include_str!("../../tests/data/changeover.tsv"),
                include_str!("../../tests/data/collision.tsv"),
                include_str!("../../tests/data/inertia.tsv"),
                include_str!("../../tests/data/kepler_drift.tsv"),
                include_str!("../../tests/data/pair_elements.tsv"),
            ],
            include_str!("../../tests/data/wisdom_holman.tsv"),
            include_str!("../../tests/data/leapfrog_compensated.tsv"),
            include_str!("../../tests/data/suzuki.tsv"),
        );
        assert_covered(&t);
    }

    /// Given tests/data/*_f32.tsv, when the C replay runs in f32, then every row meets its tolerance.
    #[test]
    fn replay_later_functions_f32() {
        let t = replay_all::<f32>(
            [
                include_str!("../../tests/data/changeover_f32.tsv"),
                include_str!("../../tests/data/collision_f32.tsv"),
                include_str!("../../tests/data/inertia_f32.tsv"),
                include_str!("../../tests/data/kepler_drift_f32.tsv"),
                include_str!("../../tests/data/pair_elements_f32.tsv"),
            ],
            include_str!("../../tests/data/wisdom_holman_f32.tsv"),
            include_str!("../../tests/data/leapfrog_compensated_f32.tsv"),
            include_str!("../../tests/data/suzuki_f32.tsv"),
        );
        assert_covered(&t);
    }

    /// Given invalid input or no value for the two functions without error rows, when C runs, then
    /// the status is `RM_NBODY_INVALID_INPUT` or `RM_NBODY_NO_VALUE`.
    fn explicit_errors<T: Api>() {
        let (z, x) = ([T::ZERO; 3], [T::ONE, T::ZERO, T::ZERO]);
        let bad = [T::NAN, T::ZERO, T::ZERO];
        let (mut present, mut out) = (0_usize, T::ZERO);
        let mut d = zero_detail();
        let code = T::lct(
            [&bad, &z, &x, &z],
            T::ONE,
            T::ONE,
            &mut present,
            &mut out,
            &raw mut d,
        );
        check_error("linear_collision_time nan", "InvalidInput:r1", code, &d);
        let mut m = [T::ZERO; 7];
        let mut d = zero_detail();
        let code = T::merge(T::NAN, [&z, &z], T::ONE, [&x, &z], &mut m, &raw mut d);
        assert_eq!(rm_nbody_error_kind(code), RM_NBODY_INVALID_INPUT);
        let mut d = zero_detail();
        let code = T::merge(T::ZERO, [&z, &z], T::ZERO, [&x, &z], &mut m, &raw mut d);
        check_error("merge_pair massless", "NoValue", code, &d);
    }

    #[test]
    fn explicit_errors_both_types() {
        explicit_errors::<f64>();
        explicit_errors::<f32>();
    }
}
