//! A small display tree used by equation formatting.

use super::rational::{self, Rat};

#[derive(Clone, Debug)]
pub enum MathNode {
    Text {
        value: String,
    },
    Number {
        value: String,
    },
    Variable {
        value: String,
    },
    Row {
        items: Vec<MathNode>,
    },
    Fraction {
        numerator: Box<MathNode>,
        denominator: Box<MathNode>,
    },
    Sqrt {
        radicand: Box<MathNode>,
    },
    Superscript {
        base: Box<MathNode>,
        exponent: Box<MathNode>,
    },
    Parentheses {
        inner: Box<MathNode>,
    },
}

pub fn text(value: impl Into<String>) -> MathNode {
    MathNode::Text {
        value: value.into(),
    }
}

pub fn number(value: impl Into<String>) -> MathNode {
    MathNode::Number {
        value: value.into(),
    }
}

pub fn variable(value: impl Into<String>) -> MathNode {
    MathNode::Variable {
        value: value.into(),
    }
}

pub fn row(items: Vec<MathNode>) -> MathNode {
    if items.len() == 1 {
        items.into_iter().next().unwrap()
    } else {
        MathNode::Row { items }
    }
}

pub fn frac(numerator: MathNode, denominator: MathNode) -> MathNode {
    MathNode::Fraction {
        numerator: Box::new(numerator),
        denominator: Box::new(denominator),
    }
}

pub fn sqrt(radicand: MathNode) -> MathNode {
    MathNode::Sqrt {
        radicand: Box::new(radicand),
    }
}

pub fn superscript(base: MathNode, exponent: MathNode) -> MathNode {
    MathNode::Superscript {
        base: Box::new(base),
        exponent: Box::new(exponent),
    }
}

pub fn parentheses(inner: MathNode) -> MathNode {
    MathNode::Parentheses {
        inner: Box::new(inner),
    }
}

pub fn rational(value: &Rat) -> MathNode {
    if rational::is_integer(value) {
        number(value.numer().to_string())
    } else {
        frac(
            number(value.numer().to_string()),
            number(value.denom().to_string()),
        )
    }
}

pub fn rational_with_minus(value: &Rat) -> MathNode {
    if rational::is_integer(value) {
        number(rational::pretty(value))
    } else {
        frac(
            number(value.numer().to_string().replace('-', "\u{2212}")),
            number(value.denom().to_string()),
        )
    }
}

/// Render a `MathNode` as LaTeX.  Kept here so copy-to-LaTeX and the solver
/// always describe the same expression.
pub fn to_latex(node: &MathNode) -> String {
    match node {
        MathNode::Text { value } => latex_text(value),
        MathNode::Number { value } => value.replace('\u{2212}', "-"),
        MathNode::Variable { value } => value.clone(),
        MathNode::Row { items } => items.iter().map(to_latex).collect(),
        MathNode::Fraction {
            numerator,
            denominator,
        } => format!(
            "\\frac{{{}}}{{{}}}",
            to_latex(numerator),
            to_latex(denominator)
        ),
        MathNode::Sqrt { radicand } => format!("\\sqrt{{{}}}", to_latex(radicand)),
        MathNode::Superscript { base, exponent } => {
            format!("{}^{{{}}}", to_latex(base), to_latex(exponent))
        }
        MathNode::Parentheses { inner } => format!("\\left({}\\right)", to_latex(inner)),
    }
}

fn latex_text(value: &str) -> String {
    match value {
        "\u{00b1}" => "\\pm ".to_string(),
        "\u{2212}" => "-".to_string(),
        "\u{00d7}" => "\\times ".to_string(),
        "\u{00b7}" => "\\cdot ".to_string(),
        "\u{221e}" => "\\infty ".to_string(),
        "\u{0394}" => "\\Delta ".to_string(),
        "\u{2260}" => "\\neq ".to_string(),
        "\u{2264}" => "\\le ".to_string(),
        "\u{2265}" => "\\ge ".to_string(),
        other => other.to_string(),
    }
}
