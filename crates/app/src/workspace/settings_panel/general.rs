//! Settings › General: the language, how Arke starts and stays in the background (`startup.rs`
//! draws those), and the settings' own data: the backup and "Reset all" (`reset.rs`). The
//! portable copy's note heads this page and Integration.

use std::borrow::Cow;

use gpui::{AnyElement, Context, div, prelude::*};
use rust_i18n::t;

use super::rows::{card, choice, expander};
use super::{Page, SettingsPanel, backup};
use crate::assets::Icon;
use crate::settings::Language;
use crate::theme;

/// The languages: the system's, then every file in `locales/`, English first. Each names itself
/// (`language.name`), so the names are the same in every locale.
pub(super) fn language_options() -> Vec<(Language, Cow<'static, str>)> {
    let mut codes: Vec<&'static str> = crate::texts::locales().collect();
    codes.sort_unstable_by_key(|code| (*code != "en", *code));
    let system = (Language::System, t!("settings.language_system"));
    std::iter::once(system)
        .chain(
            codes
                .into_iter()
                .map(|code| (Language::Locale(code), t!("language.name", locale = code))),
        )
        .collect()
}
pub(super) fn language(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Globe,
        t!("settings.language"),
        None,
        choice(
            "language",
            &language_options(),
            p.s.language,
            |st, v| st.language = v,
            p.ui,
        ),
    )
}

/// A portable copy writes nothing outside its folder: this says why what would is off (#345).
/// Only drawn in a portable copy (`registry.rs`).
pub(super) fn portable_note(_: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    div()
        .px(theme::s_4())
        .text_size(theme::fs_12())
        .text_color(theme::text_subtle())
        .child(t!("settings.portable").to_string())
        .into_any_element()
}

/// The settings' backup: export to Downloads, import from a file, and how it went.
pub(super) fn backup(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let body = backup::backup_body(p.panel.backup.as_ref(), &p.panel.import_input, p.window, cx);
    expander(
        "backup",
        Icon::Restore,
        t!("backup.title"),
        t!("backup.desc"),
        backup::backup_summary(),
        p.panel.expanded.contains("backup"),
        body,
        cx,
    )
}
