// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `theme.active` and `theme.list` over `oblikovati_command_core::ThemeLibrary`.

use crate::host::encode_wire_reply as encode;
use oblikovati_api::{Error, wire::*};
use oblikovati_command_core::ThemeLibrary;

/// Read-only theme wire methods.
pub(crate) const THEME_QUERY_METHODS: [&str; 2] = [METHOD_THEME_ACTIVE, METHOD_THEME_LIST];

/// Dispatch `theme.active` or `theme.list` against `library`.
pub(crate) fn apply(library: &ThemeLibrary, method: &str) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_THEME_ACTIVE => encode(&active_view(library)),
        METHOD_THEME_LIST => encode(&list_view(library)),
        _ => Err(Error(format!(
            "theme method {method:?}: expected one of {THEME_QUERY_METHODS:?}"
        ))),
    }
}

fn active_view(library: &ThemeLibrary) -> ThemeView {
    let active = library.active();
    ThemeView {
        name: active.name().into(),
        kind: active.kind().0.to_string(),
        colors: Some(active.hex_colors()),
    }
}

fn list_view(library: &ThemeLibrary) -> ListThemesResult {
    ListThemesResult {
        themes: Some(
            library
                .themes()
                .iter()
                .map(|theme| ThemeSummary {
                    name: theme.name().into(),
                    kind: theme.kind().0.to_string(),
                    active: theme.name() == library.active().name(),
                })
                .collect(),
        ),
    }
}
