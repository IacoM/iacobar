//! Interface language of the texts that come from Rust (dialog titles,
//! error messages, default names). The frontend has its own dictionaries
//! (src/lib/i18n) and asks `ui_language` which one to use, so both agree.

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Globalization::GetUserDefaultUILanguage;

static ENGLISH: AtomicBool = AtomicBool::new(false);

/// True when Windows itself is in Italian (any Italian variant).
fn windows_is_italian() -> bool {
    const LANG_ITALIAN: u16 = 0x10;
    (unsafe { GetUserDefaultUILanguage() } & 0x3ff) == LANG_ITALIAN
}

/// "auto" | "it" | "en" -> "it" or "en".
pub fn resolve(setting: &str) -> &'static str {
    match setting {
        "it" => "it",
        "en" => "en",
        _ if windows_is_italian() => "it",
        _ => "en",
    }
}

/// Called whenever the settings are loaded or saved.
pub fn set(setting: &str) {
    ENGLISH.store(resolve(setting) == "en", Ordering::Relaxed);
}

/// The Italian or the English text, following the language setting.
pub fn tr(it: &'static str, en: &'static str) -> &'static str {
    if ENGLISH.load(Ordering::Relaxed) { en } else { it }
}
