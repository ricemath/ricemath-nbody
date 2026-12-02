//! Given fixture calls on private arrays, concurrent C results must equal a serial run.
use ricemath_nbody::Float;
use ricemath_nbody_capi::*;
use std::io::Write;

const SYSTEMS: &str = include_str!("../../tests/fixtures/systems.tsv");
const FUNCTIONS: &[&str] = &[
    "accelerations",
    "energy",
    "leapfrog_kdk",
    "closest_pair",
    "hill_radius",
];

struct Case {
    function: String,
    label: String,
    system: String,
    args: Vec<f64>,
    bodies: Vec<[f64; 7]>,
}
fn numbers(text: &str) -> Vec<f64> {
    text.split(',')
        .filter(|n| *n != "-")
        .map(|n| n.parse().expect("fixture number"))
        .collect()
}
fn read(text: &str) -> Vec<Case> {
    let mut cases: Vec<Case> = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let fields: Vec<&str> = line.split('\t').collect();
        let [function, label, args, system, ..] = fields.as_slice() else {
            panic!("fixture columns")
        };
        if !FUNCTIONS.contains(function)
            || cases
                .last()
                .is_some_and(|c| c.function == *function && c.label == *label)
        {
            continue;
        }
        let bodies = if *system == "-" {
            Vec::new()
        } else {
            let row = SYSTEMS
                .lines()
                .find(|l| l.split('\t').next() == Some(system))
                .expect("fixture system");
            numbers(row.split('\t').nth(2).expect("system values"))
                .chunks_exact(7)
                .map(|b| b.try_into().expect("body columns"))
                .collect()
        };
        cases.push(Case {
            function: (*function).to_string(),
            label: (*label).to_string(),
            system: (*system).to_string(),
            args: numbers(args),
            bodies,
        });
    }
    cases
}
fn detail(word: u32) -> RmNbodyErrorDetail {
    RmNbodyErrorDetail {
        code: i32::try_from(word).expect("small marker"),
        set: word,
        expected: u64::from(word),
        found: u64::from(word),
        index: u64::from(word),
        expected_value: f64::from(word),
        found_value: f64::from(word),
        field: [i8::try_from(word).expect("small marker"); 32],
        reason: [i8::try_from(word).expect("small marker"); 128],
    }
}
type ResultBits = (i32, Vec<u64>, RmNbodyErrorDetail);
macro_rules! runner {
    ($name:ident, $t:ty, $acc:ident, $energy:ident, $step:ident, $pair:ident, $hill:ident) => {
        fn $name(c: &Case) -> ResultBits {
            let mu: Vec<$t> = c.bodies.iter().map(|b| <$t>::from_f64(b[0])).collect();
            let mut p: Vec<[$t; 3]> = c
                .bodies
                .iter()
                .map(|b| {
                    [
                        <$t>::from_f64(b[1]),
                        <$t>::from_f64(b[2]),
                        <$t>::from_f64(b[3]),
                    ]
                })
                .collect();
            let mut v: Vec<[$t; 3]> = c
                .bodies
                .iter()
                .map(|b| {
                    [
                        <$t>::from_f64(b[4]),
                        <$t>::from_f64(b[5]),
                        <$t>::from_f64(b[6]),
                    ]
                })
                .collect();
            let mut a = vec![[<$t>::from_f64(-123.0); 3]; mu.len()];
            match c.label.as_str() {
                "short_pos" => {
                    p.pop();
                }
                "short_vel" => {
                    v.pop();
                }
                "short_acc" => {
                    a.pop();
                }
                _ => {}
            }
            let arg = |k| <$t>::from_f64(c.args.get(k).copied().unwrap_or(f64::NAN));
            let (mut out, mut i, mut j) = (<$t>::from_f64(-123.0), 123_usize, 123_usize);
            let mut d = detail(7);
            // SAFETY: arrays and outputs are private, disjoint, aligned and valid for their stated lengths.
            let code = unsafe {
                match c.function.as_str() {
                    "accelerations" => $acc(
                        mu.as_ptr(),
                        mu.len(),
                        p.as_ptr(),
                        p.len(),
                        arg(0),
                        a.as_mut_ptr(),
                        a.len(),
                        &raw mut d,
                    ),
                    "energy" => $energy(
                        mu.as_ptr(),
                        mu.len(),
                        p.as_ptr(),
                        p.len(),
                        v.as_ptr(),
                        v.len(),
                        arg(0),
                        &raw mut out,
                        &raw mut d,
                    ),
                    "leapfrog_kdk" => $step(
                        mu.as_ptr(),
                        mu.len(),
                        p.as_mut_ptr(),
                        p.len(),
                        v.as_mut_ptr(),
                        v.len(),
                        a.as_mut_ptr(),
                        a.len(),
                        arg(0),
                        arg(1),
                        c.args
                            .get(2)
                            .expect("steps")
                            .to_string()
                            .parse()
                            .expect("integer steps"),
                        &raw mut d,
                    ),
                    "closest_pair" => $pair(
                        p.as_ptr(),
                        p.len(),
                        &raw mut i,
                        &raw mut j,
                        &raw mut out,
                        &raw mut d,
                    ),
                    "hill_radius" => {
                        $hill(arg(0), arg(1), arg(2), arg(3), &raw mut out, &raw mut d)
                    }
                    _ => unreachable!(),
                }
            };
            if code == 0 {
                assert_eq!(d, detail(0));
            }
            let mut bits: Vec<u64> = mu
                .iter()
                .chain(p.iter().flatten())
                .chain(v.iter().flatten())
                .chain(a.iter().flatten())
                .chain(std::iter::once(&out))
                .map(|x| x.to_bits().into())
                .collect();
            bits.extend([
                u64::try_from(i).expect("index"),
                u64::try_from(j).expect("index"),
            ]);
            (code, bits, d)
        }
    };
}
runner!(
    run64,
    f64,
    rm_nbody_accelerations,
    rm_nbody_energy,
    rm_nbody_leapfrog_kdk,
    rm_nbody_closest_pair,
    rm_nbody_hill_radius
);
runner!(
    run32,
    f32,
    rm_nbody_accelerations_f32,
    rm_nbody_energy_f32,
    rm_nbody_leapfrog_kdk_f32,
    rm_nbody_closest_pair_f32,
    rm_nbody_hill_radius_f32
);

