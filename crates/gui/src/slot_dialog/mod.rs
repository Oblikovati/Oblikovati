// SPDX-License-Identifier: GPL-2.0-only
//! Full v1.1 Properties panel for Part Modify Slot (rounded/rectangular, seats, clearance, end mill, center marks).
mod catalog;
mod controls;
mod diagram;
pub mod types;

use crate::declarative::view_models::feature::{
    HoleFastenerSpec, HoleKind, HoleTerminationSurface, SlotCenterMarks, SlotShape,
};
use crate::feature_properties::SessionPresets;
use crate::{GuiCommandState, GuiHoleSeatKind, GuiHoleTermination};
use catalog::{clearance_dimensions, validate_fields};
use imgui::Ui;
use oblikovati_foundation::DatumFeatureId as FeatureId;
pub use types::{
    GuiSlotAction, GuiSlotEditSeed, GuiSlotPick, GuiSlotPreview, GuiSlotPreviewState,
    GuiSlotRequest,
};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct SlotPresetFields {
    pub(super) shape: SlotShape,
    pub(super) kind: HoleKind,
    pub(super) seat: GuiHoleSeatKind,
    pub(super) length: String,
    pub(super) width: String,
    pub(super) rotation: String,
    pub(super) depth: String,
    pub(super) seat_width: String,
    pub(super) seat_depth: String,
    pub(super) seat_angle: String,
    pub(super) termination: GuiHoleTermination,
    pub(super) end_mill_pointed: bool,
    pub(super) end_mill_angle: String,
    pub(super) center_marks: SlotCenterMarks,
    pub(super) direction_flipped: bool,
    pub(super) extend_start: bool,
    pub(super) imate: bool,
    pub(super) fastener: Option<HoleFastenerSpec>,
}

impl Default for SlotPresetFields {
    fn default() -> Self {
        Self {
            shape: SlotShape::Rounded,
            kind: HoleKind::Simple,
            seat: GuiHoleSeatKind::None,
            length: "4 mm".into(),
            width: "2 mm".into(),
            rotation: "0 deg".into(),
            depth: "8 mm".into(),
            seat_width: "4 mm".into(),
            seat_depth: "2 mm".into(),
            seat_angle: "90 deg".into(),
            termination: GuiHoleTermination::ThroughAll,
            end_mill_pointed: false,
            end_mill_angle: "90 deg".into(),
            center_marks: SlotCenterMarks::None,
            direction_flipped: false,
            extend_start: false,
            imate: false,
            fastener: None,
        }
    }
}

pub(crate) struct SlotDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    editing: Option<FeatureId>,
    body: Option<Vec<u8>>,
    pub(super) face: Option<Vec<u8>>,
    position: Option<[f64; 3]>,
    pub(super) shape: SlotShape,
    pub(super) kind: HoleKind,
    pub(super) seat: GuiHoleSeatKind,
    pub(super) length: String,
    pub(super) width: String,
    pub(super) rotation: String,
    pub(super) depth: String,
    pub(super) seat_width: String,
    pub(super) seat_depth: String,
    pub(super) seat_angle: String,
    pub(super) termination: GuiHoleTermination,
    pub(super) termination_surface: Option<HoleTerminationSurface>,
    pub(super) end_mill_pointed: bool,
    pub(super) end_mill_angle: String,
    pub(super) center_marks: SlotCenterMarks,
    pub(super) direction_flipped: bool,
    pub(super) extend_start: bool,
    pub(super) imate: bool,
    pub(super) fastener: Option<HoleFastenerSpec>,
    preview_hidden: bool,
    pub(super) input_geometry_open: bool,
    presets: SessionPresets<SlotPresetFields>,
    attempted: Option<GuiSlotRequest>,
    pub(super) submitted: Option<GuiSlotRequest>,
    pub(super) reopen_after_commit: bool,
    consumed_pick: Option<GuiSlotPick>,
}

