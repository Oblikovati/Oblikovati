// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Overlay View dialog and sheet selection flow for creating and editing drawing overlays.
use super::base_view_dialog::STYLES;
use super::base_view_modals::BaseViewModals;
use super::base_view_tabs::style_index;
use super::drawing_break_out_overlay::find_view;
use super::drawing_sheet_hit_test::hit_test_view;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{
    GuiCommandState, GuiDrawingOverlayAction, GuiDrawingOverlayCreateRequest,
    GuiDrawingOverlayEditRequest, GuiDrawingProjection, GuiShellAction,
};
use imgui::{MouseButton, Ui};
use oblikovati_model::drawing::{
    DEFAULT_OVERLAY_DESIGN_VIEW, DEFAULT_OVERLAY_LABEL_FORMAT, DEFAULT_OVERLAY_MODEL_STATE,
    DrawingDocument, DrawingOverlayLayer, next_overlay_name,
};

const WINDOW_TITLE: &str = "Overlay View";
const WINDOW_WIDTH: f32 = 340.0;
const WINDOW_HEIGHT: f32 = 410.0;
const PROMPT_SELECT_VIEW: &str = "Select a parent view";
const REPRESENTATIONS: [&str; 1] = [DEFAULT_OVERLAY_MODEL_STATE];
const LAYERS: [&str; 2] = [
    DrawingOverlayLayer::AsOverlay.label(),
    DrawingOverlayLayer::AsParts.label(),
];

/// Interactive stage of the Place Views > Overlay workflow.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum OverlayStage {
    #[default]
    Idle,
    SelectView,
    Create {
        parent_view: String,
    },
    Edit {
        parent_view: String,
        overlay_name: String,
    },
}

/// Owns the dockable Overlay View dialog and its Format Text modal state.
pub(crate) struct OverlayViewDialog {
    dock_state: DockableState,
    pub(super) stage: OverlayStage,
    model_state: usize,
    design_view: usize,
    tangent_edges: bool,
    foreshortened: bool,
    user_work_features: bool,
    view_identifier: String,
    show_label: bool,
    label_format: String,
    style: usize,
    layer: usize,
    modals: BaseViewModals,
    document: Option<u64>,
    redraw_frames: u8,
}

impl Default for OverlayViewDialog {
    fn default() -> Self {
        Self {
            dock_state: DockableState::default(),
            stage: OverlayStage::Idle,
            model_state: 0,
            design_view: 0,
            tangent_edges: false,
            foreshortened: false,
            user_work_features: false,
            view_identifier: String::new(),
            show_label: false,
            label_format: DEFAULT_OVERLAY_LABEL_FORMAT.into(),
            style: 0,
            layer: 0,
            modals: BaseViewModals::default(),
            document: None,
            redraw_frames: 0,
        }
    }
}

impl DockableWindow for OverlayViewDialog {}

