// SPDX-License-Identifier: GPL-2.0-only
//! Full v1.1 Properties panel for Part Modify Hole (simple, clearance, tapped, taper tapped, seats, drill points, presets).
mod catalog;
mod controls;
mod diagram;
pub mod types;

use crate::declarative::view_models::feature::{
    HoleFastenerSpec, HoleKind, HoleTerminationSurface, HoleThreadSpec,
};
use crate::feature_properties::SessionPresets;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use catalog::{clearance_dimensions, validate_fields};
use imgui::Ui;
use oblikovati_foundation::DatumFeatureId as FeatureId;
pub use types::{
    GuiHoleAction, GuiHoleEditSeed, GuiHolePick, GuiHolePreview, GuiHolePreviewState,
    GuiHoleRequest, GuiHoleSeatKind, GuiHoleTermination,
};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct HolePresetFields {
    pub(super) kind: HoleKind,
    pub(super) seat: GuiHoleSeatKind,
    pub(super) diameter: String,
    pub(super) depth: String,
    pub(super) seat_diameter: String,
    pub(super) seat_depth: String,
    pub(super) seat_angle: String,
    pub(super) termination: GuiHoleTermination,
    pub(super) drill_point_angled: bool,
    pub(super) drill_point_angle: String,
    pub(super) direction_flipped: bool,
    pub(super) extend_start: bool,
    pub(super) fastener: Option<HoleFastenerSpec>,
    pub(super) thread: Option<HoleThreadSpec>,
}

impl Default for HolePresetFields {
    fn default() -> Self {
        Self {
            kind: HoleKind::Simple,
            seat: GuiHoleSeatKind::None,
            diameter: "4 mm".into(),
            depth: "8 mm".into(),
            seat_diameter: "6 mm".into(),
            seat_depth: "2 mm".into(),
            seat_angle: "90 deg".into(),
            termination: GuiHoleTermination::ThroughAll,
            drill_point_angled: false,
            drill_point_angle: "118 deg".into(),
            direction_flipped: false,
            extend_start: true,
            fastener: None,
            thread: None,
        }
    }
}

pub(crate) struct HoleDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    editing: Option<FeatureId>,
    body: Option<Vec<u8>>,
    pub(super) face: Option<Vec<u8>>,
    position: Option<[f64; 3]>,
    pub(super) kind: HoleKind,
    pub(super) seat: GuiHoleSeatKind,
    pub(super) diameter: String,
    pub(super) depth: String,
    pub(super) seat_diameter: String,
    pub(super) seat_depth: String,
    pub(super) seat_angle: String,
    pub(super) termination: GuiHoleTermination,
    pub(super) termination_surface: Option<HoleTerminationSurface>,
    pub(super) drill_point_angled: bool,
    pub(super) drill_point_angle: String,
    pub(super) direction_flipped: bool,
    pub(super) extend_start: bool,
    pub(super) fastener: Option<HoleFastenerSpec>,
    pub(super) thread: Option<HoleThreadSpec>,
    preview_hidden: bool,
    pub(super) input_geometry_open: bool,
    presets: SessionPresets<HolePresetFields>,
    attempted: Option<GuiHoleRequest>,
    pub(super) submitted: Option<GuiHoleRequest>,
    pub(super) reopen_after_commit: bool,
    consumed_pick: Option<GuiHolePick>,
}

impl Default for HoleDialog {
    fn default() -> Self {
        let mut presets = SessionPresets::default();
        presets.shown = true;
        let f = HolePresetFields::default();
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            body: None,
            face: None,
            position: None,
            kind: f.kind,
            seat: f.seat,
            diameter: f.diameter,
            depth: f.depth,
            seat_diameter: f.seat_diameter,
            seat_depth: f.seat_depth,
            seat_angle: f.seat_angle,
            termination: f.termination,
            termination_surface: None,
            drill_point_angled: f.drill_point_angled,
            drill_point_angle: f.drill_point_angle,
            direction_flipped: f.direction_flipped,
            extend_start: f.extend_start,
            fastener: f.fastener,
            thread: f.thread,
            preview_hidden: false,
            input_geometry_open: true,
            presets,
            attempted: None,
            submitted: None,
            reopen_after_commit: false,
            consumed_pick: None,
        }
    }
}

impl crate::dockable_window::DockableWindow for HoleDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(HoleDialog, "Hole");

impl HoleDialog {
    fn reset_defaults(&mut self) {
        self.termination_surface = None;
        self.apply_preset(HolePresetFields::default());
    }

    pub(super) fn apply_clearance_dimensions(&mut self, spec: &HoleFastenerSpec) {
        let (bore, sd, sdepth) = clearance_dimensions(&spec.size, spec.fit);
        self.diameter = bore.into();
        self.seat_diameter = sd.into();
        self.seat_depth = sdepth.into();
    }

    fn current_preset(&self) -> HolePresetFields {
        HolePresetFields {
            kind: self.kind,
            seat: self.seat,
            diameter: self.diameter.clone(),
            depth: self.depth.clone(),
            seat_diameter: self.seat_diameter.clone(),
            seat_depth: self.seat_depth.clone(),
            seat_angle: self.seat_angle.clone(),
            termination: self.termination,
            drill_point_angled: self.drill_point_angled,
            drill_point_angle: self.drill_point_angle.clone(),
            direction_flipped: self.direction_flipped,
            extend_start: self.extend_start,
            fastener: self.fastener.clone(),
            thread: self.thread.clone(),
        }
    }

