// SPDX-License-Identifier: GPL-2.0-only
//! Theme choices of the user and the theme of the next frame (#4308).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::SketchOverlayPalette;
use oblikovati_gui::{GuiShellAction, GuiThemeState};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Change the theme library. `None` means that `action` is not a theme action.
    pub(super) fn theme_action(&mut self, action: &GuiShellAction) -> Option<Result<(), String>> {
        Some(match action {
            GuiShellAction::SetTheme(name) => self.set_active_theme(name),
            GuiShellAction::DuplicateTheme { base, name } => {
                let themes = &mut self.workspace.preferences_mut().themes;
                themes.duplicate(base, name)
            }
            GuiShellAction::DeleteTheme { name } => {
                self.workspace.preferences_mut().themes.remove(name)
            }
            GuiShellAction::EditThemeColor { name, token, value } => {
                self.edit_theme_color(name, token, value)
            }
            _ => return None,
        })
    }

    fn edit_theme_color(
        &mut self,
        name: &str,
        token: &oblikovati_api::types::ThemeToken,
        value: &oblikovati_api::types::Rgba,
    ) -> Result<(), String> {
        let themes = &mut self.workspace.preferences_mut().themes;
        let active = themes.active().name();
        if active != name {
            return Err(format!(
                "theme {name:?}: expected the active theme {active:?}"
            ));
        }
        if themes.edit_active_color(token, value.clone())? {
            return Ok(());
        }
        Err(format!("theme {name:?}: expected a custom theme to edit"))
    }

    /// Copy the theme library for the GUI only after it changed. This version has no store for
    /// custom themes, thus the GUI must not offer to save one.
    pub(in crate::runtime) fn refresh_theme(&mut self) {
        let library = &self.workspace.preferences().themes;
        let revision = Some(library.revision());
        if self.frame.theme_revision == revision {
            return;
        }
        let theme = GuiThemeState::from_library(library).with_custom_save_available(false);
        self.frame.theme = Some(theme);
        self.frame.theme_revision = revision;
    }

    /// The sketch colors of the active theme, for the native viewport.
    pub(in crate::runtime) fn sketch_palette(&self) -> Option<&SketchOverlayPalette> {
        let theme = self.frame.theme.as_ref();
        theme.map(GuiThemeState::sketch_palette)
    }
}
