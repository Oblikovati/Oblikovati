// SPDX-License-Identifier: GPL-2.0-only
//! Tab contents and lookup helpers for the dockable Drawing View form.
use super::base_view_dialog::{BaseViewDialog, ORIENTATIONS, SCALE_PRESETS, STYLES};
use crate::GuiCommandState;
use imgui::Ui;
use oblikovati_api::types::{
    BASE_VIEW_BACK, BASE_VIEW_BOTTOM, BASE_VIEW_FRONT, BASE_VIEW_ISO, BASE_VIEW_LEFT,
    BASE_VIEW_RIGHT, BASE_VIEW_TOP, HIDDEN_LINE_REMOVED_VIEW_STYLE, HIDDEN_LINE_VIEW_STYLE,
    SHADED_HIDDEN_LINE_VIEW_STYLE, SHADED_VIEW_STYLE,
};

const REPRESENTATIONS: [&str; 1] = ["Primary"];
const JUSTIFICATIONS: [&str; 2] = ["Centered", "Fixed"];

impl BaseViewDialog {
    pub(super) fn component_tab(&mut self, ui: &Ui, state: &GuiCommandState) -> bool {
        let mut edited = false;
        let locked = self.editing_view.is_some();
        let source_disabled = ui.begin_disabled(locked);
        edited |= self.source_choice(ui, state);
        ui.same_line();
        if crate::widget_abi::button(ui, "Browse...", [0., 0.]) {
            self.modals.request_file_chooser();
        }
        drop(source_disabled);
        ui.separator();
        ui.combo_simple_string("Model State", &mut self.model_state, &REPRESENTATIONS);
        ui.combo_simple_string("Design View", &mut self.design_view, &REPRESENTATIONS);
        ui.separator();
        let orient_labels = ORIENTATIONS.map(|(label, _)| label);
        edited |= ui.combo_simple_string("Orientation", &mut self.orientation, &orient_labels);
        ui.input_text("View Identifier", &mut self.view_name)
            .build();
        if ui.checkbox("Toggle Label Visibility", &mut self.show_label) {
            edited = true;
        }
        ui.same_line();
        if crate::widget_abi::button(ui, "Edit View Label", [0., 0.]) {
            self.modals
                .request_format_text(self.label_format.as_deref(), self.editing_is_detail);
        }
        edited |= self.scale_control(ui);
        ui.text("Style");
        for (idx, (label, _)) in STYLES.iter().enumerate() {
            if idx > 0 {
                ui.same_line();
            }
            if ui.radio_button(label, &mut self.style, idx) {
                edited = true;
            }
        }
        edited
    }

    pub(super) fn display_options_tab(&mut self, ui: &Ui) {
        ui.checkbox("Thread Feature", &mut self.thread_feature);
        ui.checkbox("Tangent Edges", &mut self.tangent_edges);
        ui.checkbox("Interference Edges", &mut self.interference_edges);
        ui.combo_simple_string(
            "View Justification",
            &mut self.view_justification,
            &JUSTIFICATIONS,
        );
    }

    pub(super) fn recovery_options_tab(&mut self, ui: &Ui) {
        ui.checkbox("Include Surface Bodies", &mut self.surface_bodies);
        ui.checkbox("Include Mesh Bodies", &mut self.mesh_bodies);
        ui.checkbox("Include Work Features", &mut self.work_features);
        ui.checkbox("Include Model Dimensions", &mut self.model_dimensions);
    }

    fn source_choice(&mut self, ui: &Ui, state: &GuiCommandState) -> bool {
        let shown = self
            .source_path
            .as_deref()
            .and_then(|path| std::path::Path::new(path).file_name())
            .and_then(std::ffi::OsStr::to_str)
            .or(self.source_path.as_deref())
            .or_else(|| {
                state
                    .documents
                    .iter()
                    .find(|row| Some(row.id) == self.source && row.type_ == "part")
                    .map(|row| row.name.as_str())
            })
            .unwrap_or("Select a saved model");
        ui.set_next_item_width(220.);
        let Some(_combo) = ui.begin_combo("File", shown) else {
            return false;
        };
        let previous = (self.source, self.source_path.clone());
        for row in state.documents.iter().filter(|row| row.type_ == "part") {
            if ui
                .selectable_config(&row.name)
                .selected(Some(row.id) == self.source)
                .build()
            {
                let saved = state
                    .document_storage
                    .get(&row.id)
                    .and_then(|s| s.path.clone());
                if saved.is_none() {
                    self.unsaved_source_id = Some(row.id);
                    self.modals.request_unsaved_warning(row.name.clone());
                } else {
                    self.source = Some(row.id);
                    self.source_path = saved;
                }
            }
        }
        previous != (self.source, self.source_path.clone())
    }

    fn scale_control(&mut self, ui: &Ui) -> bool {
        let mut changed = false;
        if self.editing_is_detail && ui.checkbox("Scale from Base", &mut self.scale_from_base) {
            if self.scale_from_base
                && let Some(parent_scale) = self.parent_scale
            {
                self.scale = parent_scale;
                self.scale_text = oblikovati_model::drawing::format_scale(parent_scale);
            }
            changed = true;
        }
        let scale_disabled = ui.begin_disabled(self.editing_is_detail && self.scale_from_base);
        ui.set_next_item_width(140.);
        if let Some(_combo) = ui.begin_combo("Scale", &self.scale_text) {
            for (label, value) in SCALE_PRESETS {
                if ui
                    .selectable_config(label)
                    .selected((self.scale - value).abs() < 1e-6)
                    .build()
                {
                    self.scale = value;
                    self.scale_text = label.into();
                    changed = true;
                }
            }
        }
        drop(scale_disabled);
        changed
    }
}

pub(super) fn next_view_name(state: &GuiCommandState) -> String {
    let Some(drawing) = state
        .document
        .and_then(|id| state.drawing_documents.get(&id))
    else {
        return "VIEW:1".into();
    };
    let views = &drawing.sheets()[drawing.active_sheet()].views;
    let mut index = views.len() + 1;
    while views.iter().any(|v| v.name == format!("VIEW:{index}")) {
        index += 1;
    }
    format!("VIEW:{index}")
}

pub(super) fn orientation_index(orientation: oblikovati_api::types::BaseViewOrientation) -> usize {
    match orientation {
        BASE_VIEW_FRONT => 0,
        BASE_VIEW_TOP => 1,
        BASE_VIEW_BOTTOM => 2,
        BASE_VIEW_LEFT => 3,
        BASE_VIEW_RIGHT => 4,
        BASE_VIEW_BACK => 5,
        BASE_VIEW_ISO => 6,
        _ => 0,
    }
}

pub(super) fn style_index(style: oblikovati_api::types::DrawingViewStyle) -> usize {
    match style {
        HIDDEN_LINE_VIEW_STYLE => 0,
        HIDDEN_LINE_REMOVED_VIEW_STYLE => 1,
        SHADED_VIEW_STYLE | SHADED_HIDDEN_LINE_VIEW_STYLE => 2,
        _ => 0,
    }
}

pub(super) fn preferred_source(state: &GuiCommandState) -> Option<u64> {
    let reference = state
        .document
        .and_then(|id| state.drawing_documents.get(&id))
        .map(|drawing| drawing.model_reference())
        .unwrap_or("");
    let parts = || state.documents.iter().filter(|row| row.type_ == "part");
    parts()
        .find(|row| {
            state
                .document_storage
                .get(&row.id)
                .and_then(|storage| storage.path.as_deref())
                .unwrap_or(&row.name)
                == reference
        })
        .or_else(|| parts().next())
        .map(|row| row.id)
}
