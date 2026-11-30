// SPDX-License-Identifier: GPL-2.0-only
//! Shape Generator Settings, Preserve Region, Symmetry Plane, and Mesh Settings dialogs (#3918).
use super::types::{
    GuiPreserveRegionDraft, GuiShapeGeneratorAction, GuiShapeGeneratorPickMode,
    GuiShapeGeneratorState, GuiSymmetryPlaneDraft,
};
use crate::GuiShellAction;
use imgui::Ui;
use oblikovati_model::shape_generator::{
    MassTargetMode, PreserveRegionShape, ShapeGeneratorMeshSettings, ShapeGeneratorSettings,
};

#[derive(Clone, Debug)]
pub(super) struct SettingsDialogState {
    pub open: bool,
    pub mode: MassTargetMode,
    pub reduction_text: String,
    pub target_mass_text: String,
    pub min_member_enabled: bool,
    pub min_member_text: String,
    pub mesh_res_text: String,
}

impl Default for SettingsDialogState {
    fn default() -> Self {
        Self::from_settings(&ShapeGeneratorSettings::default())
    }
}

impl SettingsDialogState {
    pub(super) fn from_settings(s: &ShapeGeneratorSettings) -> Self {
        Self {
            open: true,
            mode: s.target_mode,
            reduction_text: format!("{:.0}", s.target_reduction_percent),
            target_mass_text: format!("{:.3}", s.target_mass_kg),
            min_member_enabled: s.minimum_member_size_enabled,
            min_member_text: format!("{:.0} mm", s.minimum_member_size_mm),
            mesh_res_text: format!("{:.0}", s.mesh_resolution_percent),
        }
    }

    fn parsed_settings(&self) -> ShapeGeneratorSettings {
        ShapeGeneratorSettings {
            target_mode: self.mode,
            target_reduction_percent: parse_leading_f64(&self.reduction_text).unwrap_or(60.0),
            target_mass_kg: parse_leading_f64(&self.target_mass_text).unwrap_or(0.050),
            minimum_member_size_enabled: self.min_member_enabled,
            minimum_member_size_mm: parse_leading_f64(&self.min_member_text).unwrap_or(0.0),
            mesh_resolution_percent: parse_leading_f64(&self.mesh_res_text).unwrap_or(50.0),
        }
    }

