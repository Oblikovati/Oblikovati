// SPDX-License-Identifier: GPL-2.0-only
//! The Appearance Browser, the Appearance Editor and the Texture Editor (#4429). The host owns the
//! open edit, and each control asks it for one change.

mod asset_display;
mod browser;
mod browser_rows;
mod creation_menu;
mod editor;
mod form;
mod material_browser;
#[cfg(test)]
mod material_browser_tests;
mod material_editor;
mod material_editor_tabs;
#[cfg(test)]
mod material_editor_tests;
mod material_rows;
mod material_types;
mod number;
mod number_field;
mod picture;
mod picture_chooser;
mod question;
mod rename;
#[cfg(test)]
mod tests;
mod texture;
mod types;

pub use types::{
    GuiAppearanceAction, GuiAppearanceBrowser, GuiAppearanceEditor, GuiAppearanceWindows,
    GuiSaveAnswer, GuiTextureEditor,
};

pub use material_types::{
    GuiMaterial, GuiMaterialAction, GuiMaterialAppearance, GuiMaterialBehavior, GuiMaterialEditor,
    GuiMaterialPhysics,
};

use crate::dockable_lifecycle::DockRegistry;
use crate::{GuiCommandState, GuiShellAction};
use browser::Target;
use imgui::Ui;

/// The widget state of the appearance/material windows and of their questions.
#[derive(Default)]
pub(crate) struct AppearanceUi {
    browser: browser::AppearanceBrowserUi,
    materials: material_browser::MaterialBrowserUi,
    editor: editor::AppearanceEditorUi,
    material_editor: material_editor::MaterialEditorUi,
    texture: texture::TextureEditorUi,
    chooser: picture_chooser::PictureChooser,
    question: question::SaveQuestion,
}

impl AppearanceUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        self.browser.register_dockable(registry)?;
        self.materials.register_dockable(registry)?;
        self.editor.register_dockable(registry)?;
        self.material_editor.register_dockable(registry)?;
        self.texture.register_dockable(registry)
    }

    /// The host tells which panel of the shell is open; one of them is the Material Browser.
    pub(crate) fn show_materials(&mut self, is_open: bool) {
        self.materials.set_open(is_open);
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        let windows = state.appearance.as_deref();
        let editor = windows.and_then(|windows| windows.editor.as_ref());
        let browser = windows.and_then(|windows| windows.browser.as_ref());
        self.browser.set_open(browser.is_some());
        self.editor.set_open(editor.is_some());
        self.material_editor
            .set_open(state.material_editor.is_some());
        let texture = editor.and_then(|editor| editor.texture.as_ref());
        self.texture.set_open(texture.is_some());
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.materials.draw(ui, state, actions);
        if let Some(windows) = state.appearance.as_deref() {
            self.draw_appearances(ui, windows, state, actions);
        }
        let asked = self
            .material_editor
            .draw(ui, state.material_editor.as_deref());
        actions.extend(asked.map(GuiShellAction::Material));
    }

    fn draw_appearances(
        &mut self,
        ui: &Ui,
        windows: &crate::GuiAppearanceWindows,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let target = Target {
            has_selection: state.orientation_selection_available,
            uses: &appearance_uses(state, windows),
        };
        let mut asked = Vec::new();
        self.draw_windows(ui, windows, target, &mut asked);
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
        target: Target<'_>,
        asked: &mut Vec<crate::GuiAppearanceAction>,
    ) {
        if let Some(browser) = &windows.browser {
            self.browser.draw(ui, windows, browser, target, asked);
        }
        if let Some(editor) = &windows.editor {
            self.editor.draw(ui, windows, editor, asked);
            if let Some(texture) = &editor.texture {
                self.texture.draw(ui, texture, asked);
            }
        }
    }
}

/// Each appearance that the part, one of its bodies, or a face has, with the name of the owner.
fn appearance_uses<'a>(
    state: &'a GuiCommandState,
    windows: &'a crate::GuiAppearanceWindows,
) -> Vec<(&'a str, String)> {
    let faces = windows.browser.iter().flat_map(|it| &it.face_uses);
    let faces = faces.map(|(id, count)| match count {
        1 => (id.as_str(), "1 face".to_owned()),
        _ => (id.as_str(), format!("{count} faces")),
    });
    let Some(part) = &state.browser else {
        return faces.collect();
    };
    let whole = part.part_appearance.as_deref();
    let whole = whole.map(|id| (id, part.name.clone())).into_iter();
    let bodies = part.bodies.iter().chain(&part.surface_bodies);
    let bodies = bodies.map(|body| (body.appearance.as_str(), body.name.clone()));
    whole.chain(bodies).chain(faces).collect()
}
