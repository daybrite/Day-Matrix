//! The settings screen: appearance, language, default homeserver, the signed-in profile
//! (display name + avatar), sign-out, and About — styled as the app's own cards, reachable
//! from both the login screen and the room list.

use crate::res;
use crate::theme::{self, palette};
use day::prelude::*;
use matrix_core::SyncStatus;
use std::cell::OnceCell;

const PREF_LOCALE: &str = "matrix.locale"; // a res::locales::ALL tag; absent = system
const PREF_HOMESERVER: &str = "matrix.homeserver";

thread_local! {
    static OPEN: OnceCell<Signal<bool>> = const { OnceCell::new() };
    static SYSTEM_LOCALE: OnceCell<String> = const { OnceCell::new() };
}

/// Whether the settings screen is showing (root swaps views on it).
pub fn open() -> Signal<bool> {
    OPEN.with(|c| *c.get_or_init(|| Scope::detached().enter(|| Signal::new(false))))
}

/// Show settings the way the platform wants it (docs/windows.md): a singleton Preferences
/// WINDOW where the backend opens windows (desktop — also reachable via the auto
/// Settings…/⌘, menu item), the existing in-app overlay swap elsewhere (mobile keeps its
/// presentation byte-identical).
pub fn show() {
    if capability(Cap::MultiWindow) != Support::Unsupported {
        day::open_preferences();
    } else {
        open().set(true);
    }
}

/// Dismiss settings, whichever way [`show`] presented it: close the preferences window if one
/// is open (`day.preferences` is the singleton key the framework opens it under — see
/// docs/windows.md), else clear the in-app overlay.
pub fn hide() {
    match day::window_by_key("day.preferences") {
        Some(window) => window.close(),
        None => open().set(false),
    }
}

fn system_locale() -> String {
    SYSTEM_LOCALE.with(|c| {
        c.get()
            .cloned()
            .unwrap_or_else(|| res::locales::DEFAULT.to_string())
    })
}

/// Apply the persisted language override — called once from `root()`, after the catalog
/// installs and before the first build.
pub fn apply_startup() {
    SYSTEM_LOCALE.with(|c| {
        let _ = c.set(day::locale().get_untracked());
    });
    if let Some(tag) = day_part_prefs::get(PREF_LOCALE) {
        if !tag.is_empty() {
            day::prelude::set_locale(&tag);
        }
    }
}

/// The homeserver the login screen prefills: the saved preference, else a platform default
/// (the Android emulator reaches the host at 10.0.2.2).
pub fn default_homeserver() -> String {
    if let Some(hs) = day_part_prefs::get(PREF_HOMESERVER) {
        if !hs.trim().is_empty() {
            return hs;
        }
    }
    #[cfg(target_os = "android")]
    return "http://10.0.2.2:6167".to_string();
    #[cfg(not(target_os = "android"))]
    "http://localhost:6167".to_string()
}

/// One rounded settings card with a muted section title above it.
fn card(title: LocalizedText, inner: AnyPiece) -> AnyPiece {
    column((
        label(title)
            .font(Font::Footnote)
            .weight(FontWeight::Semibold)
            .color(move || palette().text_muted),
        inner
            .padding(16.0)
            .background(move || palette().bg_card)
            .corner_radius(14.0),
    ))
    .spacing(6.0)
    .align(HAlign::Leading)
    .any()
}

