//! Compact plots for the worked-solution section.
//!
//! The input is parsed with the very same expression parser the solver uses,
//! then sampled over a window that contains the real roots.  A single-variable
//! equation draws its two sides (their crossings are the solutions); a system
//! draws each equation as a curve in the x–y plane.

use crate::i18n::{self, Lang};
use crate::solver::parser::{
    Expr, normalize_input, parse_expression, split_equation, split_statements,
};
use num_traits::ToPrimitive;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveKind {
    /// The left-hand side (or the first equation of a system).
    Main,
    /// The right-hand side (or the following equations).
    Other,
}

#[derive(Clone, Debug)]
pub struct Curve {
    pub points: Vec<(f64, f64)>,
    pub kind: CurveKind,
}

#[derive(Clone, Debug)]
pub struct Plot {
    pub curves: Vec<Curve>,
    /// Real solutions, drawn as dots on the x-axis.
    pub marks: Vec<(f64, f64)>,
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: f64,
    pub y_max: f64,
    pub caption: String,
}

/// Build a plot from the original input, if it contains plottable equations.
pub fn build(input: &str, lang: Lang) -> Option<Plot> {
    let normalized = normalize_input(input);
    let statements = split_statements(&normalized);
    if statements.is_empty() || statements.len() > 3 {
        return None;
    }

    let mut equations = Vec::new();
    for statement in &statements {
        let (left, right) = split_equation(statement).ok()??;
        equations.push((
            parse_expression(&left).ok()?,
            parse_expression(&right).ok()?,
        ));
    }
    if equations.is_empty() {
        return None;
    }

    let plot = if equations.len() == 1 {
        let (left, right) = &equations[0];
        single(left, right, lang)?
    } else {
        system(&equations, lang)?
    };

    if plot.curves.iter().all(|curve| curve.points.is_empty()) {
        None
    } else {
        Some(plot)
    }
}

fn eval(expr: &Expr, x: f64, y: f64) -> Option<f64> {
    let finite = |value: f64| {
        if value.is_finite() && value.abs() < 1e12 {
            Some(value)
        } else {
            None
        }
    };

    match expr {
        Expr::Num(value) => finite(value.to_f64()?),
        Expr::Var(name) => match name.as_str() {
            "x" => finite(x),
            "y" => finite(y),
            _ => None,
        },
        Expr::Neg(inner) => finite(-eval(inner, x, y)?),
        Expr::Add(items) => {
            let mut sum = 0.0;
            for item in items {
                sum += eval(item, x, y)?;
            }
            finite(sum)
        }
        Expr::Sub(a, b) => finite(eval(a, x, y)? - eval(b, x, y)?),
        Expr::Mul(items) => {
            let mut product = 1.0;
            for item in items {
                product *= eval(item, x, y)?;
            }
            finite(product)
        }
        Expr::Div(a, b) => {
            let denominator = eval(b, x, y)?;
            if denominator.abs() < 1e-12 {
                return None;
            }
            finite(eval(a, x, y)? / denominator)
        }
        Expr::Pow(base, exponent) => {
            let base = eval(base, x, y)?;
            let exponent = eval(exponent, x, y)?;
            if base < 0.0 && exponent.fract().abs() > 1e-9 {
                return None;
            }
            finite(base.powf(exponent))
        }
        Expr::Sqrt(inner) => {
            let value = eval(inner, x, y)?;
            if value < 0.0 {
                return None;
            }
            finite(value.sqrt())
        }
    }
}

/// Bisect a sign change of `f(x) = 0`.
fn bisect_x(f: &Expr, mut low: f64, mut high: f64) -> f64 {
    let mut f_low = eval(f, low, 0.0).unwrap_or(0.0);
    for _ in 0..50 {
        let middle = (low + high) / 2.0;
        let Some(f_middle) = eval(f, middle, 0.0) else {
            break;
        };
        if f_middle.signum() == f_low.signum() {
            low = middle;
            f_low = f_middle;
        } else {
            high = middle;
        }
    }
    (low + high) / 2.0
}

/// Scan a generous interval for real roots of a single-variable expression.
fn find_roots(f: &Expr) -> Vec<f64> {
    let mut roots = Vec::new();
    let mut previous: Option<(f64, f64)> = None;
    let mut x = -24.0;

    while x <= 24.0 {
        let value = eval(f, x, 0.0);
        if let (Some((before, former)), Some(current)) = (previous, value) {
            if former.abs() < 1e3 && current.abs() < 1e3 {
                if former == 0.0 {
                    roots.push(before);
                } else if former.signum() != current.signum() {
                    let root = bisect_x(f, before, x);
                    if !roots.iter().any(|old: &f64| (old - root).abs() < 1e-3) {
                        roots.push(root);
                    }
                }
            }
        }
        previous = value.map(|value| (x, value));
        x += 0.05;
    }

    roots.sort_by(|a, b| a.total_cmp(b));
    roots.truncate(12);
    roots
}

