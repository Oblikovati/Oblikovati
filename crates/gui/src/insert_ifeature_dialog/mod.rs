// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Insert iFeature placement wizard and Open file picker (#3918).
mod catalog;
mod modals;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use modals::{InsertOpenModal, LoadedIFeature, OpenOutcome, PlacementErrorModal};
pub use types::{
    GuiInsertIFeatureAction, GuiInsertIFeatureCompletionMode, GuiInsertIFeatureError,
    GuiInsertIFeatureErrorKind, GuiInsertIFeatureFacePick, GuiInsertIFeaturePlacementRequest,
    GuiInsertIFeaturePositionRow, GuiInsertIFeatureSizeRow, GuiInsertIFeatureState,
    GuiInsertIFeatureStep,
};

const DIALOG_TITLE: &str = "Insert iFeature";
const INDICATOR_GREEN: [f32; 4] = [0.13, 0.77, 0.37, 1.0];
const INDICATOR_PENDING: [f32; 4] = [0.85, 0.65, 0.20, 1.0];

#[derive(Default)]
pub(crate) struct InsertIFeatureDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    step: GuiInsertIFeatureStep,
    loaded: Option<LoadedIFeature>,
    face_key: Option<Vec<u8>>,
    face_label: Option<String>,
    size_parameters: Vec<GuiInsertIFeatureSizeRow>,
    completion_mode: GuiInsertIFeatureCompletionMode,
    presets_shown: bool,
    consumed_pick_seq: u64,
    consumed_error_seq: u64,
    last_synced: Option<GuiInsertIFeatureState>,
    last_preview: Option<GuiInsertIFeaturePlacementRequest>,
    picker: InsertOpenModal,
    error_modal: PlacementErrorModal,
}

impl DockableWindow for InsertIFeatureDialog {}

