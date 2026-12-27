// SPDX-License-Identifier: GPL-2.0-only
//! Theme choices of the user and the theme of the next frame (#4308).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::SketchOverlayPalette;
use oblikovati_gui::{GuiColorSchemeState, GuiShellAction, GuiThemeState};
use oblikovati_viewport::ViewportBackground;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Change the theme library. `None` means that `action` is not a theme action.
    pub(super) fn theme_action(&mut self, action: &GuiShellAction) -> Option<Result<(), String>> {
        Some(match action {
            GuiShellAction::SetTheme(name) => {
                let selected = self.set_active_theme(name);
                selected.and_then(|()| self.keep_active_theme())
            }
            GuiShellAction::SaveTheme { name } => self.save_theme(name),
            GuiShellAction::DuplicateTheme { base, name } => {
                let themes = &mut self.workspace.preferences_mut().themes;
                themes.duplicate(base, name)
            }
            GuiShellAction::DeleteTheme { name } => self.delete_theme(name),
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

    /// Copy the theme library for the GUI only after it changed. Without a settings folder, the
    /// GUI must not offer to save a theme.
    pub(in crate::runtime) fn refresh_theme(&mut self) {
        let library = &self.workspace.preferences().themes;
        let revision = Some(library.revision());
        if self.frame.theme_revision == revision {
            return;
        }
        let can_save = self.frame.theme_files.is_some();
        let theme = GuiThemeState::from_library(library).with_custom_save_available(can_save);
        self.frame.theme = Some(theme);
        self.frame.theme_revision = revision;
    }

    /// The sketch colors of the active theme, for the native viewport.
    pub(in crate::runtime) fn sketch_palette(&self) -> Option<&SketchOverlayPalette> {
        let theme = self.frame.theme.as_ref();
        theme.map(GuiThemeState::sketch_palette)
    }

    /// The active color scheme; its default follows the theme.
    pub(in crate::runtime) fn color_scheme(&self) -> Result<GuiColorSchemeState, String> {
        let schemes = &self.workspace.preferences().color_schemes;
        let palette = self.frame.theme.as_ref().map(GuiThemeState::palette);
        GuiColorSchemeState::from_registry_and_theme(schemes, palette)
    }

    /// The background for the native viewport. When the scheme has none that the window can draw,
    /// the status line shows the reason once and the last background stays.
    pub(in crate::runtime) fn viewport_background(&mut self) -> Option<ViewportBackground> {
        let refused = match self.color_scheme() {
            Ok(scheme) => {
                self.frame.background_refusal = None;
                return Some(scheme.background());
            }
            Err(refused) => refused,
        };
        if self.frame.background_refusal.as_ref() != Some(&refused) {
            self.status_message.clone_from(&refused);
            self.frame.background_refusal = Some(refused);
        }
        None
    }
}