fn single(left: &Expr, right: &Expr, lang: Lang) -> Option<Plot> {
    let difference = Expr::Sub(Box::new(left.clone()), Box::new(right.clone()));
    let roots = find_roots(&difference);

    let (x_min, x_max) = if roots.is_empty() {
        (-5.0, 5.0)
    } else {
        let low = roots.iter().copied().fold(f64::INFINITY, f64::min);
        let high = roots.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let padding = ((high - low) * 0.3).max(2.0);
        (low - padding, high + padding)
    };

    let samples = 220usize;
    let mut grid = Vec::with_capacity(samples + 1);
    for index in 0..=samples {
        let x = x_min + (x_max - x_min) * index as f64 / samples as f64;
        grid.push((x, eval(left, x, 0.0), eval(right, x, 0.0)));
    }

    let mut values: Vec<f64> = grid
        .iter()
        .flat_map(|(_, a, b)| [*a, *b].into_iter().flatten())
        .collect();
    values.push(0.0);
    if values.is_empty() {
        return None;
    }

    let low = values.iter().copied().fold(f64::INFINITY, f64::min);
    let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let extra = ((high - low) * 0.08).max(0.5);
    let y_min = (low - extra).max(-60.0);
    let y_max = (high + extra).min(60.0);

    let main = grid
        .iter()
        .filter_map(|(x, a, _)| a.map(|y| (*x, y)))
        .collect();
    let right_is_zero = matches!(right, Expr::Num(value) if value.to_f64() == Some(0.0));

    let mut curves = vec![Curve {
        points: main,
        kind: CurveKind::Main,
    }];
    if !right_is_zero {
        curves.push(Curve {
            points: grid
                .iter()
                .filter_map(|(x, _, b)| b.map(|y| (*x, y)))
                .collect(),
            kind: CurveKind::Other,
        });
    }

    Some(Plot {
        curves,
        // Put the dot on the actual crossing, not on a possibly off-screen
        // x-axis.
        marks: roots
            .into_iter()
            .map(|x| {
                let y = eval(left, x, 0.0)
                    .or_else(|| eval(right, x, 0.0))
                    .unwrap_or(0.0);
                (x, y)
            })
            .collect(),
        x_min,
        x_max,
        y_min,
        y_max,
        caption: i18n::pick_str(
            lang,
            "نمودار · محل برخوردها همان جوابها است",
            "Graph · the crossings are the solutions",
        )
        .to_owned(),
    })
}

fn bisect_y(f: &Expr, x: f64, mut low: f64, mut high: f64) -> f64 {
    let mut f_low = eval(f, x, low).unwrap_or(0.0);
    for _ in 0..40 {
        let middle = (low + high) / 2.0;
        let Some(f_middle) = eval(f, x, middle) else {
            break;
        };
        if f_middle.signum() == f_low.signum() {
            low = middle;
            f_low = f_middle;
        } else {
            high = middle;
        }
    }
    (low + high) / 2.0
}

fn solve_for_y(f: &Expr, x: f64) -> Option<f64> {
    let low = -8.0;
    let high = 8.0;
    let steps = 220usize;
    let mut previous: Option<(f64, f64)> = None;

    for index in 0..=steps {
        let y = low + (high - low) * index as f64 / steps as f64;
        let value = eval(f, x, y);
        if let (Some((before, former)), Some(current)) = (previous, value) {
            if former.abs() < 1e3 && current.abs() < 1e3 && former.signum() != current.signum() {
                return Some(bisect_y(f, x, before, y));
            }
        }
        previous = value.map(|value| (y, value));
    }
    None
}

fn system(equations: &[(Expr, Expr)], lang: Lang) -> Option<Plot> {
    let functions: Vec<Expr> = equations
        .iter()
        .map(|(left, right)| Expr::Sub(Box::new(left.clone()), Box::new(right.clone())))
        .collect();

    let samples = 160usize;
    let mut curves = Vec::with_capacity(functions.len());

    for (index, function) in functions.iter().enumerate() {
        let mut points = Vec::with_capacity(samples + 1);
        for sample in 0..=samples {
            let x = -6.0 + 12.0 * sample as f64 / samples as f64;
            if let Some(y) = solve_for_y(function, x) {
                if y >= -8.0 && y <= 8.0 {
                    points.push((x, y));
                }
            }
        }
        curves.push(Curve {
            points,
            kind: if index == 0 {
                CurveKind::Main
            } else {
                CurveKind::Other
            },
        });
    }

    // Mark the intersection of the first two curves — that is the solution.
    let mut marks = Vec::new();
    if curves.len() >= 2 {
        let mut best: Option<((f64, f64), f64)> = None;
        for first in &curves[0].points {
            for second in &curves[1].points {
                let distance = (first.0 - second.0).powi(2) + (first.1 - second.1).powi(2);
                if best.is_none_or(|(_, previous)| distance < previous) {
                    best = Some((
                        ((first.0 + second.0) / 2.0, (first.1 + second.1) / 2.0),
                        distance,
                    ));
                }
            }
        }
        if let Some((point, _)) = best {
            marks.push(point);
        }
    }

    Some(Plot {
        curves,
        marks,
        x_min: -6.0,
        x_max: 6.0,
        y_min: -8.0,
        y_max: 8.0,
        caption: i18n::pick_str(
            lang,
            "نمودار · هر منحنی یک معادله است",
            "Graph · each curve is one equation",
        )
        .to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plots_a_quadratic_with_two_roots() {
        let plot = build("x^2 - 5x + 6 = 0", Lang::En).unwrap();
        assert_eq!(plot.marks.len(), 2);
        assert!((plot.marks[0].0 - 2.0).abs() < 1e-3);
        assert!((plot.marks[1].0 - 3.0).abs() < 1e-3);
    }

    #[test]
    fn plots_both_sides_of_a_radical_equation() {
        let plot = build("sqrt(x + 3) = x - 3", Lang::En).unwrap();
        assert_eq!(plot.curves.len(), 2);
    }

    #[test]
    fn plots_a_linear_system() {
        let plot = build("x + y = 5; x - y = 1", Lang::En).unwrap();
        assert_eq!(plot.curves.len(), 2);
    }

    #[test]
    fn ignores_plain_expressions() {
        assert!(build("2 + 3 * 4", Lang::En).is_none());
    }
}
