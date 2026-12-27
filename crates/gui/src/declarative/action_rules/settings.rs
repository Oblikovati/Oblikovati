// SPDX-License-Identifier: GPL-2.0-only
//! The options of the application and its themes.

use crate::{GuiCommandState, GuiShellAction as Action, GuiThemeState};

pub(super) fn offers(action: &Action, state: &GuiCommandState) -> Option<bool> {
    let theme = |allows: &dyn Fn(&GuiThemeState) -> bool| state.theme.as_ref().is_some_and(allows);
    let active = |it: &GuiThemeState, name: &str| it.active_name() == name;
    Some(match action {
        Action::SetMarkingMenu(_)
        | Action::SetMarkingMenuPreferences(..)
        | Action::SetKeymap(_)
        | Action::SetPromptFrequency { .. } => true,
        Action::SetUiScale(_) => state.ui_scale.is_some(),
        Action::SetSketchOptions(_) => state.sketch_options.is_some(),
        Action::SetPartOptions(_) => state.part_options.is_some(),
        Action::SetTheme(name) => theme(&|it| it.contains(name)),
        Action::EditThemeColor { name, .. } => theme(&|it| it.editable() && active(it, name)),
        Action::DuplicateTheme { base, .. } => {
            theme(&|it| it.creation_available() && active(it, base))
        }
        Action::DeleteTheme { name } => theme(&|it| it.deletion_available() && active(it, name)),
        Action::SaveTheme { name } => theme(&|it| it.save_available() && active(it, name)),
        Action::SetColorScheme(request) => {
            let schemes = state.color_scheme.as_ref();
            schemes.is_some_and(|schemes| schemes.contains(&request.name))
        }
        _ => return None,
    })
}
