// SPDX-License-Identifier: GPL-2.0-only
//! Shape Generator Load dockable dialogs (#3918).
use super::settings_geometry::parse_leading_f64;
use super::types::{
    GuiLoadDraft, GuiShapeGeneratorAction, GuiShapeGeneratorPickMode, GuiShapeGeneratorState,
};
use crate::GuiShellAction;
use crate::declarative::view_models::shape_generator::{
    GuiStudyLoad as StudyLoad, GuiStudyLoadKind as StudyLoadKind,
};
use imgui::Ui;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LoadDialogKind {
    Force,
    Pressure,
    Gravity,
    Moment,
    Bearing,
}

#[derive(Clone, Debug)]
pub(super) struct LoadDialogState {
    pub open: bool,
    pub kind: LoadDialogKind,
    pub edit_id: Option<u64>,
    pub name: String,
    pub face_ref: Option<String>,
    pub face_label: String,
    pub face_center: [f64; 3],
    pub face_normal: [f64; 3],
    pub edge_ref: Option<String>,
    pub edge_label: String,
    pub direction: [f64; 3],
    pub reversed: bool,
    pub magnitude_text: String,
    pub use_components: bool,
    pub comp_x_text: String,
    pub comp_y_text: String,
    pub comp_z_text: String,
    pub display_glyph: bool,
    pub glyph_scale_text: String,
    pub expanded: bool,
    pub picking_edge: bool,
    pub pick_seq: u64,
}

impl Default for LoadDialogState {
    fn default() -> Self {
        Self {
            open: false,
            kind: LoadDialogKind::Force,
            edit_id: None,
            name: "Force:1".into(),
            face_ref: None,
            face_label: String::new(),
            face_center: [0.0; 3],
            face_normal: [0.0, 0.0, -1.0],
            edge_ref: None,
            edge_label: String::new(),
            direction: [1.0, 0.0, 0.0],
            reversed: false,
            magnitude_text: String::new(),
            use_components: false,
            comp_x_text: "0.0".into(),
            comp_y_text: "0.0".into(),
            comp_z_text: "-100.0".into(),
            display_glyph: true,
            glyph_scale_text: "1.0".into(),
            expanded: false,
            picking_edge: false,
            pick_seq: 0,
        }
    }
}

impl LoadDialogState {
    pub(super) fn open_fresh(
        &mut self,
        kind: LoadDialogKind,
        sg: &GuiShapeGeneratorState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let name = match kind {
            LoadDialogKind::Force => sg.study.next_numbered_name("Force"),
            LoadDialogKind::Pressure => sg.study.next_numbered_name("Pressure"),
            LoadDialogKind::Gravity => "Gravity".into(),
            LoadDialogKind::Moment => sg.study.next_numbered_name("Moment"),
            LoadDialogKind::Bearing => sg.study.next_numbered_name("Bearing Load"),
        };
        let magnitude_text = match kind {
            LoadDialogKind::Gravity => "9810.0 mm/s^2".into(),
            _ => String::new(),
        };
        let picking_edge = kind == LoadDialogKind::Gravity;
        *self = Self {
            open: true,
            kind,
            edit_id: None,
            name,
            magnitude_text,
            picking_edge,
            pick_seq: sg.pick_seq,
            ..Self::default()
        };
        let pick_mode = match kind {
            LoadDialogKind::Gravity => GuiShapeGeneratorPickMode::StraightEdge,
            LoadDialogKind::Bearing => GuiShapeGeneratorPickMode::CylindricalFace,
            _ => GuiShapeGeneratorPickMode::SolidFace,
        };
        actions.push(GuiShellAction::ShapeGenerator(
            GuiShapeGeneratorAction::SetPickMode(pick_mode),
        ));
    }

