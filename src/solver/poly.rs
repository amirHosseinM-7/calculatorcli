//! Exact univariate polynomials over the rationals, plus the small amount of
//! integer factorisation needed for "higher degree when solvable".

use std::collections::BTreeSet;

use num_bigint::BigInt;
use num_traits::{One, Signed, ToPrimitive, Zero};

use super::math::{self, MathNode};
use super::rational::{self, Rat};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Poly {
    /// Coefficients in ascending order (constant first), trailing zeros trimmed.
    pub coeffs: Vec<Rat>,
}

impl Default for Poly {
    fn default() -> Self {
        Self::zero()
    }
}

impl Poly {
    pub fn zero() -> Self {
        Self { coeffs: Vec::new() }
    }

    pub fn constant(value: Rat) -> Self {
        if value.is_zero() {
            Self::zero()
        } else {
            Self {
                coeffs: vec![value],
            }
        }
    }

    pub fn variable() -> Self {
        Self {
            coeffs: vec![rational::zero(), rational::one()],
        }
    }

    pub fn from_coeffs(mut coeffs: Vec<Rat>) -> Self {
        while coeffs.last().is_some_and(|c| c.is_zero()) {
            coeffs.pop();
        }
        Self { coeffs }
    }

    pub fn from_ints(coeffs: &[i64]) -> Self {
        Self::from_coeffs(coeffs.iter().map(|&n| rational::int(n)).collect())
    }

    pub fn is_zero(&self) -> bool {
        self.coeffs.is_empty()
    }

    pub fn degree(&self) -> Option<usize> {
        if self.coeffs.is_empty() {
            None
        } else {
            Some(self.coeffs.len() - 1)
        }
    }

    pub fn coeff(&self, degree: usize) -> Rat {
        self.coeffs
            .get(degree)
            .cloned()
            .unwrap_or_else(rational::zero)
    }

    pub fn leading(&self) -> Option<&Rat> {
        self.coeffs.last()
    }

    pub fn is_constant(&self) -> bool {
        self.coeffs.len() <= 1
    }

    pub fn add(&self, other: &Poly) -> Poly {
        let len = self.coeffs.len().max(other.coeffs.len());
        let mut out = Vec::with_capacity(len);
        for i in 0..len {
            out.push(self.coeff(i) + other.coeff(i));
        }
        Poly::from_coeffs(out)
    }

    pub fn sub(&self, other: &Poly) -> Poly {
        let len = self.coeffs.len().max(other.coeffs.len());
        let mut out = Vec::with_capacity(len);
        for i in 0..len {
            out.push(self.coeff(i) - other.coeff(i));
        }
        Poly::from_coeffs(out)
    }

    pub fn neg(&self) -> Poly {
        Poly::from_coeffs(self.coeffs.iter().map(|c| -c.clone()).collect())
    }

    pub fn scale(&self, factor: &Rat) -> Poly {
        if factor.is_zero() {
            return Poly::zero();
        }
        Poly::from_coeffs(self.coeffs.iter().map(|c| c * factor).collect())
    }

    pub fn mul(&self, other: &Poly) -> Poly {
        if self.is_zero() || other.is_zero() {
            return Poly::zero();
        }
        let mut out = vec![rational::zero(); self.coeffs.len() + other.coeffs.len() - 1];
        for (i, a) in self.coeffs.iter().enumerate() {
            for (j, b) in other.coeffs.iter().enumerate() {
                out[i + j] += a * b;
            }
        }
        Poly::from_coeffs(out)
    }

    pub fn pow(&self, exponent: u32) -> Poly {
        let mut result = Poly::constant(rational::one());
        for _ in 0..exponent {
            result = result.mul(self);
        }
        result
    }

    pub fn eval(&self, x: &Rat) -> Rat {
        let mut value = rational::zero();
        for coefficient in self.coeffs.iter().rev() {
            value = value * x + coefficient;
        }
        value
    }

    /// Exact polynomial long division.  Returns `(quotient, remainder)`.
    pub fn div_rem(&self, divisor: &Poly) -> Option<(Poly, Poly)> {
        if divisor.is_zero() {
            return None;
        }
        if self.degree().unwrap_or(0) < divisor.degree().unwrap_or(0) {
            return Some((Poly::zero(), self.clone()));
        }
        let mut remainder = self.clone();
        let divisor_degree = divisor.degree().unwrap();
        let divisor_lead = divisor.leading().unwrap().clone();
        let mut quotient = vec![rational::zero(); self.degree().unwrap() - divisor_degree + 1];
        while !remainder.is_zero() && remainder.degree().unwrap() >= divisor_degree {
            let degree = remainder.degree().unwrap() - divisor_degree;
            let factor = remainder.leading().unwrap() / &divisor_lead;
            quotient[degree] = factor.clone();
            let mut shifted = vec![rational::zero(); degree];
            shifted.extend(divisor.coeffs.iter().map(|c| c * &factor));
            remainder = remainder.sub(&Poly::from_coeffs(shifted));
        }
        Some((Poly::from_coeffs(quotient), remainder))
    }

