// SPDX-License-Identifier: GPL-2.0-only
//! Identity tab for the Material Editor.
use super::MaterialDraft;
use crate::declarative::view_models::assets::GuiMaterialType as MaterialType;
use crate::widget_abi;
use imgui::Ui;

#[derive(Default)]
pub(super) struct IdentityState {
    comments_focused: bool,
}

pub(super) fn draw(ui: &Ui, draft: &mut MaterialDraft, state: &mut IdentityState) {
    if let Some(_desc) = ui
        .tree_node_config("Descriptive Information")
        .default_open(true)
        .push()
    {
        ui.input_text("Name", &mut draft.name).build();
        ui.input_text("Description", &mut draft.metadata.description)
            .build();
        draw_type_combo(ui, &mut draft.metadata.material_type);
        let comments_height = if state.comments_focused {
            ui.frame_height() * 3.2
        } else {
            ui.frame_height()
        };
        widget_abi::input_text_multiline(
            ui,
            "Comments",
            &mut draft.metadata.comments,
            [0., comments_height],
        );
        let tab_to_keywords = ui.is_item_active() && ui.is_key_pressed(imgui::Key::Tab);
        state.comments_focused = ui.is_item_active() && !tab_to_keywords;
        if tab_to_keywords {
            ui.set_keyboard_focus_here();
        }
        ui.input_text("Keywords", &mut draft.metadata.keywords)
            .build();
    }
    if let Some(_product) = ui
        .tree_node_config("Product Information")
        .default_open(true)
        .push()
    {
        ui.input_text("Manufacturer", &mut draft.metadata.manufacturer)
            .build();
        ui.input_text("Model", &mut draft.metadata.model).build();
        ui.input_text("Cost", &mut draft.metadata.cost).build();
        ui.input_text("URL", &mut draft.metadata.url).build();
    }
    if let Some(_annotation) = ui.tree_node_config("Annotation").default_open(true).push() {
        ui.input_text("Keynote", &mut draft.metadata.keynote)
            .build();
        ui.input_text("Mark", &mut draft.metadata.mark).build();
    }
}

fn draw_type_combo(ui: &Ui, selected: &mut MaterialType) {
    let Some(_combo) = ui.begin_combo_with_flags(
        "Type",
        selected.label(),
        imgui::ComboBoxFlags::HEIGHT_LARGEST,
    ) else {
        return;
    };
    for kind in MaterialType::ALL {
        if ui
            .selectable_config(kind.label())
            .selected(*selected == kind)
            .build()
        {
            *selected = kind;
        }
    }
}