    pub(super) fn open_edit(
        &mut self,
        load: &StudyLoad,
        sg: &GuiShapeGeneratorState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        *self = Self {
            open: true,
            edit_id: Some(load.id),
            name: load.name.clone(),
            pick_seq: sg.pick_seq,
            ..Self::default()
        };
        match &load.kind {
            StudyLoadKind::Force {
                face_ref,
                face_center,
                face_normal,
                magnitude_n,
                use_vector_components,
                components_n,
                display_glyph,
                glyph_scale,
            } => {
                self.kind = LoadDialogKind::Force;
                self.face_ref = Some(face_ref.clone());
                self.face_label = format!("Face ({})", &face_ref[..face_ref.len().min(8)]);
                self.face_center = *face_center;
                self.face_normal = *face_normal;
                self.magnitude_text = format!("{magnitude_n:.3} N");
                self.use_components = *use_vector_components;
                self.comp_x_text = format!("{:.3}", components_n[0]);
                self.comp_y_text = format!("{:.3}", components_n[1]);
                self.comp_z_text = format!("{:.3}", components_n[2]);
                self.display_glyph = *display_glyph;
                self.glyph_scale_text = format!("{glyph_scale:.2}");
            }
            StudyLoadKind::Pressure {
                face_ref,
                face_center,
                face_normal,
                magnitude_mpa,
                display_glyph,
                glyph_scale,
            } => {
                self.kind = LoadDialogKind::Pressure;
                self.face_ref = Some(face_ref.clone());
                self.face_label = format!("Face ({})", &face_ref[..face_ref.len().min(8)]);
                self.face_center = *face_center;
                self.face_normal = *face_normal;
                self.magnitude_text = format!("{magnitude_mpa:.3} MPa");
                self.display_glyph = *display_glyph;
                self.glyph_scale_text = format!("{glyph_scale:.2}");
            }
            _ => {}
        }
        actions.push(GuiShellAction::ShapeGenerator(
            GuiShapeGeneratorAction::SetPickMode(GuiShapeGeneratorPickMode::SolidFace),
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
        if self.picking_edge {
            if let Some(edge) = &sg.picked_edge {
                self.edge_ref = Some(edge.edge_ref.clone());
                self.edge_label = edge.label.clone();
                self.direction = edge.direction;
                actions.push(GuiShellAction::ShapeGenerator(
                    GuiShapeGeneratorAction::PreviewLoad(self.draft()),
                ));
            }
        } else if let Some(face) = &sg.picked_face {
            self.face_ref = Some(face.face_ref.clone());
            self.face_label = face.label.clone();
            self.face_center = face.center;
            self.face_normal = face.normal;
            if self.kind == LoadDialogKind::Moment {
                self.picking_edge = true;
                actions.push(GuiShellAction::ShapeGenerator(
                    GuiShapeGeneratorAction::SetPickMode(GuiShapeGeneratorPickMode::StraightEdge),
                ));
            }
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::PreviewLoad(self.draft()),
            ));
        }
    }

    fn is_ready(&self) -> bool {
        let mag = parse_leading_f64(&self.magnitude_text).unwrap_or(0.0);
        match self.kind {
            LoadDialogKind::Force | LoadDialogKind::Pressure | LoadDialogKind::Bearing => {
                self.face_ref.is_some() && mag.abs() > 0.0
            }
            LoadDialogKind::Gravity => self.edge_ref.is_some() && mag.abs() > 0.0,
            LoadDialogKind::Moment => {
                self.face_ref.is_some() && self.edge_ref.is_some() && mag.abs() > 0.0
            }
        }
    }

    fn draft(&self) -> Option<GuiLoadDraft> {
        let mag = parse_leading_f64(&self.magnitude_text).unwrap_or(0.0);
        let scale = parse_leading_f64(&self.glyph_scale_text)
            .unwrap_or(1.0)
            .max(0.1);
        let comps = [
            parse_leading_f64(&self.comp_x_text).unwrap_or(0.0),
            parse_leading_f64(&self.comp_y_text).unwrap_or(0.0),
            parse_leading_f64(&self.comp_z_text).unwrap_or(0.0),
        ];
        let kind = match self.kind {
            LoadDialogKind::Force => StudyLoadKind::Force {
                face_ref: self.face_ref.clone()?,
                face_center: self.face_center,
                face_normal: self.face_normal,
                magnitude_n: mag,
                use_vector_components: self.use_components,
                components_n: comps,
                display_glyph: self.display_glyph,
                glyph_scale: scale,
            },
            LoadDialogKind::Pressure => StudyLoadKind::Pressure {
                face_ref: self.face_ref.clone()?,
                face_center: self.face_center,
                face_normal: self.face_normal,
                magnitude_mpa: mag,
                display_glyph: self.display_glyph,
                glyph_scale: scale,
            },
            LoadDialogKind::Gravity => StudyLoadKind::Gravity {
                direction_edge_ref: self.edge_ref.clone()?,
                direction: self.direction,
                reversed: self.reversed,
                magnitude_mm_s2: mag,
                use_vector_components: self.use_components,
                components_mm_s2: comps,
                display_glyph: self.display_glyph,
            },
            LoadDialogKind::Moment => StudyLoadKind::Moment {
                face_ref: self.face_ref.clone()?,
                face_center: self.face_center,
                direction_edge_ref: self.edge_ref.clone()?,
                axis: self.direction,
                magnitude_n_mm: mag,
                display_glyph: self.display_glyph,
                glyph_scale: scale,
            },
            LoadDialogKind::Bearing => StudyLoadKind::Bearing {
                face_ref: self.face_ref.clone()?,
                face_center: self.face_center,
                axis: self.face_normal,
                magnitude_n: mag,
                display_glyph: self.display_glyph,
                glyph_scale: scale,
            },
        };
        Some(GuiLoadDraft {
            edit_id: self.edit_id,
            name: self.name.clone(),
            kind,
        })
    }