impl OverlayViewDialog {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(WINDOW_TITLE, &self.dock_state)
    }

    pub(super) fn is_active(&self) -> bool {
        !matches!(self.stage, OverlayStage::Idle)
    }

    pub(super) fn is_form_open(&self) -> bool {
        matches!(
            self.stage,
            OverlayStage::Create { .. } | OverlayStage::Edit { .. }
        )
    }

    pub(super) fn needs_frame(&self) -> bool {
        self.is_active() || self.modals.needs_frame() || self.redraw_frames > 0
    }

    pub(crate) fn cancel(&mut self) {
        if self.is_active() {
            self.redraw_frames = 2;
        }
        self.stage = OverlayStage::Idle;
        self.document = None;
    }

    pub(super) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        self.redraw_frames = self.redraw_frames.saturating_sub(1);
        if self.is_active() && self.document != state.document {
            self.cancel();
        }
        self.dock_state.set_open(self.is_form_open());
    }

    pub(super) fn status_prompt(&self) -> Option<&'static str> {
        match self.stage {
            OverlayStage::SelectView => Some(PROMPT_SELECT_VIEW),
            OverlayStage::Idle | OverlayStage::Create { .. } | OverlayStage::Edit { .. } => None,
        }
    }

    /// Start Overlay from Place Views, prompting the user to select a placed parent view.
    pub(crate) fn start(&mut self, state: &GuiCommandState) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.reset_defaults(doc_id);
        self.stage = OverlayStage::SelectView;
    }

    /// Select a placed parent view while in `SelectView`, opening the Overlay View form.
    pub(super) fn select_view(&mut self, state: &GuiCommandState, parent_view: &str) {
        if !matches!(self.stage, OverlayStage::SelectView) {
            return;
        }
        let Some(doc_id) = state.document else {
            return;
        };
        let Some(drawing) = state.drawing_documents.get(&doc_id) else {
            return;
        };
        let views = &drawing.sheets()[drawing.active_sheet()].views;
        let Some(parent) = views.iter().find(|v| v.name == parent_view) else {
            return;
        };
        self.reset_defaults(doc_id);
        self.view_identifier = next_overlay_name(views);
        self.style = style_index(parent.resolved_style(views));
        self.stage = OverlayStage::Create {
            parent_view: parent_view.to_owned(),
        };
    }

    /// Reopen the Overlay View form to edit an existing overlay entry in place.
    pub(crate) fn open_edit(
        &mut self,
        state: &GuiCommandState,
        parent_view: &str,
        overlay_name: &str,
    ) {
        let Some(doc_id) = state.document else {
            return;
        };
        let Some(spec) = find_view(state, parent_view)
            .and_then(|v| v.overlays.iter().find(|ov| ov.name == overlay_name))
        else {
            return;
        };
        self.document = Some(doc_id);
        self.model_state = REPRESENTATIONS
            .iter()
            .position(|&item| item == spec.model_state)
            .unwrap_or(0);
        self.design_view = REPRESENTATIONS
            .iter()
            .position(|&item| item == spec.design_view)
            .unwrap_or(0);
        self.tangent_edges = spec.tangent_edges;
        self.foreshortened = spec.foreshortened;
        self.user_work_features = spec.user_work_features;
        self.view_identifier = spec.name.clone();
        self.show_label = spec.show_label;
        self.label_format = spec.label_format.clone();
        self.style = style_index(spec.style);
        self.layer = match spec.layer {
            DrawingOverlayLayer::AsOverlay => 0,
            DrawingOverlayLayer::AsParts => 1,
        };
        self.stage = OverlayStage::Edit {
            parent_view: parent_view.to_owned(),
            overlay_name: spec.name.clone(),
        };
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if matches!(self.stage, OverlayStage::SelectView) && ui.is_key_pressed(imgui::Key::Escape) {
            self.cancel();
            return;
        }
        if !self.is_form_open() {
            return;
        }
        let mut confirm_requested = false;
        let mut cancel_requested = false;
        let mut opened = true;
        crate::widget_abi::window_position(ui, [300.0, 150.0], imgui::Condition::FirstUseEver);
        crate::widget_abi::window_size(
            ui,
            [WINDOW_WIDTH, WINDOW_HEIGHT],
            imgui::Condition::FirstUseEver,
        );
        Self::dockable_window(ui, WINDOW_TITLE, &mut opened).build(|| {
            self.draw_representation_group(ui);
            ui.separator();
            self.draw_display_group(ui);
            ui.separator();
            self.draw_label_group(ui);
            ui.separator();
            self.draw_style_and_layer(ui);
            ui.separator();
            if crate::widget_abi::button(ui, "OK", [80.0, 0.0]) {
                confirm_requested = true;
            }
            ui.same_line();
            if crate::widget_abi::button(ui, "Cancel", [80.0, 0.0]) {
                cancel_requested = true;
            }
        });
        if let Some(Some(formatted)) = self.modals.draw_format_text(ui) {
            self.label_format = formatted;
        }
        if !opened || cancel_requested {
            self.cancel();
            return;
        }
        if confirm_requested {
            self.emit_confirm(state, actions);
            self.cancel();
        }
    }

    fn draw_representation_group(&mut self, ui: &Ui) {
        ui.text_disabled("Representation");
        ui.set_next_item_width(180.0);
        ui.combo_simple_string("Model State", &mut self.model_state, &REPRESENTATIONS);
        ui.set_next_item_width(180.0);
        ui.combo_simple_string("Design View", &mut self.design_view, &REPRESENTATIONS);
    }

    fn draw_display_group(&mut self, ui: &Ui) {
        ui.text_disabled("Display");
        ui.checkbox("Tangent Edges", &mut self.tangent_edges);
        let fore_disabled = ui.begin_disabled(!self.tangent_edges);
        ui.checkbox("Foreshortened", &mut self.foreshortened);
        drop(fore_disabled);
        ui.checkbox("User Work Features", &mut self.user_work_features);
    }

    fn draw_label_group(&mut self, ui: &Ui) {
        ui.text_disabled("Label");
        ui.set_next_item_width(160.0);
        ui.input_text("View Identifier", &mut self.view_identifier)
            .build();
        ui.checkbox("Toggle Label Visibility", &mut self.show_label);
        ui.same_line();
        if crate::widget_abi::button(ui, "Edit View Label", [0.0, 0.0]) {
            self.modals.request_format_text_template(&self.label_format);
        }
    }

    fn draw_style_and_layer(&mut self, ui: &Ui) {
        ui.text_disabled("Style");
        for (idx, (label, _)) in STYLES.iter().enumerate() {
            if idx > 0 {
                ui.same_line();
            }
            ui.radio_button(label, &mut self.style, idx);
        }
        ui.set_next_item_width(180.0);
        ui.combo_simple_string("Layer", &mut self.layer, &LAYERS);
    }

    fn reset_defaults(&mut self, doc_id: u64) {
        self.document = Some(doc_id);
        self.model_state = 0;
        self.design_view = 0;
        self.tangent_edges = false;
        self.foreshortened = false;
        self.user_work_features = false;
        self.view_identifier.clear();
        self.show_label = false;
        self.label_format = DEFAULT_OVERLAY_LABEL_FORMAT.into();
        self.style = 0;
        self.layer = 0;
    }

    fn emit_confirm(&self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let Some(drawing) = state.document else {
            return;
        };
        let model_state = REPRESENTATIONS
            .get(self.model_state)
            .copied()
            .unwrap_or(DEFAULT_OVERLAY_MODEL_STATE)
            .to_owned();
        let design_view = REPRESENTATIONS
            .get(self.design_view)
            .copied()
            .unwrap_or(DEFAULT_OVERLAY_DESIGN_VIEW)
            .to_owned();
        let foreshortened = self.tangent_edges && self.foreshortened;
        let style = match self.style {
            1 => oblikovati_api::types::HIDDEN_LINE_REMOVED_VIEW_STYLE,
            2 => oblikovati_api::types::SHADED_VIEW_STYLE,
            _ => oblikovati_api::types::HIDDEN_LINE_VIEW_STYLE,
        };
        let layer = DrawingOverlayLayer::ALL
            .get(self.layer)
            .copied()
            .unwrap_or(DrawingOverlayLayer::AsOverlay);
        match &self.stage {
            OverlayStage::Create { parent_view } => {
                actions.push(GuiShellAction::DrawingOverlay(
                    GuiDrawingOverlayAction::Create(Box::new(GuiDrawingOverlayCreateRequest {
                        drawing,
                        parent_view: parent_view.clone(),
                        name: self.view_identifier.clone(),
                        model_state,
                        design_view,
                        tangent_edges: self.tangent_edges,
                        foreshortened,
                        user_work_features: self.user_work_features,
                        show_label: self.show_label,
                        label_format: self.label_format.clone(),
                        style,
                        layer,
                    })),
                ));
            }
            OverlayStage::Edit {
                parent_view,
                overlay_name,
            } => {
                actions.push(GuiShellAction::DrawingOverlay(
                    GuiDrawingOverlayAction::Edit(Box::new(GuiDrawingOverlayEditRequest {
                        drawing,
                        parent_view: parent_view.clone(),
                        overlay_name: overlay_name.clone(),
                        name: self.view_identifier.clone(),
                        model_state,
                        design_view,
                        tangent_edges: self.tangent_edges,
                        foreshortened,
                        user_work_features: self.user_work_features,
                        show_label: self.show_label,
                        label_format: self.label_format.clone(),
                        style,
                        layer,
                    })),
                ));
            }
            OverlayStage::Idle | OverlayStage::SelectView => {}
        }
    }
}

