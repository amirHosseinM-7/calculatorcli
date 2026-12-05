//! Complex numbers and numeric root finding.
//!
//! Exact algebra covers linear, quadratic and factorable higher-degree
//! equations.  When a factor of degree three or more is irreducible over the
//! rationals there is no square-root closed form for it, so the solver falls
//! back to the Durand–Kerner iteration (which converges for every polynomial
//! with simple roots, complex ones included) and polishes each root with a few
//! Newton steps.
//!
//! Everything here is `f64`: the results are labelled approximate, and the
//! exact path is always tried first.

use num_bigint::BigInt;

use super::rational::{self, Rat};
use super::surd;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    pub const ZERO: Complex = Complex { re: 0.0, im: 0.0 };

    pub fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    pub fn real(re: f64) -> Self {
        Self { re, im: 0.0 }
    }

    pub fn is_real(&self) -> bool {
        self.im == 0.0
    }

    pub fn add(self, other: Complex) -> Complex {
        Complex::new(self.re + other.re, self.im + other.im)
    }

    pub fn sub(self, other: Complex) -> Complex {
        Complex::new(self.re - other.re, self.im - other.im)
    }

    pub fn mul(self, other: Complex) -> Complex {
        Complex::new(
            self.re * other.re - self.im * other.im,
            self.re * other.im + self.im * other.re,
        )
    }

    pub fn div(self, other: Complex) -> Complex {
        let denominator = other.re * other.re + other.im * other.im;
        if denominator == 0.0 {
            return Complex::ZERO;
        }
        Complex::new(
            (self.re * other.re + self.im * other.im) / denominator,
            (self.im * other.re - self.re * other.im) / denominator,
        )
    }

    pub fn scale(self, factor: f64) -> Complex {
        Complex::new(self.re * factor, self.im * factor)
    }

    pub fn norm(self) -> f64 {
        self.re.hypot(self.im)
    }
}

/// Horner evaluation for coefficients in ascending order.
fn evaluate(coefficients: &[f64], z: Complex) -> Complex {
    let mut value = Complex::ZERO;
    for coefficient in coefficients.iter().rev() {
        value = value.mul(z).add(Complex::real(*coefficient));
    }
    value
}

/// All complex roots of a polynomial given by ascending coefficients.
///
/// The polynomial is assumed to be square-free; repeated roots make the
/// Durand–Kerner correction singular, which is why the solver factors repeated
/// pieces out exactly before calling this.
pub fn roots(coefficients: &[f64]) -> Vec<Complex> {
    let mut coefficients = coefficients.to_vec();
    while coefficients.len() > 1 && coefficients.last().is_some_and(|c| *c == 0.0) {
        coefficients.pop();
    }
    let degree = match coefficients.len() {
        0 => return Vec::new(),
        1 => return Vec::new(),
        _ => coefficients.len() - 1,
    };
    if coefficients[degree] == 0.0 {
        return Vec::new();
    }

    // Monic form keeps the iteration well scaled.
    let lead = coefficients[degree];
    for coefficient in &mut coefficients {
        *coefficient /= lead;
    }

    if degree == 1 {
        return vec![Complex::real(-coefficients[0])];
    }
    if degree == 2 {
        let b = coefficients[1];
        let c = coefficients[0];
        let discriminant = b * b - 4.0 * c;
        if discriminant >= 0.0 {
            let root = discriminant.sqrt();
            return vec![
                Complex::real((-b + root) / 2.0),
                Complex::real((-b - root) / 2.0),
            ];
        }
        let root = (-discriminant).sqrt();
        return vec![
            Complex::new(-b / 2.0, root / 2.0),
            Complex::new(-b / 2.0, -root / 2.0),
        ];
    }

    let radius = 1.0
        + coefficients[..degree]
            .iter()
            .fold(0.0_f64, |acc, value| acc.max(value.abs()));
    let seed = Complex::new(0.4, 0.9);
    let mut guesses: Vec<Complex> = Vec::with_capacity(degree);
    let mut current = Complex::real(radius);
    for _ in 0..degree {
        guesses.push(current);
        current = current.mul(seed);
    }

    for _ in 0..500 {
        let mut largest_step = 0.0_f64;
        for index in 0..degree {
            let value = evaluate(&coefficients, guesses[index]);
            if value.norm() == 0.0 {
                continue;
            }
            let mut denominator = Complex::new(1.0, 0.0);
            for other in 0..degree {
                if other != index {
                    denominator = denominator.mul(guesses[index].sub(guesses[other]));
                }
            }
            if denominator.norm() == 0.0 {
                // Two guesses collided: nudge one of them off the collision.
                guesses[index] = guesses[index].add(Complex::new(1e-4, 1e-4));
                continue;
            }
            let step = value.div(denominator);
            guesses[index] = guesses[index].sub(step);
            largest_step = largest_step.max(step.norm());
        }
        if largest_step < 1e-14 {
            break;
        }
    }

    // Newton polish on the monic polynomial: Durand–Kerner is globally
    // convergent but only linearly so near multiple roots.
    for guess in &mut guesses {
        for _ in 0..6 {
            let value = evaluate(&coefficients, *guess);
            let derivative = evaluate_derivative(&coefficients, *guess);
            if derivative.norm() == 0.0 {
                break;
            }
            let step = value.div(derivative);
            *guess = guess.sub(step);
            if step.norm() < 1e-16 {
                break;
            }
        }
    }

    for guess in &mut guesses {
        // Round the imaginary part away when it is numerical noise.
        let scale = guess.re.abs().max(1.0);
        if guess.im.abs() <= 1e-9 * scale {
            guess.im = 0.0;
        }
        if guess.re.abs() <= 1e-12 {
            guess.re = 0.0;
        }
    }

    guesses.sort_by(|a, b| {
        a.re.partial_cmp(&b.re)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.im.partial_cmp(&b.im).unwrap_or(std::cmp::Ordering::Equal))
    });
    guesses
}

