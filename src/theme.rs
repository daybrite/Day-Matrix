//! The app's theme: a prefs-backed Light/Dark/System mode driving both the native chrome
//! (`day::set_appearance`) and the app's own palette. `palette()` is a TRACKED read of the
//! mode signal, so every `.background(move || …)` / `.color(move || …)` closure recolors in
//! place when the mode changes — no rebuild.

use day::prelude::*;
use std::cell::OnceCell;

const PREF_THEME: &str = "matrix.theme"; // "light" | "dark"; absent = system

thread_local! {
    /// 0 = Light, 1 = Dark, 2 = System (the settings picker's indices).
    static MODE: OnceCell<Signal<usize>> = const { OnceCell::new() };
}

pub fn mode() -> Signal<usize> {
    MODE.with(|cell| {
        *cell.get_or_init(|| {
            let initial = match day_part_prefs::get(PREF_THEME).as_deref() {
                Some("light") => 0,
                Some("dark") => 1,
                _ => 2,
            };
            Scope::detached().enter(|| Signal::new(initial))
        })
    })
}

/// Persist + apply a mode picked in settings (also called once at startup).
pub fn apply(ix: usize) {
    match ix {
        0 => {
            day_part_prefs::set(PREF_THEME, "light");
            day::set_appearance(Some(false));
        }
        1 => {
            day_part_prefs::set(PREF_THEME, "dark");
            day::set_appearance(Some(true));
        }
        _ => {
            day_part_prefs::remove(PREF_THEME);
            day::set_appearance(None);
        }
    }
    mode().set(ix);
}

/// Apply the persisted mode before the first build (native chrome + palette agree from the
/// first frame).
pub fn apply_startup() {
    if capability(Cap::Appearance) != Support::Unsupported {
        let ix = mode().get_untracked();
        if ix != 2 {
            apply(ix);
        }
    }
}

/// TRACKED: is the app rendering dark? Mode 2 falls through to the platform's answer.
pub fn is_dark() -> bool {
    match mode().get() {
        0 => false,
        1 => true,
        _ => day::dark_mode(),
    }
}

/// Everything the UI paints with, resolved per theme. Fields mirror the original constants.
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg_app: Color,
    pub bg_sidebar: Color,
    pub bg_card: Color,
    pub bg_header: Color,
    pub rule: Color,
    pub own_bubble: Color,
    pub other_bubble: Color,
    pub text_primary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub error: Color,
    pub on_own: Color,
    pub on_own_muted: Color,
    pub on_other: Color,
}

const LIGHT: Palette = Palette {
    bg_app: Color::hex(0xF2F3F5),
    bg_sidebar: Color::WHITE,
    bg_card: Color::WHITE,
    bg_header: Color::hex(0xF7F8FA),
    rule: Color::hex(0xE2E3E7),
    own_bubble: Color::hex(0x2F6FDE),
    other_bubble: Color::hex(0xE9E9EB),
    text_primary: Color::hex(0x1C1C1E),
    text_muted: Color::hex(0x8A8A8E),
    accent: Color::hex(0x2F6FDE),
    error: Color::hex(0xC0392B),
    on_own: Color::WHITE,
    on_own_muted: Color::rgba(1.0, 1.0, 1.0, 0.75),
    on_other: Color::hex(0x1C1C1E),
};

const DARK: Palette = Palette {
    bg_app: Color::hex(0x101317),
    bg_sidebar: Color::hex(0x171B21),
    bg_card: Color::hex(0x1C2128),
    bg_header: Color::hex(0x171B21),
    rule: Color::hex(0x262B33),
    own_bubble: Color::hex(0x2F6FDE),
    other_bubble: Color::hex(0x262B33),
    text_primary: Color::hex(0xE8EAED),
    text_muted: Color::hex(0x9AA0A8),
    accent: Color::hex(0x5B8DEF),
    error: Color::hex(0xE0655A),
    on_own: Color::WHITE,
    on_own_muted: Color::rgba(1.0, 1.0, 1.0, 0.75),
    on_other: Color::hex(0xE8EAED),
};

/// The current palette — a TRACKED read (see the module docs).
pub fn palette() -> Palette {
    if is_dark() {
        DARK
    } else {
        LIGHT
    }
}
