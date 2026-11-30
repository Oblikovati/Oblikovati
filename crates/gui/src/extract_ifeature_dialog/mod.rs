// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Extract iFeature dialog for Part Author (#3918).
mod modals;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use modals::{ExtractSaveAsModal, PunchWarningModal, SaveAsOutcome};
use oblikovati_model::feature::FeatureId;
pub use types::{
    GuiExtractFeatureNode, GuiExtractFeatureParameter, GuiExtractIFeatureAction,
    GuiExtractIFeatureMode, GuiExtractIFeaturePick, GuiExtractIFeatureSaveRequest,
    GuiExtractIFeatureState, GuiExtractPositionGeometry, GuiExtractSizeParameter,
};

const DIALOG_TITLE: &str = "Extract iFeature";
const DEFAULT_PUNCH_WARNING: &str = "The sketch does not qualify as a punch placement sketch. A punch placement sketch must contain exactly one center mark.";

pub(crate) struct ExtractIFeatureDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    mode: GuiExtractIFeatureMode,
    features: Vec<GuiExtractFeatureNode>,
    selected_tree_param: Option<(FeatureId, u64)>,
    size_parameters: Vec<GuiExtractSizeParameter>,
    selected_size_row: Option<usize>,
    position_geometry: Vec<GuiExtractPositionGeometry>,
    punch_id: String,
    custom_depth: String,
    simplified_representation: String,
    presets_shown: bool,
    consumed_pick_seq: u64,
    last_synced: Option<GuiExtractIFeatureState>,
    save_as: ExtractSaveAsModal,
    punch_warning: PunchWarningModal,
}

impl Default for ExtractIFeatureDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            mode: GuiExtractIFeatureMode::Standard,
            features: Vec::new(),
            selected_tree_param: None,
            size_parameters: Vec::new(),
            selected_size_row: None,
            position_geometry: Vec::new(),
            punch_id: String::new(),
            custom_depth: String::new(),
            simplified_representation: "None".to_owned(),
            presets_shown: false,
            consumed_pick_seq: 0,
            last_synced: None,
            save_as: ExtractSaveAsModal::default(),
            punch_warning: PunchWarningModal::default(),
        }
    }
}

impl DockableWindow for ExtractIFeatureDialog {}

