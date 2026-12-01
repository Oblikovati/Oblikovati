// SPDX-License-Identifier: GPL-2.0-only
//! Model browser child rows and context menus for placed 2D sketch images.
use crate::{GuiCommandState, GuiShellAction, GuiSketchImageAction};
use imgui::{StyleColor, Ui};
use oblikovati_model::document_sketch::DocumentSketchId;

pub(crate) fn sketch_images(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(browser) = &state.browser else {
        return;
    };
    ui.indent();
    for row in browser.images.iter().filter(|row| row.sketch == sketch) {
        let _id = ui.push_id(format!("sketch-image-{}", row.id.0));
        let position = ui.cursor_screen_pos();
        let selected = state
            .sketch_selection
            .entities
            .contains(&(row.sketch, row.id));
        if crate::widget_abi::selectable(ui, "##sketch-image", selected, true) {
            actions.push(GuiShellAction::SketchImage(
                GuiSketchImageAction::SelectBrowser {
                    sketch: row.sketch,
                    image: row.id,
                },
            ));
        }
        let color = if row.visible {
            ui.style_color(StyleColor::Text)
        } else {
            ui.style_color(StyleColor::TextDisabled)
        };
        crate::widget_abi::literal_text(ui, position, color, &row.name);
        if let Some(_popup) = ui.begin_popup_context_item() {
            if ui.menu_item("Properties") {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::OpenProperties {
                        sketch: row.sketch,
                        image: row.id,
                    },
                ));
            }
            if row.linked && ui.menu_item("Update") {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::UpdateLinked {
                        sketch: row.sketch,
                        image: row.id,
                    },
                ));
            }
            if ui
                .menu_item_config("Visibility")
                .selected(row.visible)
                .build()
            {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::ToggleVisibility {
                        sketch: row.sketch,
                        image: row.id,
                    },
                ));
            }
            ui.separator();
            if ui.menu_item("Delete") {
                actions.push(GuiShellAction::SketchImage(GuiSketchImageAction::Delete {
                    sketch: row.sketch,
                    image: row.id,
                }));
            }
        }
    }
    ui.unindent();
}
