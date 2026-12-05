//! Bilingual support: Persian (fa) and English (en).
//!
//! Two mechanisms are provided on purpose:
//!
//! * [`pick`] takes the language explicitly.  The interface uses it because the
//!   active language lives in the application state.
//! * [`set_lang`] / [`lang`] keep an *ambient* language for the duration of one
//!   solve.  The solver produces a few hundred sentences from deep inside the
//!   algebra code; threading a `Lang` argument through every one of those
//!   functions would add noise without adding safety, so [`solve`] pins the
//!   language once and the [`tr!`](crate::tr) macro reads it back.
//!
//! The ambient value is thread-local, so parallel solves (the test harness runs
//! each test on its own thread) can never observe another language.

use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lang {
    /// Persian — right-to-left.
    Fa,
    /// English — left-to-right.
    #[default]
    En,
}

impl Lang {
    pub fn is_rtl(self) -> bool {
        matches!(self, Lang::Fa)
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::Fa => "fa",
            Lang::En => "en",
        }
    }

    pub fn other(self) -> Lang {
        match self {
            Lang::Fa => Lang::En,
            Lang::En => Lang::Fa,
        }
    }

    /// Parse a language tag such as `fa`, `fa-IR` or `en`.
    pub fn from_tag(tag: &str) -> Option<Lang> {
        let lowered = tag.trim().to_ascii_lowercase();
        let primary = lowered.split(['-', '_']).next().unwrap_or("");
        match primary {
            "fa" | "per" | "pes" | "fas" => Some(Lang::Fa),
            "en" => Some(Lang::En),
            _ => None,
        }
    }
}

/// Choose between the two translations of one message.
pub fn pick(lang: Lang, fa: impl Into<String>, en: impl Into<String>) -> String {
    match lang {
        Lang::Fa => fa.into(),
        Lang::En => en.into(),
    }
}

/// Borrowed version of [`pick`] for literals, so drawing a frame does not
/// allocate.
pub fn pick_str(lang: Lang, fa: &'static str, en: &'static str) -> &'static str {
    match lang {
        Lang::Fa => fa,
        Lang::En => en,
    }
}

thread_local! {
    static AMBIENT: Cell<Lang> = const { Cell::new(Lang::En) };
}

/// The language of the solve that is currently running.
pub fn lang() -> Lang {
    AMBIENT.with(Cell::get)
}

/// Pin the ambient language.  Call this at the start of a solve.
pub fn set_lang(lang: Lang) {
    AMBIENT.with(|cell| cell.set(lang));
}

/// True when the ambient language is Persian.
pub fn is_fa() -> bool {
    matches!(lang(), Lang::Fa)
}

/// Run `f` with the ambient language pinned, restoring the previous value.
pub fn with_lang<T>(lang: Lang, f: impl FnOnce() -> T) -> T {
    let previous = self::lang();
    set_lang(lang);
    let value = f();
    set_lang(previous);
    value
}

/// Pick the Persian or the English wording of a message.
///
/// ```ignore
/// let title = tr!(fa: "فرم استاندارد", en: "Standard form");
/// ```
#[macro_export]
macro_rules! tr {
    (fa: $fa:expr, en: $en:expr $(,)?) => {
        if $crate::i18n::is_fa() { $fa } else { $en }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_are_recognised() {
        assert_eq!(Lang::from_tag("fa"), Some(Lang::Fa));
        assert_eq!(Lang::from_tag("fa-IR"), Some(Lang::Fa));
        assert_eq!(Lang::from_tag("EN"), Some(Lang::En));
        assert_eq!(Lang::from_tag("de"), None);
    }

    #[test]
    fn ambient_language_is_restored() {
        set_lang(Lang::En);
        assert!(!is_fa());
        with_lang(Lang::Fa, || assert!(is_fa()));
        assert!(!is_fa());
    }
}
