// SPDX-License-Identifier: GPL-2.0-only
//! Assign an existing physical material from the quick access toolbar.
use crate::accessible_controls::AccessibleControls;
use crate::{GuiAuthoringContext, GuiCommandState, GuiPartAssetKind, GuiShellAction};
use imgui::Ui;

const MENU: &str = "##quick-access-materials";

pub(super) fn button(
    ui: &Ui,
    icons: &crate::icons::GuiRibbonIcons,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    open: &mut bool,
) {
    let disabled =
        ui.begin_disabled(state.authoring != GuiAuthoringContext::Part || state.transaction_open);
    let requested = std::mem::take(open);
    if icons.compact_button(ui, "Materials", crate::icons::IconGlyph::Materials) || requested {
        ui.open_popup(MENU);
    }
    drop(disabled);
    if let Some(_menu) = ui.popup_menu(MENU) {
        choices(ui, state, actions);
        ui.dummy([0., 2.]);
    }
}

fn choices(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(browser) = &state.browser else {
        return;
    };
    for material in &browser.materials {
        let selected = browser.part_material.as_deref() == Some(material.id.as_str());
        let _id = ui.push_id(&material.id);
        let picked = ui
            .menu_row_config(&material.name)
            .selected(selected)
            .build();
        if picked && !selected {
            assign_material(state.document, &material.id, actions);
        }
    }
}

fn assign_material(document: Option<u64>, id: &str, actions: &mut Vec<GuiShellAction>) {
    if let Some(document) = document {
        actions.push(GuiShellAction::AssignPartAsset {
            document,
            kind: GuiPartAssetKind::Material,
            id: id.to_owned(),
        });
    }
}
