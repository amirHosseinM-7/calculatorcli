//! The original terminal calculator, preserved under `--cli`.
//!
//! Expressions such as `2 + 3 * 4` still use `exmex` and print a floating
//! point number.  Inputs that look like equations are routed to the exact
//! solver instead.  All wording follows the language passed on the command
//! line (`--fa` or `--en`).

use std::fmt::Display;
use std::io::{self, IsTerminal, Write};

use exmex::eval_str;

use crate::i18n::{self, Lang};
use crate::solver::{self, SolveResponse, Status};

/// Wrap `text` in an SGR colour sequence when the output is a real terminal
/// and the user has not asked for plain output with `NO_COLOR`.
///
/// Windows consoles enable virtual-terminal processing in `main`; legacy
/// shells and redirected output therefore receive clean, unescaped text.
fn style(code: &str, text: impl Display) -> String {
    if colors_enabled() {
        format!("\x1b[{code}m{text}\x1b[0m")
    } else {
        text.to_string()
    }
}

fn colors_enabled() -> bool {
    std::env::var_os("NO_COLOR").is_none() && io::stdout().is_terminal()
}

fn clear_screen() {
    if colors_enabled() {
        print!("\x1b[2J\x1b[H");
    }
}

pub fn run(lang: Lang) -> io::Result<()> {
    let t = |fa: &'static str, en: &'static str| i18n::pick_str(lang, fa, en);

    println!(
        "{} \u{2014} {}",
        style("36", t("ماشین‌حساب معادله", "equation terminal")),
        t("حالت خط فرمان", "CLI mode")
    );
    println!(
        "{}",
        t(
            "یک معادله (2x + 3 = 11)، یک عبارت (2 + 3 * 4) یا help بنویسید.",
            "Type an equation (2x + 3 = 11), an expression (2 + 3 * 4), or help."
        )
    );
    println!(
        "{}",
        t(
            "برای خروج exit را بزنید یا Ctrl+C را فشار دهید.",
            "Type exit or press Ctrl+C to quit."
        )
    );
    println!();

    loop {
        print!("{} ", style("36", ">>"));
        io::stdout().flush()?;
        let mut input = String::new();
        if io::stdin().read_line(&mut input)? == 0 {
            println!();
            break;
        }
        let input = input.trim();
        if input.is_empty() {
            continue;
        }
        match input.to_ascii_lowercase().as_str() {
            "q" | "exit" | "quit" => break,
            "clear" | "cls" => {
                clear_screen();
                io::stdout().flush()?;
                continue;
            }
            "help" | "?" | "راهنما" => {
                print_help(lang);
                continue;
            }
            _ => {}
        }

        if looks_like_math(input) {
            let response = solver::solve(input, lang);
            print_response(lang, &response);
        } else {
            match eval_str::<f64>(input) {
                Ok(result) => println!("{result}"),
                Err(_) => println!(
                    "{}",
                    t(
                        "این عبارت محاسبه نشد. برای دیدن نحو پشتیبانی‌شده help را بزنید.",
                        "I couldn't evaluate that. Type help to see the supported equation syntax."
                    )
                ),
            }
        }
    }
    Ok(())
}

fn looks_like_math(input: &str) -> bool {
    input.contains('=')
        || input.contains(';')
        || input.contains('\n')
        || input
            .chars()
            .any(|c| c.is_ascii_alphabetic() || c == '√' || c == '²')
}

fn print_response(lang: Lang, response: &SolveResponse) {
    let t = |fa: &'static str, en: &'static str| i18n::pick_str(lang, fa, en);

    match response.status {
        Status::Solved => {
            println!(
                "{} \u{00b7} {}",
                style("32", &response.category),
                response.headline
            );
            for set in &response.solutions {
                for assignment in &set.assignments {
                    if assignment.variable.is_empty() {
                        println!("  {}", assignment.plain);
                    } else {
                        println!("  {} = {}", assignment.variable, assignment.plain);
                    }
                    if !assignment.approx.is_empty() {
                        println!(
                            "      {}",
                            style("2", format!("\u{2248} {}", assignment.approx.join(", ")))
                        );
                    }
                    if let Some(multiplicity) = assignment.multiplicity {
                        println!(
                            "      {}",
                            style(
                                "2",
                                i18n::pick(
                                    lang,
                                    format!("تکرار {multiplicity} بار"),
                                    format!("multiplicity {multiplicity}")
                                )
                            )
                        );
                    }
                    if assignment.approximate {
                        println!(
                            "      {}",
                            style("33", t("مقدار تقریبی", "approximate value"))
                        );
                    }
                }
            }
            if let Some(message) = &response.message {
                println!("  {}", style("2", message));
            }
            for warning in &response.warnings {
                println!("  {} {warning}", style("33", "!"));
            }
            println!(
                "{}",
                style(
                    "2",
                    format!(
                        "  {}",
                        t(
                            "برای دیدن حل گام‌به‌گام، برنامهٔ گرافیکی را اجرا کنید.",
                            "Launch the desktop app to see step-by-step work."
                        )
                    )
                )
            );
        }
        Status::NoSolution | Status::Infinite => {
            println!("{}", style("33", &response.headline));
            if let Some(message) = &response.message {
                println!("  {message}");
            }
        }
        Status::Unsupported => {
            println!("{}", style("33", &response.headline));
            if let Some(message) = &response.message {
                println!("  {message}");
            }
            if let Some(hint) = &response.hint {
                println!("  {}", style("2", hint));
            }
        }
        Status::Error => {
            println!("{}", style("31", &response.headline));
            if let Some(message) = &response.message {
                println!("  {message}");
            }
            if let Some(hint) = &response.hint {
                println!("  {}", style("2", hint));
            }
        }
    }
}

fn print_help(lang: Lang) {
    let t = |fa: &'static str, en: &'static str| i18n::pick_str(lang, fa, en);

    println!("{}", t("ورودی‌های پشتیبانی‌شده:", "Supported input:"));
    println!("  {}:      2x + 3 = 11", t("خطی", "Linear"));
    println!("  {}:   x^2 - 5x + 6 = 0", t("درجه دوم", "Quadratic"));
    println!("  {}:  x^3 - 6x^2 + 11x - 6 = 0", t("درجه سوم", "Cubic"));
    println!("  {}: x^4 - 5x^2 + 4 = 0", t("درجه چهارم", "Quartic"));
    println!(
        "  {}:      x^5 - x + 1 = 0",
        t("درجات بالاتر", "Higher degree")
    );
    println!(
        "  {}:     sqrt(x + 3) = x - 3   (√(x+3) = x - 3 {})",
        t("رادیکالی", "Radical"),
        t("هم", "too")
    );
    println!("  {}:    (2x + 1)/(x - 3) = 4", t("گویا", "Rational"));
    println!("  {}:      x + y = 5; x - y = 1", t("دستگاه", "System"));
    println!();
    println!(
        "{}",
        t(
            "نحو: ^ یا ** برای توان، ضرب ضمنی (2x، 3(x+1))، √ و ² یونیکد، اعشار (به کسر دقیق تبدیل می‌شود).",
            "Syntax: ^ or ** for powers, implicit multiplication (2x, 3(x+1)), unicode √ and ², decimals (converted to exact fractions)."
        )
    );
    println!(
        "{}",
        t(
            "دستورها: clear، help، exit — برنامهٔ گرافیکی: cargo run",
            "Commands: clear, help, exit — desktop UI: cargo run"
        )
    );
}
