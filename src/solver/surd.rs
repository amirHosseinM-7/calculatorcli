//! Exact quadratic surds and their simplified presentation.
//!
//! A number is stored as `(a + b·√rad) / c` with integer `a`, `b`, `c` and a
//! square-free positive integer `rad`.  The imaginary flag means the radical
//! is multiplied by `i`.  Constructors reduce the fraction and pull perfect
//! squares out of the radical, so `√48/2` is always displayed as `2√3`.

use num_bigint::BigInt;
use num_traits::{One, Signed, ToPrimitive, Zero};

use super::math::{self, MathNode};
use super::rational::{self, Rat};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Surd {
    pub a: BigInt,
    pub b: BigInt,
    pub c: BigInt,
    pub rad: BigInt,
    pub imag: bool,
}

#[derive(Clone, Debug)]
pub struct Formatted {
    pub node: MathNode,
    pub plain: String,
    pub latex: String,
}

impl Surd {
    pub fn rational(value: &Rat) -> Self {
        Surd::from_parts(
            value.clone(),
            rational::zero(),
            rational::one(),
            BigInt::one(),
            false,
        )
    }

    pub fn integer(value: i64) -> Self {
        Surd::rational(&rational::int(value))
    }

    /// Construct the exact value `(a + b·sqrt(rad)) / denominator`.
    pub fn from_parts(a: Rat, b: Rat, denominator: Rat, rad: BigInt, imag: bool) -> Self {
        let mut a = a;
        let mut b = b;
        let mut rad = rad.max(BigInt::one());
        if rad.is_one() && !imag {
            a += &b;
            b = rational::zero();
        }
        if b.is_zero() {
            rad = BigInt::one();
        }
        if denominator.is_zero() {
            // The engine validates denominators before this point.  A zero
            // denominator is treated as 1 so formatting can never panic.
            return Surd::rational(&rational::zero());
        }
        let denom_refs = [&a, &b, &denominator];
        let lcm = rational::lcm_of_denominators(&denom_refs);
        let mut int_a = a.numer() * (&lcm / a.denom());
        let mut int_b = b.numer() * (&lcm / b.denom());
        let mut int_c = denominator.numer() * (&lcm / denominator.denom());
        if int_c.is_negative() {
            int_a = -int_a;
            int_b = -int_b;
            int_c = -int_c;
        }
        let gcd = rational::integer_gcd(&[int_a.abs(), int_b.abs(), int_c.clone()]);
        if !gcd.is_zero() && !gcd.is_one() {
            int_a /= &gcd;
            int_b /= &gcd;
            int_c /= &gcd;
        }
        if int_b.is_zero() {
            rad = BigInt::one();
        }
        if int_a.is_zero() && int_b.is_zero() {
            return Surd {
                a: BigInt::zero(),
                b: BigInt::zero(),
                c: BigInt::one(),
                rad: BigInt::one(),
                imag: false,
            };
        }
        Surd {
            a: int_a,
            b: int_b,
            c: int_c,
            rad,
            imag,
        }
    }

    pub fn is_rational(&self) -> bool {
        self.b.is_zero() && !self.imag
    }

    pub fn value(&self) -> Rat {
        Rat::new(self.a.clone(), self.c.clone())
    }

    pub fn sign_of_b(&self) -> i8 {
        if self.b.is_negative() {
            -1
        } else if self.b.is_zero() {
            0
        } else {
            1
        }
    }

    pub fn approx_parts(&self, sign: i32) -> (f64, f64) {
        let re = self.a.to_f64().unwrap_or(0.0) / self.c.to_f64().unwrap_or(1.0);
        let im = if !self.rad.is_one() {
            let root = self.rad.to_f64().unwrap_or(0.0).sqrt();
            self.b.to_f64().unwrap_or(0.0) * root / self.c.to_f64().unwrap_or(1.0)
        } else {
            self.b.to_f64().unwrap_or(0.0) / self.c.to_f64().unwrap_or(1.0)
        };
        if sign >= 0 { (re, im) } else { (re, -im) }
    }

    pub fn approx_single(&self) -> String {
        let (re, im) = self.approx_parts(1);
        if self.imag {
            complex_approx(re, im)
        } else {
            rational::approx_f64(re + im)
        }
    }
}

