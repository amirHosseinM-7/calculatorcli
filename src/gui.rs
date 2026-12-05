//! Persian-first native desktop interface implemented with Iced.
//!
//! Typography is deliberate:
//!
//! * every equation, answer and mathematical fragment is set in the bundled
//!   STIX Two Math face (a real OpenType MATH font),
//! * all remaining text — labels, sentences, hints, buttons — uses Vazirmatn in
//!   Persian and JetBrains Mono in English,
//! * `Shaping::Advanced` is requested everywhere, because iced's default
//!   shaping is "basic" and would draw Persian letters disconnected and in
//!   visual left-to-right order.
//!
//! Two layout rules keep the right-to-left interface honest, and every widget
//! below follows them:
//!
//! 1. **Every text has a definite width.**  Persian glyph runs are positioned
//!    from the right edge of the width they were shaped with, so a text whose
//!    shaped width differs from its laid out width slides sideways.  `fill(...)`
//!    gives prose and equations the full width of their container; `tight_ui`
//!    and `tight_math` give chips and badges a `Fixed` width measured with the
//!    same shaper and fonts iced uses.  Neither relies on `align_x`.
//!
//! 2. **Horizontal order is mirrored, not reversed by hand.**  `dir_row` takes
//!    its children in reading order and flips them for Persian, and `chip_row`
//!    additionally keeps a group of chips hugging the reading-start edge.

use crate::i18n::{self, Lang};
use crate::mathfmt;
use crate::plot::{self, CurveKind, Plot};
use crate::solver::{self, Assignment, SolveResponse, Status};
use iced::advanced::text::Shaping;
use iced::alignment::Horizontal;
use iced::border::Radius;
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke, Text as CanvasText};
use iced::widget::container::Style as BoxStyle;
use iced::widget::text::IntoFragment;
use iced::widget::{Row, Space, Text, button, column, container, scrollable, text, text_input};
use iced::{
    Alignment, Background, Border, Color, Element, Font, Length, Padding, Point, Rectangle, Shadow,
    Size, Task, Theme, application, clipboard, font, mouse,
};

// ---------------------------------------------------------------- palette ---

const BG: Color = Color::from_rgb(0.039, 0.051, 0.078);
const SIDEBAR: Color = Color::from_rgb(0.047, 0.063, 0.094);
const PANEL: Color = Color::from_rgb(0.071, 0.094, 0.149);
const PANEL_SOFT: Color = Color::from_rgb(0.055, 0.078, 0.125);
const BORDER: Color = Color::from_rgb(0.118, 0.149, 0.212);
const TEXT: Color = Color::from_rgb(0.910, 0.929, 0.969);
const DIM: Color = Color::from_rgb(0.545, 0.584, 0.667);
const FAINT: Color = Color::from_rgb(0.357, 0.396, 0.471);
const ACCENT: Color = Color::from_rgb(0.498, 0.702, 1.000);
const ACCENT_SOFT: Color = Color::from_rgb(0.106, 0.165, 0.271);
const ANSWER: Color = Color::from_rgb(0.498, 0.890, 0.753);
const ANSWER_SOFT: Color = Color::from_rgb(0.059, 0.126, 0.110);
const ANSWER_BORDER: Color = Color::from_rgb(0.118, 0.290, 0.243);
const WARNING: Color = Color::from_rgb(1.000, 0.769, 0.420);

// ------------------------------------------------------------------ fonts ---

/// STIX Two Math is an OpenType MATH face designed for scientific publishing.
const MATH_FONT: Font = Font::with_name("STIX Two Math");
/// Monospaced face for the English interface.
const MONO_FONT: Font = Font::with_name("JetBrains Mono");
/// Vazirmatn is a Persian/Latin face with a large, well hinted x-height.
const PERSIAN_FONT: Font = Font::with_name("Vazirmatn");

const MATH_FONT_DATA: &[u8] = include_bytes!("../assets/fonts/STIXTwoMath-Regular.otf");
const MONO_FONT_DATA: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");
const MONO_MEDIUM_DATA: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf");
const MONO_BOLD_DATA: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf");
const PERSIAN_FONT_DATA: &[u8] = include_bytes!("../assets/fonts/Vazirmatn-Regular.ttf");
const PERSIAN_MEDIUM_DATA: &[u8] = include_bytes!("../assets/fonts/Vazirmatn-Medium.ttf");
const PERSIAN_BOLD_DATA: &[u8] = include_bytes!("../assets/fonts/Vazirmatn-Bold.ttf");

// ------------------------------------------------------------------ state ---

#[derive(Clone)]
struct HistoryItem {
    input: String,
    summary: String,
}

struct CalculatorApp {
    input: String,
    response: Option<SolveResponse>,
    plot: Option<Plot>,
    history: Vec<HistoryItem>,
    show_steps: bool,
    lang: Lang,
    captured: bool,
    frames: u32,
}

