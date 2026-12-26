// SPDX-License-Identifier: GPL-2.0-only
//! The Texture Editor: one sample of the texture with its size, and the form of the texture.

use super::{
    form::FormUi,
    picture,
    types::{GuiAppearanceAction as Ask, GuiTextureEditor},
};
use crate::GuiAccessibleRole as Role;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::accessible_values::record_last_value;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::{DockableWindow, retitled};
use imgui::Ui;

const WINDOW: &str = "Texture Editor";
const POSITION: [f32; 2] = [840., 130.];
const SIZE: [f32; 2] = [420., 620.];
const SAMPLE_SIDE: f32 = 150.;
/// The renderer has no texture coordinates of a body, thus the user must know what the model shows.
const MODEL_NOTE: &str = "The model shows the mean color of the texture.";

#[derive(Default)]
pub(super) struct TextureEditorUi {
    dock: DockableState,
    form: FormUi,
}

impl DockableWindow for TextureEditorUi {}

impl TextureEditorUi {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(&retitled(WINDOW, WINDOW), &self.dock)
    }

    pub(super) fn set_open(&self, is_open: bool) {
        self.dock.set_open(is_open);
    }

    pub(super) fn draw(&mut self, ui: &Ui, texture: &GuiTextureEditor, asked: &mut Vec<Ask>) {
        let title = retitled(&format!("{WINDOW}: {}", texture.name), WINDOW);
        Self::fit_dockable(ui, &title, POSITION, SIZE);
        let mut is_open = true;
        let form = &mut self.form;
        Self::dockable_window(ui, &title, &mut is_open)
            .without_scroll()
            .build(|| {
                sample(ui, texture);
                ui.plain_text(format!("Source: {}", texture.name));
                ui.plain_text_wrapped(&form.refusal);
                let footer = ui.text_line_height_with_spacing();
                let requests = form.draw(ui, &texture.sections, footer);
                asked.extend(requests.into_iter().map(|it| it.of(Some(&texture.slot))));
                ui.muted_text(MODEL_NOTE);
            });
        if !is_open {
            asked.push(Ask::CloseTexture);
        }
    }
}

/// The sample has the shape of its real size, with the width below and the height beside it.
fn sample(ui: &Ui, texture: &GuiTextureEditor) {
    let [width, height] = texture.size_mm;
    let longest = width.max(height).max(f64::MIN_POSITIVE);
    let size = [width, height].map(|side| (side / longest) as f32 * SAMPLE_SIDE);
    let left = ui.cursor_pos()[0];
    picture::draw(ui, &texture.sample, size);
    let shown = format!("{width:.2} mm x {height:.2} mm");
    record_last_value(ui, Role::StaticText, "Texture Preview", &shown, true);
    ui.same_line();
    ui.plain_text(format!("{height:.2} mm"));
    ui.set_cursor_pos([left, ui.cursor_pos()[1]]);
    ui.plain_text(format!("{width:.2} mm"));
}