    pub(super) fn draw(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.text("Mass Target");
        ui.radio_button(
            "Reduce Mass By (%)",
            &mut self.mode,
            MassTargetMode::ReduceByPercent,
        );
        ui.radio_button("Target Mass", &mut self.mode, MassTargetMode::TargetMass);

        {
            let _dis = ui.begin_disabled(self.mode != MassTargetMode::ReduceByPercent);
            ui.set_next_item_width(120.0);
            ui.input_text("Percentage Reduction (%)", &mut self.reduction_text)
                .build();
        }
        {
            let _dis = ui.begin_disabled(self.mode != MassTargetMode::TargetMass);
            ui.set_next_item_width(120.0);
            ui.input_text("Target Mass (kg)", &mut self.target_mass_text)
                .build();
        }

        ui.separator();
        ui.checkbox("Minimum Member Size", &mut self.min_member_enabled);
        let candidate = self.parsed_settings();
        let invalid_member = candidate.minimum_member_size_invalid();
        {
            let _dis = ui.begin_disabled(!self.min_member_enabled);
            let _red = invalid_member
                .then(|| ui.push_style_color(imgui::StyleColor::Text, [0.95, 0.22, 0.22, 1.0]));
            ui.input_text("Member Size", &mut self.min_member_text)
                .build();
        }
        if invalid_member {
            ui.text_colored([0.95, 0.22, 0.22, 1.0], "0 mm");
        }

        ui.separator();
        {
            let _dis = ui.begin_disabled(invalid_member);
            if ui.button("OK") {
                actions.push(GuiShellAction::ShapeGenerator(
                    GuiShapeGeneratorAction::ApplySettings(candidate),
                ));
                self.open = false;
            }
        }
        ui.same_line();
        if ui.button("Cancel") {
            self.open = false;
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct PreserveRegionDialogState {
    pub open: bool,
    pub shape: PreserveRegionShape,
    pub face_ref: Option<String>,
    pub face_label: String,
    pub center: [f64; 3],
    pub normal: [f64; 3],
    pub radius_text: String,
    pub length_text: String,
    pub width_text: String,
    pub height_text: String,
    pub display_glyph: bool,
    pub name: String,
    pub expanded: bool,
    pub pick_seq: u64,
}

impl Default for PreserveRegionDialogState {
    fn default() -> Self {
        Self {
            open: false,
            shape: PreserveRegionShape::Box,
            face_ref: None,
            face_label: String::new(),
            center: [0.0; 3],
            normal: [0.0, 0.0, 1.0],
            radius_text: "5.0 mm".into(),
            length_text: "10.0 mm".into(),
            width_text: "10.0 mm".into(),
            height_text: "10.0 mm".into(),
            display_glyph: true,
            name: "Preserve Region:1".into(),
            expanded: false,
            pick_seq: 0,
        }
    }
}

impl PreserveRegionDialogState {
    pub(super) fn open_fresh(
        &mut self,
        sg: &GuiShapeGeneratorState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        *self = Self {
            open: true,
            name: sg.study.next_numbered_name("Preserve Region"),
            pick_seq: sg.pick_seq,
            ..Self::default()
        };
        actions.push(GuiShellAction::ShapeGenerator(
            GuiShapeGeneratorAction::SetPickMode(GuiShapeGeneratorPickMode::SolidFace),
        ));
    }

    pub(super) fn draft(&self) -> Option<GuiPreserveRegionDraft> {
        let face_ref = self.face_ref.clone()?;
        Some(GuiPreserveRegionDraft {
            name: self.name.clone(),
            shape: self.shape,
            face_ref,
            center: self.center,
            normal: self.normal,
            radius_mm: parse_leading_f64(&self.radius_text).unwrap_or(5.0).max(0.1),
            length_mm: parse_leading_f64(&self.length_text)
                .unwrap_or(10.0)
                .max(0.1),
            width_mm: parse_leading_f64(&self.width_text).unwrap_or(10.0).max(0.1),
            height_mm: parse_leading_f64(&self.height_text)
                .unwrap_or(10.0)
                .max(0.1),
            display_glyph: self.display_glyph,
        })
    }

    pub(super) fn sync_pick(
        &mut self,
        sg: &GuiShapeGeneratorState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if sg.pick_seq == self.pick_seq {
            return;
        }
        self.pick_seq = sg.pick_seq;
        if let Some(face) = &sg.picked_face {
            self.face_ref = Some(face.face_ref.clone());
            self.face_label = face.label.clone();
            self.center = face.center;
            self.normal = face.normal;
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::PreviewPreserveRegion(self.draft()),
            ));
        }
    }

    pub(super) fn draw(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let mut preview_dirty = false;
        ui.text(if self.face_label.is_empty() {
            "Select a solid face".to_string()
        } else {
            format!("Face: {}", self.face_label)
        });
        if ui.radio_button("Box", &mut self.shape, PreserveRegionShape::Box) {
            preview_dirty = true;
        }
        ui.same_line();
        if ui.radio_button("Cylinder", &mut self.shape, PreserveRegionShape::Cylinder) {
            preview_dirty = true;
        }

        if ui.button(if self.expanded { "<< Less" } else { "More >>" }) {
            self.expanded = !self.expanded;
        }
        if self.expanded {
            ui.separator();
            if self.shape == PreserveRegionShape::Cylinder {
                if ui.input_text("Radius", &mut self.radius_text).build() {
                    preview_dirty = true;
                }
                if ui.input_text("Length", &mut self.length_text).build() {
                    preview_dirty = true;
                }
            } else {
                if ui.input_text("Width", &mut self.width_text).build() {
                    preview_dirty = true;
                }
                if ui.input_text("Height", &mut self.height_text).build() {
                    preview_dirty = true;
                }
                if ui.input_text("Length", &mut self.length_text).build() {
                    preview_dirty = true;
                }
            }
            ui.text(format!(
                "Center Point: ({:.1}, {:.1}, {:.1}) mm",
                self.center[0] * 10.0,
                self.center[1] * 10.0,
                self.center[2] * 10.0
            ));
            if ui.checkbox("Display Glyph", &mut self.display_glyph) {
                preview_dirty = true;
            }
            ui.input_text("Name", &mut self.name).build();
        }

        if preview_dirty && let Some(draft) = self.draft() {
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::PreviewPreserveRegion(Some(draft)),
            ));
        }

        ui.separator();
        {
            let _dis = ui.begin_disabled(self.face_ref.is_none());
            if ui.button("OK")
                && let Some(draft) = self.draft()
            {
                actions.push(GuiShellAction::ShapeGenerator(
                    GuiShapeGeneratorAction::CommitPreserveRegion(draft),
                ));
                self.open = false;
            }
        }
        ui.same_line();
        if ui.button("Cancel") {
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::PreviewPreserveRegion(None),
            ));
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::SetPickMode(GuiShapeGeneratorPickMode::None),
            ));
            self.open = false;
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct SymmetryPlaneDialogState {
    pub open: bool,
    pub origin: [f64; 3],
    pub active_planes: [bool; 3],
    pub display_glyph: bool,
    pub name: String,
    pub expanded: bool,
}

impl Default for SymmetryPlaneDialogState {
    fn default() -> Self {
        Self {
            open: false,
            origin: [0.0; 3],
            active_planes: [true, false, false],
            display_glyph: true,
            name: "Symmetry Plane:1".into(),
            expanded: false,
        }
    }
}

