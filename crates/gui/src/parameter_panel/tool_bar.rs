// SPDX-License-Identifier: GPL-2.0-only
//! The buttons above the tables of the Parameters window.

use super::{export_xml, import_xml, purge_unused};
use crate::accessible_controls::AccessibleControls;
use crate::{GuiModelUpdate, GuiParameterAction, GuiParameterSnapshot};
use imgui::Ui;
use oblikovati_api::types::{
    MODEL_VALUE_LOWER, MODEL_VALUE_MEDIAN, MODEL_VALUE_NOMINAL, MODEL_VALUE_UPPER, ModelValueType,
};

const ALL_VALUES: [(&str, ModelValueType); 4] = [
    ("Upper Size", MODEL_VALUE_UPPER),
    ("Nominal Size", MODEL_VALUE_NOMINAL),
    ("Median Size", MODEL_VALUE_MEDIAN),
    ("Lower Size", MODEL_VALUE_LOWER),
];

#[derive(Default)]
pub(super) struct ParameterTools {
    export_xml: export_xml::ParameterExportXml,
    import_xml: import_xml::ParameterImportXml,
    purge: purge_unused::ParameterPurge,
}

impl ParameterTools {
    /// True when the user pressed Done.
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        view: &GuiParameterSnapshot,
        actions: &mut Vec<GuiParameterAction>,
    ) -> bool {
        self.draw_export(ui, view, actions);
        ui.same_line();
        self.import_xml.draw(ui, view.document, actions);
        ui.same_line();
        self.purge.draw(ui, view, actions);
        ui.same_line();
        draw_all_values(ui, view.document, actions);
        ui.same_line();
        draw_update(ui, view, actions);
        ui.same_line();
        crate::widget_abi::button(ui, "Done", [0.; 2])
    }

    fn draw_export(
        &mut self,
        ui: &Ui,
        view: &GuiParameterSnapshot,
        actions: &mut Vec<GuiParameterAction>,
    ) {
        if crate::widget_abi::button(ui, "Export to XML...", [0.; 2]) {
            let filename = format!("{}-params.xml", view.document_name);
            self.export_xml.request(view.document, filename);
        }
        self.export_xml.draw(ui, actions);
    }
}

/// Without the mark, the model keeps its shape until the user updates it.
fn draw_update(ui: &Ui, view: &GuiParameterSnapshot, actions: &mut Vec<GuiParameterAction>) {
    let mut is_immediate = view.update == GuiModelUpdate::Immediate;
    if ui.check_row("Immediate Update", &mut is_immediate) {
        actions.push(GuiParameterAction::Window {
            document: view.document,
            tool: crate::GuiParameterWindowTool::ImmediateUpdate(is_immediate),
        });
    }
    if view.update == GuiModelUpdate::Waiting {
        ui.same_line();
        ui.plain_text("The model needs an update");
    }
}

/// Select the size that the model uses, for each parameter with a tolerance.
fn draw_all_values(ui: &Ui, document: u64, actions: &mut Vec<GuiParameterAction>) {
    ui.set_next_item_width(150.);
    let list = ui.drop_list("##all-values", "Set All Values");
    let Some(_list) = list.name("Set All Values").open() else {
        return;
    };
    for (label, selection) in ALL_VALUES {
        if ui.choice_row_config(label).build() {
            actions.push(GuiParameterAction::SetAllValues {
                document,
                selection,
            });
        }
    }
}
