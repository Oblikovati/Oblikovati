// SPDX-License-Identifier: GPL-2.0-only
//! Pictures in the windows for appearances, and the image slot with its menu.

use super::form::{FieldPen, FormRequest};
use crate::GuiAccessibleRole as Role;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::accessible_values::record_last_value;
use imgui::Ui;
use oblikovati_command_core::{SurfacePicture, SurfaceValue};

const THUMBNAIL: [f32; 2] = [48., 48.];
const NO_IMAGE: &str = "No image selected";
const MENU: &str = "##image-menu";

/// Draw `picture` as large as `size` permits; the item that ImGui knows has this size.
pub(super) fn draw(ui: &Ui, picture: &SurfacePicture, size: [f32; 2]) {
    let origin = ui.cursor_screen_pos();
    crate::widget_abi::dummy(ui, size);
    cells(ui, picture, origin, size);
    let end = [origin[0] + size[0], origin[1] + size[1]];
    ui.get_window_draw_list()
        .add_rect(origin, end, crate::theme::strong_border(ui))
        .thickness(1.0)
        .build();
}

fn cells(ui: &Ui, picture: &SurfacePicture, origin: [f32; 2], size: [f32; 2]) {
    let image = crate::GuiPreviewImage {
        extent: picture.extent,
        rgb: picture.rgb.clone(),
    };
    crate::declarative::preview_picture::draw_preview_cells(ui, &image, origin, size);
}

/// The thumbnail opens the texture, and the menu beside it changes the texture.
pub(super) fn slot(
    pen: &mut FieldPen<'_>,
    shown: Option<&(String, SurfacePicture)>,
    is_file: bool,
    kinds: &[String],
) {
    let name = draw_thumbnail(pen, shown);
    pen.ui.same_line();
    pen.ui.plain_text(name);
    pen.ui.same_line();
    if pen
        .ui
        .sign_button("v##menu", &format!("{} Menu", pen.name), [0.; 2])
    {
        pen.ui.open_popup(MENU);
    }
    menu(pen, shown.map(|(name, _)| name.as_str()), is_file, kinds);
}

fn draw_thumbnail<'a>(
    pen: &mut FieldPen<'_>,
    shown: Option<&'a (String, SurfacePicture)>,
) -> &'a str {
    let ui = pen.ui;
    let origin = ui.cursor_screen_pos();
    let name = shown.map_or(NO_IMAGE, |(name, _)| name);
    let is_pressed = ui.sign_button("##thumbnail", &pen.name, THUMBNAIL);
    record_last_value(ui, Role::Button, &pen.name, name, true);
    if let Some((_, picture)) = shown {
        cells(ui, picture, origin, THUMBNAIL);
    }
    if is_pressed && shown.is_some() {
        pen.asked
            .push(FormRequest::EditTexture(pen.field.id.clone()));
    }
    name
}

fn menu(pen: &mut FieldPen<'_>, shown: Option<&str>, is_file: bool, kinds: &[String]) {
    let Some(_menu) = pen.ui.popup_menu(MENU) else {
        return;
    };
    draw_menu_kinds(pen, kinds);
    pen.ui.separator();
    draw_menu_edit_rows(pen, shown, is_file);
}

fn draw_menu_kinds(pen: &mut FieldPen<'_>, kinds: &[String]) {
    let id = &pen.field.id;
    if pen.ui.menu_row("Image") {
        pen.asked.push(FormRequest::ChoosePicture(id.clone()));
    }
    for kind in kinds {
        if pen.ui.menu_row(kind) {
            let value = SurfaceValue::Texture(kind.clone());
            pen.asked.push(FormRequest::Change(id.clone(), value));
        }
    }
}

fn draw_menu_edit_rows(pen: &mut FieldPen<'_>, shown: Option<&str>, is_file: bool) {
    let id = &pen.field.id;
    let subject = shown.filter(|_| !is_file).unwrap_or("Image");
    let row = |verb: &str| pen.ui.menu_row_config(format!("{verb} {subject}"));
    if row("Edit").enabled(shown.is_some()).build() {
        pen.asked.push(FormRequest::EditTexture(id.clone()));
    }
    if row("Remove").enabled(shown.is_some()).build() {
        let change = FormRequest::Change(id.clone(), SurfaceValue::NoImage);
        pen.asked.push(change);
    }
}