#[derive(Debug, Clone)]
enum Message {
    InputChanged(String),
    Solve,
    Clear,
    ClearHistory,
    ToggleSteps(bool),
    ToggleLang,
    LoadHistory(String),
    LoadExample(&'static str),
    Insert(&'static str),
    Copy(String),
    FontLoaded,
    Capture,
    Captured(Option<iced::window::Screenshot>),
}

pub fn run(lang: Lang) -> iced::Result {
    application("حل‌کنندهٔ معادله", update, view)
        .theme(|_| Theme::Dark)
        .subscription(subscription)
        .window_size((
            1040.0,
            std::env::var("CALC_HEIGHT")
                .ok()
                .and_then(|value| value.parse::<f32>().ok())
                .unwrap_or(820.0),
        ))
        .run_with(move || {
            // `CALC_INPUT` is a development aid for capturing specific plots;
            // an installed build normally starts with the quadratic example.
            let initial =
                std::env::var("CALC_INPUT").unwrap_or_else(|_| "x^2 - 5x + 6 = 0".to_owned());
            let mut app = CalculatorApp {
                input: initial,
                show_steps: true,
                lang,
                captured: false,
                frames: 0,
                response: None,
                plot: None,
                history: Vec::new(),
            };
            solve(&mut app);
            (
                app,
                Task::batch([
                    font::load(MATH_FONT_DATA).map(|_| Message::FontLoaded),
                    font::load(MONO_FONT_DATA).map(|_| Message::FontLoaded),
                    font::load(MONO_MEDIUM_DATA).map(|_| Message::FontLoaded),
                    font::load(MONO_BOLD_DATA).map(|_| Message::FontLoaded),
                    font::load(PERSIAN_FONT_DATA).map(|_| Message::FontLoaded),
                    font::load(PERSIAN_MEDIUM_DATA).map(|_| Message::FontLoaded),
                    font::load(PERSIAN_BOLD_DATA).map(|_| Message::FontLoaded),
                ]),
            )
        })
}

fn update(app: &mut CalculatorApp, message: Message) -> Task<Message> {
    match message {
        Message::InputChanged(value) => app.input = value,
        Message::Solve => solve(app),
        Message::Clear => {
            app.input.clear();
            app.response = None;
            app.plot = None;
        }
        Message::ClearHistory => app.history.clear(),
        Message::ToggleSteps(value) => app.show_steps = value,
        Message::ToggleLang => {
            app.lang = app.lang.other();
            // Re-solve so the worked solution switches language too.
            if !app.input.trim().is_empty() {
                solve(app);
            }
        }
        Message::LoadHistory(input) => {
            app.input = input;
            solve(app);
        }
        Message::LoadExample(input) => {
            app.input = input.to_owned();
            solve(app);
        }
        Message::Insert(token) => app.input.push_str(token),
        Message::Copy(value) => return clipboard::write(value),
        Message::FontLoaded => {}
        Message::Capture => {
            app.frames += 1;
            if app.captured || app.frames < 140 {
                return Task::none();
            }
            app.captured = true;
            return iced::window::get_latest()
                .and_then(|id| iced::window::screenshot(id).map(Some))
                .map(Message::Captured);
        }
        Message::Captured(screenshot) => {
            if let Some(shot) = screenshot {
                let width = shot.size.width;
                let height = shot.size.height;
                let mut out = format!("P6\n{width} {height}\n255\n").into_bytes();
                for pixel in shot.bytes.chunks_exact(4) {
                    out.extend_from_slice(&pixel[..3]);
                }
                // `std::env::temp_dir()` is %TEMP% on Windows, /var/folders/… on
                // macOS and /tmp on Linux; never hard-code a POSIX path.
                let path = std::env::temp_dir().join("calc_shot.ppm");
                let _ = std::fs::write(path, out);
            }
        }
    }
    Task::none()
}

fn subscription(app: &CalculatorApp) -> iced::Subscription<Message> {
    if app.captured || !capture_enabled() {
        iced::Subscription::none()
    } else {
        iced::window::frames().map(|_| Message::Capture)
    }
}

/// The frame-based screenshot dump is a development aid only. It stays off
/// unless `CALC_SHOT` is set, so an installed build never writes to `/tmp`.
fn capture_enabled() -> bool {
    std::env::var_os("CALC_SHOT").is_some()
}

fn solve(app: &mut CalculatorApp) {
    let input = app.input.trim();
    if input.is_empty() {
        return;
    }
    let response = solver::solve(input, app.lang);
    let summary = solution_summary(&response);
    // Sampling the equation for the graph is comparatively expensive; do it
    // once per solution, not on every UI redraw.
    let plot = plot::build(input, app.lang);
    app.history.retain(|item| item.input != input);
    app.history.insert(
        0,
        HistoryItem {
            input: input.to_owned(),
            summary,
        },
    );
    app.history.truncate(30);
    app.response = Some(response);
    app.plot = plot;
}

// -------------------------------------------------------------- direction ---

/// A row whose children are given in reading order and mirrored for Persian.
fn dir_row<'a>(lang: Lang, items: Vec<Element<'a, Message>>) -> Row<'a, Message> {
    let items: Vec<Element<'a, Message>> = if lang.is_rtl() {
        items.into_iter().rev().collect()
    } else {
        items
    };
    Row::with_children(items).width(Length::Fill)
}