    /// Divide by `(x - root)` using synthetic division.
    pub fn divide_linear(&self, root: &Rat) -> Poly {
        if self.is_zero() {
            return Poly::zero();
        }
        let n = self.coeffs.len();
        if n == 1 {
            return Poly::zero();
        }
        let mut quotient = vec![rational::zero(); n - 1];
        quotient[n - 2] = self.coeffs[n - 1].clone();
        for i in (1..n - 1).rev() {
            quotient[i - 1] = self.coeffs[i].clone() + root * &quotient[i];
        }
        Poly::from_coeffs(quotient)
    }

    /// Primitive integer coefficients (clear denominators, divide out content,
    /// make the leading coefficient positive).
    pub fn integer_coefficients(&self) -> Option<Vec<BigInt>> {
        if self.is_zero() {
            return Some(vec![BigInt::zero()]);
        }
        let lcm = rational::lcm_of_denominators(&self.coeffs.iter().collect::<Vec<_>>());
        let mut ints: Vec<BigInt> = self
            .coeffs
            .iter()
            .map(|c| c.numer() * (&lcm / c.denom()))
            .collect();
        let gcd = rational::integer_gcd(&ints);
        if !gcd.is_zero() && !gcd.is_one() {
            for value in &mut ints {
                *value /= &gcd;
            }
        }
        while ints.len() > 1 && ints.last().is_some_and(|v| v.is_zero()) {
            ints.pop();
        }
        if ints.last().is_some_and(|v| v.is_negative()) {
            for value in &mut ints {
                *value = -value.clone();
            }
        }
        Some(ints)
    }

    pub fn rational_roots(&self) -> Vec<Rat> {
        let Some(ints) = self.integer_coefficients() else {
            return Vec::new();
        };
        if ints.len() <= 1 {
            return Vec::new();
        }
        let constant = ints.first().cloned().unwrap_or_default();
        let leading = ints.last().cloned().unwrap_or_default();
        let mut candidates: Vec<Rat> = Vec::new();
        let numerators = integer_divisors(&constant);
        let denominators = integer_divisors(&leading);
        for p in &numerators {
            for q in &denominators {
                if q.is_zero() {
                    continue;
                }
                let candidate = Rat::new(p.clone(), q.clone());
                if !candidates.contains(&candidate) {
                    candidates.push(candidate);
                }
            }
        }
        if constant.is_zero() && !candidates.iter().any(|c| c.is_zero()) {
            candidates.push(rational::zero());
        }
        let mut roots = Vec::new();
        for candidate in candidates {
            if self.eval(&candidate).is_zero() && !roots.contains(&candidate) {
                roots.push(candidate);
            }
        }
        roots.sort_by(rational::cmp);
        roots
    }