impl SymmetryPlaneDialogState {
    pub(super) fn open_fresh(
        &mut self,
        sg: &GuiShapeGeneratorState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        *self = Self {
            open: true,
            origin: sg.bbox_center,
            active_planes: [true, false, false],
            display_glyph: true,
            name: sg.study.next_numbered_name("Symmetry Plane"),
            expanded: false,
        };
        actions.push(GuiShellAction::ShapeGenerator(
            GuiShapeGeneratorAction::PreviewSymmetryPlane(Some(self.draft())),
        ));
    }

    pub(super) fn draft(&self) -> GuiSymmetryPlaneDraft {
        GuiSymmetryPlaneDraft {
            name: self.name.clone(),
            origin: self.origin,
            active_planes: self.active_planes,
            display_glyph: self.display_glyph,
        }
    }

    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        sg: &GuiShapeGeneratorState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let mut dirty = false;
        if ui.button("Center of bounding box") {
            self.origin = sg.bbox_center;
            dirty = true;
        }
        ui.text("Active Planes");
        let labels = ["Plane 1 (YZ)", "Plane 2 (XZ)", "Plane 3 (XY)"];
        for (idx, label) in labels.iter().enumerate() {
            if idx > 0 {
                ui.same_line();
            }
            let active = self.active_planes[idx];
            let _hl = active.then(|| {
                ui.push_style_color(
                    imgui::StyleColor::Button,
                    ui.style_color(imgui::StyleColor::ButtonActive),
                )
            });
            if ui.button(label) {
                self.active_planes[idx] = !self.active_planes[idx];
                dirty = true;
            }
        }
        if ui.button(if self.expanded { "<< Less" } else { "More >>" }) {
            self.expanded = !self.expanded;
        }
        if self.expanded {
            ui.separator();
            if ui.checkbox("Display Glyph", &mut self.display_glyph) {
                dirty = true;
            }
            ui.input_text("Name", &mut self.name).build();
        }
        if dirty {
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::PreviewSymmetryPlane(Some(self.draft())),
            ));
        }

        ui.separator();
        let any_active = self.active_planes.iter().any(|&v| v);
        {
            let _dis = ui.begin_disabled(!any_active);
            if ui.button("OK") {
                actions.push(GuiShellAction::ShapeGenerator(
                    GuiShapeGeneratorAction::CommitSymmetryPlane(self.draft()),
                ));
                self.open = false;
            }
        }
        ui.same_line();
        if ui.button("Cancel") {
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::PreviewSymmetryPlane(None),
            ));
            self.open = false;
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct MeshSettingsDialogState {
    pub open: bool,
    pub avg_text: String,
    pub min_text: String,
    pub grading_text: String,
    pub angle_text: String,
}

impl Default for MeshSettingsDialogState {
    fn default() -> Self {
        Self::from_settings(&ShapeGeneratorMeshSettings::default())
    }
}

impl MeshSettingsDialogState {
    pub(super) fn from_settings(s: &ShapeGeneratorMeshSettings) -> Self {
        Self {
            open: true,
            avg_text: format!("{:.3}", s.average_element_size),
            min_text: format!("{:.3}", s.minimum_element_size),
            grading_text: format!("{:.3}", s.grading_factor),
            angle_text: format!("{:.1} deg", s.maximum_turn_angle_deg),
        }
    }

    pub(super) fn draw(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.set_next_item_width(120.0);
        ui.input_text("Average Element Size", &mut self.avg_text)
            .build();
        ui.set_next_item_width(120.0);
        ui.input_text("Minimum Element Size", &mut self.min_text)
            .build();
        ui.set_next_item_width(120.0);
        ui.input_text("Grading Factor", &mut self.grading_text)
            .build();
        ui.set_next_item_width(120.0);
        ui.input_text("Maximum Turn Angle", &mut self.angle_text)
            .build();
        ui.separator();
        if ui.button("OK") {
            let settings = ShapeGeneratorMeshSettings {
                average_element_size: parse_leading_f64(&self.avg_text).unwrap_or(0.1).max(0.01),
                minimum_element_size: parse_leading_f64(&self.min_text).unwrap_or(0.2).max(0.01),
                grading_factor: parse_leading_f64(&self.grading_text)
                    .unwrap_or(1.5)
                    .max(1.0),
                maximum_turn_angle_deg: parse_leading_f64(&self.angle_text)
                    .unwrap_or(60.0)
                    .clamp(5.0, 90.0),
            };
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::ApplyMeshSettings(settings),
            ));
            self.open = false;
        }
        ui.same_line();
        if ui.button("Cancel") {
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::SetPickMode(GuiShapeGeneratorPickMode::None),
            ));
            self.open = false;
        }
    }
}

pub(super) fn parse_leading_f64(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    let token = trimmed.split_whitespace().next()?;
    token.parse::<f64>().ok().filter(|v| v.is_finite())
}