/// A row of chips that hugs the reading-start edge of the available width.
fn chip_row<'a>(lang: Lang, items: Vec<Element<'a, Message>>) -> Row<'a, Message> {
    let mut children: Vec<Element<'a, Message>> = Vec::with_capacity(items.len() + 1);
    let slack = Space::new(Length::Fill, Length::Shrink);

    if lang.is_rtl() {
        // Children are laid out left to right, so the slack has to come first
        // for the chips to end up against the right edge.
        children.push(slack.into());
        children.extend(items.into_iter().rev());
    } else {
        children.extend(items);
        children.push(slack.into());
    }

    Row::with_children(children).align_y(Alignment::Center)
}

// ------------------------------------------------------------------- text ---

/// Interface chrome: buttons, labels, chips.
fn chrome_font(lang: Lang) -> Font {
    if lang.is_rtl() {
        PERSIAN_FONT
    } else {
        MONO_FONT
    }
}

/// Running prose.  English keeps the mathematical face it always had; Persian
/// needs Vazirmatn, and the math symbols inside a sentence fall back to STIX.
fn prose_font(lang: Lang) -> Font {
    if lang.is_rtl() {
        PERSIAN_FONT
    } else {
        MATH_FONT
    }
}

fn ui<'a>(lang: Lang, value: impl IntoFragment<'a>) -> Text<'a> {
    text(value)
        .font(chrome_font(lang))
        .shaping(Shaping::Advanced)
}

fn prose<'a>(lang: Lang, value: impl IntoFragment<'a>) -> Text<'a> {
    text(value)
        .font(prose_font(lang))
        .shaping(Shaping::Advanced)
}

fn math<'a>(value: impl IntoFragment<'a>) -> Text<'a> {
    text(value).font(MATH_FONT).shaping(Shaping::Advanced)
}

fn label<'a>(lang: Lang, value: impl IntoFragment<'a>) -> Text<'a> {
    ui(lang, value).size(11)
}

/// A chip/badge label whose width is fixed to its measured, intrinsic width.
fn tight_ui<'a>(lang: Lang, value: &str, size: f32, color: Color) -> Element<'a, Message> {
    let family = if lang.is_rtl() {
        "Vazirmatn"
    } else {
        "JetBrains Mono"
    };
    let measured = crate::metrics::width(value, size, family);

    ui(lang, value.to_owned())
        .size(size)
        .color(color)
        .width(Length::Fixed(measured))
        .into()
}

/// A mathematical chip label with a measured, fixed width.
fn tight_math<'a>(value: &str, size: f32, color: Color) -> Element<'a, Message> {
    let measured = crate::metrics::width(value, size, "STIX Two Math");

    math(value.to_owned())
        .size(size)
        .color(color)
        .width(Length::Fixed(measured))
        .into()
}

/// Prose, headings and equations stretch across their container.  Persian
/// glyph runs are right-aligned by the shaper inside that full width.
fn fill<'a>(text: Text<'a>) -> Element<'a, Message> {
    text.width(Length::Fill).into()
}

// ------------------------------------------------------------------- view ---

fn view(app: &CalculatorApp) -> Element<'_, Message> {
    dir_row(app.lang, vec![sidebar(app), main_column(app)])
        .height(Length::Fill)
        .into()
}

fn sidebar(app: &CalculatorApp) -> Element<'_, Message> {
    let lang = app.lang;
    let mut items = column![dir_row(
        lang,
        vec![
            fill(label(lang, i18n::pick_str(lang, "تاریخچه", "HISTORY")).color(FAINT)),
            button(tight_ui(
                lang,
                i18n::pick_str(lang, "پاک کن", "clear"),
                11.0,
                FAINT
            ))
            .padding([4, 8])
            .style(ghost_button)
            .on_press(Message::ClearHistory)
            .into(),
        ],
    )]
    .spacing(14)
    .width(Length::Fill);

    if app.history.is_empty() {
        items = items.push(fill(
            prose(
                lang,
                i18n::pick_str(
                    lang,
                    "معادله‌های حل‌شده اینجا نمایش داده می‌شوند.",
                    "Solved equations appear here.",
                ),
            )
            .size(12)
            .color(FAINT),
        ));
    }

    for item in &app.history {
        items = items.push(
            button(
                column![
                    fill(math(mathfmt::pretty(&item.input)).size(14).color(TEXT)),
                    fill(math(mathfmt::pretty(&item.summary)).size(15).color(ANSWER)),
                ]
                .spacing(4)
                .width(Length::Fill),
            )
            .padding([8, 10])
            .width(Length::Fill)
            .style(history_button)
            .on_press(Message::LoadHistory(item.input.clone())),
        );
    }

    let items = items.padding(Padding {
        top: 0.0,
        right: 10.0,
        bottom: 4.0,
        left: 0.0,
    });
    container(scrollable(items).height(Length::Fill).style(scroll_style))
        .width(240)
        .height(Length::Fill)
        .padding([22, 16])
        .style(sidebar_box)
        .into()
}