    /// Try to split the polynomial into two quadratics with integer
    /// coefficients.
    ///
    /// This is the workhorse that makes high-degree equations exact: once the
    /// rational roots are gone, a quartic either factors into two quadratics
    /// (and is therefore solvable with square roots) or it does not.
    ///
    /// Writing `P = (a x² + b x + c)(d x² + e x + f)·Q` and matching the
    /// leading, trailing and two adjacent coefficients gives `a | a_n`,
    /// `c | a_0` and a 2×2 linear system for `(b, e)`.  When that system is
    /// singular the two factors are symmetric and `b` is enumerated up to the
    /// Cauchy root bound instead.  Every candidate is verified with an exact
    /// multiplication, so a `Some` answer is always correct.
    pub fn find_quadratic_factor(&self) -> Option<(Poly, Poly)> {
        let degree = self.degree()?;
        if degree < 4 {
            return None;
        }
        let ints = self.integer_coefficients()?;
        if ints.len() != degree + 1 {
            return None;
        }
        let a0 = ints[0].clone();
        let a1 = ints[1].clone();
        let a_prev = ints[degree - 1].clone();
        let an = ints[degree].clone();
        if a0.is_zero() || an.is_zero() {
            // A zero constant term means x divides P; that root has already
            // been divided out before this point.
            return None;
        }

        // Cauchy bound on the size of any root, and therefore on |b|.
        let scale = ints
            .iter()
            .take(degree)
            .map(|value| value.abs().to_f64().unwrap_or(1.0) / an.to_f64().unwrap_or(1.0))
            .fold(0.0_f64, f64::max);
        let root_bound = 1.0 + scale;

        let mut budget = 60_000usize;
        for a in integer_divisors(&an) {
            if a.is_zero() || !(&an % &a).is_zero() {
                continue;
            }
            let d = &an / &a;
            for c in integer_divisors(&a0) {
                if c.is_zero() || !(&a0 % &c).is_zero() {
                    continue;
                }
                budget = budget.saturating_sub(1);
                if budget == 0 {
                    return None;
                }
                let f = &a0 / &c;
                let determinant = &d * &c - &a * &f;
                let candidates: Vec<BigInt> = if determinant.is_zero() {
                    // Symmetric factors: b is free within the root bound.
                    let limit = 2.0 * a.to_f64().unwrap_or(1.0).abs() * root_bound;
                    let limit = if limit.is_finite() {
                        (limit.ceil() as i64).clamp(0, 400)
                    } else {
                        0
                    };
                    let mut found = Vec::new();
                    for value in -limit..=limit {
                        let b = BigInt::from(value);
                        let numerator = &a_prev - &b * &d;
                        if a.is_zero() || !(&numerator % &a).is_zero() {
                            continue;
                        }
                        found.push(b);
                    }
                    found
                } else {
                    let b_numerator = &a_prev * &c - &a * &a1;
                    let e_numerator = &d * &a1 - &f * &a_prev;
                    if !(&b_numerator % &determinant).is_zero()
                        || !(&e_numerator % &determinant).is_zero()
                    {
                        continue;
                    }
                    vec![&b_numerator / &determinant]
                };
                for b in candidates {
                    let candidate = Poly::from_ints_big(&[c.clone(), b, a.clone()]);
                    if candidate.degree() != Some(2) {
                        continue;
                    }
                    // Exact division is the authority: it works for any degree
                    // and can never return a wrong factorisation.
                    let Some((quotient, remainder)) = self.div_rem(&candidate) else {
                        continue;
                    };
                    if remainder.is_zero() && quotient.degree().unwrap_or(0) >= 1 {
                        return Some((candidate, quotient));
                    }
                }
            }
        }
        None
    }
}

impl Poly {
    fn from_ints_big(coeffs: &[BigInt]) -> Poly {
        Poly::from_coeffs(
            coeffs
                .iter()
                .map(|n| Rat::from_integer(n.clone()))
                .collect(),
        )
    }
}

fn integer_divisors(value: &BigInt) -> Vec<BigInt> {
    if value.is_zero() {
        return vec![BigInt::zero()];
    }
    let abs = value.abs();
    let mut out: BTreeSet<BigInt> = BTreeSet::new();
    if let Some(n) = abs.to_u128() {
        let limit = (n as f64).sqrt() as u128 + 2;
        let limit = limit.min(1_000_000);
        let mut i = 1u128;
        while i <= limit && i * i <= n {
            if n % i == 0 {
                out.insert(BigInt::from(i));
                out.insert(BigInt::from(n / i));
            }
            i += 1;
        }
    } else {
        for i in 1u64..=1000 {
            let divisor = BigInt::from(i);
            if (&abs % &divisor).is_zero() {
                out.insert(divisor.clone());
                out.insert(&abs / divisor);
            }
        }
    }
    let mut result = Vec::new();
    for divisor in out {
        result.push(divisor.clone());
        result.push(-divisor);
    }
    result.retain(|d| !d.is_zero());
    result.sort();
    result.dedup();
    result
}

pub fn equation_math(polynomial: &Poly, variable: &str) -> MathNode {
    math::row(vec![
        polynomial_math(polynomial, variable),
        math::text(" = "),
        math::number("0"),
    ])
}

pub fn polynomial_math(polynomial: &Poly, variable: &str) -> MathNode {
    if polynomial.is_zero() {
        return math::number("0");
    }
    let mut items = Vec::new();
    let mut first = true;
    for degree in (0..polynomial.coeffs.len()).rev() {
        let coefficient = &polynomial.coeffs[degree];
        if coefficient.is_zero() {
            continue;
        }
        let negative = coefficient.is_negative();
        let absolute = rational::abs(coefficient);
        if first {
            if negative {
                items.push(math::text("\u{2212}"));
            }
            first = false;
        } else if negative {
            items.push(math::text(" \u{2212} "));
        } else {
            items.push(math::text(" + "));
        }
        let show_coefficient = degree == 0 || absolute != rational::one();
        if show_coefficient {
            items.push(math::rational(&absolute));
        }
        if degree == 1 {
            items.push(math::variable(variable));
        } else if degree > 1 {
            items.push(math::superscript(
                math::variable(variable),
                math::number(degree.to_string()),
            ));
        }
    }
    math::row(items)
}