/// Decompose `sqrt(value)` into `coefficient * sqrt(radicand)`.
/// `value` must be non-negative.
pub fn sqrt_rational(value: &Rat) -> (Rat, BigInt) {
    if value.is_zero() {
        return (rational::zero(), BigInt::one());
    }
    let n = value.numer();
    let d = value.denom();
    let mut remaining = n * d;
    let mut outside = BigInt::one();
    let mut p = 2u64;
    while p <= 100_000 {
        let p_big = BigInt::from(p);
        if &p_big * &p_big > remaining {
            break;
        }
        let square = &p_big * &p_big;
        while (&remaining % &square).is_zero() {
            remaining /= &square;
            outside *= &p_big;
        }
        p += if p == 2 { 1 } else { 2 };
    }
    if let Some(root) = rational::isqrt(&remaining) {
        outside *= root;
        remaining = BigInt::one();
    }
    let coefficient = Rat::new(outside, d.clone());
    (coefficient, remaining)
}

pub fn format_rational(value: &Rat) -> Formatted {
    let surd = Surd::rational(value);
    format_single(&surd)
}

pub fn format_single(surd: &Surd) -> Formatted {
    if surd.b.is_zero() {
        return format_rational_value(&Rat::new(surd.a.clone(), surd.c.clone()));
    }
    let has_real = !surd.a.is_zero();
    let b_abs = surd.b.abs();
    let c = surd.c.clone();

    let mut node_items = Vec::new();
    let mut plain = String::new();
    let mut latex = String::new();

    if has_real {
        node_items.push(math::number(pretty_big(&surd.a)));
        plain.push_str(&surd.a.to_string());
        latex.push_str(&surd.a.to_string());
    }
    if surd.b.is_negative() {
        if has_real {
            node_items.push(math::text(" \u{2212} "));
            plain.push_str(" - ");
            latex.push_str(" - ");
        } else {
            node_items.push(math::text("\u{2212}"));
            plain.push('-');
            latex.push('-');
        }
    } else if has_real {
        node_items.push(math::text(" + "));
        plain.push_str(" + ");
        latex.push_str(" + ");
    }

    node_items.extend(radical_items(&b_abs, &surd.rad, surd.imag));
    plain.push_str(&radical_plain(&b_abs, &surd.rad, surd.imag));
    latex.push_str(&radical_latex(&b_abs, &surd.rad, surd.imag));

    let multiple_terms = has_real;
    finish_formatted(node_items, plain, latex, &c, multiple_terms)
}

/// Format a conjugate pair `a ± b·sqrt(rad)` over a shared denominator.
pub fn format_pair(plus: &Surd, minus: &Surd) -> Option<Formatted> {
    let (plus, minus) = if plus.b.is_negative() {
        (minus, plus)
    } else {
        (plus, minus)
    };
    if plus.a != minus.a
        || plus.c != minus.c
        || plus.rad != minus.rad
        || plus.imag != minus.imag
        || plus.b != -minus.b.clone()
        || plus.b.is_zero()
    {
        return None;
    }
    let c = plus.c.clone();
    let b_abs = plus.b.abs();
    let has_real = !plus.a.is_zero();

    let mut node_items = Vec::new();
    let mut plain = String::new();
    let mut latex = String::new();

    if has_real {
        node_items.push(math::number(pretty_big(&plus.a)));
        plain.push_str(&plus.a.to_string());
        latex.push_str(&plus.a.to_string());
        node_items.push(math::text(" \u{00b1} "));
        plain.push_str(" \u{00b1} ");
        latex.push_str(" \\pm ");
    } else {
        node_items.push(math::text("\u{00b1}"));
        plain.push('\u{00b1}');
        latex.push_str("\\pm ");
    }

    node_items.extend(radical_items(&b_abs, &plus.rad, plus.imag));
    plain.push_str(&radical_plain(&b_abs, &plus.rad, plus.imag));
    latex.push_str(&radical_latex(&b_abs, &plus.rad, plus.imag));

    let multiple_terms = has_real;
    Some(finish_formatted(
        node_items,
        plain,
        latex,
        &c,
        multiple_terms,
    ))
}

fn finish_formatted(
    numerator_items: Vec<MathNode>,
    mut plain: String,
    mut latex: String,
    denominator: &BigInt,
    multiple_terms: bool,
) -> Formatted {
    let node = if denominator.is_one() {
        math::row(numerator_items)
    } else {
        math::frac(
            math::row(numerator_items),
            math::number(denominator.to_string()),
        )
    };
    if !denominator.is_one() {
        if multiple_terms {
            plain = format!("({plain})/{}", denominator);
            latex = format!("\\frac{{{latex}}}{{{denominator}}}");
        } else {
            plain = format!("{plain}/{}", denominator);
            latex = format!("\\frac{{{latex}}}{{{denominator}}}");
        }
    }
    Formatted { node, plain, latex }
}

