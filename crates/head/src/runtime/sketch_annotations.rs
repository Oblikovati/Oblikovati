// SPDX-License-Identifier: GPL-2.0-only

//! Dimension labels, relation marks, and freedom marks of the sketches at their pixels (#4308).

use super::DesktopRuntime;
use oblikovati_api::wire::{METHOD_PARAMETERS_SET, ParameterSetArgs};
use oblikovati_command_core::{SketchAnnotation, SketchDimensionLabel};
use oblikovati_foundation::{DocumentSketchId, SketchConstraintId, SketchLocalEntityId};
use oblikovati_gui::{
    GuiCommandState, GuiConstraintGlyph, GuiDimensionEdit, GuiDimensionLabel,
    GuiDimensionLabelRole, GuiDimensionValue, GuiFreedomMark,
    declarative::view_models::sketch::GuiFreedomIndicatorKind,
};
use oblikovati_viewport::ViewportCamera;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Read the labels and marks of the document state that the window shows now.
    pub(super) fn refresh_sketch_annotations(&mut self) {
        let read = self.workspace.sketch_annotations();
        self.frame.annotations = match read {
            Ok(annotations) => annotations,
            Err(cause) => {
                self.status_message = format!("Sketch labels: {cause}");
                Vec::new()
            }
        };
        let mut rows = self.frame.annotations.iter();
        let declined = rows.find_map(|row| match row {
            SketchAnnotation::Declined { sketch, cause } => Some((sketch, cause)),
            _ => None,
        });
        if let Some((sketch, cause)) = declined {
            self.status_message = format!("Sketch {sketch}: a label is missing: {cause}");
        }
    }

    pub(super) fn apply_sketch_annotations(&self, commands: &mut GuiCommandState) {
        let open = self.active_sketch_index();
        let marks = MarkProjection {
            camera: self.current_camera,
            extent: self.frame.pick.extent.unwrap_or_default(),
            open: open.and_then(|id| u64::try_from(id).ok()),
            selected: self.marks_of_selection(),
        };
        let rows = &self.frame.annotations;
        commands.dimension_labels = rows.iter().filter_map(|row| marks.label(row)).collect();
        commands.constraint_glyphs = rows.iter().filter_map(|row| marks.glyph(row)).collect();
        commands.freedom_marks = rows.iter().filter_map(|row| marks.freedom(row)).collect();
        [
            commands.sketch_constraints_shown,
            commands.degrees_of_freedom_shown,
        ] = self.workspace.sketch_marks_shown();
    }

    /// The entities whose relations are visible because the user selected them.
    fn marks_of_selection(&self) -> Vec<u64> {
        let options = self.workspace.sketch_options();
        if !options.show_constraints_for_selected_objects {
            return Vec::new();
        }
        self.workspace.selected_sketch_entities()
    }

    /// Give a new value to the parameter of a dimension label.
    pub(super) fn edit_dimension_value(&mut self, value: &GuiDimensionValue) -> Result<(), String> {
        let mut rows = self.frame.annotations.iter();
        let label = rows.find_map(|row| match row {
            SketchAnnotation::Dimension(label)
                if (label.sketch, label.constraint) == (value.sketch, value.constraint) =>
            {
                Some(label)
            }
            _ => None,
        });
        let (sketch, constraint) = (value.sketch, value.constraint);
        let label = label.ok_or_else(|| {
            format!("dimension {constraint}: expected a dimension of sketch {sketch}")
        })?;
        if label.driven {
            let name = &label.parameter;
            return Err(format!("dimension {name}: expected a driving dimension"));
        }
        let change = ParameterSetArgs {
            name: label.parameter.clone(),
            expression: value.expression.clone(),
            ..Default::default()
        };
        self.run_wire_change(METHOD_PARAMETERS_SET, &change)?;
        self.status_message = format!("{} = {}", change.name, change.expression);
        Ok(())
    }

    /// Run `Sketch.ShowConstraints` or `Sketch.ShowDegreesOfFreedom`; false for other commands.
    pub(super) fn try_toggle_sketch_marks(&mut self, command: &str) -> Result<bool, String> {
        let toggled = self.workspace.toggle_sketch_marks(command);
        let Some(shown) = toggled.map_err(|cause| cause.to_string())? else {
            return Ok(false);
        };
        self.sync_display_from_workspace()?;
        let state = if shown { "visible" } else { "hidden" };
        self.status_message = match command {
            "Sketch.ShowConstraints" => format!("Constraint marks are {state}"),
            _ => format!("Degrees of freedom are {state}"),
        };
        Ok(true)
    }
}