fn main_column(app: &CalculatorApp) -> Element<'_, Message> {
    let lang = app.lang;

    let title = column![
        fill(
            prose(
                lang,
                i18n::pick_str(lang, "حل‌کنندهٔ معادله", "Equation Solver")
            )
            .size(28)
            .color(TEXT)
        ),
        fill(
            prose(
                lang,
                i18n::pick_str(
                    lang,
                    "جبر دقیق، گام‌به‌گام و به زبان فارسی",
                    "Exact algebra, typeset in STIX Two Math",
                ),
            )
            .size(14)
            .color(DIM)
        ),
    ]
    .spacing(6)
    .width(Length::Fill);

    let steps_toggle = button(tight_ui(
        lang,
        i18n::pick_str(lang, "مرحله‌های حل", "Steps"),
        12.0,
        if app.show_steps { ACCENT } else { FAINT },
    ))
    .padding([6, 12])
    .style(if app.show_steps {
        chip_active
    } else {
        chip_button
    })
    .on_press(Message::ToggleSteps(!app.show_steps));

    let language_toggle = button(tight_ui(
        lang,
        i18n::pick_str(lang, "English", "فارسی"),
        12.0,
        DIM,
    ))
    .padding([6, 12])
    .style(ghost_button)
    .on_press(Message::ToggleLang);

    let header = dir_row(
        lang,
        vec![title.into(), steps_toggle.into(), language_toggle.into()],
    )
    .spacing(8)
    .align_y(Alignment::Center);

    // The input line is typeset in the same MATH face as the results, so the
    // equation keeps its mathematical shape while it is being typed.  It stays
    // left-aligned in both languages: equations are read left to right.
    let editor = text_input(
        i18n::pick_str(lang, "مثال: x^2 - 5x + 6 = 0", "e.g. x^2 - 5x + 6 = 0"),
        &app.input,
    )
    .on_input(Message::InputChanged)
    .on_submit(Message::Solve)
    .padding([12, 14])
    .size(20)
    .font(MATH_FONT)
    .align_x(Horizontal::Left)
    .style(input_box)
    .width(Length::Fill);

    let mut insert_items: Vec<Element<'_, Message>> = vec![tight_ui(
        lang,
        i18n::pick_str(lang, "درج", "INSERT"),
        11.0,
        FAINT,
    )];
    for (display, inserted) in [
        ("x", "x"),
        ("y", "y"),
        ("x\u{00b2}", "^2"),
        ("x\u{00b3}", "^3"),
        ("\u{221a}", "sqrt("),
        ("(", "("),
        (")", ")"),
        ("=", "="),
        ("+", "+"),
        ("\u{2212}", "-"),
        ("\u{00d7}", "*"),
        ("\u{00f7}", "/"),
    ] {
        insert_items.push(
            button(tight_math(display, 16.0, TEXT))
                .padding([4, 10])
                .style(chip_button)
                .on_press(Message::Insert(inserted))
                .into(),
        );
    }
    let quick_insert = chip_row(lang, insert_items).spacing(6);

    let controls = dir_row(
        lang,
        vec![
            button(tight_ui(
                lang,
                i18n::pick_str(lang, "حل کن", "Solve"),
                14.0,
                BG,
            ))
            .padding([10, 22])
            .style(primary_button)
            .on_press(Message::Solve)
            .into(),
            button(tight_ui(
                lang,
                i18n::pick_str(lang, "پاک کردن", "Clear"),
                14.0,
                DIM,
            ))
            .padding([10, 18])
            .style(ghost_button)
            .on_press(Message::Clear)
            .into(),
            Space::new(Length::Fill, Length::Shrink).into(),
            fill(
                ui(
                    lang,
                    i18n::pick_str(lang, "برای حل Enter را بزنید", "enter to solve"),
                )
                .size(11)
                .color(FAINT),
            ),
        ],
    )
    .spacing(10)
    .align_y(Alignment::Center);

    // Three short rows keep the examples inside the window width instead of
    // forcing the whole column wider than the viewport.
    let mut first_row: Vec<Element<'_, Message>> = vec![tight_ui(
        lang,
        i18n::pick_str(lang, "نمونه‌ها", "EXAMPLES"),
        11.0,
        FAINT,
    )];
    first_row.extend(example_chips(&[
        "2x + 3 = 11",
        "x^2 - 5x + 6 = 0",
        "x^3 - 6x^2 + 11x - 6 = 0",
    ]));

    let mut second_row: Vec<Element<'_, Message>> =
        vec![Space::new(Length::Fixed(72.0), Length::Shrink).into()];
    second_row.extend(example_chips(&[
        "x^4 + 4 = 0",
        "x^5 - x + 1 = 0",
        "sqrt(x + 3) = x - 3",
    ]));

    let mut third_row: Vec<Element<'_, Message>> =
        vec![Space::new(Length::Fixed(72.0), Length::Shrink).into()];
    third_row.extend(example_chips(&[
        "(2x + 1)/(x - 3) = 4",
        "x + y = 5; x - y = 1",
    ]));

    let examples = column![
        chip_row(lang, first_row).spacing(6),
        chip_row(lang, second_row).spacing(6),
        chip_row(lang, third_row).spacing(6),
    ]
    .spacing(6)
    .width(Length::Fill);

    let mut body = column![
        header,
        Space::new(Length::Shrink, 6),
        input_panel(lang, editor, quick_insert, controls),
        examples,
    ]
    .spacing(16)
    .padding(Padding {
        top: 0.0,
        right: 16.0,
        bottom: 4.0,
        left: 0.0,
    })
    .width(Length::Fill);

    if let Some(response) = &app.response {
        body = body.push(render_response(
            lang,
            response,
            app.show_steps,
            app.plot.as_ref(),
        ));
    }

    container(scrollable(body).height(Length::Fill).style(scroll_style))
        .padding([24, 28])
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn example_chips<'a>(examples: &[&'static str]) -> Vec<Element<'a, Message>> {
    examples
        .iter()
        .map(|example| {
            button(tight_math(&mathfmt::pretty(example), 13.0, DIM))
                .padding([4, 9])
                .style(chip_button)
                .on_press(Message::LoadExample(example))
                .into()
        })
        .collect()
}