impl ExtractIFeatureDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(DIALOG_TITLE, &self.dock)
    }

    pub(crate) fn is_opening(&self) -> bool {
        self.save_as.is_opening() || self.punch_warning.is_opening()
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        self.document = state.document;
        self.dock.set_open(self.document.is_some());
        self.mode = GuiExtractIFeatureMode::Standard;
        self.features.clear();
        self.selected_tree_param = None;
        self.size_parameters.clear();
        self.selected_size_row = None;
        self.position_geometry.clear();
        self.punch_id.clear();
        self.custom_depth.clear();
        self.simplified_representation = "None".to_owned();
        self.last_synced = None;
        self.save_as.close();
        self.punch_warning.close();
        self.consumed_pick_seq = state
            .extract_ifeature_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);
        if self.document.is_some() {
            actions.push(GuiShellAction::ExtractIFeature(
                GuiExtractIFeatureAction::Open,
            ));
        }
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::ExtractIFeature(
                GuiExtractIFeatureAction::Clear,
            ));
        }
        self.features.clear();
        self.size_parameters.clear();
        self.position_geometry.clear();
        self.selected_tree_param = None;
        self.selected_size_row = None;
        self.last_synced = None;
        self.save_as.close();
        self.punch_warning.close();
    }

    pub(crate) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document.is_some()
            && (self.document != state.document || state.authoring != GuiAuthoringContext::Part)
        {
            self.close(actions);
        }
    }

    fn consume_picks(&mut self, state: &GuiCommandState) {
        let Some(pick) = &state.extract_ifeature_pick else {
            return;
        };
        if pick.sequence <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.sequence;
        if self
            .features
            .iter()
            .any(|existing| existing.feature_id == pick.node.feature_id)
        {
            return;
        }
        for geom in &pick.node.position_geometry {
            if !self
                .position_geometry
                .iter()
                .any(|existing| existing.name == geom.name)
            {
                self.position_geometry.push(geom.clone());
            }
        }
        let ineligible = !pick.node.punch_eligible;
        let reason = pick.node.punch_reason.clone();
        self.features.push(pick.node.clone());
        if self.mode == GuiExtractIFeatureMode::SheetMetalPunch && ineligible {
            self.punch_warning
                .request(reason.unwrap_or_else(|| DEFAULT_PUNCH_WARNING.to_owned()));
        }
    }

    fn punch_ineligible_reason(&self) -> Option<String> {
        if self.features.is_empty() {
            return None;
        }
        self.features
            .iter()
            .find(|node| !node.punch_eligible)
            .map(|node| {
                node.punch_reason
                    .clone()
                    .unwrap_or_else(|| DEFAULT_PUNCH_WARNING.to_owned())
            })
    }

    fn save_enabled(&self) -> bool {
        if self.features.is_empty() {
            return false;
        }
        match self.mode {
            GuiExtractIFeatureMode::Standard => true,
            GuiExtractIFeatureMode::SheetMetalPunch => self.punch_ineligible_reason().is_none(),
        }
    }

    fn current_state(&self, state: &GuiCommandState) -> Option<GuiExtractIFeatureState> {
        Some(GuiExtractIFeatureState {
            document: self.document?,
            generation: state.document_generation?,
            mode: self.mode,
            selected_features: self.features.iter().map(|node| node.name.clone()).collect(),
            size_parameters: self.size_parameters.clone(),
            position_geometry: self.position_geometry.clone(),
            save_enabled: self.save_enabled(),
            punch_warning_open: self.punch_warning.active,
            save_as_open: self.save_as.active,
        })
    }

    fn sync_owner_state(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let next = self.current_state(state);
        if next != self.last_synced {
            self.last_synced = next.clone();
            if let Some(snapshot) = next {
                actions.push(GuiShellAction::ExtractIFeature(
                    GuiExtractIFeatureAction::SyncState(Box::new(snapshot)),
                ));
            }
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        (area, icons): (
            crate::application::document_creation::workspaces::WorkspaceArea,
            &GuiRibbonIcons,
        ),
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.synchronize(state, actions);
        if self.document.is_none() {
            return;
        }
        self.consume_picks(state);
        let height = 640.0_f32.min((area.bottom - area.top) - 16.0).max(340.0);
        widget_abi::fit_viewport_properties(ui, DIALOG_TITLE, area, [430.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        let mut should_close = false;
        Self::dockable_window(ui, DIALOG_TITLE, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            let _ = draw_properties_header(
                ui,
                icons,
                DIALOG_TITLE,
                "##extract-ifeature-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            let body_height = (ui.content_region_avail()[1] - 42.0).max(160.0);
            ui.child_window("##extract-ifeature-body")
                .size([0., body_height])
                .border(false)
                .build(|| {
                    self.draw_mode_selector(ui);
                    ui.separator();
                    self.draw_selected_features_tree(ui);
                    self.draw_transfer_buttons(ui);
                    self.draw_size_parameters(ui);
                    self.draw_position_geometry(ui);
                    if self.mode == GuiExtractIFeatureMode::SheetMetalPunch {
                        ui.separator();
                        self.draw_punch_options(ui);
                    }
                });
            ui.separator();
            if self.draw_footer(ui) {
                should_close = true;
            }
            if let Some(SaveAsOutcome::Saved(path)) = self.save_as.draw(ui)
                && let (Some(document), Some(generation)) =
                    (self.document, state.document_generation)
            {
                actions.push(GuiShellAction::ExtractIFeature(
                    GuiExtractIFeatureAction::Save(Box::new(GuiExtractIFeatureSaveRequest {
                        document,
                        generation,
                        path,
                        mode: self.mode,
                        selected_features: self
                            .features
                            .iter()
                            .map(|node| node.name.clone())
                            .collect(),
                        size_parameters: self.size_parameters.clone(),
                        position_geometry: self.position_geometry.clone(),
                        punch_id: self.punch_id.clone(),
                        custom_depth: self.custom_depth.clone(),
                        simplified_representation: self.simplified_representation.clone(),
                    })),
                ));
                should_close = true;
            }
            self.punch_warning.draw(ui);
        });
        if !open || should_close {
            self.close(actions);
        } else {
            self.sync_owner_state(state, actions);
        }
    }

    fn draw_mode_selector(&mut self, ui: &Ui) {
        ui.text("iFeature Type");
        if ui.radio_button_bool(
            "Standard iFeature",
            self.mode == GuiExtractIFeatureMode::Standard,
        ) {
            self.mode = GuiExtractIFeatureMode::Standard;
        }
        if ui.radio_button_bool(
            "Sheet Metal Punch iFeature",
            self.mode == GuiExtractIFeatureMode::SheetMetalPunch,
        ) {
            let switched = self.mode != GuiExtractIFeatureMode::SheetMetalPunch;
            self.mode = GuiExtractIFeatureMode::SheetMetalPunch;
            if switched && let Some(reason) = self.punch_ineligible_reason() {
                self.punch_warning.request(reason);
            }
        }
    }

    fn draw_selected_features_tree(&mut self, ui: &Ui) {
        ui.text("Selected Features");
        ui.child_window("##extract-features-tree")
            .size([0., 80.])
            .border(true)
            .build(|| {
                if self.features.is_empty() {
                    ui.text_disabled("Select features in the browser or viewport");
                    return;
                }
                for node in &self.features {
                    ui.text(&node.name);
                    ui.indent_by(16.);
                    for param in &node.parameters {
                        let key = (node.feature_id, param.parameter_id);
                        let selected = self.selected_tree_param == Some(key);
                        let label = format!(
                            "{} ({})##tree-{}-{}",
                            param.name, param.value_display, node.feature_id.0, param.parameter_id
                        );
                        if ui.selectable_config(&label).selected(selected).build() {
                            self.selected_tree_param = Some(key);
                        }
                    }
                    ui.unindent_by(16.);
                }
            });
    }

    fn selected_tree_parameter(&self) -> Option<&GuiExtractFeatureParameter> {
        let (feature_id, param_id) = self.selected_tree_param?;
        self.features
            .iter()
            .find(|node| node.feature_id == feature_id)?
            .parameters
            .iter()
            .find(|param| param.parameter_id == param_id)
    }

    fn draw_transfer_buttons(&mut self, ui: &Ui) {
        let candidate = self.selected_tree_parameter().cloned();
        let can_add = candidate.as_ref().is_some_and(|param| {
            !self
                .size_parameters
                .iter()
                .any(|existing| existing.name == param.name)
        });
        let add_disabled = ui.begin_disabled(!can_add);
        if widget_abi::button(ui, ">>", [44., 24.])
            && let Some(param) = candidate
        {
            self.size_parameters.push(GuiExtractSizeParameter {
                name: param.name,
                value: param.value_display,
                limit: "None".to_owned(),
                prompt: param.default_prompt,
            });
        }
        drop(add_disabled);
        ui.same_line();
        let can_remove = self
            .selected_size_row
            .is_some_and(|idx| idx < self.size_parameters.len());
        let remove_disabled = ui.begin_disabled(!can_remove);
        if widget_abi::button(ui, "<<", [44., 24.])
            && let Some(idx) = self.selected_size_row
            && idx < self.size_parameters.len()
        {
            self.size_parameters.remove(idx);
            self.selected_size_row = None;
        }
        drop(remove_disabled);
    }

    fn draw_size_parameters(&mut self, ui: &Ui) {
        ui.text("Size Parameters");
        ui.child_window("##extract-size-params")
            .size([0., 70.])
            .border(true)
            .build(|| {
                ui.text_disabled("Name       Value      Limit      Prompt");
                ui.separator();
                if self.size_parameters.is_empty() {
                    ui.text_disabled("(none)");
                    return;
                }
                for (index, row) in self.size_parameters.iter().enumerate() {
                    let selected = self.selected_size_row == Some(index);
                    let label = format!(
                        "{}  |  {}  |  {}  |  {}##size-row-{index}",
                        row.name, row.value, row.limit, row.prompt
                    );
                    if ui.selectable_config(&label).selected(selected).build() {
                        self.selected_size_row = Some(index);
                    }
                }
            });
    }

    fn draw_position_geometry(&self, ui: &Ui) {
        ui.text("Position Geometry");
        ui.child_window("##extract-position-geom")
            .size([0., 54.])
            .border(true)
            .build(|| {
                ui.text_disabled("Name               Prompt");
                ui.separator();
                if self.position_geometry.is_empty() {
                    ui.text_disabled("(none)");
                    return;
                }
                for row in &self.position_geometry {
                    ui.text(format!("{}  |  {}", row.name, row.prompt));
                }
            });
    }

    fn draw_punch_options(&mut self, ui: &Ui) {
        ui.text("Manufacturing");
        ui.set_next_item_width(180.);
        ui.input_text("Punch ID", &mut self.punch_id).build();
        ui.set_next_item_width(180.);
        ui.input_text("Custom Depth", &mut self.custom_depth)
            .build();
        ui.text("Simplified Representation");
        ui.set_next_item_width(180.);
        ui.input_text("##simplified-rep", &mut self.simplified_representation)
            .build();
    }

    fn draw_footer(&mut self, ui: &Ui) -> bool {
        let save_enabled = self.save_enabled();
        let disabled = ui.begin_disabled(!save_enabled);
        if crate::theme::primary_button(ui, "Save", [84., 28.]) && save_enabled {
            self.save_as.request();
        }
        drop(disabled);
        ui.same_line();
        crate::theme::secondary_button(ui, "Cancel", [84., 28.])
    }
}
