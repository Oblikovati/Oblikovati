// SPDX-License-Identifier: GPL-2.0-only
//! The options of the application and its themes.

use crate::{GuiCommandState, GuiShellAction as Action, GuiThemeState};

pub(super) fn offers(action: &Action, state: &GuiCommandState) -> Option<bool> {
    Some(match action {
        Action::SetMarkingMenu(_)
        | Action::SetMarkingMenuPreferences(..)
        | Action::SetKeymap(_)
        | Action::SetPromptFrequency { .. } => true,
        Action::SetUiScale(_) => state.ui_scale.is_some(),
        Action::SetSketchOptions(_) => state.sketch_options.is_some(),
        Action::SetPartOptions(_) => state.part_options.is_some(),
        Action::SetColorScheme(req) => state
            .color_scheme
            .as_ref()
            .is_some_and(|s| s.contains(&req.name)),
        _ => return offers_theme(action, state.theme.as_ref()),
    })
}

fn offers_theme(action: &Action, theme: Option<&GuiThemeState>) -> Option<bool> {
    let check = |f: fn(&GuiThemeState) -> bool, name: &str| {
        theme.is_some_and(|it| f(it) && it.active_name() == name)
    };
    Some(match action {
        Action::SetTheme(name) => theme.is_some_and(|it| it.contains(name)),
        Action::EditThemeColor { name, .. } => check(GuiThemeState::editable, name),
        Action::DuplicateTheme { base, .. } => check(GuiThemeState::creation_available, base),
        Action::DeleteTheme { name } => check(GuiThemeState::deletion_available, name),
        Action::SaveTheme { name } => check(GuiThemeState::save_available, name),
        _ => return None,
    })
}