impl InsertIFeatureDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(DIALOG_TITLE, &self.dock)
    }

    pub(crate) fn is_opening(&self) -> bool {
        self.picker.is_opening() || self.error_modal.is_opening()
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let Some(document) = state.document else {
            return;
        };
        let initial_dir = catalog::resolve_initial_catalog_dir(state, document);
        self.document = Some(document);
        self.step = GuiInsertIFeatureStep::SelectFile;
        self.loaded = None;
        self.face_key = None;
        self.face_label = None;
        self.size_parameters.clear();
        self.completion_mode = GuiInsertIFeatureCompletionMode::DoNotActivateSketchEdit;
        self.last_synced = None;
        self.last_preview = None;
        self.dock.set_open(false);
        self.error_modal.close();
        self.picker.open_in(initial_dir.as_deref());
        self.consumed_pick_seq = state
            .insert_ifeature_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);
        self.consumed_error_seq = state
            .insert_ifeature_error
            .as_ref()
            .map_or(0, |err| err.sequence);
        actions.push(GuiShellAction::InsertIFeature(
            GuiInsertIFeatureAction::Open,
        ));
    }

    pub(crate) fn open_catalog(
        &mut self,
        state: &GuiCommandState,
        name: &str,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(document) = state.document else {
            return;
        };
        let Some(loaded) = catalog::load_catalog_ifeature(name) else {
            return;
        };
        self.document = Some(document);
        self.size_parameters = loaded.size_parameters.clone();
        self.loaded = Some(loaded);
        self.step = GuiInsertIFeatureStep::Position;
        self.face_key = None;
        self.face_label = None;
        self.completion_mode = GuiInsertIFeatureCompletionMode::DoNotActivateSketchEdit;
        self.last_synced = None;
        self.last_preview = None;
        self.picker.close();
        self.error_modal.close();
        self.dock.set_open(true);
        self.consumed_pick_seq = state
            .insert_ifeature_pick
            .as_ref()
            .map_or(0, |p| p.sequence);
        self.consumed_error_seq = state
            .insert_ifeature_error
            .as_ref()
            .map_or(0, |e| e.sequence);
        actions.push(GuiShellAction::InsertIFeature(
            GuiInsertIFeatureAction::OpenCatalog(name.to_owned()),
        ));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::InsertIFeature(
                GuiInsertIFeatureAction::Clear,
            ));
        }
        self.step = GuiInsertIFeatureStep::SelectFile;
        self.loaded = None;
        self.face_key = None;
        self.face_label = None;
        self.size_parameters.clear();
        self.last_synced = None;
        self.last_preview = None;
        self.picker.close();
        self.error_modal.close();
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

    fn consume_owner_events(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if let Some(pick) = &state.insert_ifeature_pick
            && pick.sequence > self.consumed_pick_seq
        {
            self.consumed_pick_seq = pick.sequence;
            if self.loaded.is_some() {
                self.face_key = Some(pick.face_key.clone());
                self.face_label = Some(pick.face_label.clone());
                self.emit_preview_if_ready(state, actions);
            }
        }
        if let Some(err) = &state.insert_ifeature_error
            && err.sequence > self.consumed_error_seq
        {
            self.consumed_error_seq = err.sequence;
            self.error_modal.request(
                err.headline.clone(),
                err.cause.clone(),
                err.kind.dismiss_label(),
            );
        }
    }

    fn placement_request(
        &self,
        state: &GuiCommandState,
    ) -> Option<GuiInsertIFeaturePlacementRequest> {
        Some(GuiInsertIFeaturePlacementRequest {
            document: self.document?,
            generation: state.document_generation?,
            package_path: self.loaded.as_ref()?.path.clone(),
            face_key: self.face_key.clone()?,
            size_parameters: self.size_parameters.clone(),
            completion_mode: self.completion_mode,
        })
    }

    fn emit_preview_if_ready(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(request) = self.placement_request(state) else {
            return;
        };
        if self.last_preview.as_ref() != Some(&request) {
            self.last_preview = Some(request.clone());
            actions.push(GuiShellAction::InsertIFeature(
                GuiInsertIFeatureAction::PreviewPlacement(Box::new(request)),
            ));
        }
    }

    fn current_state(&self, state: &GuiCommandState) -> Option<GuiInsertIFeatureState> {
        let selected_file = self
            .loaded
            .as_ref()
            .map(|item| item.path.clone())
            .or_else(|| self.picker.preview.as_ref().map(|item| item.path.clone()));
        let selected_filename = self
            .loaded
            .as_ref()
            .map(|item| item.filename.clone())
            .or_else(|| self.picker.selected_filename());
        let preview_visible = self.picker.preview.is_some() || self.loaded.is_some();
        let sketch_plane_ready = self.face_key.is_some();
        Some(GuiInsertIFeatureState {
            document: self.document?,
            generation: state.document_generation?,
            step: self.step,
            open_dialog_open: self.picker.active,
            selected_file,
            selected_filename,
            preview_visible,
            sketch_plane_ready,
            placement_preview_active: sketch_plane_ready && self.last_preview.is_some(),
            size_parameters: self.size_parameters.clone(),
            completion_mode: self.completion_mode,
            error_open: self.error_modal.active,
            error_message: self
                .error_modal
                .active
                .then(|| self.error_modal.headline.clone()),
        })
    }

    fn sync_owner_state(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let next = self.current_state(state);
        if next != self.last_synced {
            self.last_synced = next.clone();
            if let Some(snapshot) = next {
                actions.push(GuiShellAction::InsertIFeature(
                    GuiInsertIFeatureAction::SyncState(Box::new(snapshot)),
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
        self.consume_owner_events(state, actions);
        if self.picker.active {
            match self.picker.draw(ui) {
                OpenOutcome::Opened(loaded) => {
                    self.size_parameters = loaded.size_parameters.clone();
                    self.loaded = Some(loaded);
                    self.step = GuiInsertIFeatureStep::Position;
                    self.dock.set_open(true);
                }
                OpenOutcome::Cancelled => {
                    self.close(actions);
                    return;
                }
                OpenOutcome::Pending => {}
            }
            self.sync_owner_state(state, actions);
            return;
        }
        if !self.dock.is_open() {
            return;
        }
        let height = 520.0_f32.min((area.bottom - area.top) - 16.0).max(320.0);
        widget_abi::fit_viewport_properties(ui, DIALOG_TITLE, area, [430.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        let mut should_close = false;
        let mut size_changed = false;
        let mut refresh_clicked = false;
        let mut finish_clicked = false;
        Self::dockable_window(ui, DIALOG_TITLE, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            let _ = draw_properties_header(
                ui,
                icons,
                DIALOG_TITLE,
                "##insert-ifeature-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            self.draw_step_strip(ui);
            ui.separator();
            let body_height = (ui.content_region_avail()[1] - 42.0).max(160.0);
            ui.child_window("##insert-ifeature-body")
                .size([0., body_height])
                .border(false)
                .build(|| match self.step {
                    GuiInsertIFeatureStep::SelectFile | GuiInsertIFeatureStep::Position => {
                        self.draw_position_page(ui);
                    }
                    GuiInsertIFeatureStep::Size => {
                        let (changed, refreshed) = self.draw_size_page(ui);
                        size_changed = changed;
                        refresh_clicked = refreshed;
                    }
                    GuiInsertIFeatureStep::PrecisePos => {
                        self.draw_precise_pos_page(ui);
                    }
                });
            ui.separator();
            let (cancelled, finished) = self.draw_footer(ui);
            should_close = cancelled;
            finish_clicked = finished;
            if self.error_modal.draw(ui) {
                actions.push(GuiShellAction::InsertIFeature(
                    GuiInsertIFeatureAction::DismissError,
                ));
            }
        });
        if size_changed {
            self.emit_preview_if_ready(state, actions);
        }
        if refresh_clicked && let Some(request) = self.placement_request(state) {
            actions.push(GuiShellAction::InsertIFeature(
                GuiInsertIFeatureAction::Refresh(Box::new(request)),
            ));
        }
        if finish_clicked && let Some(request) = self.placement_request(state) {
            actions.push(GuiShellAction::InsertIFeature(
                GuiInsertIFeatureAction::Finish(Box::new(request)),
            ));
        }
        if !open || should_close {
            self.close(actions);
        } else {
            self.sync_owner_state(state, actions);
        }
    }

    fn draw_step_strip(&self, ui: &Ui) {
        let steps = [
            (GuiInsertIFeatureStep::Position, "Position"),
            (GuiInsertIFeatureStep::Size, "Size"),
            (GuiInsertIFeatureStep::PrecisePos, "Precise Pos."),
        ];
        for (idx, (step, label)) in steps.into_iter().enumerate() {
            if idx > 0 {
                ui.same_line();
                ui.text_disabled(">");
                ui.same_line();
            }
            if self.step == step {
                ui.text(label);
            } else {
                ui.text_disabled(label);
            }
        }
    }

    fn draw_position_page(&self, ui: &Ui) {
        if let Some(loaded) = &self.loaded {
            ui.text_disabled(format!("iFeature: {}", loaded.filename));
        }
        ui.dummy([0., 4.]);
        ui.text("Position");
        ui.text_disabled("Select a planar face or work plane in the viewport.");
        ui.dummy([0., 6.]);
        let ready = self.face_key.is_some();
        let color = if ready {
            INDICATOR_GREEN
        } else {
            INDICATOR_PENDING
        };
        let pos = ui.cursor_screen_pos();
        ui.get_window_draw_list()
            .add_circle([pos[0] + 7., pos[1] + 8.], 5.5, color)
            .filled(true)
            .build();
        ui.dummy([18., 16.]);
        ui.same_line();
        if let Some(label) = &self.face_label {
            ui.text(format!("Sketch Plane: {label}"));
        } else {
            ui.text("Sketch Plane: Pick Sketch Plane");
        }
    }

    fn draw_size_page(&mut self, ui: &Ui) -> (bool, bool) {
        ui.text("Size");
        ui.text_disabled("Review or edit size parameters for this iFeature.");
        ui.dummy([0., 4.]);
        let mut changed = false;
        for (idx, row) in self.size_parameters.iter_mut().enumerate() {
            ui.align_text_to_frame_padding();
            ui.text(&row.name);
            ui.same_line_with_pos(150.);
            ui.set_next_item_width(150.);
            let id = format!("##ifeature-size-{idx}");
            if ui.input_text(&id, &mut row.value).build() {
                changed = true;
            }
            ui.same_line();
            ui.text_disabled(&row.limit);
        }
        ui.dummy([0., 8.]);
        let refreshed = crate::theme::secondary_button(ui, "Refresh", [84., 28.]);
        (changed, refreshed)
    }

    fn draw_precise_pos_page(&mut self, ui: &Ui) {
        ui.text("Precise Pos.");
        ui.text_disabled("Choose whether to edit the placement sketch after Finish.");
        ui.dummy([0., 8.]);
        if ui.radio_button_bool(
            "Activate Sketch Edit Immediately",
            self.completion_mode == GuiInsertIFeatureCompletionMode::ActivateSketchEdit,
        ) {
            self.completion_mode = GuiInsertIFeatureCompletionMode::ActivateSketchEdit;
        }
        if ui.radio_button_bool(
            "Do not Activate Sketch Edit",
            self.completion_mode == GuiInsertIFeatureCompletionMode::DoNotActivateSketchEdit,
        ) {
            self.completion_mode = GuiInsertIFeatureCompletionMode::DoNotActivateSketchEdit;
        }
    }

    fn draw_footer(&mut self, ui: &Ui) -> (bool, bool) {
        let can_back = matches!(
            self.step,
            GuiInsertIFeatureStep::Size | GuiInsertIFeatureStep::PrecisePos
        );
        let back_disabled = ui.begin_disabled(!can_back);
        if crate::theme::secondary_button(ui, "Back", [76., 28.]) && can_back {
            self.step = match self.step {
                GuiInsertIFeatureStep::Size => GuiInsertIFeatureStep::Position,
                GuiInsertIFeatureStep::PrecisePos => GuiInsertIFeatureStep::Size,
                other => other,
            };
        }
        drop(back_disabled);
        ui.same_line();
        let mut finished = false;
        if self.step == GuiInsertIFeatureStep::PrecisePos {
            let can_finish = self.face_key.is_some();
            let finish_disabled = ui.begin_disabled(!can_finish);
            if crate::theme::primary_button(ui, "Finish", [80., 28.]) && can_finish {
                finished = true;
            }
            drop(finish_disabled);
        } else {
            let can_next = match self.step {
                GuiInsertIFeatureStep::Position => self.face_key.is_some(),
                GuiInsertIFeatureStep::Size => true,
                _ => false,
            };
            let next_disabled = ui.begin_disabled(!can_next);
            if crate::theme::primary_button(ui, "Next", [80., 28.]) && can_next {
                self.step = match self.step {
                    GuiInsertIFeatureStep::Position => GuiInsertIFeatureStep::Size,
                    GuiInsertIFeatureStep::Size => GuiInsertIFeatureStep::PrecisePos,
                    other => other,
                };
            }
            drop(next_disabled);
        }
        ui.same_line();
        let cancelled = crate::theme::secondary_button(ui, "Cancel", [80., 28.]);
        (cancelled, finished)
    }
}
