//! The Rust examples of the guide page "Numbers with an uncertainty" run here, and their output is
//! compared with the output that the page shows.

use ricemath_nbody::timescales::hill_radius_u;
use ricemath_nbody::uncertain::Measured;

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

// The text block that follows the marker on the page.
fn page_output(marker: &str) -> String {
    let (_, rest) = PAGE.split_once(marker).expect("marker is on the page");
    let (_, rest) = rest.split_once("```text\n").expect("output block");
    let (out, _) = rest.split_once("```").expect("end of output block");
    out.to_owned()
}

fn plain_and_uncertain() -> Result<String, Box<dyn core::error::Error>> {
    // Plain call.
    let plain = ricemath_nbody::hill_radius(1.0_f64, 0.1, 1e-3, 1.0)?;
    // Uncertain call: one Measured (value, std_dev) for each input, in the same order.
    let measured = hill_radius_u(
        Measured::new(1.0, 0.01)?,
        Measured::new(0.1, 0.01)?,
        Measured::exact(1e-3),
        Measured::exact(1.0),
    )?;
    Ok(format!(
        "{plain}\n{} {}\n",
        measured.value, measured.std_dev
    ))
}

fn near_a_limit() -> Result<String, Box<dyn core::error::Error>> {
    // e = 0.99 with a std_dev of 0.01 is within 2 standard deviations of the limit 1.
    let r = hill_radius_u(
        Measured::exact(1.0_f64),
        Measured::new(0.99, 0.01)?,
        Measured::exact(1e-3),
        Measured::exact(1.0),
    )?;
    Ok(format!("{r}\n"))
}

#[test]
fn guide_example_plain_and_uncertain_matches_page() {
    let got = plain_and_uncertain().unwrap();
    assert_eq!(got, page_output("<!-- example: plain-and-uncertain -->"));
}

#[test]
fn guide_example_warning_matches_page() {
    let got = near_a_limit().unwrap();
    assert_eq!(got, page_output("<!-- example: warning -->"));
}

#[test]
fn guide_example_code_is_on_the_page() {
    for line in [
        "let plain = ricemath_nbody::hill_radius(1.0_f64, 0.1, 1e-3, 1.0)?;",
        "let measured = hill_radius_u(",
        "Measured::new(1.0, 0.01)?,",
        "Measured::exact(1e-3),",
    ] {
        assert!(PAGE.contains(line), "missing on the page: {line}");
    }
}

#[test]
fn guide_values_have_the_bits_of_the_plain_call() {
    let plain = ricemath_nbody::hill_radius(1.0_f64, 0.1, 1e-3, 1.0).unwrap();
    let u = hill_radius_u(
        Measured::new(1.0_f64, 0.01).unwrap(),
        Measured::new(0.1, 0.01).unwrap(),
        Measured::exact(1e-3),
        Measured::exact(1.0),
    )
    .unwrap();
    assert_eq!(u.value.to_bits(), plain.to_bits());
}
