// SPDX-License-Identifier: GPL-2.0-only
//! The properties of a placed image. Each control changes the image immediately, thus Escape keeps
//! the change and Undo takes it back.

use super::{GuiImageProperties, GuiImageTurn, GuiSketchImageAction as Ask};
use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::folder_browser::DialogEscape;
use crate::application::model_browser::color_dialog::{ColorAnswer, ColorDialog, TITLE};
use imgui::Ui;

pub(super) const WINDOW: &str = "Image Properties";
const TURN_SIZE: [f32; 2] = [120., 0.];
/// Two rows of two buttons, in their places in the window.
const TURNS: [[(&str, GuiImageTurn); 2]; 2] = [
    [
        ("Rotate Left", GuiImageTurn::Left),
        ("Rotate Right", GuiImageTurn::Right),
    ],
    [
        ("Flip Vertical", GuiImageTurn::FlipVertical),
        ("Flip Horizontal", GuiImageTurn::FlipHorizontal),
    ],
];

#[derive(Default)]
pub(super) struct ImagePropertiesUi {
    /// The image whose window is open.
    open: Option<u64>,
    colors: ColorDialog,
    escape: DialogEscape,
    /// The user sees each change in the view, thus the image keeps its own colors.
    veil: crate::widget_abi::ModalVeil,
}

impl ImagePropertiesUi {
    /// Open the window once for each image.
    fn follow(&mut self, ui: &Ui, image: Option<u64>) {
        if image == self.open {
            return;
        }
        self.open = image;
        if image.is_some() {
            ui.open_popup(WINDOW);
        }
    }

    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        shown: Option<&GuiImageProperties>,
        asked: &mut Vec<Ask>,
    ) {
        self.follow(ui, shown.map(|shown| shown.id));
        self.veil.lift(ui, shown.is_some());
        let Some(_window) = ui.modal_dialog(WINDOW) else {
            return;
        };
        match shown {
            Some(shown) => self.contents(ui, shown, asked),
            None => ui.close_current_popup(),
        }
    }

    fn contents(&mut self, ui: &Ui, shown: &GuiImageProperties, asked: &mut Vec<Ask>) {
        ui.plain_text(&shown.name);
        draw_transparency(ui, shown, asked);
        self.draw_key(ui, shown);
        ui.separator();
        draw_turns(ui, shown.id, asked);
        ui.separator();
        let accepted = ui.push_button("OK");
        if accepted || self.escape.pressed(ui) {
            asked.push(Ask::CloseProperties);
            ui.close_current_popup();
        }
        self.draw_colors(ui, shown, asked);
    }

    fn draw_key(&mut self, ui: &Ui, shown: &GuiImageProperties) {
        if ui.push_button("Set Chroma Key") {
            self.colors.begin_with(shown.key);
            ui.open_popup(TITLE);
        }
    }

    /// The window Color is in front, thus it comes after all controls of this one.
    fn draw_colors(&mut self, ui: &Ui, shown: &GuiImageProperties, asked: &mut Vec<Ask>) {
        if let Some(ColorAnswer::Chosen(key)) = self.colors.panel(ui) {
            asked.push(Ask::SetKey(shown.id, key));
        }
    }
}

fn draw_transparency(ui: &Ui, shown: &GuiImageProperties, asked: &mut Vec<Ask>) {
    if ui.radio_row("Not transparent", !shown.use_mask) && shown.use_mask {
        asked.push(Ask::UseMask(shown.id, false));
    }
    if ui.radio_row("Use Mask", shown.use_mask) && !shown.use_mask {
        asked.push(Ask::UseMask(shown.id, true));
    }
}

fn draw_turns(ui: &Ui, image: u64, asked: &mut Vec<Ask>) {
    ui.plain_text("Orientation");
    for [left, right] in TURNS {
        draw_turn(ui, image, left, asked);
        ui.same_line();
        draw_turn(ui, image, right, asked);
    }
}

fn draw_turn(ui: &Ui, image: u64, (name, turn): (&str, GuiImageTurn), asked: &mut Vec<Ask>) {
    if crate::widget_abi::button(ui, name, TURN_SIZE) {
        asked.push(Ask::Turn(image, turn));
    }
}