pub fn settings_view() -> AnyPiece {
    let st = matrix_core::state();

    // Appearance (only where the backend honors a runtime override).
    let theme_supported = capability(Cap::Appearance) != Support::Unsupported;
    let theme_ix = theme::mode();
    watch(move || theme_ix.get(), |ix, _| theme::apply(*ix));
    let appearance: AnyPiece = if !theme_supported {
        // No runtime override on this backend — the card would be a dead control.
        column(()).any()
    } else {
        card(
            res::str::settings_appearance_section(),
            row((
                label(res::str::settings_theme_label())
                    .font(Font::Body)
                    .color(move || palette().text_primary)
                    .grow(),
                picker(
                    [
                        res::str::theme_light().format(),
                        res::str::theme_dark().format(),
                        res::str::settings_system().format(),
                    ],
                    theme_ix,
                )
                .segmented()
                .id("settings-theme"),
            ))
            .spacing(12.0)
            .align(VAlign::Center)
            .any(),
        )
    };

    // Language: "System" + every bundled locale under its own name.
    let stored_tag = day_part_prefs::get(PREF_LOCALE).unwrap_or_default();
    let lang_ix = Signal::new(
        res::locales::ALL
            .iter()
            .position(|(tag, _)| *tag == stored_tag)
            .map(|i| i + 1)
            .unwrap_or(0),
    );
    watch(
        move || lang_ix.get(),
        |ix, _| match ix.checked_sub(1).and_then(|i| res::locales::ALL.get(i)) {
            Some((tag, _)) => {
                day_part_prefs::set(PREF_LOCALE, tag);
                day::prelude::set_locale(tag);
            }
            None => {
                day_part_prefs::remove(PREF_LOCALE);
                day::prelude::set_locale(&system_locale());
            }
        },
    );
    let mut lang_options = vec![res::str::settings_system().format()];
    lang_options.extend(res::locales::ALL.iter().map(|(_, n)| (*n).to_string()));
    let language = card(
        res::str::settings_language_section(),
        row((
            label(res::str::settings_language_label())
                .font(Font::Body)
                .color(move || palette().text_primary)
                .grow(),
            picker(lang_options, lang_ix).id("settings-language"),
        ))
        .spacing(12.0)
        .align(VAlign::Center)
        .any(),
    );

    // Default homeserver.
    let hs = Signal::new(default_homeserver());
    let hs_saved = Signal::new(false);
    let server = card(
        res::str::settings_server_section(),
        column((
            text_field(hs).id("settings-homeserver"),
            label(res::str::settings_server_hint())
                .font(Font::Footnote)
                .color(move || palette().text_muted),
            row((
                button(res::str::settings_server_save())
                    .action(move || {
                        day_part_prefs::set(PREF_HOMESERVER, hs.get_untracked().trim());
                        hs_saved.set(true);
                    })
                    .id("settings-homeserver-save"),
                when(
                    move || hs_saved.get(),
                    move || {
                        label(res::str::settings_server_saved())
                            .font(Font::Footnote)
                            .color(move || palette().text_muted)
                            .id("settings-homeserver-saved")
                    },
                ),
            ))
            .spacing(10.0)
            .align(VAlign::Center),
        ))
        .spacing(10.0)
        .align(HAlign::Leading)
        .any(),
    );

    // Profile — only while signed in.
    let profile = when(
        move || matches!(st.status.get(), SyncStatus::Syncing),
        move || {
            let name = Signal::new(st.my_display_name.get_untracked());
            // The profile may still be loading when settings opens: adopt the fetched name
            // once, unless the user already started editing.
            watch(
                move || st.my_display_name.get(),
                move |fetched, _| {
                    if name.get_untracked().is_empty() && !fetched.is_empty() {
                        name.set(fetched.clone());
                    }
                },
            );
            let save_name = move || {
                matrix_core::set_display_name(
                    name.get_untracked(),
                    res::str::settings_profile_saved().format(),
                    res::str::settings_profile_error().format(),
                );
            };
            card(
                res::str::settings_profile_section(),
                column((
                    row((
                        crate::profile_avatar(56.0),
                        column((
                            label(move || st.me.get().unwrap_or_default())
                                .font(Font::Footnote)
                                .color(move || palette().text_muted),
                            avatar_change_button(),
                        ))
                        .spacing(6.0)
                        .align(HAlign::Leading),
                    ))
                    .spacing(14.0)
                    .align(VAlign::Center),
                    label(res::str::settings_display_name_label())
                        .font(Font::Footnote)
                        .color(move || palette().text_muted),
                    text_field(name).id("settings-display-name"),
                    row((
                        button(res::str::settings_display_name_save())
                            .action(save_name)
                            .id("settings-display-name-save"),
                        label(move || st.profile_note.get())
                            .font(Font::Footnote)
                            .color(move || palette().text_muted)
                            .id("settings-profile-note"),
                    ))
                    .spacing(10.0)
                    .align(VAlign::Center),
                    divider(),
                    button(res::str::settings_signout())
                        .action(move || {
                            matrix_core::logout();
                            open().set(false);
                        })
                        .id("settings-signout"),
                ))
                .spacing(10.0)
                .align(HAlign::Leading)
                .any(),
            )
        },
    );

    let about = card(
        res::str::settings_about_section(),
        column((
            row((
                label(res::str::settings_about_version())
                    .font(Font::Body)
                    .color(move || palette().text_primary)
                    .grow(),
                label(env!("CARGO_PKG_VERSION"))
                    .font(Font::Body)
                    .color(move || palette().text_muted)
                    .id("settings-version"),
            ))
            .spacing(12.0),
            link(
                res::str::settings_about_built_with(),
                "https://daybrite.dev",
            )
            .id("settings-day-link"),
        ))
        .spacing(10.0)
        .align(HAlign::Leading)
        .any(),
    );

    let header = row((
        label(res::str::settings_title())
            .font(Font::Title2)
            .weight(FontWeight::Bold)
            .color(move || palette().text_primary)
            .id("settings-title"),
        spacer(),
        button(res::str::settings_done())
            .action(hide)
            .prominent()
            .id("settings-done"),
    ))
    .align(VAlign::Center);

    let body = column((header, appearance, language, server, profile, about))
        .spacing(18.0)
        .align(HAlign::Leading)
        .padding(24.0)
        .max_width(560.0);

    // Centered column, full-height scroll, app background. Cross-axis centering (not
    // spacer-row centering) so the body's max_width sees the pane width and contracts on
    // narrow phone screens.
    scroll(column((body,)).align(HAlign::Center))
        .grow()
        .background(move || palette().bg_app)
        .any()
}

/// The avatar picker: desktop + iOS read the picked file directly; Android's picker answers
/// `content://` URIs the app cannot read as paths, so the button is not offered there.
#[cfg(not(target_os = "android"))]
fn avatar_change_button() -> AnyPiece {
    button(res::str::settings_avatar_change())
        .action(|| {
            day::task(async {
                let picked = open_file()
                    .filter("Images", &["png", "jpg", "jpeg", "gif", "webp"])
                    .await;
                if let Some(url) = picked {
                    let ext = url
                        .file_name()
                        .and_then(|n| n.rsplit('.').next().map(str::to_string));
                    match url.read() {
                        Ok(bytes) => matrix_core::set_avatar_bytes(
                            bytes,
                            ext,
                            res::str::settings_profile_saved().format(),
                            res::str::settings_profile_error().format(),
                        ),
                        Err(e) => matrix_core::state().profile_note.set(format!(
                            "{}: {e}",
                            res::str::settings_profile_error().format()
                        )),
                    }
                }
            });
        })
        .id("settings-avatar-change")
        .any()
}

#[cfg(target_os = "android")]
fn avatar_change_button() -> AnyPiece {
    column(()).any()
}
