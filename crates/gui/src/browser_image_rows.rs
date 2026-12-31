// SPDX-License-Identifier: GPL-2.0-only
//! The images of a sketch in the model browser, each below its sketch (#4430).
use super::found_row::{self, GuiBrowserRow};
use crate::accessible_controls::AccessibleControls;
use crate::{GuiBrowserImage, GuiCommandState, GuiShellAction, GuiSketchImageAction as Ask};
use imgui::Ui;
use oblikovati_foundation::DocumentSketchId;

pub(super) fn image_rows(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(browser) = &state.browser else {
        return;
    };
    ui.indent();
    let images = browser.images.iter();
    for image in images.filter(|image| image.sketch == sketch) {
        image_row(ui, state, image, actions);
    }
    ui.unindent();
}

fn image_row(
    ui: &Ui,
    state: &GuiCommandState,
    image: &GuiBrowserImage,
    actions: &mut Vec<GuiShellAction>,
) {
    let _image = ui.push_id(format!("sketch-image-{}", image.id.0));
    let place = GuiBrowserRow::SketchItem(image.sketch, image.id);
    super::block_rows::block_row(ui, &image.name, found_row::is_found(state, place));
    found_row::scroll_to(ui, state, place);
    let Some(_menu) = ui.item_menu(None) else {
        return;
    };
    for row in menu_rows(image) {
        menu_row(ui, state, (image.sketch, row), actions);
    }
}

/// Only an image of the open sketch can change.
fn menu_row(
    ui: &Ui,
    state: &GuiCommandState,
    (sketch, (label, checked, ask)): (DocumentSketchId, (&str, bool, Ask)),
    actions: &mut Vec<GuiShellAction>,
) {
    let action = GuiShellAction::SketchImage(ask);
    let enabled = state.active_sketch == Some(sketch) && action.dispatchable(state);
    let row = ui.menu_row_config(label).selected(checked);
    if row.enabled(enabled).build() {
        actions.push(action);
    }
}

/// An image without a link has no file to read again.
fn menu_rows(image: &GuiBrowserImage) -> Vec<(&'static str, bool, Ask)> {
    let id = image.id.0;
    let mut rows = vec![("Properties", false, Ask::OpenProperties(id))];
    if image.linked {
        rows.push(("Update", false, Ask::Update(id)));
    }
    let toggled = Ask::SetVisible(id, !image.visible);
    rows.push(("Visibility", image.visible, toggled));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_foundation::SketchLocalEntityId;

    #[test]
    fn only_a_linked_image_has_update() {
        let mut image = GuiBrowserImage {
            sketch: DocumentSketchId(1),
            id: SketchLocalEntityId(4),
            name: "Image1".into(),
            linked: true,
            visible: false,
        };
        let update = ("Update", false, Ask::Update(4));
        assert!(menu_rows(&image).contains(&update));
        image.linked = false;
        assert!(!menu_rows(&image).contains(&update));
        let show = ("Visibility", false, Ask::SetVisible(4, true));
        assert!(menu_rows(&image).contains(&show));
    }
}
