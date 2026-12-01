// SPDX-License-Identifier: GPL-2.0-only
//! Placed sketch block instance rows and their context menus under a sketch row.
use super::{BrowserView, GuiBrowserBlockInstance, GuiCommandState, GuiShellAction, StyleColor};
use imgui::Ui;
use oblikovati_model::document_sketch::DocumentSketchId;

pub(super) fn block_instances(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(browser) = &state.browser else {
        return;
    };
    ui.indent();
    for instance in browser
        .block_instances
        .iter()
        .filter(|instance| instance.sketch == sketch)
    {
        block_instance_row(ui, state, instance, view, actions);
    }
    ui.unindent();
}

fn block_instance_row(
    ui: &Ui,
    state: &GuiCommandState,
    instance: &GuiBrowserBlockInstance,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let action = GuiShellAction::SelectBrowserBlock {
        document: state.document.unwrap_or(0),
        sketch: instance.sketch,
        instance: instance.id,
        toggle: ui.io().key_shift || ui.io().key_ctrl,
    };
    let selected = state
        .sketch_selection
        .entities
        .contains(&(instance.sketch, instance.id));
    let _id = ui.push_id(format!("block-{}", instance.id.0));
    let position = ui.cursor_screen_pos();
    let disabled = ui.begin_disabled(!action.dispatchable(state));
    if crate::widget_abi::selectable(ui, "##block-instance", selected, true) {
        actions.push(action);
    }
    if let Some(_popup) = ui.begin_popup_context_item() {
        let edit_block = GuiShellAction::SketchBlock(crate::GuiSketchBlockAction::EditBlock {
            definition: instance.definition.clone(),
            instance: Some(instance.id),
        });
        if ui
            .menu_item_config("Edit Block")
            .enabled(edit_block.dispatchable(state))
            .build()
        {
            actions.push(edit_block);
        }
        let explode = GuiShellAction::ExplodeSketchBlock {
            document: state.document.unwrap_or(0),
            sketch: instance.sketch,
            instance: instance.id,
        };
        if ui
            .menu_item_config("Explode")
            .enabled(explode.dispatchable(state))
            .build()
        {
            actions.push(explode);
        }
        if ui.menu_item("Properties") {
            view.geometry.request_block_instance(
                instance.sketch,
                instance.id,
                instance.style.clone(),
            );
        }
    }
    crate::widget_abi::literal_text(
        ui,
        position,
        ui.style_color(StyleColor::Text),
        &format!("{}:{}", instance.definition, instance.ordinal),
    );
    drop(disabled);
}

pub(crate) fn context_block_rows(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(context) = &state.sketch_context else {
        return;
    };
    let Some(instance) = context.block else {
        return;
    };
    let action = GuiShellAction::ExplodeSketchContext {
        token: context.token,
        instance,
    };
    if ui
        .menu_item_config("Explode")
        .enabled(action.enabled(state))
        .build()
    {
        actions.push(action);
    }
    if ui.menu_item("Properties") {
        let sketch = state
            .browser
            .as_ref()
            .and_then(|b| {
                b.block_instances
                    .iter()
                    .find(|i| i.id == instance)
                    .map(|i| i.sketch)
            })
            .unwrap_or(DocumentSketchId(0));
        actions.push(GuiShellAction::SketchGeometryFormat(
            crate::GuiSketchGeometryFormatAction::OpenBlockInstanceProperties { sketch, instance },
        ));
    }
}