/// Given both precisions and error cases, when four threads replay three rounds from
/// different offsets, then every code, result bit and error detail equals the serial call.
#[test]
fn concurrent_calls_match_serial() -> Result<(), std::io::Error> {
    type Run = fn(&Case) -> ResultBits;
    let runs: [(&str, Run); 2] = [
        (include_str!("../../tests/fixtures/cases.tsv"), run64),
        (include_str!("../../tests/fixtures/cases_f32.tsv"), run32),
    ];
    for (text, run) in runs {
        let cases = read(text);
        assert_eq!(cases.len(), 91);
        for system in ["coincident", "negmu", "nanpos"] {
            assert!(cases.iter().any(|c| c.system == system));
        }
        for label in ["short_pos", "short_vel", "short_acc"] {
            assert!(cases.iter().any(|c| c.label == label));
        }
        let serial: Vec<_> = cases.iter().map(run).collect();
        assert!(serial.iter().any(|r| r.0 != 0));
        std::thread::scope(|scope| {
            for thread in 0..4 {
                let (cases, serial) = (&cases, &serial);
                scope.spawn(move || {
                    for _ in 0..3 {
                        for offset in 0..cases.len() {
                            let at = (offset + thread * cases.len() / 4) % cases.len();
                            let c = &cases[at];
                            assert_eq!(
                                run(c),
                                serial[at],
                                "{} {} thread {thread}",
                                c.function,
                                c.label
                            );
                        }
                    }
                });
            }
        });
        writeln!(
            std::io::stderr(),
            "thread replay: {} serial calls, {} concurrent calls",
            cases.len(),
            cases.len() * 12
        )?;
    }
    Ok(())
}