    pub(super) fn draw(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let mut dirty = false;
        if self.edit_id.is_some() {
            let title = match self.kind {
                LoadDialogKind::Force => "Edit Force",
                LoadDialogKind::Pressure => "Edit Pressure",
                _ => "Edit Load",
            };
            ui.text(title);
            ui.separator();
        }
        if self.kind != LoadDialogKind::Gravity {
            ui.text(if self.face_label.is_empty() {
                "Location: (select face)".to_string()
            } else {
                format!("Location: {}", self.face_label)
            });
        }
        if matches!(self.kind, LoadDialogKind::Gravity | LoadDialogKind::Moment) {
            ui.text(if self.edge_label.is_empty() {
                "Direction: (select straight edge)".to_string()
            } else {
                format!("Direction: {}", self.edge_label)
            });
            if self.kind == LoadDialogKind::Gravity && ui.button("Reverse Direction") {
                self.reversed = !self.reversed;
                self.direction = [-self.direction[0], -self.direction[1], -self.direction[2]];
                dirty = true;
            }
        }
        let mag_label = match self.kind {
            LoadDialogKind::Force | LoadDialogKind::Bearing => "Magnitude (N)",
            LoadDialogKind::Pressure => "Magnitude (MPa)",
            LoadDialogKind::Gravity => "Magnitude (mm/s^2)",
            LoadDialogKind::Moment => "Magnitude (N mm)",
        };
        ui.set_next_item_width(140.0);
        if ui.input_text(mag_label, &mut self.magnitude_text).build() {
            dirty = true;
        }
        if matches!(self.kind, LoadDialogKind::Gravity)
            && ui.checkbox("Use Vector Components", &mut self.use_components)
        {
            dirty = true;
        }
        if self.kind == LoadDialogKind::Gravity && self.use_components {
            ui.input_text("Gx", &mut self.comp_x_text).build();
            ui.input_text("Gy", &mut self.comp_y_text).build();
            ui.input_text("Gz", &mut self.comp_z_text).build();
        }

        if ui.button(if self.expanded { "<< Less" } else { "More >>" }) {
            self.expanded = !self.expanded;
        }
        if self.expanded {
            ui.separator();
            if self.kind == LoadDialogKind::Force {
                if ui.checkbox("Use Vector Components", &mut self.use_components) {
                    dirty = true;
                }
                if self.use_components {
                    ui.input_text("Fx", &mut self.comp_x_text).build();
                    ui.input_text("Fy", &mut self.comp_y_text).build();
                    ui.input_text("Fz", &mut self.comp_z_text).build();
                }
            }
            if ui.checkbox("Display Glyph", &mut self.display_glyph) {
                dirty = true;
            }
            ui.input_text("Glyph Scale", &mut self.glyph_scale_text)
                .build();
            ui.input_text("Name", &mut self.name).build();
        }

        if dirty {
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::PreviewLoad(self.draft()),
            ));
        }

        ui.separator();
        {
            let _dis = ui.begin_disabled(!self.is_ready());
            if ui.button("OK")
                && let Some(draft) = self.draft()
            {
                actions.push(GuiShellAction::ShapeGenerator(
                    GuiShapeGeneratorAction::CommitLoad(draft),
                ));
                self.open = false;
            }
        }
        ui.same_line();
        if ui.button("Cancel") {
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::PreviewLoad(None),
            ));
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::SetPickMode(GuiShapeGeneratorPickMode::None),
            ));
            self.open = false;
        }
    }
}