/// Handle left-click parent-view selection on the active sheet while Overlay is in `SelectView`.
pub(super) fn handle_overlay_input(
    ui: &Ui,
    state: &GuiCommandState,
    drawing: &DrawingDocument,
    projection: Option<&GuiDrawingProjection>,
    geom: ([f32; 2], [f32; 2], [f32; 2], [f64; 2]),
    overlay_view: &mut OverlayViewDialog,
) -> bool {
    let (pointer, minimum, maximum, dimensions) = geom;
    match overlay_view.stage {
        OverlayStage::Idle => false,
        OverlayStage::SelectView => {
            if ui.is_mouse_clicked(MouseButton::Left)
                && let Some(proj) = projection
                && let Some(view_name) =
                    hit_test_view(pointer, drawing, proj, minimum, maximum, dimensions, false)
            {
                overlay_view.select_view(state, &view_name);
            }
            true
        }
        OverlayStage::Create { .. } | OverlayStage::Edit { .. } => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::types::BASE_VIEW_FRONT;
    use oblikovati_model::drawing::DrawingBaseViewDefinition;

    #[test]
    fn start_select_view_and_foreshortened_defaults() {
        let mut doc = DrawingDocument::new();
        doc.set_model_reference("part.opd").unwrap();
        doc.add_base_view_definition(
            0,
            DrawingBaseViewDefinition::new("VIEW:1", BASE_VIEW_FRONT, 1.0, [100.0, 100.0]).unwrap(),
        )
        .unwrap();
        let mut state = GuiCommandState {
            document: Some(1),
            ..Default::default()
        };
        state.drawing_documents.insert(1, doc);

        let mut dialog = OverlayViewDialog::default();
        dialog.start(&state);
        assert_eq!(dialog.status_prompt(), Some(PROMPT_SELECT_VIEW));
        assert!(!dialog.is_form_open());

        dialog.select_view(&state, "VIEW:1");
        assert!(dialog.is_form_open());
        assert_eq!(dialog.view_identifier, "VIEW:2");
        assert!(!dialog.tangent_edges);
        assert!(!dialog.foreshortened);
        assert!(!dialog.show_label);
        assert_eq!(dialog.label_format, DEFAULT_OVERLAY_LABEL_FORMAT);
        assert_eq!(dialog.layer, 0);
    }
}
