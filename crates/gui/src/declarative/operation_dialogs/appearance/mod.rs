// SPDX-License-Identifier: GPL-2.0-only
//! The Appearance Browser, the Appearance Editor and the Texture Editor (#4429). The host owns the
//! open edit, and each control asks it for one change.

mod browser;
mod creation_menu;
mod editor;
mod form;
mod number;
mod number_field;
mod picture;
mod picture_chooser;
mod question;
#[cfg(test)]
mod tests;
mod texture;
mod types;

pub use types::{
    GuiAppearanceAction, GuiAppearanceBrowser, GuiAppearanceEditor, GuiAppearanceWindows,
    GuiSaveAnswer, GuiTextureEditor,
};

use crate::dockable_lifecycle::DockRegistry;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

/// The widget state of the three windows and of their questions.
#[derive(Default)]
pub(crate) struct AppearanceUi {
    browser: browser::AppearanceBrowserUi,
    editor: editor::AppearanceEditorUi,
    texture: texture::TextureEditorUi,
    chooser: picture_chooser::PictureChooser,
    question: question::SaveQuestion,
}

impl AppearanceUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        self.browser.register_dockable(registry)?;
        self.editor.register_dockable(registry)?;
        self.texture.register_dockable(registry)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        let windows = state.appearance.as_deref();
        let editor = windows.and_then(|windows| windows.editor.as_ref());
        let browser = windows.and_then(|windows| windows.browser.as_ref());
        self.browser.set_open(browser.is_some());
        self.editor.set_open(editor.is_some());
        let texture = editor.and_then(|editor| editor.texture.as_ref());
        self.texture.set_open(texture.is_some());
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(windows) = state.appearance.as_deref() else {
            return;
        };
        let mut asked = Vec::new();
        let has_sel = state.orientation_selection_available;
        self.draw_windows(ui, windows, has_sel, &mut asked);
        let wants = windows.editor.as_ref().is_some_and(|it| it.wants_picture);
        self.chooser.draw(ui, wants, &mut asked);
        self.question.draw(ui, &windows.question, &mut asked);
        actions.extend(asked.into_iter().map(GuiShellAction::Appearance));
    }

    fn draw_windows(
        &mut self,
        ui: &Ui,
        windows: &crate::GuiAppearanceWindows,
        has_selection: bool,
        asked: &mut Vec<crate::GuiAppearanceAction>,
    ) {
        if let Some(browser) = &windows.browser {
            self.browser
                .draw(ui, windows, browser, has_selection, asked);
        }
        if let Some(editor) = &windows.editor {
            self.editor.draw(ui, windows, editor, asked);
            if let Some(texture) = &editor.texture {
                self.texture.draw(ui, texture, asked);
            }
        }
    }
}