fn input_panel<'a>(
    lang: Lang,
    editor: iced::widget::text_input::TextInput<'a, Message>,
    quick_insert: Row<'a, Message>,
    controls: Row<'a, Message>,
) -> Element<'a, Message> {
    container(
        column![
            fill(
                label(
                    lang,
                    i18n::pick_str(lang, "معادله یا عبارت", "EQUATION OR EXPRESSION")
                )
                .color(FAINT)
            ),
            editor,
            quick_insert,
            controls,
        ]
        .spacing(12)
        .width(Length::Fill),
    )
    .padding(18)
    .width(Length::Fill)
    .style(panel_box)
    .into()
}

fn render_response<'a>(
    lang: Lang,
    response: &'a SolveResponse,
    show_steps: bool,
    plot: Option<&'a Plot>,
) -> Element<'a, Message> {
    let mut panel = column![
        dir_row(
            lang,
            vec![
                fill(label(lang, i18n::pick_str(lang, "معادله", "EQUATION")).color(FAINT)),
                status_chip(lang, response),
            ],
        )
        .align_y(Alignment::Center),
        fill(math(mathfmt::pretty(&response.input)).size(28).color(TEXT)),
    ]
    .spacing(10)
    .width(Length::Fill);

    panel = panel.push(divider());
    panel = panel.push(
        dir_row(
            lang,
            vec![
                fill(label(lang, i18n::pick_str(lang, "پاسخ", "ANSWER")).color(FAINT)),
                tight_ui(lang, &response.category, 11.0, FAINT),
            ],
        )
        .align_y(Alignment::Center),
    );

    let assignments: Vec<&Assignment> = response
        .solutions
        .iter()
        .flat_map(|set| set.assignments.iter())
        .collect();

    if assignments.is_empty() {
        panel = panel.push(fill(
            prose(lang, response.headline.clone())
                .size(26)
                .color(if response.ok { TEXT } else { WARNING }),
        ));
    } else {
        for assignment in assignments {
            panel = panel.push(answer_row(lang, assignment));
        }
    }

    if let Some(message) = &response.message {
        panel = panel.push(fill(prose(lang, message.clone()).size(14).color(DIM)));
    }
    if let Some(hint) = &response.hint {
        panel = panel.push(fill(prose(lang, hint.clone()).size(13).color(FAINT)));
    }
    for warning in &response.warnings {
        panel = panel.push(
            dir_row(
                lang,
                vec![
                    fill(prose(lang, warning.clone()).size(13).color(WARNING)),
                    tight_ui(lang, "!", 12.0, WARNING),
                ],
            )
            .spacing(8)
            .align_y(Alignment::Center),
        );
    }

    let card = container(panel.spacing(8))
        .padding(22)
        .width(Length::Fill)
        .style(answer_box);

    let mut stack = column![card].spacing(16).width(Length::Fill);
    if show_steps && !response.steps.is_empty() {
        stack = stack.push(steps_panel(lang, response, plot));
    }
    stack.into()
}

