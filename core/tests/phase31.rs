// SPDX-License-Identifier: GPL-3.0-or-later
//! Phase 31: Euler continued fractions, proved by summing their series exactly.

use bforthen::euler;

/// Sum of the series as text, or "-" if there is no summed split.
fn sum_of(a: &[i64], b: &[i64]) -> String {
    euler::prove(a, b)
        .and_then(|p| p.sum.map(|s| s.show()))
        .unwrap_or_else(|| "-".into())
}

#[test]
fn classic_euler_fractions() {
    // 1/ζ(2): a = 2n² + 2n + 1, b = −n⁴
    assert_eq!(sum_of(&[1, 2, 2], &[0, 0, 0, 0, -1]), "ζ(2)");
    // 1/ζ(3): a = 2n³ + 3n² + 3n + 1, b = −n⁶
    assert_eq!(sum_of(&[1, 3, 3, 2], &[0, 0, 0, 0, 0, 0, -1]), "ζ(3)");
    // 1/ln 2: a = 3n² + 5n + 2, b = −2n⁴ − 2n³
    let p = euler::prove(&[2, 5, 3], &[0, 0, 0, -2, -2]).unwrap();
    assert_eq!(p.sum.as_ref().unwrap().show(), "ln 2");
    assert_eq!(p.closed_form().unwrap(), "1/ln 2");
    assert!(p.checked);
    assert!(p.matches("ln2", [1, 0, 0, 1]));
    assert!(!p.matches("ln2", [2, 0, 0, 1]));
}

#[test]
fn zeta2_tail_family() {
    // a = 2n² + (c + 2)n + (c + 1), b = −n³(n + c): x = 1/(ζ(2) − 1 − 1/4 − … − 1/c²)
    let mut h = (0i64, 1i64);
    for c in 0..=8i64 {
        if c > 0 {
            h = add(h, (1, c * c));
        }
        let p = euler::prove(&[c + 1, c + 2, 2], &[0, 0, 0, -c, -1]).unwrap();
        let want = if c == 0 {
            "ζ(2)".to_string()
        } else {
            format!("ζ(2) − {}", show(h))
        };
        assert_eq!(p.sum.as_ref().unwrap().show(), want, "c = {c}");
        assert!(p.checked, "c = {c}");
    }
}

#[test]
fn ln2_family_and_dilogarithm() {
    // a = 3n² + (c + 4)n + 2, b = −2n³(n + c); c = 0 gives 1/Li₂(1/2)
    let p = euler::prove(&[2, 4, 3], &[0, 0, 0, 0, -2]).unwrap();
    assert_eq!(p.sum.as_ref().unwrap().show(), "ζ(2)/2 − (ln 2)²/2");
    assert!(p.checked);
    for c in 1..=6i64 {
        let p = euler::prove(&[2, c + 4, 3], &[0, 0, 0, -2 * c, -2]).unwrap();
        let s = p.sum.as_ref().unwrap().show();
        let head = if c == 1 {
            "ln 2".to_string()
        } else {
            format!("ln 2/{c}")
        };
        assert!(s.starts_with(&head), "c = {c}: {s}");
        assert!(p.checked, "c = {c}: {s}");
    }
}

#[test]
fn non_euler_fractions_are_not_claimed() {
    // Apéry: a = 34n³ + 51n² + 27n + 5, b = −n⁶
    let p = euler::prove(&[5, 27, 51, 34], &[0, 0, 0, 0, 0, 0, -1]);
    assert!(p.is_none(), "{p:?}");
    // Apéry for ζ(2): a = 11n² + 11n + 3, b = n⁴
    assert!(euler::prove(&[3, 11, 11], &[0, 0, 0, 0, 1]).is_none());
}

fn add(a: (i64, i64), b: (i64, i64)) -> (i64, i64) {
    let (n, d) = (a.0 * b.1 + b.0 * a.1, a.1 * b.1);
    let g = gcd(n, d);
    (n / g, d / g)
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn show(x: (i64, i64)) -> String {
    if x.1 == 1 {
        x.0.to_string()
    } else {
        format!("{}/{}", x.0, x.1)
    }
}

#[test]
fn identified_euler_fractions_are_proved() {
    use bforthen::cf;
    // 1/(ζ(2) − 1): a = 2n² + 3n + 2, b = −n⁴ − n³
    let (_, f) = cf::identify(&cf::Cf::new(vec![2, 3, 2], vec![0, 0, 0, -1, -1]), 2);
    let f = f.expect("identified");
    assert_eq!(f.identity(), "1/(ζ(2) − 1)");
    assert!(f.proved());
    assert_eq!(f.tag(), "PROVED");
    let line = cf::log_line("F", &f);
    assert!(line.starts_with("F  PROVED      fraction"), "{line}");
    assert!(
        line.contains("proved: Euler fraction h₁ = n², h₂ = n² + n"),
        "{line}"
    );
    // Apéry's 6/ζ(3) is not an Euler fraction: it stays a conjecture
    let (_, f) = cf::identify(
        &cf::Cf::new(vec![5, 27, 51, 34], vec![0, 0, 0, 0, 0, 0, -1]),
        2,
    );
    let f = f.expect("identified");
    assert!(f.euler.is_none());
    assert_eq!(f.tag(), "CONJECTURE");
}

#[test]
fn two_digit_exponents_in_latex() {
    assert_eq!(bforthen::latex::plain("−n¹⁰"), "-n^{10}");
    assert_eq!(bforthen::latex::plain("2n² + 1"), "2n^2 + 1");
}
