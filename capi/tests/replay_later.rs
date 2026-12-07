//! Replays `tests/data/*.tsv` through the exported C functions for the 16 later functions
//! (changeover, collision, inertia, Kepler drift, pair elements, Wisdom-Holman, compensated
//! leapfrog, suzuki4 and suzuki6). A value row meets its route tolerance (`k eps scale`); an error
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

    fn regroup<T: Float>(s: &str) -> Vec<V3<T>> {
        nums::<T>(s)
            .chunks_exact(3)
            .map(|c| [c[0], c[1], c[2]])
            .collect()
    }

    fn vecs<T: Float>(s: &str) -> Vec<V3<T>> {
        s.split(';')
            .filter(|_| s != "-")
            .map(|v| regroup::<T>(v)[0])
            .collect()
    }

    fn zero_detail() -> RmNbodyErrorDetail {
        // SAFETY: a plain C struct of integers, floats and character arrays; all zero bytes are valid.
        let mut d: RmNbodyErrorDetail = unsafe { core::mem::zeroed() };
        d.code = -1;
        d
    }

    fn field_of(d: &RmNbodyErrorDetail) -> String {
        let end = d
            .field
            .iter()
            .position(|c| *c == 0)
            .unwrap_or(d.field.len());
        let bytes: Vec<u8> = d.field[..end].iter().map(|c| c.to_ne_bytes()[0]).collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// Checks one status code and detail against the `error` column.
    fn check_error(label: &str, column: &str, code: i32, d: &RmNbodyErrorDetail) {
        let kind = if column == "NoValue" {
            RM_NBODY_NO_VALUE
        } else {
            RM_NBODY_INVALID_INPUT
        };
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
        assert_eq!(
            code,
            call(core::ptr::null_mut()),
            "{label}: code with null detail"
        );
        if column == "-" {
            assert_eq!(code, 0, "{label}: expected success, detail {d:?}");
        } else {
            check_error(label, column, code, &d);
        }
        column == "-"
    }

    fn within<T: Float>(label: &str, y: T, o: f64, k: f64, scale: f64) {
        let (y, bound) = (y.to_f64(), k * T::EPSILON.to_f64() * scale);
        assert!(
            y.is_finite() && (y - o).abs() <= bound,
            "{label}: {y} vs {o}, bound {bound}"
        );
    }

    fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
        text.lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
            .map(|l| l.split('\t').collect())
    }

    /// Per function: (value rows, invalid-input rows, no-value rows) replayed.
    type Tally = std::collections::BTreeMap<String, (usize, usize, usize)>;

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
                // Rows without scale and `k` columns use `k = 4` and the oracle magnitude (at least 1).
                let k = r.get(oc + 2).map_or(4.0, |k| k.parse().unwrap_or(16.0));
                let scales: Vec<&str> = r.get(oc + 1).map_or(vec![], |s| s.split(',').collect());
                let os: Vec<&str> = r[oc].split(',').filter(|o| *o != "none").collect();
                assert_eq!(ys.len(), os.len(), "{label}");
                for (i, (y, o)) in ys.iter().zip(os).enumerate() {
                    let s = scales.get(i).or(scales.first());
                    let scale = s.map_or(f(o).abs().max(1.0), |s| f(s));
                    within(&label, *y, f(o), k, scale);
                    if let Some(x) = r.get(oc + 3).filter(|x| **x != "-") {
                        let xs: Vec<&str> = x.split(',').collect();
                        assert_eq!(xs.len(), ys.len(), "{label}: route X components");
                        let factor = k * T::EPSILON.to_f64();
                        let bound = if r[0].contains("inertia") {
                            factor.max(1e-12) * scale
                        } else {
                            (0.05 + factor) * scale
                        };
                        assert!(
                            (y.to_f64() - f(xs[i])).abs() <= bound,
                            "{label}: route X component {i}, bound {bound}"
                        );
                    }
                }
            }
            let e = t.entry(r[0].to_string()).or_default();
            let known = r[ec] == "-" || r[ec] == "NoValue" || r[ec].starts_with("InvalidInput:");
            assert!(known, "unknown error {}", r[ec]);
            if r[ec] == "-" {
                e.0 += 1;
            } else if r[ec] == "NoValue" {
                e.2 += 1;
            } else {
                e.1 += 1;
            }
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
        rep::<T>(text, t, (3, 4), |r, d| {
            let a: Vec<T> = nums(r[2]);
            let v = |i: usize| [a[i], a[i + 1], a[i + 2]];
            let (mut present, mut out) = (7_usize, T::from_f64(-123.0));
            if r[0] == "linear_collision_time" {
                let b = [&v(0), &v(3), &v(6), &v(9)];
                let code = T::lct(b, a[12], a[13], &mut present, &mut out, d);
                (code, if present == 1 { vec![out] } else { vec![] })
            } else {
                let mut m = [out; 7];
                (
                    T::merge(a[0], [&v(1), &v(4)], a[7], [&v(8), &v(11)], &mut m, d),
                    vec![m[0]],
                )
            }
        });
    }

    fn inertia<T: Api>(text: &str, t: &mut Tally) {
        rep::<T>(text, t, (5, 6), |r, d| {
            let mu: Vec<T> = nums(r[2]);
            let (mut pos, mut vel) = (regroup::<T>(r[3]), regroup::<T>(r[4]));
            if r[1] == "short_pos" {
                pos.pop();
            }
            if r[1] == "short_vel" {
                vel.pop();
            }
            let mut out = [T::from_f64(-123.0); 9];
            let (code, n) = match r[0] {
                "moment_of_inertia" => (T::moi(&mu, &pos, &mut out[0], d), 1),
                "moment_of_inertia_rate" => (T::moir(&mu, &pos, &vel, &mut out[0], d), 1),
                _ => (T::tensor(&mu, &pos, &mut out, d), 9),
            };
            (code, out[..n].to_vec())
        });
    }

    fn kepler<T: Api>(text: &str, t: &mut Tally) {
        rep::<T>(text, t, (5, 6), |r, d| {
            let (a, mut out) = (nums::<T>(r[2]), [T::from_f64(-123.0); 6]);
            let code = T::kd(
                a[0],
                &[a[1], a[2], a[3]],
                &[a[4], a[5], a[6]],
                a[7],
                &mut out,
                d,
            );
            (code, pick(&out[..], r[4]))
        });
    }

    fn pair<T: Api>(text: &str, t: &mut Tally) {
        rep::<T>(text, t, (5, 6), |r, d| {
            let mu: Vec<T> = nums(r[2]);
            let (pos, vel, mut out) = (vecs::<T>(r[3]), vecs::<T>(r[4]), T::from_f64(-123.0));
            let code = match r[0] {
                "pair_semi_major_axis" => T::sma(mu[0], &pos[0], &vel[0], &mut out, d),
                "pair_eccentricity" => T::ecc(mu[0], &pos[0], &vel[0], &mut out, d),
                _ => T::mpp(&mu, &pos, &vel, &mut out, d),
            };
            (code, vec![out])
        });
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

    fn output<T: Float>(p: &[V3<T>], v: &[V3<T>]) -> Vec<T> {
        p.iter()
            .zip(v)
            .flat_map(|(p, v)| p.iter().chain(v))
            .copied()
            .collect()
    }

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
        rep::<T>(text, t, (5, 6), |r, d| {
            let a: Vec<&str> = r[2].split(',').collect();
            let (mu, p, v) = fresh::<T>(r[3]);
            let (nan, zero) = (vec![[T::NAN; 3]; mu.len()], vec![[T::ZERO; 3]; mu.len()]);
            let mut w = [p, v, nan, zero.clone(), zero];
            fault(r[1], ["pos", "vel", "acc", "pos_c", "vel_c"], &mut w);
            let s = [T::from_f64(f(a[0])), T::from_f64(f(a[1]))];
            let code = T::lkc(&mu, &mut w, s, a[2].parse().unwrap_or(0), d);
            (code, pick(&output(&w[0], &w[1]), r[4]))
        });
    }

    fn pick<T: Float>(y: &[T], index: &str) -> Vec<T> {
        index
            .parse::<usize>()
            .ok()
            .and_then(|i| y.get(i).copied())
            .into_iter()
            .collect()
    }

    fn suzuki<T: Api>(text: &str, t: &mut Tally) {
        rep::<T>(text, t, (5, 6), |r, d| {
            let a: Vec<&str> = r[2].split(',').collect();
            let prefix = format!("# system\t{}\t", r[3]);
            let values = text
                .lines()
                .find_map(|l| l.strip_prefix(&prefix))
                .unwrap_or("-");
            let (mu, p, v) = body_system::<T>(values);
            let mut w = [p, v, vec![[T::NAN; 3]; mu.len()]];
            fault(r[1], ["pos", "vel", "acc"], &mut w);
            let s = [T::from_f64(f(a[0])), T::from_f64(f(a[1]))];
            let call = if r[0] == "suzuki4" { T::s4 } else { T::s6 };
            let code = call(&mu, &mut w, s, a[2].parse().unwrap_or(0), d);
            (code, pick(&output(&w[0], &w[1]), r[4]))
        });
    }

    /// Builds the failing input of a named `wisdom_holman` error case, as the core test does.
    fn wh_error<T: Float>(case: &str) -> (Vec<T>, W<T, 5>, T) {
        let mut mu = vec![T::ONE, T::from_f64(0.001)];
        let p = vec![[T::ZERO; 3], [T::ONE, T::ZERO, T::ZERO]];
        let v = vec![[T::ZERO; 3], [T::ZERO, T::ONE, T::ZERO]];
        let mut w = [p.clone(), v, p.clone(), p.clone(), p];
        let mut dt = T::from_f64(0.01);
        fault(case, ["pos", "vel", "acc", "jpos", "jvel"], &mut w);
        match case {
            "empty" => mu.clear(),
            "negative_mu" => mu[1] = -T::ONE,
            "nan_mu" => mu[1] = T::NAN,
            "central_zero" => mu[0] = T::ZERO,
            "nan_dt" => dt = T::NAN,
            "collision" => w[0][1] = w[0][0],
            "inner_zero" => {
                mu.push(T::ZERO);
                for s in &mut w {
                    s.push([T::ZERO; 3]);
                }
                w[0][2] = [T::HALF, T::ZERO, T::ZERO];
                mu[1] = T::ONE;
            }
            "overflow" => mu.fill(T::from_f64(if size_of::<T>() == 4 { 3e38 } else { 1e308 })),
            _ => assert!(case.contains('_'), "unknown case {case}"),
        }
        (mu, w, dt)
    }

    fn wisdom<T: Api>(text: &str, t: &mut Tally) {
        rep::<T>(text, t, (7, 8), |r, d| {
            if r[7] != "-" {
                let (mu, mut w, dt) = wh_error::<T>(r[1]);
                return (T::wh(&mu, &mut w, dt, 1, d), Vec::new());
            }
            let (mu, p, v) = (nums::<T>(r[2]), regroup::<T>(r[3]), regroup::<T>(r[4]));
            let mut w = [p.clone(), v, p.clone(), p.clone(), p];
            let code = T::wh(
                &mu,
                &mut w,
                T::from_f64(f(r[5])),
                r[6].parse().unwrap_or(0),
                d,
            );
            (code, output(&w[0], &w[1]))
        });
    }

    /// All 16 functions replayed with a value row; all but the two collision functions (checked in
    /// `explicit_errors`) replayed with an error row.
    fn assert_covered(t: &Tally) {
        assert_eq!(t.len(), 16, "{t:?}");
        assert!(
            t.values().all(|v| v.0 > 0),
            "a function has no value row: {t:?}"
        );
        for (name, counts) in t {
            if name != "linear_collision_time" && name != "merge_pair" {
                assert!(counts.1 > 0, "{name}: no InvalidInput row");
            }
        }
        assert!(t.values().any(|v| v.2 > 0), "no NoValue row: {t:?}");
    }

    /// Given `tests/data` of one float type, when the C replay runs, every row meets its tolerance.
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

    /// Given bad input for the two functions without error rows, C gives the invalid or no-value status.
    fn explicit_errors<T: Api>() {
        let (z, x) = ([T::ZERO; 3], [T::ONE, T::ZERO, T::ZERO]);
        let bad = [T::NAN, T::ZERO, T::ZERO];
        let (mut present, mut out, mut m) = (0_usize, T::ZERO, [T::ZERO; 7]);
        run("lct nan", "InvalidInput:r1", &mut |d| {
            T::lct(
                [&bad, &z, &x, &z],
                T::ONE,
                T::ONE,
                &mut present,
                &mut out,
                d,
            )
        });
        run("merge nan", "InvalidInput:mu1", &mut |d| {
            T::merge(T::NAN, [&z, &z], T::ONE, [&x, &z], &mut m, d)
        });
        run("merge massless", "NoValue", &mut |d| {
            T::merge(T::ZERO, [&z, &z], T::ZERO, [&x, &z], &mut m, d)
        });
    }

    #[test]
    fn explicit_errors_both_types() {
        explicit_errors::<f64>();
        explicit_errors::<f32>();
    }

    const FRESH: &str = include_str!("../../tests/sverif/generated/fresh_points.tsv");

    /// Families of the fresh table that this C replay covers; every other family stays explicit.
    const FRESH_COVERED: [&str; 3] = ["momentum", "energy", "hill_radius"];
    /// Families of the fresh table that no C fresh replay covers yet (unresolved, listed on purpose).
    const FRESH_UNCOVERED: [&str; 32] = [
        "angular_momentum",
        "center_of_mass",
        "min_free_fall_time",
        "min_crossing_time",
        "accelerations",
        "changeover_weight",
        "changeover_weight_derivative",
        "closest_pair",
        "from_jacobi",
        "inertia_tensor",
        "linear_closest_approach",
        "linear_collision_time",
        "merge_pair",
        "min_pair_period",
        "moment_of_inertia",
        "moment_of_inertia_rate",
        "mutual_hill_radius",
        "pair_eccentricity",
        "pair_semi_major_axis",
        "to_center_of_mass_frame",
        "to_jacobi",
        "virial_ratio",
        "kepler_drift",
        "leapfrog_dkd",
        "leapfrog_kdk",
        "leapfrog_kdk_compensated",
        "suzuki4",
        "suzuki6",
        "triple_jump6",
        "triple_jump8",
        "wisdom_holman",
        "yoshida4",
    ];

    fn fresh_rows(ty: &str, name: &str) -> Vec<(Vec<f64>, usize, f64, f64)> {
        let rows: Vec<_> = FRESH
            .lines()
            .filter(|l| !l.starts_with('#'))
            .skip(1)
            .filter_map(|l| {
                let c: Vec<&str> = l.split('\t').collect();
                (c[0] == name && c[1] == ty).then(|| {
                    (
                        c[2].split(' ').map(f).collect(),
                        c[3].parse().unwrap(),
                        f(c[4]),
                        f(c[5]),
                    )
                })
            })
            .collect();
        assert!(rows.len() >= 3, "{name} {ty}: too few fresh rows");
        rows
    }

    /// Given the fresh points, when C replays them, each value meets its independent bound.
    fn fresh_c<T: Api + CFresh>(ty: &str) {
        let t = T::from_f64;
        let tri = |x: &[f64]| -> Vec<V3<T>> {
            x.chunks(3).map(|c| [t(c[0]), t(c[1]), t(c[2])]).collect()
        };
        for (x, idx, o, s) in fresh_rows(ty, "momentum") {
            let n: usize = format!("{}", x[0]).parse().unwrap();
            let mu: Vec<T> = x[1..=n].iter().map(|&v| t(v)).collect();
            let vel = tri(&x[1 + n..]);
            let mut out = [T::ZERO; 3];
            assert_eq!(T::c_momentum(&mu, &vel, &mut out, core::ptr::null_mut()), 0);
            within("momentum", out[idx], o, 16.0, s);
        }
        for (x, _, o, s) in fresh_rows(ty, "energy") {
            let n: usize = format!("{}", x[0]).parse().unwrap();
            let mu: Vec<T> = x[2..2 + n].iter().map(|&v| t(v)).collect();
            let (pos, vel) = (tri(&x[2 + n..2 + 4 * n]), tri(&x[2 + 4 * n..]));
            let mut out = T::ZERO;
            let code = T::c_energy(&mu, &pos, &vel, t(x[1]), &mut out, core::ptr::null_mut());
            assert_eq!(code, 0);
            within("energy", out, o, 16.0, s);
        }
        for (x, _, o, s) in fresh_rows(ty, "hill_radius") {
            let mut out = T::ZERO;
            let code = T::c_hill(
                t(x[0]),
                t(x[1]),
                t(x[2]),
                t(x[3]),
                &mut out,
                core::ptr::null_mut(),
            );
            assert_eq!(code, 0);
            within("hill_radius", out, o, 16.0, s);
        }
    }

    /// C calls of the first-release families, one trait for both precisions.
    trait CFresh: Float {
        fn c_momentum(mu: &[Self], v: &[V3<Self>], o: &mut [Self; 3], d: Det) -> i32;
        fn c_energy(
            mu: &[Self],
            p: &[V3<Self>],
            v: &[V3<Self>],
            e: Self,
            o: &mut Self,
            d: Det,
        ) -> i32;
        fn c_hill(a: Self, e: Self, mb: Self, mc: Self, o: &mut Self, d: Det) -> i32;
        fn c_hill_null_out(d: Det) -> i32;
    }
    macro_rules! cfresh {
        ($t:ty, $m:ident, $e:ident, $h:ident) => {
            impl CFresh for $t {
                fn c_momentum(mu: &[Self], v: &[V3<Self>], o: &mut [Self; 3], d: Det) -> i32 {
                    // SAFETY: pointers come from live slices and arrays of the stated lengths.
                    unsafe { $m(mu.as_ptr(), mu.len(), v.as_ptr().cast(), v.len(), o, d) }
                }
                fn c_energy(
                    mu: &[Self],
                    p: &[V3<Self>],
                    v: &[V3<Self>],
                    e: Self,
                    o: &mut Self,
                    d: Det,
                ) -> i32 {
                    // SAFETY: pointers come from live slices and a live reference of the stated lengths.
                    unsafe {
                        $e(
                            mu.as_ptr(),
                            mu.len(),
                            p.as_ptr().cast(),
                            p.len(),
                            v.as_ptr().cast(),
                            v.len(),
                            e,
                            o,
                            d,
                        )
                    }
                }
                fn c_hill(a: Self, e: Self, mb: Self, mc: Self, o: &mut Self, d: Det) -> i32 {
                    // SAFETY: `o` is a live reference; `d` is null or a live detail record.
                    unsafe { $h(a, e, mb, mc, o, d) }
                }
                fn c_hill_null_out(d: Det) -> i32 {
                    // SAFETY: a null output pointer is the case under test; the function checks it.
                    unsafe { $h(1.0, 0.1, 1e-3, 1.0, core::ptr::null_mut(), d) }
                }
            }
        };
    }
    cfresh!(
        f64,
        rm_nbody_momentum,
        rm_nbody_energy,
        rm_nbody_hill_radius
    );
    cfresh!(
        f32,
        rm_nbody_momentum_f32,
        rm_nbody_energy_f32,
        rm_nbody_hill_radius_f32
    );

    #[test]
    fn fresh_points_replay_through_c_f64() {
        fresh_c::<f64>("f64");
    }

    #[test]
    fn fresh_points_replay_through_c_f32() {
        fresh_c::<f32>("f32");
    }

    /// Given the fresh table, covered plus uncovered families are exactly its families.
    #[test]
    fn fresh_coverage_is_enumerated() {
        let mut seen: Vec<&str> = FRESH
            .lines()
            .filter(|l| !l.starts_with('#'))
            .skip(1)
            .map(|l| l.split('\t').next().unwrap())
            .collect();
        seen.sort_unstable();
        seen.dedup();
        let mut listed: Vec<&str> = FRESH_COVERED.into_iter().chain(FRESH_UNCOVERED).collect();
        listed.sort_unstable();
        assert_eq!(seen, listed);
    }

    /// Given invalid input, C gives the core variant and field; a null pointer gives the null status.
    fn c_contracts<T: Api + CFresh>() {
        let mut out = T::ZERO;
        run("hill a=0", "InvalidInput:a", &mut |d| {
            T::c_hill(
                T::ZERO,
                T::from_f64(0.1),
                T::from_f64(1e-3),
                T::ONE,
                &mut out,
                d,
            )
        });
        run("hill e=1", "InvalidInput:e", &mut |d| {
            T::c_hill(T::ONE, T::ONE, T::from_f64(1e-3), T::ONE, &mut out, d)
        });
        let z = [[T::ZERO; 3]; 2];
        run("energy coincident", "NoValue", &mut |d| {
            T::c_energy(&[T::ONE, T::ONE], &z, &z, T::ZERO, &mut out, d)
        });
        run("energy empty", "InvalidInput:mu", &mut |d| {
            T::c_energy(&[], &[], &[], T::ZERO, &mut out, d)
        });
        let mut o3 = [T::ZERO; 3];
        run("momentum mismatch", "InvalidInput:vel", &mut |d| {
            T::c_momentum(&[T::ONE, T::ONE], &z[..1], &mut o3, d)
        });
        let mut d = zero_detail();
        let code = T::c_hill_null_out(&raw mut d);
        assert_eq!(
            rm_nbody_error_kind(code),
            RM_NBODY_NULL_POINTER,
            "null out pointer"
        );
        assert_eq!(T::c_hill_null_out(core::ptr::null_mut()), code);
    }

    #[test]
    fn c_error_contracts_both_types() {
        c_contracts::<f64>();
        c_contracts::<f32>();
    }
}