fn answer_row(lang: Lang, assignment: &Assignment) -> Element<'_, Message> {
    let value = mathfmt::pretty(&assignment.plain);
    let display = if assignment.variable.is_empty() {
        value.clone()
    } else {
        format!("{} = {}", mathfmt::pretty(&assignment.variable), value)
    };

    let mut details = column![].spacing(6).width(Length::Fill);
    if !assignment.approx.is_empty() {
        details = details.push(fill(
            ui(
                lang,
                format!(
                    "\u{2248} {}",
                    assignment
                        .approx
                        .iter()
                        .map(|approx| mathfmt::pretty(approx))
                        .collect::<Vec<_>>()
                        .join(",  ")
                ),
            )
            .size(14)
            .color(DIM),
        ));
    }
    if let Some(multiplicity) = assignment.multiplicity {
        details = details.push(fill(
            ui(
                lang,
                i18n::pick(
                    lang,
                    format!("تکرار {multiplicity} بار"),
                    format!("multiplicity {multiplicity}"),
                ),
            )
            .size(12)
            .color(FAINT),
        ));
    }
    if assignment.approximate {
        details = details.push(fill(
            ui(lang, i18n::pick_str(lang, "مقدار تقریبی", "approximate"))
                .size(12)
                .color(WARNING),
        ));
    }
    if assignment.complex {
        details = details.push(fill(
            ui(lang, i18n::pick_str(lang, "ریشهٔ مختلط", "complex root"))
                .size(12)
                .color(FAINT),
        ));
    }

    let block = column![
        fill(
            math(display.clone())
                .size(32)
                .line_height(1.2)
                .color(ANSWER)
        ),
        details,
    ]
    .spacing(2)
    .width(Length::Fill);

    dir_row(
        lang,
        vec![
            block.into(),
            button(tight_ui(
                lang,
                i18n::pick_str(lang, "کپی", "copy"),
                11.0,
                FAINT,
            ))
            .padding([5, 10])
            .style(ghost_button)
            .on_press(Message::Copy(display))
            .into(),
        ],
    )
    .align_y(Alignment::Center)
    .into()
}

fn steps_panel<'a>(
    lang: Lang,
    response: &'a SolveResponse,
    plot: Option<&'a Plot>,
) -> Element<'a, Message> {
    let mut list = column![fill(
        label(lang, i18n::pick_str(lang, "مرحله‌های حل", "SOLUTION STEPS")).color(FAINT)
    )]
    .spacing(6)
    .width(Length::Fill);

    if let Some(plot) = plot {
        list = list.push(plot_panel(lang, plot.clone()));
    }

    for (index, step) in response.steps.iter().enumerate() {
        let mut entry = column![fill(
            prose(lang, mathfmt::pretty(&step.title))
                .size(12)
                .color(TEXT)
        )]
        .spacing(2)
        .width(Length::Fill);

        if let Some(detail) = &step.detail {
            if !detail.trim().is_empty() {
                entry = entry.push(fill(
                    prose(lang, mathfmt::pretty(detail))
                        .size(13)
                        .line_height(1.3)
                        .color(DIM),
                ));
            }
        }

        list = list.push(
            container(
                dir_row(
                    lang,
                    vec![
                        container(tight_ui(lang, &format!("{}", index + 1), 10.0, ACCENT))
                            .padding([2, 6])
                            .style(step_badge)
                            .into(),
                        entry.into(),
                    ],
                )
                .spacing(8)
                .align_y(Alignment::Start),
            )
            .padding([7, 9])
            .width(Length::Fill)
            .style(step_box),
        );
    }

    container(list).padding(12).style(panel_box).into()
}

// ------------------------------------------------------------------- plot ---

fn plot_panel<'a>(lang: Lang, plot: Plot) -> Element<'a, Message> {
    let caption_text = plot.caption.clone();
    let caption = fill(label(lang, caption_text).size(10).color(FAINT));

    column![
        caption,
        Canvas::new(PlotCanvas { plot })
            .width(Length::Fill)
            .height(Length::Fixed(132.0)),
    ]
    .spacing(2)
    .width(Length::Fill)
    .into()
}

/// A compact axes-and-curves drawing of the current equation.
struct PlotCanvas {
    plot: Plot,
}

