// SPDX-License-Identifier: GPL-2.0-only
//! Shape Generator Constraint dockable dialog (#3918).
use super::types::{
    GuiConstraintDraft, GuiShapeGeneratorAction, GuiShapeGeneratorPickMode, GuiShapeGeneratorState,
};
use crate::GuiShellAction;
use crate::declarative::view_models::shape_generator::GuiStudyConstraintKind as StudyConstraintKind;
use imgui::Ui;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ConstraintDialogKind {
    Fixed,
    Frictionless,
    Pin,
}

#[derive(Clone, Debug)]
pub(super) struct ConstraintDialogState {
    pub open: bool,
    pub kind: ConstraintDialogKind,
    pub name: String,
    pub face_ref: Option<String>,
    pub face_label: String,
    pub face_center: [f64; 3],
    pub face_normal: [f64; 3],
    pub axis: [f64; 3],
    pub fix_radial: bool,
    pub fix_axial: bool,
    pub fix_tangential: bool,
    pub expanded: bool,
    pub pick_seq: u64,
}

impl Default for ConstraintDialogState {
    fn default() -> Self {
        Self {
            open: false,
            kind: ConstraintDialogKind::Fixed,
            name: "Fixed Constraint:1".into(),
            face_ref: None,
            face_label: String::new(),
            face_center: [0.0; 3],
            face_normal: [0.0, 0.0, 1.0],
            axis: [0.0, 0.0, 1.0],
            fix_radial: true,
            fix_axial: true,
            fix_tangential: false,
            expanded: false,
            pick_seq: 0,
        }
    }
}

impl ConstraintDialogState {
    pub(super) fn open_fresh(
        &mut self,
        kind: ConstraintDialogKind,
        sg: &GuiShapeGeneratorState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let prefix = match kind {
            ConstraintDialogKind::Fixed => "Fixed Constraint",
            ConstraintDialogKind::Frictionless => "Frictionless Constraint",
            ConstraintDialogKind::Pin => "Pin Constraint",
        };
        *self = Self {
            open: true,
            kind,
            name: sg.study.next_numbered_name(prefix),
            pick_seq: sg.pick_seq,
            ..Self::default()
        };
        let mode = match kind {
            ConstraintDialogKind::Pin => GuiShapeGeneratorPickMode::CylindricalFace,
            _ => GuiShapeGeneratorPickMode::SolidFace,
        };
        actions.push(GuiShellAction::ShapeGenerator(
            GuiShapeGeneratorAction::SetPickMode(mode),
        ));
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
            self.face_center = face.center;
            self.face_normal = face.normal;
            self.axis = face.axis;
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::PreviewConstraint(self.draft()),
            ));
        }
    }

    fn draft(&self) -> Option<GuiConstraintDraft> {
        let face_ref = self.face_ref.clone()?;
        let kind = match self.kind {
            ConstraintDialogKind::Fixed => StudyConstraintKind::Fixed {
                face_ref,
                face_center: self.face_center,
                face_normal: self.face_normal,
            },
            ConstraintDialogKind::Frictionless => StudyConstraintKind::Frictionless {
                face_ref,
                face_center: self.face_center,
                face_normal: self.face_normal,
            },
            ConstraintDialogKind::Pin => StudyConstraintKind::Pin {
                face_ref,
                face_center: self.face_center,
                axis: self.axis,
                fix_radial: self.fix_radial,
                fix_axial: self.fix_axial,
                fix_tangential: self.fix_tangential,
            },
        };
        Some(GuiConstraintDraft {
            edit_id: None,
            name: self.name.clone(),
            kind,
        })
    }

    pub(super) fn draw(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        ui.text(if self.face_label.is_empty() {
            match self.kind {
                ConstraintDialogKind::Pin => "Select a cylindrical face".to_string(),
                _ => "Select a face".to_string(),
            }
        } else {
            format!("Location: {}", self.face_label)
        });

        if self.kind == ConstraintDialogKind::Pin {
            if ui.button(if self.expanded { "<< Less" } else { "More >>" }) {
                self.expanded = !self.expanded;
            }
            if self.expanded {
                ui.separator();
                ui.checkbox("Fix Radial Direction", &mut self.fix_radial);
                ui.checkbox("Fix Axial Direction", &mut self.fix_axial);
                ui.checkbox("Fix Tangential Direction", &mut self.fix_tangential);
                ui.input_text("Name", &mut self.name).build();
            }
        }

        ui.separator();
        let mut open = self.open;
        draw_face_draft_footer(
            ui,
            self.face_ref.is_some(),
            &mut open,
            actions,
            |actions| {
                if let Some(draft) = self.draft() {
                    actions.push(GuiShellAction::ShapeGenerator(
                        GuiShapeGeneratorAction::CommitConstraint(draft),
                    ));
                }
            },
            GuiShapeGeneratorAction::PreviewConstraint(None),
        );
        self.open = open;
    }
}

pub(super) fn draw_face_draft_footer(
    ui: &Ui,
    has_face: bool,
    open: &mut bool,
    actions: &mut Vec<GuiShellAction>,
    on_commit: impl FnOnce(&mut Vec<GuiShellAction>),
    clear_preview: GuiShapeGeneratorAction,
) {
    {
        let _dis = ui.begin_disabled(!has_face);
        if ui.button("OK") {
            on_commit(actions);
            *open = false;
        }
    }
    ui.same_line();
    if ui.button("Cancel") {
        actions.push(GuiShellAction::ShapeGenerator(clear_preview));
        actions.push(GuiShellAction::ShapeGenerator(
            GuiShapeGeneratorAction::SetPickMode(GuiShapeGeneratorPickMode::None),
        ));
        *open = false;
    }
}