fn radical_items(coefficient: &BigInt, rad: &BigInt, imag: bool) -> Vec<MathNode> {
    let mut items = Vec::new();
    if coefficient != &BigInt::one() {
        items.push(math::number(coefficient.to_string()));
    }
    if imag {
        items.push(math::text("i"));
    }
    if rad != &BigInt::one() {
        items.push(math::sqrt(math::number(rad.to_string())));
    }
    items
}

fn radical_plain(coefficient: &BigInt, rad: &BigInt, imag: bool) -> String {
    let mut out = String::new();
    if coefficient != &BigInt::one() {
        out.push_str(&coefficient.to_string());
    }
    if imag {
        out.push('i');
    }
    if rad != &BigInt::one() {
        out.push('\u{221a}');
        out.push_str(&rad.to_string());
    }
    out
}

fn radical_latex(coefficient: &BigInt, rad: &BigInt, imag: bool) -> String {
    let mut out = String::new();
    if coefficient != &BigInt::one() {
        out.push_str(&coefficient.to_string());
    }
    if imag {
        out.push('i');
    }
    if rad != &BigInt::one() {
        out.push_str(&format!("\\sqrt{{{rad}}}"));
    }
    out
}

fn pretty_big(value: &BigInt) -> String {
    value.to_string().replace('-', "\u{2212}")
}

fn format_rational_value(value: &Rat) -> Formatted {
    let node = if rational::is_integer(value) {
        math::number(rational::pretty(value))
    } else {
        math::frac(
            math::number(value.numer().to_string().replace('-', "\u{2212}")),
            math::number(value.denom().to_string()),
        )
    };
    Formatted {
        node,
        plain: rational::plain(value),
        latex: rational::latex(value),
    }
}

pub fn approx_pair(plus: &Surd, minus: &Surd) -> Vec<String> {
    let (plus, _minus) = if plus.b.is_negative() {
        (minus, plus)
    } else {
        (plus, minus)
    };
    if plus.imag {
        let re = plus.a.to_f64().unwrap_or(0.0) / plus.c.to_f64().unwrap_or(1.0);
        let im = plus.approx_parts(1).1.abs();
        vec![complex_approx(re, im), complex_approx(re, -im)]
    } else {
        let (re, im) = plus.approx_parts(1);
        vec![rational::approx_f64(re + im), rational::approx_f64(re - im)]
    }
}

pub fn complex_approx(re: f64, im: f64) -> String {
    if im == 0.0 {
        return rational::approx_f64(re);
    }
    let imag_text = format!("{}i", rational::approx_f64(im.abs()));
    if re == 0.0 {
        if im < 0.0 {
            format!("\u{2212}{imag_text}")
        } else {
            imag_text
        }
    } else if im < 0.0 {
        format!("{} \u{2212} {imag_text}", rational::approx_f64(re))
    } else {
        format!("{} + {imag_text}", rational::approx_f64(re))
    }
}

/// The approximate value of a single surd, used by the radical-equation
/// verifier.
pub fn numeric_value(surd: &Surd) -> Option<f64> {
    if surd.imag {
        return None;
    }
    let (re, im) = surd.approx_parts(1);
    let value = re + im;
    if value.is_finite() { Some(value) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simplifies_square_roots() {
        let (coefficient, rad) = sqrt_rational(&rational::int(12));
        assert_eq!(coefficient, rational::int(2));
        assert_eq!(rad, BigInt::from(3));
        let (coefficient, rad) = sqrt_rational(&rational::int(48));
        assert_eq!(coefficient, rational::int(4));
        assert_eq!(rad, BigInt::from(3));
    }

    #[test]
    fn reduces_fractions_with_radicals() {
        let plus = Surd::from_parts(
            rational::int(4),
            rational::int(2),
            rational::int(2),
            BigInt::from(3),
            false,
        );
        assert_eq!(format_single(&plus).plain, "2 + \u{221a}3");
    }

    #[test]
    fn formats_complex_pair() {
        let plus = Surd::from_parts(
            rational::int(-1),
            rational::int(1),
            rational::int(2),
            BigInt::from(3),
            true,
        );
        let minus = Surd::from_parts(
            rational::int(-1),
            rational::int(-1),
            rational::int(2),
            BigInt::from(3),
            true,
        );
        assert_eq!(
            format_pair(&plus, &minus).unwrap().plain,
            "(-1 \u{00b1} i\u{221a}3)/2"
        );
    }
}
