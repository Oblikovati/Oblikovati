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
    pub(super) fn open_edit(&mut self, state: &GuiCommandState, view_name: &str) {
        let Some((drawing_id, drawing, sheet, view)) = active_sheet_view(state, view_name) else {
            return;
        };
        self.reset_defaults(state);
        self.set_document(Some(drawing_id));
        self.editing_view = Some(view.name.clone());
        self.editing_parent = view.parent_view.clone();
        self.editing_is_detail = matches!(
            view.kind,
            oblikovati_api::types::DRAWING_VIEW_DETAIL
                | oblikovati_api::types::DRAWING_VIEW_SECTION
        );
        self.editing_is_projected = view.kind == oblikovati_api::types::DRAWING_VIEW_PROJECTED;
        self.align_to_base = !view.alignment_broken;
        self.orientation_from_base = true;
        self.definition_in_base = view.alignment_broken;
        self.source = preferred_source(state);
        let model_ref = view.resolved_model_reference(&sheet.views, drawing.model_reference());
        self.source_path = (!model_ref.is_empty()).then(|| model_ref.to_owned());
        self.view_name = view.display_identifier().to_owned();
        self.orientation = orientation_index(view.orientation);
        self.original_orientation = self.orientation;
        self.style_from_base =
            view.parent_view.is_some() && view.style == oblikovati_api::types::FROM_BASE_VIEW_STYLE;
        self.style = style_index(view.resolved_style(&sheet.views));
        self.parent_scale = view
            .parent_view
            .as_deref()
            .and_then(|p| sheet.views.iter().find(|v| v.name == p))
            .map_or(view.scale, |p| p.scale);
        self.scale_from_base = view.scale_from_base();
        self.scale = if self.scale_from_base {
            self.parent_scale
        } else {
            view.scale
        };
        self.scale_text = crate::declarative::view_models::drawing::format_scale(self.scale);
        self.center = [view.center_x_mm, view.center_y_mm];
        self.show_label = view.show_label();
        self.label_format = None;
        self.projected.clear();
        self.preview_dirty = !self.editing_is_detail;
    }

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
        let state_disabled = ui.begin_disabled(locked);
        ui.combo_simple_string("Model State", &mut self.model_state, &REPRESENTATIONS);
        ui.combo_simple_string("Design View", &mut self.design_view, &REPRESENTATIONS);
        drop(state_disabled);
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
        let has_parent = self.editing_parent.is_some();
        if has_parent && ui.checkbox("Scale from Base", &mut self.scale_from_base) {
            if self.scale_from_base {
                self.scale = self.parent_scale;
                self.scale_text =
                    crate::declarative::view_models::drawing::format_scale(self.parent_scale);
            }
            edited = true;
        }
        let scale_disabled = ui.begin_disabled(has_parent && self.scale_from_base);
        edited |= self.scale_control(ui);
        drop(scale_disabled);
        if has_parent && ui.checkbox("Style from Base", &mut self.style_from_base) {
            edited = true;
        }
        ui.text("Style");
        let style_disabled = ui.begin_disabled(has_parent && self.style_from_base);
        for (idx, (label, _)) in STYLES.iter().enumerate() {
            if idx > 0 {
                ui.same_line();
            }
            if ui.radio_button(label, &mut self.style, idx) {
                edited = true;
            }
        }
        drop(style_disabled);
        edited
    }

    pub(super) fn display_options_tab(&mut self, ui: &Ui) {
        if self.editing_is_projected {
            if ui.checkbox("Align to Base", &mut self.align_to_base) {
                self.definition_in_base = !self.align_to_base;
            }
            ui.checkbox("Orientation from Base", &mut self.orientation_from_base);
            let align_locked = ui.begin_disabled(self.align_to_base);
            ui.checkbox("Definition in Base View", &mut self.definition_in_base);
            ui.combo_simple_string(
                "View Justification",
                &mut self.view_justification,
                &JUSTIFICATIONS,
            );
            drop(align_locked);
            ui.separator();
        }
        ui.checkbox("Thread Feature", &mut self.thread_feature);
        ui.checkbox("Tangent Edges", &mut self.tangent_edges);
        ui.checkbox("Interference Edges", &mut self.interference_edges);
        if !self.editing_is_projected {
            ui.combo_simple_string(
                "View Justification",
                &mut self.view_justification,
                &JUSTIFICATIONS,
            );
        }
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

pub(super) fn active_sheet_view<'a>(
    state: &'a GuiCommandState,
    view_name: &str,
) -> Option<(
    u64,
    &'a crate::declarative::view_models::drawing::GuiDrawingDocument,
    &'a crate::declarative::view_models::drawing::GuiDrawingSheetRecipe,
    &'a crate::declarative::view_models::drawing::GuiDrawingBaseViewDefinition,
)> {
    let drawing_id = state.document?;
    let drawing = state.drawing_documents.get(&drawing_id)?;
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let view = sheet.views.iter().find(|v| v.name == view_name)?;
    Some((drawing_id, drawing, sheet, view))
}

macro_rules! impl_drawing_stage_dialog {
    ($ty:ty, $stage:ident, $title:expr $(, extra_needs_frame: |$s:ident| $extra:expr)?) => {

        impl $ty {
            pub(super) fn register_dockable(
                &self,
                registry: &mut crate::dockable_lifecycle::DockRegistry,
            ) -> Result<(), String> {
                registry.register::<Self>($title, &self.dock_state)
            }

            pub(super) fn is_active(&self) -> bool {
                !matches!(self.stage, $stage::Idle)
            }

            pub(super) fn is_form_open(&self) -> bool {
                matches!(self.stage, $stage::Create { .. } | $stage::Edit { .. })
            }

            pub(super) fn needs_frame(&self) -> bool {
                self.is_active() $(|| { let $s = self; $extra })? || self.redraw_frames > 0
            }

            pub(super) fn sync_before_docking(&mut self, state: &crate::GuiCommandState) {
                self.redraw_frames = self.redraw_frames.saturating_sub(1);
                if self.is_active() && self.document != state.document {
                    self.cancel();
                }
                self.dock_state.set_open(self.is_form_open());
            }
        }
    };
}
pub(super) use impl_drawing_stage_dialog;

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