impl canvas::Program<Message> for PlotCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let left = 24.0_f64;
        let right = 10.0_f64;
        let top = 6.0_f64;
        let bottom = 14.0_f64;
        let width = (frame.width() as f64 - left - right).max(1.0);
        let height = (frame.height() as f64 - top - bottom).max(1.0);
        let plot = &self.plot;

        let to_x = |value: f64| left + (value - plot.x_min) / (plot.x_max - plot.x_min) * width;
        let to_y =
            |value: f64| top + height - (value - plot.y_min) / (plot.y_max - plot.y_min) * height;

        // Background and a light integer grid.
        frame.fill_rectangle(
            Point::new(left as f32, top as f32),
            Size::new(width as f32, height as f32),
            PANEL_SOFT,
        );

        let step = if plot.x_max - plot.x_min <= 8.0 {
            1.0
        } else if plot.x_max - plot.x_min <= 24.0 {
            2.0
        } else {
            5.0
        };

        let mut grid = Path::new(|path| {
            let mut x = (plot.x_min / step).ceil() * step;
            while x <= plot.x_max {
                let px = to_x(x) as f32;
                path.move_to(Point::new(px, top as f32));
                path.line_to(Point::new(px, (top + height) as f32));
                x += step;
            }
            let mut y = (plot.y_min / step).ceil() * step;
            while y <= plot.y_max {
                let py = to_y(y) as f32;
                path.move_to(Point::new(left as f32, py));
                path.line_to(Point::new((left + width) as f32, py));
                y += step;
            }
        });
        frame.stroke(&grid, Stroke::default().with_color(BORDER).with_width(1.0));

        // Axes through the origin, when it is inside the window.
        if plot.y_min <= 0.0 && plot.y_max >= 0.0 {
            let axis = Path::line(
                Point::new(left as f32, to_y(0.0) as f32),
                Point::new((left + width) as f32, to_y(0.0) as f32),
            );
            frame.stroke(&axis, Stroke::default().with_color(DIM).with_width(1.2));
        }
        if plot.x_min <= 0.0 && plot.x_max >= 0.0 {
            let axis = Path::line(
                Point::new(to_x(0.0) as f32, top as f32),
                Point::new(to_x(0.0) as f32, (top + height) as f32),
            );
            frame.stroke(&axis, Stroke::default().with_color(DIM).with_width(1.2));
        }

        // Each curve is one path; discontinuities simply start a new segment.
        for curve in &plot.curves {
            let color = if curve.kind == CurveKind::Main {
                ACCENT
            } else {
                WARNING
            };
            let path = Path::new(|builder| {
                let mut drawing = false;
                for (x, y) in &curve.points {
                    if *y < plot.y_min || *y > plot.y_max {
                        drawing = false;
                        continue;
                    }
                    let point = Point::new(to_x(*x) as f32, to_y(*y) as f32);
                    if drawing {
                        builder.line_to(point);
                    } else {
                        builder.move_to(point);
                        drawing = true;
                    }
                }
            });
            frame.stroke(&path, Stroke::default().with_color(color).with_width(1.8));
        }

        // Real solutions are marked on the x-axis.
        for (x, y) in &plot.marks {
            let center = Point::new(to_x(*x) as f32, to_y(*y) as f32);
            frame.fill(&Path::circle(center, 3.6), ANSWER);
        }

        frame.fill_text(CanvasText {
            content: "x".to_owned(),
            position: Point::new((left + width - 8.0) as f32, to_y(0.0).max(top) as f32 + 2.0),
            color: FAINT,
            size: 9.0.into(),
            font: MONO_FONT,
            ..CanvasText::default()
        });
        frame.fill_text(CanvasText {
            content: "y".to_owned(),
            position: Point::new(
                to_x(0.0).min(left + width - 10.0) as f32 + 3.0,
                (top + 1.0) as f32,
            ),
            color: FAINT,
            size: 9.0.into(),
            font: MONO_FONT,
            ..CanvasText::default()
        });

        let _ = &mut grid;
        vec![frame.into_geometry()]
    }
}

// ------------------------------------------------------------- components ---

fn divider() -> Element<'static, Message> {
    container(Space::new(Length::Fill, Length::Fixed(1.0)))
        .width(Length::Fill)
        .style(|_| BoxStyle {
            background: Some(Background::Color(BORDER)),
            ..BoxStyle::default()
        })
        .into()
}

fn status_chip(lang: Lang, response: &SolveResponse) -> Element<'_, Message> {
    let (text_value, color, background) = match response.status {
        Status::Solved => {
            if response.approximate {
                (
                    i18n::pick_str(lang, "تقریبی", "approximate"),
                    WARNING,
                    ACCENT_SOFT,
                )
            } else {
                (i18n::pick_str(lang, "حل شد", "solved"), ANSWER, ANSWER_SOFT)
            }
        }
        Status::NoSolution | Status::Infinite => (
            i18n::pick_str(lang, "بدون جواب", "no solution"),
            WARNING,
            ACCENT_SOFT,
        ),
        Status::Unsupported => (
            i18n::pick_str(lang, "پشتیبانی نمی‌شود", "unsupported"),
            WARNING,
            ACCENT_SOFT,
        ),
        Status::Error => (i18n::pick_str(lang, "خطا", "error"), WARNING, ACCENT_SOFT),
    };

    container(tight_ui(lang, text_value, 11.0, color))
        .padding([3, 9])
        .style(move |_| BoxStyle {
            background: Some(Background::Color(background)),
            border: Border {
                color: background,
                width: 1.0,
                radius: Radius::from(20.0),
            },
            ..BoxStyle::default()
        })
        .into()
}