impl Default for SlotDialog {
    fn default() -> Self {
        let mut presets = SessionPresets::default();
        presets.shown = true;
        let f = SlotPresetFields::default();
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            body: None,
            face: None,
            position: None,
            shape: f.shape,
            kind: f.kind,
            seat: f.seat,
            length: f.length,
            width: f.width,
            rotation: f.rotation,
            depth: f.depth,
            seat_width: f.seat_width,
            seat_depth: f.seat_depth,
            seat_angle: f.seat_angle,
            termination: f.termination,
            termination_surface: None,
            end_mill_pointed: f.end_mill_pointed,
            end_mill_angle: f.end_mill_angle,
            center_marks: f.center_marks,
            direction_flipped: f.direction_flipped,
            extend_start: f.extend_start,
            imate: f.imate,
            fastener: f.fastener,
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

impl crate::dockable_window::DockableWindow for SlotDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(SlotDialog, "Slot");

impl SlotDialog {
    fn reset_defaults(&mut self) {
        self.termination_surface = None;
        self.apply_preset(SlotPresetFields::default());
    }

    pub(super) fn apply_clearance_dimensions(&mut self, spec: &HoleFastenerSpec) {
        let (width, sw, sd) = clearance_dimensions(&spec.size, spec.fit);
        self.width = width.into();
        self.seat_width = sw.into();
        self.seat_depth = sd.into();
    }

    fn current_preset(&self) -> SlotPresetFields {
        SlotPresetFields {
            shape: self.shape,
            kind: self.kind,
            seat: self.seat,
            length: self.length.clone(),
            width: self.width.clone(),
            rotation: self.rotation.clone(),
            depth: self.depth.clone(),
            seat_width: self.seat_width.clone(),
            seat_depth: self.seat_depth.clone(),
            seat_angle: self.seat_angle.clone(),
            termination: self.termination,
            end_mill_pointed: self.end_mill_pointed,
            end_mill_angle: self.end_mill_angle.clone(),
            center_marks: self.center_marks,
            direction_flipped: self.direction_flipped,
            extend_start: self.extend_start,
            imate: self.imate,
            fastener: self.fastener.clone(),
        }
    }

    fn apply_preset(&mut self, preset: SlotPresetFields) {
        self.shape = preset.shape;
        self.kind = preset.kind;
        self.seat = preset.seat;
        self.length = preset.length;
        self.width = preset.width;
        self.rotation = preset.rotation;
        self.depth = preset.depth;
        self.seat_width = preset.seat_width;
        self.seat_depth = preset.seat_depth;
        self.seat_angle = preset.seat_angle;
        self.termination = preset.termination;
        self.end_mill_pointed = preset.end_mill_pointed;
        self.end_mill_angle = preset.end_mill_angle;
        self.center_marks = preset.center_marks;
        self.direction_flipped = preset.direction_flipped;
        self.extend_start = preset.extend_start;
        self.imate = preset.imate;
        self.fastener = preset.fastener;
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiSlotRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        Some(GuiSlotRequest {
            document,
            generation,
            feature: self.editing,
            body: self.body.clone(),
            face: self.face.clone(),
            position: self.position,
            shape: self.shape,
            kind: self.kind,
            seat: self.seat,
            length: self.length.clone(),
            width: self.width.clone(),
            rotation: self.rotation.clone(),
            depth: self.depth.clone(),
            seat_width: self.seat_width.clone(),
            seat_depth: self.seat_depth.clone(),
            seat_angle: self.seat_angle.clone(),
            termination: self.termination,
            termination_surface: self.termination_surface.clone(),
            end_mill_pointed: self.end_mill_pointed,
            end_mill_angle: self.end_mill_angle.clone(),
            center_marks: self.center_marks,
            direction_flipped: self.direction_flipped,
            extend_start: self.extend_start,
            imate: self.imate,
            fastener: self.fastener.clone(),
            preview_hidden: self.preview_hidden,
        })
    }

    fn draw_body(&mut self, ui: &Ui, state: &GuiCommandState) -> bool {
        let mut enter_commit = false;
        let local_error = validate_fields(self);
        self.draw_input_geometry(ui);
        if let Some(error) = local_error {
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {error}"));
        } else if let Some(preview) = &state.slot_preview
            && let GuiSlotPreview::Failed(msg) | GuiSlotPreview::UnchangedCut(msg) = &preview.result
        {
            ui.text_colored([0.92, 0.34, 0.34, 1.0], format!("! {msg}"));
        }
        self.draw_shape_type_and_seat(ui, local_error.is_some());
        if self.kind == HoleKind::Clearance {
            self.draw_clearance_controls(ui);
        }
        self.draw_behavior(ui);
        diagram::draw_slot_diagram(
            ui,
            &diagram::SlotDiagramSpec {
                shape: self.shape,
                seat: self.seat,
                termination: self.termination,
                end_mill_pointed: self.end_mill_pointed,
                length: &self.length,
                width: &self.width,
                depth: &self.depth,
                seat_width: &self.seat_width,
                seat_depth: &self.seat_depth,
                seat_angle: &self.seat_angle,
                end_mill_angle: &self.end_mill_angle,
                invalid: local_error.is_some(),
            },
        );
        enter_commit |= self.draw_dimensions(ui, local_error);
        enter_commit
    }
}

crate::feature_properties::part_dialog_macros::impl_part_dialog_sync_and_preview! {
    SlotDialog,
    shell_variant: Slot,
    action: GuiSlotAction,
    reopen_with_actions: |this: &mut SlotDialog, state, _actions| this.open(state, None)
}

crate::feature_properties::part_dialog_macros::impl_fastener_dialog_wiring! {
    dialog: SlotDialog,
    preset: SlotPresetFields,
    shell_variant: Slot,
    action: GuiSlotAction,
    pick_field: slot_pick,
    title: "Slot",
    id: "slot",
    size: (280.0, 660.0, 340.0)
}

crate::feature_properties::part_dialog_macros::impl_part_open!(SlotDialog, |this, state, edit| {
    this.reopen_after_commit = false;
    this.preview_hidden = false;
    this.consumed_pick = state.slot_pick.clone();
    if let Some(id) = edit
        && let Some(seed) = state
            .browser
            .as_ref()
            .and_then(|browser| browser.slot_edits.get(&id))
    {
        this.presets.clear_selection();
        this.body = Some(seed.body.clone());
        this.face = Some(seed.face.clone());
        this.position = seed.position;
        this.shape = seed.shape;
        this.kind = seed.kind;
        this.seat = seed.seat;
        this.length = seed.length.clone();
        this.width = seed.width.clone();
        this.rotation = seed.rotation.clone();
        this.depth = seed.depth.clone();
        this.seat_width = seed.seat_width.clone();
        this.seat_depth = seed.seat_depth.clone();
        this.seat_angle = seed.seat_angle.clone();
        this.termination = seed.termination;
        this.termination_surface = seed.termination_surface.clone();
        this.end_mill_pointed = seed.end_mill_pointed;
        this.end_mill_angle = seed.end_mill_angle.clone();
        this.center_marks = seed.center_marks;
        this.direction_flipped = seed.direction_flipped;
        this.extend_start = seed.extend_start;
        this.imate = seed.imate;
        this.fastener = seed.fastener.clone();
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