/// The view that shows the marks, and the conditions for the marks of the open sketch.
struct MarkProjection {
    camera: ViewportCamera,
    extent: [u32; 2],
    open: Option<u64>,
    selected: Vec<u64>,
}

impl MarkProjection {
    fn pixel(&self, point: [f64; 3]) -> Option<[i32; 2]> {
        self.camera.model_pixel(point, self.extent).ok().flatten()
    }

    fn segment(&self, ends: Option<[[f64; 3]; 2]>) -> Option<[[i32; 2]; 2]> {
        let [from, to] = ends?;
        Some([self.pixel(from)?, self.pixel(to)?])
    }

    fn label(&self, row: &SketchAnnotation) -> Option<GuiDimensionLabel> {
        let SketchAnnotation::Dimension(label) = row else {
            return None;
        };
        Some(GuiDimensionLabel {
            pixel: self.pixel(label.at)?,
            line: self.segment(label.line),
            witnesses: self.segment(label.witnesses),
            unit: Some(label.unit.clone()).filter(|unit| !unit.is_empty()),
            text: label.text.clone(),
            basic_box: label.basic_box,
            role: if label.driven {
                GuiDimensionLabelRole::Driven
            } else {
                GuiDimensionLabelRole::Driving
            },
            edit: self.editor(label),
        })
    }

    /// Only a dimension of the open sketch opens its editor.
    fn editor(&self, label: &SketchDimensionLabel) -> Option<GuiDimensionEdit> {
        (self.open == Some(label.sketch)).then(|| GuiDimensionEdit {
            sketch: label.sketch,
            constraint: label.constraint,
            name: label.parameter.clone(),
            expression: label.expression.clone(),
            driven: label.driven,
        })
    }

    fn glyph(&self, row: &SketchAnnotation) -> Option<GuiConstraintGlyph> {
        let SketchAnnotation::Relation {
            sketch,
            constraint,
            at,
            text,
            related,
            shown,
        } = row
        else {
            return None;
        };
        let of_selection = related.iter().any(|id| self.selected.contains(id));
        if self.open != Some(*sketch) || !(*shown || of_selection) {
            return None;
        }
        Some(GuiConstraintGlyph {
            sketch: DocumentSketchId(*sketch),
            constraint: SketchConstraintId(*constraint),
            related: related.iter().copied().map(SketchLocalEntityId).collect(),
            pixel: self.pixel(*at)?,
            text: (*text).to_owned(),
            selected: false,
        })
    }

    fn freedom(&self, row: &SketchAnnotation) -> Option<GuiFreedomMark> {
        let SketchAnnotation::Freedom {
            sketch,
            at,
            tips,
            rotation,
        } = row
        else {
            return None;
        };
        if self.open != Some(*sketch) {
            return None;
        }
        let pixel = self.pixel(*at)?;
        let tips = tips.iter().filter_map(|tip| self.pixel(*tip));
        Some(GuiFreedomMark {
            kind: if *rotation {
                GuiFreedomIndicatorKind::Rotation
            } else {
                GuiFreedomIndicatorKind::Translation
            },
            pixel,
            axes: tips.filter_map(|tip| screen_axis(pixel, tip)).collect(),
        })
    }
}

/// An axis that points at the user has no direction in the window.
fn screen_axis(from: [i32; 2], to: [i32; 2]) -> Option<[f32; 2]> {
    let [x, y] = [0, 1].map(|axis| (to[axis] - from[axis]) as f32);
    let length = x.hypot(y);
    (length >= 1.0).then(|| [x / length, y / length])
}
