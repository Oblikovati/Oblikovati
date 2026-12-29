// SPDX-License-Identifier: GPL-2.0-only
//! The Appearance Browser, the Appearance Editor and the Texture Editor (#4429). The host owns the
//! open edit, and each control asks it for one change.

mod browser;
mod browser_rows;
mod creation_menu;
mod editor;
mod form;
mod material_editor;
mod material_editor_tabs;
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

/// The widget state of the appearance/material windows and of their questions.
#[derive(Default)]
pub(crate) struct AppearanceUi {
    browser: browser::AppearanceBrowserUi,
    editor: editor::AppearanceEditorUi,
    material_editor: material_editor::MaterialEditorUi,
    texture: texture::TextureEditorUi,
    chooser: picture_chooser::PictureChooser,
    question: question::SaveQuestion,
}

impl AppearanceUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        self.browser.register_dockable(registry)?;
        self.editor.register_dockable(registry)?;
        self.material_editor.register_dockable(registry)?;
        self.texture.register_dockable(registry)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        let windows = state.appearance.as_deref();
        let editor = windows.and_then(|windows| windows.editor.as_ref());
        let browser = windows.and_then(|windows| windows.browser.as_ref());
        self.browser.set_open(browser.is_some());
        self.editor.set_open(editor.is_some());
        self.material_editor.sync_dock_open();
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
        if !self.material_editor.has_save_prompt() {
            self.question.draw(ui, &windows.question, &mut asked);
        }
        actions.extend(asked.into_iter().map(GuiShellAction::Appearance));
    }

    fn draw_windows(
        &mut self,
        ui: &Ui,
        windows: &crate::GuiAppearanceWindows,
        has_selection: bool,
        asked: &mut Vec<crate::GuiAppearanceAction>,
    ) {
        self.draw_browser(ui, windows, has_selection, asked);
        if let Some(editor) = &windows.editor {
            self.editor.draw(ui, windows, editor, asked);
            if let Some(texture) = &editor.texture {
                self.texture.draw(ui, texture, asked);
            }
        }
        self.material_editor.draw(ui);
    }

    fn draw_browser(
        &mut self,
        ui: &Ui,
        windows: &crate::GuiAppearanceWindows,
        has_selection: bool,
        asked: &mut Vec<crate::GuiAppearanceAction>,
    ) {
        if let Some(browser) = &windows.browser
            && let Some((id, name)) = self
                .browser
                .draw(ui, windows, browser, has_selection, asked)
        {
            self.material_editor.open(&id, &name);
        }
    }
}