    fn apply_preset(&mut self, preset: HolePresetFields) {
        self.kind = preset.kind;
        self.seat = preset.seat;
        self.diameter = preset.diameter;
        self.depth = preset.depth;
        self.seat_diameter = preset.seat_diameter;
        self.seat_depth = preset.seat_depth;
        self.seat_angle = preset.seat_angle;
        self.termination = preset.termination;
        self.drill_point_angled = preset.drill_point_angled;
        self.drill_point_angle = preset.drill_point_angle;
        self.direction_flipped = preset.direction_flipped;
        self.extend_start = preset.extend_start;
        self.fastener = preset.fastener;
        self.thread = preset.thread;
    }

    pub(crate) fn sync_before_docking(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document.is_some()
            && (self.document != state.document
                || !state.fillet_available
                || state.authoring != GuiAuthoringContext::Part)
        {
            self.close(actions);
            return;
        }
        if let Some(submitted) = &self.submitted
            && state
                .fillet_selection
                .as_ref()
                .is_none_or(|(generation, _)| *generation != submitted.generation)
        {
            self.presets.record_accepted(self.current_preset());
            if self.reopen_after_commit {
                self.reopen_after_commit = false;
                self.open(state, None);
            } else {
                self.close(actions);
            }
        }
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiHoleRequest> {
        let document = self.document?;
        let (generation, _) = state.fillet_selection.as_ref()?;
        Some(GuiHoleRequest {
            document,
            generation: *generation,
            feature: self.editing,
            body: self.body.clone(),
            face: self.face.clone(),
            position: self.position,
            kind: self.kind,
            seat: self.seat,
            diameter: self.diameter.clone(),
            depth: self.depth.clone(),
            seat_diameter: self.seat_diameter.clone(),
            seat_depth: self.seat_depth.clone(),
            seat_angle: self.seat_angle.clone(),
            termination: self.termination,
            termination_surface: self.termination_surface.clone(),
            drill_point_angled: self.drill_point_angled,
            drill_point_angle: self.drill_point_angle.clone(),
            direction_flipped: self.direction_flipped,
            extend_start: self.extend_start,
            fastener: self.fastener.clone(),
            thread: self.thread.clone(),
            preview_hidden: self.preview_hidden,
        })
    }

    fn draw_body(&mut self, ui: &Ui, state: &GuiCommandState) -> bool {
        let mut enter_commit = false;
        let local_error = validate_fields(self);
        self.draw_input_geometry(ui);
        self.draw_type_and_seat(ui, local_error.is_some());
        if let Some(error) = local_error {
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {error}"));
        } else if let Some(preview) = &state.hole_preview
            && let GuiHolePreview::Failed(msg) | GuiHolePreview::UnchangedCut(msg) = &preview.result
        {
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
        if self.kind == HoleKind::Clearance {
            self.draw_clearance_controls(ui);
        } else if matches!(self.kind, HoleKind::Tapped | HoleKind::TaperTapped) {
            self.draw_thread_controls(ui);
        }
        self.draw_behavior(ui);
        diagram::draw_hole_diagram(
            ui,
            &diagram::HoleDiagramSpec {
                seat: self.seat,
                termination: self.termination,
                drill_point_angled: self.drill_point_angled,
                diameter: &self.diameter,
                depth: &self.depth,
                seat_diameter: &self.seat_diameter,
                seat_depth: &self.seat_depth,
                seat_angle: &self.seat_angle,
                drill_point_angle: &self.drill_point_angle,
                invalid: local_error.is_some(),
            },
        );
        enter_commit |= self.draw_dimensions(ui, local_error);
        enter_commit
    }

    fn refresh_preview(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let candidate = self.request(state);
        crate::feature_properties::part_dialog::refresh_part_preview(
            &mut self.attempted,
            candidate,
            state,
            actions,
            |req| GuiShellAction::Hole(GuiHoleAction::Preview(Box::new(req))),
            || GuiShellAction::Hole(GuiHoleAction::Clear),
        );
    }
}

crate::feature_properties::part_dialog_macros::impl_fastener_dialog_wiring! {
    dialog: HoleDialog,
    preset: HolePresetFields,
    shell_variant: Hole,
    action: GuiHoleAction,
    pick_field: hole_pick,
    title: "Hole",
    id: "hole",
    size: (280.0, 620.0, 320.0)
}

crate::feature_properties::part_dialog_macros::impl_part_open!(HoleDialog, |this, state, edit| {
    this.reopen_after_commit = false;
    this.preview_hidden = false;
    this.consumed_pick = state.hole_pick.clone();
    if let Some(id) = edit
        && let Some(seed) = state
            .browser
            .as_ref()
            .and_then(|browser| browser.hole_edits.get(&id))
    {
        this.presets.clear_selection();
        this.body = Some(seed.body.clone());
        this.face = Some(seed.face.clone());
        this.position = seed.position;
        this.kind = seed.kind;
        this.seat = seed.seat;
        this.diameter = seed.diameter.clone();
        this.depth = seed.depth.clone();
        this.seat_diameter = seed.seat_diameter.clone();
        this.seat_depth = seed.seat_depth.clone();
        this.seat_angle = seed.seat_angle.clone();
        this.termination = seed.termination;
        this.termination_surface = seed.termination_surface.clone();
        this.drill_point_angled = seed.drill_point_angled;
        this.drill_point_angle = seed.drill_point_angle.clone();
        this.direction_flipped = seed.direction_flipped;
        this.extend_start = seed.extend_start;
        this.fastener = seed.fastener.clone();
        this.thread = seed.thread.clone();
        this.input_geometry_open = false;
        return;
    }
    this.body = None;
    this.face = state.selected_model_face.clone();
    this.position = None;
    this.input_geometry_open = true;
    if let Some(saved) = this.presets.initial_fields() {
        this.apply_preset(saved);
    } else {
        this.reset_defaults();
    }
});