fn evaluate_derivative(coefficients: &[f64], z: Complex) -> Complex {
    let derivative: Vec<f64> = coefficients
        .iter()
        .enumerate()
        .skip(1)
        .map(|(degree, coefficient)| coefficient * degree as f64)
        .collect();
    evaluate(&derivative, z)
}

/// Convert exact rational coefficients into `f64` for the numeric solver.
pub fn coefficients_from_rationals(coefficients: &[Rat]) -> Vec<f64> {
    coefficients.iter().map(rational::to_f64).collect()
}

/// Recover a small rational number that a float is standing in for.
///
/// Numeric roots of an equation that *does* factor rationally should never be
/// reported as `1.9999999999`; the caller verifies the candidate exactly before
/// trusting it.
pub fn snap_rational(value: f64) -> Option<Rat> {
    if !value.is_finite() {
        return None;
    }
    // A genuine root found by the iteration reproduces its exact value to
    // within a few units in the last place, so the tolerance is tight and the
    // denominator is capped.  Together they stop irrational values such as π
    // from being "recovered" as a large fraction.
    let tolerance = 1e-12 * value.abs().max(1.0);
    let (mut numerator, mut denominator) = continued_fraction(value, 100_000);
    if denominator == 0 {
        return None;
    }
    if (value - numerator as f64 / denominator as f64).abs() > tolerance {
        return None;
    }
    if numerator == 0 {
        return Some(rational::zero());
    }
    let gcd = integer_gcd(numerator, denominator);
    numerator /= gcd;
    denominator /= gcd;
    if denominator < 0 {
        numerator = -numerator;
        denominator = -denominator;
    }
    Some(Rat::new(BigInt::from(numerator), BigInt::from(denominator)))
}

fn integer_gcd(mut a: i64, mut b: i64) -> i64 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    a.max(1)
}

/// Continued-fraction approximation with a bounded denominator.
fn continued_fraction(value: f64, max_denominator: i64) -> (i64, i64) {
    let mut x = value;
    let mut previous_numerator = 0i64;
    let mut numerator = 1i64;
    let mut previous_denominator = 1i64;
    let mut denominator = 0i64;
    for _ in 0..64 {
        let integer = x.floor();
        if !integer.is_finite() || integer.abs() > 9.0e15 {
            break;
        }
        let integer = integer as i64;
        let next_numerator = integer
            .checked_mul(numerator)
            .and_then(|product| product.checked_add(previous_numerator));
        let next_denominator = integer
            .checked_mul(denominator)
            .and_then(|product| product.checked_add(previous_denominator));
        let (Some(next_numerator), Some(next_denominator)) = (next_numerator, next_denominator)
        else {
            break;
        };
        if next_denominator.abs() > max_denominator {
            break;
        }
        previous_numerator = numerator;
        numerator = next_numerator;
        previous_denominator = denominator;
        denominator = next_denominator;
        let fraction = x - integer as f64;
        if fraction.abs() < 1e-15 {
            break;
        }
        x = 1.0 / fraction;
    }
    (numerator, denominator)
}

/// Display a complex root the way the rest of the solver writes numbers.
pub fn format(value: Complex) -> String {
    if value.is_real() {
        rational::approx_f64(value.re)
    } else {
        surd::complex_approx(value.re, value.im)
    }
}

/// LaTeX form of an approximate complex root.
pub fn format_latex(value: Complex) -> String {
    let real = rational::approx_f64(value.re).replace('\u{2212}', "-");
    let imaginary = rational::approx_f64(value.im.abs()).replace('\u{2212}', "-");
    if value.is_real() {
        return real;
    }
    if value.re == 0.0 {
        return if value.im < 0.0 {
            format!("-{imaginary}i")
        } else {
            format!("{imaginary}i")
        };
    }
    let sign = if value.im < 0.0 { "-" } else { "+" };
    format!("{real} {sign} {imaginary}i")
}

/// How many decimals an approximate answer shows.
pub fn is_meaningful(value: &Complex) -> bool {
    value.re.is_finite() && value.im.is_finite()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn solves_a_depressed_cubic() {
        // x^3 - 2x - 5 = 0 has one real root near 2.0945514815.
        let roots = roots(&[-5.0, -2.0, 0.0, 1.0]);
        let real: Vec<&Complex> = roots.iter().filter(|root| root.is_real()).collect();
        assert_eq!(real.len(), 1);
        assert!(close(real[0].re, 2.094_551_481_542_33));
    }

    #[test]
    fn finds_complex_conjugate_roots() {
        // x^3 + 1 = 0 → -1, and 0.5 ± 0.866i
        let roots = roots(&[1.0, 0.0, 0.0, 1.0]);
        assert_eq!(roots.len(), 3);
        let imaginary: Vec<&Complex> = roots.iter().filter(|root| !root.is_real()).collect();
        assert_eq!(imaginary.len(), 2);
        assert!(close(imaginary[0].re, 0.5));
        assert!(close(imaginary[0].im.abs(), 0.866_025_4));
    }

    #[test]
    fn snaps_floats_back_to_rationals() {
        assert_eq!(snap_rational(0.5), Some(rational::from_ints(1, 2)));
        assert_eq!(snap_rational(3.0), Some(rational::int(3)));
        assert_eq!(snap_rational(-0.25), Some(rational::from_ints(-1, 4)));
        assert_eq!(snap_rational(std::f64::consts::PI), None);
    }
}
