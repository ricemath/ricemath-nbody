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
    type W<T, const N: usize> = [Vec<V3<T>>; N];

    /// Declares the trait of C calls and its f64 and f32 impls from one table: name, parameters,
    /// the two C symbols and the C argument list.
    macro_rules! api {
        ($($n:ident($($p:ident: $pt:ty),*) = $f64:ident / $f32:ident($($a:expr),*);)*) => {
            trait Api: Float { $(fn $n($($p: $pt),*) -> i32;)* }
            impl Api for f64 { $(fn $n($($p: $pt),*) -> i32 {
                // SAFETY: every pointer comes from a live slice, array or reference of the stated length.
                unsafe { $f64($($a),*) }
            })* }
            impl Api for f32 { $(fn $n($($p: $pt),*) -> i32 {
                // SAFETY: every pointer comes from a live slice, array or reference of the stated length.
                unsafe { $f32($($a),*) }
            })* }
        };
    }

    api! {
        cw(r: Self, rc: Self, o: &mut Self, d: Det) = rm_nbody_changeover_weight / rm_nbody_changeover_weight_f32(r, rc, o, d);
        cwd(r: Self, rc: Self, o: &mut Self, d: Det) = rm_nbody_changeover_weight_derivative / rm_nbody_changeover_weight_derivative_f32(r, rc, o, d);
        mhr(a: [Self; 5], o: &mut Self, d: Det) = rm_nbody_mutual_hill_radius / rm_nbody_mutual_hill_radius_f32(a[0], a[1], a[2], a[3], a[4], o, d);
        lct(b: [&V3<Self>; 4], rs: Self, dt: Self, p: &mut usize, o: &mut Self, d: Det) = rm_nbody_linear_collision_time / rm_nbody_linear_collision_time_f32(core::ptr::from_ref(b[0]), core::ptr::from_ref(b[1]), core::ptr::from_ref(b[2]), core::ptr::from_ref(b[3]), rs, dt, p, o, d);
        merge(m1: Self, b1: [&V3<Self>; 2], m2: Self, b2: [&V3<Self>; 2], o: &mut [Self; 7], d: Det) = rm_nbody_merge_pair / rm_nbody_merge_pair_f32(m1, core::ptr::from_ref(b1[0]), core::ptr::from_ref(b1[1]), m2, core::ptr::from_ref(b2[0]), core::ptr::from_ref(b2[1]), o.as_mut_ptr(), d);
        moi(mu: &[Self], pos: &[V3<Self>], o: &mut Self, d: Det) = rm_nbody_moment_of_inertia / rm_nbody_moment_of_inertia_f32(mu.as_ptr(), mu.len(), pos.as_ptr().cast(), pos.len(), o, d);
        moir(mu: &[Self], pos: &[V3<Self>], vel: &[V3<Self>], o: &mut Self, d: Det) = rm_nbody_moment_of_inertia_rate / rm_nbody_moment_of_inertia_rate_f32(mu.as_ptr(), mu.len(), pos.as_ptr().cast(), pos.len(), vel.as_ptr().cast(), vel.len(), o, d);
        tensor(mu: &[Self], pos: &[V3<Self>], o: &mut [Self; 9], d: Det) = rm_nbody_inertia_tensor / rm_nbody_inertia_tensor_f32(mu.as_ptr(), mu.len(), pos.as_ptr().cast(), pos.len(), o.as_mut_ptr(), d);
        sma(mu: Self, dr: &V3<Self>, dv: &V3<Self>, o: &mut Self, d: Det) = rm_nbody_pair_semi_major_axis / rm_nbody_pair_semi_major_axis_f32(mu, core::ptr::from_ref(dr), core::ptr::from_ref(dv), o, d);
        ecc(mu: Self, dr: &V3<Self>, dv: &V3<Self>, o: &mut Self, d: Det) = rm_nbody_pair_eccentricity / rm_nbody_pair_eccentricity_f32(mu, core::ptr::from_ref(dr), core::ptr::from_ref(dv), o, d);
        mpp(mu: &[Self], pos: &[V3<Self>], vel: &[V3<Self>], o: &mut Self, d: Det) = rm_nbody_min_pair_period / rm_nbody_min_pair_period_f32(mu.as_ptr(), mu.len(), pos.as_ptr().cast(), pos.len(), vel.as_ptr().cast(), vel.len(), o, d);
        kd(gm: Self, pos: &V3<Self>, vel: &V3<Self>, dt: Self, o: &mut [Self; 6], d: Det) = rm_nbody_kepler_drift / rm_nbody_kepler_drift_f32(gm, core::ptr::from_ref(pos), core::ptr::from_ref(vel), dt, o.as_mut_ptr(), d);
        wh(mu: &[Self], w: &mut W<Self, 5>, dt: Self, steps: u32, d: Det) = rm_nbody_wisdom_holman / rm_nbody_wisdom_holman_f32(mu.as_ptr(), mu.len(), w[0].as_mut_ptr(), w[0].len(), w[1].as_mut_ptr(), w[1].len(), w[2].as_mut_ptr(), w[2].len(), w[3].as_mut_ptr(), w[3].len(), w[4].as_mut_ptr(), w[4].len(), dt, steps, d);
        lkc(mu: &[Self], w: &mut W<Self, 5>, s: [Self; 2], steps: u32, d: Det) = rm_nbody_leapfrog_kdk_compensated / rm_nbody_leapfrog_kdk_compensated_f32(mu.as_ptr(), mu.len(), w[0].as_mut_ptr(), w[0].len(), w[1].as_mut_ptr(), w[1].len(), w[2].as_mut_ptr(), w[2].len(), w[3].as_mut_ptr(), w[3].len(), w[4].as_mut_ptr(), w[4].len(), s[0], s[1], steps, d);
        s4(mu: &[Self], w: &mut W<Self, 3>, s: [Self; 2], steps: u32, d: Det) = rm_nbody_suzuki4 / rm_nbody_suzuki4_f32(mu.as_ptr(), mu.len(), w[0].as_mut_ptr(), w[0].len(), w[1].as_mut_ptr(), w[1].len(), w[2].as_mut_ptr(), w[2].len(), s[0], s[1], steps, d);
        s6(mu: &[Self], w: &mut W<Self, 3>, s: [Self; 2], steps: u32, d: Det) = rm_nbody_suzuki6 / rm_nbody_suzuki6_f32(mu.as_ptr(), mu.len(), w[0].as_mut_ptr(), w[0].len(), w[1].as_mut_ptr(), w[1].len(), w[2].as_mut_ptr(), w[2].len(), s[0], s[1], steps, d);
    }

    fn f(s: &str) -> f64 {
        s.parse().unwrap_or_else(|_| panic!("bad number {s:?}"))
    }

    fn nums<T: Float>(s: &str) -> Vec<T> {
        if s == "-" || s.is_empty() {
            return Vec::new();
        }
        s.split(',').map(|x| T::from_f64(f(x))).collect()
    }

    /// Groups a flat number list into vectors of three.
    fn regroup<T: Float>(s: &str) -> Vec<V3<T>> {
        nums::<T>(s).chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
    }

    /// Reads `a;b;c` vectors, each a comma list of three.
    fn vecs<T: Float>(s: &str) -> Vec<V3<T>> {
        s.split(';').filter(|_| s != "-").map(|v| regroup::<T>(v)[0]).collect()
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
        let end = d.field.iter().position(|c| *c == 0).unwrap_or(d.field.len());
        let bytes: Vec<u8> = d.field[..end].iter().map(|c| c.to_ne_bytes()[0]).collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// Checks one status code and detail against the `error` column.
    fn check_error(label: &str, column: &str, code: i32, d: &RmNbodyErrorDetail) {
        let kind = if column == "NoValue" { RM_NBODY_NO_VALUE } else { RM_NBODY_INVALID_INPUT };
        assert_eq!(rm_nbody_error_kind(code), kind, "{label}: code {code}");
        assert_eq!(d.code, code, "{label}: detail code");
        if let Some(name) = column.strip_prefix("InvalidInput:") {
            assert_eq!(field_of(d), name, "{label}: detail field");
        }
    }

    /// Calls with a detail record, then with none; checks both, and returns true on success.
    /// The closure builds its own state, so the second call starts fresh.
    fn run(label: &str, column: &str, call: &mut dyn FnMut(Det) -> i32) -> bool {
        let mut d = zero_detail();
        let code = call(&raw mut d);
        assert_eq!(code, call(core::ptr::null_mut()), "{label}: code with null detail");
        if column == "-" {
            assert_eq!(code, 0, "{label}: expected success, detail {d:?}");
        } else {
            check_error(label, column, code, &d);
        }
        column == "-"
    }

    fn within<T: Float>(label: &str, y: T, o: f64, k: f64, scale: f64) {
        let (y, bound) = (y.to_f64(), k * T::EPSILON.to_f64() * scale);
        assert!(y.is_finite() && (y - o).abs() <= bound, "{label}: {y} vs {o}, bound {bound}");
    }

    /// Checks `y` against the oracle, scale and `k` columns 6, 7 and 8 of a row.
    fn chk<T: Float>(label: &str, y: T, r: &[&str]) {
        within(label, y, f(r[6]), f(r[8]), f(r[7]));
    }

    fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
        text.lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
            .map(|l| l.split('\t').collect())
    }

    /// Per function: (value rows, error rows) replayed.
    #[derive(Default, Debug)]
    struct Tally(std::collections::BTreeMap<String, (usize, usize)>);

    impl Tally {
        fn add(&mut self, function: &str, error: &str) {
            let e = self.0.entry(function.to_string()).or_default();
            if error == "-" {
                e.0 += 1;
            } else {
                let known = error == "NoValue" || error.starts_with("InvalidInput:");
                assert!(known, "unknown error {error}");
                e.1 += 1;
            }
        }
    }

    /// Replays the rows of one file. `call` runs the C function on a row and gives its status and the
    /// values to compare with the oracle list in column `oc` (scale in `oc + 1`, `k` in `oc + 2`);
    /// the status is checked against column `ec`.
    fn rep<T: Float>(
        text: &str,
        t: &mut Tally,
        (ec, oc): (usize, usize),
        mut call: impl FnMut(&[&str], Det) -> (i32, Vec<T>),
    ) {
        for r in rows(text) {
            let label = format!("{} {}", r[0], r[1]);
            let mut ys = Vec::new();
            let ok = run(&label, r[ec], &mut |d| {
                let (code, y) = call(&r, d);
                ys = y;
                code
            });
            if ok {
                let k = r[oc + 2].parse().unwrap_or(16.0);
                assert_eq!(ys.len(), r[oc].split(',').count(), "{label}");
                let (o, s) = (r[oc].split(','), r[oc + 1].split(',').cycle());
                for ((y, o), s) in ys.iter().zip(o).zip(s) {
                    within(&label, *y, f(o), k, f(s));
                }
            }
            t.add(r[0], r[ec]);
        }
    }

    fn changeover<T: Api>(text: &str, t: &mut Tally) {
        rep::<T>(text, t, (3, 4), |r, d| {
            let (a, mut out) = (nums::<T>(r[2]), T::from_f64(-123.0));
            let code = match r[0] {
                "changeover_weight" => T::cw(a[0], a[1], &mut out, d),
                "changeover_weight_derivative" => T::cwd(a[0], a[1], &mut out, d),
                _ => T::mhr([a[0], a[1], a[2], a[3], a[4]], &mut out, d),
            };
            (code, vec![out])
        });
    }

    fn collision<T: Api>(text: &str, t: &mut Tally) {
        for r in rows(text) {
            let a: Vec<T> = nums(r[2]);
            let v = |i: usize| [a[i], a[i + 1], a[i + 2]];
            let label = format!("{} {}", r[0], r[1]);
            let (mut present, mut out) = (7_usize, T::from_f64(-123.0));
            let mut m = [out; 7];
            let (b0, b1, b2, b3) = (v(0), v(3), v(6), v(9));
            let (r1, v1, r2, v2) = (v(1), v(4), v(8), v(11));
            let lin = r[0] == "linear_collision_time";
            let ok = run(&label, r[3], &mut |d| {
                if lin {
                    T::lct([&b0, &b1, &b2, &b3], a[12], a[13], &mut present, &mut out, d)
                } else {
                    T::merge(a[0], [&r1, &v1], a[7], [&r2, &v2], &mut m, d)
                }
            });
            if ok && lin && r[4] == "none" {
                assert_eq!(present, 0, "{label}");
            } else if ok {
                let (y, o) = if lin { (out, f(r[4])) } else { (m[0], f(r[4])) };
                assert!(!lin || present == 1, "{label}");
                within(&label, y, o, 4.0, o.abs().max(1.0));
            }
            t.add(r[0], r[3]);
        }
    }

    fn inertia<T: Api>(text: &str, t: &mut Tally) {
        for r in rows(text) {
            let mu: Vec<T> = nums(r[2]);
            let (mut pos, mut vel) = (regroup::<T>(r[3]), regroup::<T>(r[4]));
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
                let (o, s) = (r[6].split(','), r[7].split(','));
                let k = r[8].parse::<f64>().unwrap_or(16.0);
                assert_eq!(o.clone().count(), s.clone().count(), "{label}");
                for ((y, o), s) in out.iter().zip(o).zip(s) {
                    within(&label, *y, f(o), k, f(s));
                }
            }
            t.add(r[0], r[5]);
        }
    }

    fn kepler<T: Api>(text: &str, t: &mut Tally) {
        for r in rows(text) {
            let a: Vec<T> = nums(r[2]);
            let label = format!("{} {}", r[0], r[1]);
            let mut out = [T::from_f64(-123.0); 6];
            let ok = run(&label, r[5], &mut |d| {
                T::kd(a[0], &[a[1], a[2], a[3]], &[a[4], a[5], a[6]], a[7], &mut out, d)
            });
            if ok {
                chk(&format!("{label} [{}]", r[4]), out[r[4].parse::<usize>().unwrap_or(99)], &r);
            }
            t.add(r[0], r[5]);
        }
    }

    fn pair<T: Api>(text: &str, t: &mut Tally) {
        for r in rows(text) {
            let mu: Vec<T> = nums(r[2]);
            let (pos, vel) = (vecs::<T>(r[3]), vecs::<T>(r[4]));
            let label = format!("{} {}", r[0], r[1]);
            let mut out = T::from_f64(-123.0);
            let ok = run(&label, r[5], &mut |d| match r[0] {
                "pair_semi_major_axis" => T::sma(mu[0], &pos[0], &vel[0], &mut out, d),
                "pair_eccentricity" => T::ecc(mu[0], &pos[0], &vel[0], &mut out, d),
                _ => T::mpp(&mu, &pos, &vel, &mut out, d),
            });
            if ok {
                chk(&label, out, &r);
            }
            t.add(r[0], r[5]);
        }
    }

    /// Splits a flat `mu pos(3) vel(3)` list of bodies into three arrays.
    fn body_system<T: Float>(values: &str) -> (Vec<T>, Vec<V3<T>>, Vec<V3<T>>) {
        let (mut mu, mut p, mut v) = (Vec::new(), Vec::new(), Vec::new());
        for c in nums::<T>(values).chunks_exact(7) {
            mu.push(c[0]);
            p.push([c[1], c[2], c[3]]);
            v.push([c[4], c[5], c[6]]);
        }
        (mu, p, v)
    }

    /// A system of `tests/fixtures/systems.tsv`; `circular` is `kepler` with a massless body 1.
    fn fresh<T: Float>(name: &str) -> (Vec<T>, Vec<V3<T>>, Vec<V3<T>>) {
        let src = if name == "circular" { "kepler" } else { name };
        let line = include_str!("../../tests/fixtures/systems.tsv")
            .lines()
            .find(|l| l.split('\t').next() == Some(src))
            .unwrap_or_else(|| panic!("no system {name}"));
        let (mut mu, p, mut v) = body_system::<T>(line.split('\t').nth(2).unwrap_or("-"));
        if name == "circular" {
            mu[1] = T::ZERO;
            v[1] = [T::ZERO, T::ONE, T::ZERO];
        }
        (mu, p, v)
    }

    /// Positions then velocities of each body, in one list.
    fn output<T: Float>(p: &[V3<T>], v: &[V3<T>]) -> Vec<T> {
        p.iter().zip(v).flat_map(|(p, v)| p.iter().chain(v)).copied().collect()
    }

    /// Applies the `short_<name>` fault of a row to the workspace arrays.
    fn fault<T: Float, const N: usize>(case: &str, names: [&str; N], w: &mut W<T, N>) {
        for (i, name) in names.into_iter().enumerate() {
            if case == format!("short_{name}") {
                w[i].pop();
            }
            if case == format!("nan_{name}") {
                w[i][0][1] = T::NAN;
            }
            if case == format!("inf_{name}") {
                w[i][0][2] = T::from_f64(f64::INFINITY);
            }
        }
    }

    fn leapfrog<T: Api>(text: &str, t: &mut Tally) {
        for r in rows(text) {
            let a: Vec<&str> = r[2].split(',').collect();
            let (mu, p, v) = fresh::<T>(r[3]);
            let n = mu.len();
            let (nan, zero) = (vec![[T::NAN; 3]; n], vec![[T::ZERO; 3]; n]);
            let mut base = [p, v, nan, zero.clone(), zero];
            fault(r[1], ["pos", "vel", "acc", "pos_c", "vel_c"], &mut base);
            let s = [T::from_f64(f(a[0])), T::from_f64(f(a[1]))];
            let (label, mut y) = (format!("{} {}", r[0], r[1]), Vec::new());
            let ok = run(&label, r[5], &mut |d| {
                let mut w = base.clone();
                let code = T::lkc(&mu, &mut w, s, a[2].parse().unwrap_or(0), d);
                y = output(&w[0], &w[1]);
                code
            });
            if ok {
                chk(&format!("{label} [{}]", r[4]), y[r[4].parse::<usize>().unwrap_or(9999)], &r);
            }
            t.add(r[0], r[5]);
        }
    }

    fn suzuki<T: Api>(text: &str, t: &mut Tally) {
        for r in rows(text) {
            let a: Vec<&str> = r[2].split(',').collect();
            let prefix = format!("# system\t{}\t", r[3]);
            let values = text.lines().find_map(|l| l.strip_prefix(&prefix)).unwrap_or("-");
            let (mu, p, v) = body_system::<T>(values);
            let mut base = [p, v, vec![[T::NAN; 3]; mu.len()]];
            fault(r[1], ["pos", "vel", "acc"], &mut base);
            let s = [T::from_f64(f(a[0])), T::from_f64(f(a[1]))];
            let steps: u32 = a[2].parse().unwrap_or(0);
            let (label, mut y) = (format!("{} {}", r[0], r[1]), Vec::new());
            let ok = run(&label, r[5], &mut |d| {
                let mut w = base.clone();
                let call = if r[0] == "suzuki4" { T::s4 } else { T::s6 };
                let code = call(&mu, &mut w, s, steps, d);
                y = output(&w[0], &w[1]);
                code
            });
            if ok {
                chk(&format!("{label} [{}]", r[4]), y[r[4].parse::<usize>().unwrap_or(9999)], &r);
            }
            t.add(r[0], r[5]);
        }
    }

    /// Builds the failing input of a named `wisdom_holman` error case, as the core test does.
    fn wh_error<T: Float>(case: &str) -> (Vec<T>, W<T, 5>, T) {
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
            if r[7] == "-" {
                let mu: Vec<T> = nums(r[2]);
                let (p, v) = (regroup::<T>(r[3]), regroup::<T>(r[4]));
                let mut w = [p.clone(), v, p.clone(), p.clone(), p];
                let (dt, steps) = (T::from_f64(f(r[5])), r[6].parse().unwrap_or(0));
                let code = T::wh(&mu, &mut w, dt, steps, core::ptr::null_mut());
                assert_eq!(code, 0, "{label}");
                for (y, o) in output(&w[0], &w[1]).iter().zip(r[8].split(',')) {
                    within(&label, *y, f(o), f(r[10]), f(r[9]));
                }
            } else {
                run(&label, r[7], &mut |d| {
                    let (mu, mut w, dt) = wh_error::<T>(r[1]);
                    T::wh(&mu, &mut w, dt, 1, d)
                });
            }
            t.add(r[0], r[7]);
        }
    }

    /// All 16 functions replayed with a value row; all but the two collision functions (checked in
    /// `explicit_errors`) replayed with an error row.
    fn assert_covered(t: &Tally) {
        assert_eq!(t.0.len(), 16, "{t:?}");
        assert!(t.0.values().all(|v| v.0 > 0), "a function has no value row: {t:?}");
        assert!(t.0.values().filter(|v| v.1 == 0).count() <= 2, "no error row: {t:?}");
    }

    /// Given the `tests/data` files of one float type, when the C replay runs, then every row
    /// meets its tolerance.
    macro_rules! replay {
        ($name:ident, $t:ty, $sfx:literal) => {
            #[test]
            fn $name() {
                macro_rules! data {
                    ($f:literal) => {
                        include_str!(concat!("../../tests/data/", $f, $sfx, ".tsv"))
                    };
                }
                let mut t = Tally::default();
                changeover::<$t>(data!("changeover"), &mut t);
                collision::<$t>(data!("collision"), &mut t);
                inertia::<$t>(data!("inertia"), &mut t);
                kepler::<$t>(data!("kepler_drift"), &mut t);
                pair::<$t>(data!("pair_elements"), &mut t);
                wisdom::<$t>(data!("wisdom_holman"), &mut t);
                leapfrog::<$t>(data!("leapfrog_compensated"), &mut t);
                suzuki::<$t>(data!("suzuki"), &mut t);
                assert_covered(&t);
            }
        };
    }

    replay!(replay_later_functions_f64, f64, "");
    replay!(replay_later_functions_f32, f32, "_f32");

    /// Given invalid input or no value for the two functions without error rows, when C runs, then
    /// the status is `RM_NBODY_INVALID_INPUT` or `RM_NBODY_NO_VALUE`.
    fn explicit_errors<T: Api>() {
        let (z, x) = ([T::ZERO; 3], [T::ONE, T::ZERO, T::ZERO]);
        let bad = [T::NAN, T::ZERO, T::ZERO];
        let (mut present, mut out, mut m) = (0_usize, T::ZERO, [T::ZERO; 7]);
        let mut d = zero_detail();
        let code = T::lct([&bad, &z, &x, &z], T::ONE, T::ONE, &mut present, &mut out, &raw mut d);
        check_error("linear_collision_time nan", "InvalidInput:r1", code, &d);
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