pub fn polynomial_plain(polynomial: &Poly, variable: &str) -> String {
    if polynomial.is_zero() {
        return "0".to_string();
    }
    let mut out = String::new();
    let mut first = true;
    for degree in (0..polynomial.coeffs.len()).rev() {
        let coefficient = &polynomial.coeffs[degree];
        if coefficient.is_zero() {
            continue;
        }
        let negative = coefficient.is_negative();
        let absolute = rational::abs(coefficient);
        if first {
            if negative {
                out.push('-');
            }
            first = false;
        } else {
            out.push_str(if negative { " - " } else { " + " });
        }
        let show_coefficient = degree == 0 || absolute != rational::one();
        if show_coefficient {
            if !rational::is_integer(&absolute) && degree > 0 {
                out.push('(');
                out.push_str(&rational::plain(&absolute));
                out.push(')');
            } else {
                out.push_str(&rational::plain(&absolute));
            }
        }
        if degree > 0 {
            out.push_str(variable);
            if degree > 1 {
                out.push('^');
                out.push_str(&degree.to_string());
            }
        }
    }
    out
}

pub fn polynomial_latex(polynomial: &Poly, variable: &str) -> String {
    if polynomial.is_zero() {
        return "0".to_string();
    }
    let mut out = String::new();
    let mut first = true;
    for degree in (0..polynomial.coeffs.len()).rev() {
        let coefficient = &polynomial.coeffs[degree];
        if coefficient.is_zero() {
            continue;
        }
        let negative = coefficient.is_negative();
        let absolute = rational::abs(coefficient);
        if first {
            if negative {
                out.push('-');
            }
            first = false;
        } else {
            out.push_str(if negative { " - " } else { " + " });
        }
        let show_coefficient = degree == 0 || absolute != rational::one();
        if show_coefficient {
            out.push_str(&rational::latex(&absolute));
        }
        if degree > 0 {
            out.push_str(variable);
            if degree > 1 {
                out.push_str(&format!("^{{{degree}}}"));
            }
        }
    }
    out
}

pub fn equation_plain(polynomial: &Poly, variable: &str) -> String {
    format!("{} = 0", polynomial_plain(polynomial, variable))
}

pub fn equation_latex(polynomial: &Poly, variable: &str) -> String {
    format!("{} = 0", polynomial_latex(polynomial, variable))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divides_out_a_root() {
        let poly = Poly::from_ints(&[6, -5, 1]);
        let quotient = poly.divide_linear(&rational::int(2));
        assert_eq!(quotient, Poly::from_ints(&[-3, 1]));
    }

    #[test]
    fn finds_rational_roots() {
        let poly = Poly::from_ints(&[-6, 11, -6, 1]);
        let roots = poly.rational_roots();
        assert_eq!(
            roots,
            vec![rational::int(1), rational::int(2), rational::int(3)]
        );
    }

    #[test]
    fn factors_a_monic_quartic() {
        // x^4 + 2x^2 + 1 = (x^2 + 1)^2
        let poly = Poly::from_ints(&[1, 0, 2, 0, 1]);
        let factors = poly.find_quadratic_factor();
        assert!(factors.is_some());
    }

    #[test]
    fn factors_a_quartic_without_rational_roots() {
        // x^4 + 4 = (x^2 - 2x + 2)(x^2 + 2x + 2)
        let poly = Poly::from_ints(&[4, 0, 0, 0, 1]);
        let (first, second) = poly.find_quadratic_factor().expect("should factor");
        assert_eq!(first.mul(&second), poly);
        assert!(poly.rational_roots().is_empty());
    }

    #[test]
    fn factors_a_symmetric_sextic_remainder() {
        // x^4 + x^2 + 1 = (x^2 + x + 1)(x^2 - x + 1)
        let poly = Poly::from_ints(&[1, 0, 1, 0, 1]);
        let (first, second) = poly.find_quadratic_factor().expect("should factor");
        assert_eq!(first.mul(&second), poly);
    }

    #[test]
    fn leaves_an_irreducible_quartic_alone() {
        // x^4 + x^3 + x^2 + x + 1 is the 5th cyclotomic polynomial.
        let poly = Poly::from_ints(&[1, 1, 1, 1, 1]);
        assert!(poly.find_quadratic_factor().is_none());
    }
}