// ----------------------------------------------------------------- styles ---

fn scroll_style(_theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let hovered = matches!(
        status,
        scrollable::Status::Hovered { .. } | scrollable::Status::Dragged { .. }
    );
    let scroller = if hovered {
        Color::from_rgb(0.36, 0.42, 0.53)
    } else {
        Color::from_rgb(0.20, 0.24, 0.32)
    };
    let rail = scrollable::Rail {
        background: None,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius::from(8.0),
        },
        scroller: scrollable::Scroller {
            color: scroller,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: Radius::from(8.0),
            },
        },
    };
    scrollable::Style {
        container: BoxStyle::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
    }
}

fn sidebar_box(_theme: &Theme) -> BoxStyle {
    BoxStyle {
        background: Some(Background::Color(SIDEBAR)),
        ..BoxStyle::default()
    }
}

fn panel_box(_theme: &Theme) -> BoxStyle {
    BoxStyle {
        background: Some(Background::Color(PANEL_SOFT)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: Radius::from(14.0),
        },
        ..BoxStyle::default()
    }
}

fn answer_box(_theme: &Theme) -> BoxStyle {
    BoxStyle {
        background: Some(Background::Color(PANEL)),
        border: Border {
            color: ANSWER_BORDER,
            width: 1.0,
            radius: Radius::from(16.0),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.35),
            offset: iced::Vector::new(0.0, 6.0),
            blur_radius: 18.0,
        },
        ..BoxStyle::default()
    }
}

fn step_box(_theme: &Theme) -> BoxStyle {
    BoxStyle {
        background: Some(Background::Color(PANEL)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: Radius::from(10.0),
        },
        ..BoxStyle::default()
    }
}

fn step_badge(_theme: &Theme) -> BoxStyle {
    BoxStyle {
        background: Some(Background::Color(ACCENT_SOFT)),
        border: Border {
            color: ACCENT_SOFT,
            width: 1.0,
            radius: Radius::from(7.0),
        },
        ..BoxStyle::default()
    }
}

fn primary_button(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => Color::from_rgb(0.66, 0.81, 1.0),
        _ => ACCENT,
    };
    button::Style {
        background: Some(Background::Color(background)),
        text_color: BG,
        border: Border {
            color: background,
            width: 0.0,
            radius: Radius::from(10.0),
        },
        shadow: Shadow::default(),
    }
}

fn ghost_button(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => Some(Background::Color(PANEL)),
        _ => None,
    };
    button::Style {
        background,
        text_color: TEXT,
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: Radius::from(10.0),
        },
        shadow: Shadow::default(),
    }
}

fn chip_button(_theme: &Theme, status: button::Status) -> button::Style {
    let (background, border) = match status {
        button::Status::Hovered | button::Status::Pressed => (PANEL, ACCENT),
        _ => (PANEL_SOFT, BORDER),
    };
    button::Style {
        background: Some(Background::Color(background)),
        text_color: TEXT,
        border: Border {
            color: border,
            width: 1.0,
            radius: Radius::from(8.0),
        },
        shadow: Shadow::default(),
    }
}

fn chip_active(_theme: &Theme, status: button::Status) -> button::Style {
    let border = match status {
        button::Status::Hovered | button::Status::Pressed => Color::from_rgb(0.66, 0.81, 1.0),
        _ => ACCENT,
    };
    button::Style {
        background: Some(Background::Color(ACCENT_SOFT)),
        text_color: TEXT,
        border: Border {
            color: border,
            width: 1.0,
            radius: Radius::from(8.0),
        },
        shadow: Shadow::default(),
    }
}

fn history_button(_theme: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => Some(Background::Color(PANEL)),
        _ => None,
    };
    button::Style {
        background,
        text_color: TEXT,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius::from(9.0),
        },
        shadow: Shadow::default(),
    }
}

fn input_box(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border = match status {
        text_input::Status::Focused { .. } => ACCENT,
        text_input::Status::Hovered => Color::from_rgb(0.22, 0.28, 0.38),
        _ => BORDER,
    };
    text_input::Style {
        background: Background::Color(BG),
        border: Border {
            color: border,
            width: 1.0,
            radius: Radius::from(10.0),
        },
        icon: DIM,
        placeholder: FAINT,
        value: TEXT,
        selection: ACCENT_SOFT,
    }
}

// ----------------------------------------------------------------- summary ---

fn solution_summary(response: &SolveResponse) -> String {
    let values: Vec<String> = response
        .solutions
        .iter()
        .flat_map(|set| set.assignments.iter())
        .map(|assignment| {
            if assignment.variable.is_empty() {
                assignment.plain.clone()
            } else {
                format!("{} = {}", assignment.variable, assignment.plain)
            }
        })
        .collect();
    if values.is_empty() {
        response.headline.clone()
    } else {
        values.join(",  ")
    }
}
