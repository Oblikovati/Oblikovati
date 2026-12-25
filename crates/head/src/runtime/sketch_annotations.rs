// SPDX-License-Identifier: GPL-2.0-only

//! Dimension labels, relation marks, and freedom marks of the sketches at their pixels (#4308).

use super::{
    DesktopRuntime,
    shell_actions::{created_marks::CreatedMarks, spatial_marks::SpatialMarks},
};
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
        self.follow_spatial_marks();
        let read = self.workspace.sketch_annotations();
        self.frame.annotations = match read {
            Ok(annotations) => annotations,
            Err(cause) => {
                self.status_message = format!("Sketch labels: {cause}");
                Vec::new()
            }
        };
        self.follow_created_marks();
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
        let marks = self.mark_projection();
        let chosen = marks.chosen.iter();
        commands.selected_sketch_dimensions = marks.open.map_or_else(Vec::new, |sketch| {
            chosen.map(|constraint| (sketch, *constraint)).collect()
        });
        let rows = &self.frame.annotations;
        let preview = self.dimension_under_cursor();
        let preview = preview.and_then(|label| marks.preview(label));
        let labels = rows.iter().filter_map(|row| marks.label(row));
        commands.dimension_labels = labels.chain(preview).collect();
        commands.constraint_glyphs = rows.iter().filter_map(|row| marks.glyph(row)).collect();
        commands.freedom_marks = rows.iter().filter_map(|row| marks.freedom(row)).collect();
        [
            commands.sketch_constraints_shown,
            commands.degrees_of_freedom_shown,
        ] = self.workspace.sketch_marks_shown();
    }

    fn mark_projection(&self) -> MarkProjection<'_> {
        let open = self.active_sketch();
        MarkProjection {
            camera: self.current_camera,
            extent: self.frame.pick.extent.unwrap_or_default(),
            open: open.map(|sketch| sketch.0),
            selected: self.marks_of_selection(),
            chosen: self.workspace.selected_sketch_constraints(),
            hovered: self.hovered_mark(),
            dragged: self.dragged_label(),
            spatial: &self.frame.spatial_marks,
            created: &self.frame.created_marks,
        }
    }

    /// The lines of the dimensions that open an editor, in pixels.
    pub(super) fn dimension_lines(&self) -> Vec<[[i32; 2]; 2]> {
        let marks = self.mark_projection();
        let labels = self.frame.annotations.iter();
        let labels = labels.filter_map(|row| marks.label(row));
        let lines = labels.filter(|label| label.edit.is_some());
        lines
            .flat_map(|label| label.segments().collect::<Vec<_>>())
            .collect()
    }

    /// The relation marks of the open sketch that the window shows now.
    pub(super) fn sketch_relation_glyphs(&self) -> Vec<GuiConstraintGlyph> {
        let marks = self.mark_projection();
        let rows = self.frame.annotations.iter();
        rows.filter_map(|row| marks.glyph(row)).collect()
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

    /// The warning window tells the reason of a refused size. The Dimension tool still waits for
    /// geometry, thus the status bar keeps its prompt.
    pub(super) fn prompt_after_refused_size(
        &mut self,
        edited: Result<(), String>,
    ) -> Result<(), String> {
        if edited.is_ok() || !self.dimension_tool_is_active() {
            return edited;
        }
        self.show_sketch_tool_panel();
        Ok(())
    }

    /// Run a command for the marks of the open 2D sketch; false for other commands.
    pub(super) fn try_toggle_sketch_marks(&mut self, command: &str) -> Result<bool, String> {
        if let Some(visible) = all_marks_command(command) {
            self.set_all_constraint_marks(visible)?;
            return Ok(true);
        }
        let toggled = self.workspace.toggle_sketch_marks(command);
        let Some(shown) = toggled.map_err(|cause| cause.to_string())? else {
            return Ok(false);
        };
        // The command hides all marks, thus also those that show only because they are new.
        if !shown && command == "Sketch.ShowConstraints" {
            self.frame.created_marks.hide_all();
        }
        self.sync_display_from_workspace()?;
        let state = if shown { "visible" } else { "hidden" };
        self.status_message = match command {
            "Sketch.ShowConstraints" => format!("Constraint marks are {state}"),
            _ => format!("Degrees of freedom are {state}"),
        };
        Ok(true)
    }
}

/// The commands of F8 and F9 in a 2D sketch.
fn all_marks_command(command: &str) -> Option<bool> {
    match command {
        "Sketch.ShowAllConstraints" => Some(true),
        "Sketch.HideAllConstraints" => Some(false),
        _ => None,
    }
}

/// The view that shows the marks, and the conditions for the marks of the open sketch.
struct MarkProjection<'a> {
    camera: ViewportCamera,
    extent: [u32; 2],
    open: Option<u64>,
    selected: Vec<u64>,
    /// The selected dimensions and relations.
    chosen: Vec<u64>,
    hovered: Option<u64>,
    dragged: Option<(u64, [i32; 2])>,
    spatial: &'a SpatialMarks,
    created: &'a CreatedMarks,
}

impl MarkProjection<'_> {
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
        let mut line = self.segment(label.line);
        let mut pixel = self.pixel(label.at)?;
        if let Some((_, offset)) = self.dragged.filter(|(id, _)| self.owns(label, *id)) {
            pixel = add(pixel, offset);
            // The line of a radius ends at the curve, thus only a line with witnesses moves. A
            // curved line gets its new radius when the label has its place.
            let moves = label.witnesses.is_some() && label.bend.is_empty();
            line = line.map(|line| {
                if moves {
                    shifted_line(line, offset)
                } else {
                    line
                }
            });
        }
        Some(GuiDimensionLabel {
            pixel,
            line,
            bend: label.bend.iter().filter_map(|at| self.pixel(*at)).collect(),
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

    /// A dimension that is not in the document has no value to edit.
    fn preview(&self, label: SketchDimensionLabel) -> Option<GuiDimensionLabel> {
        let shown = self.label(&SketchAnnotation::Dimension(Box::new(label)))?;
        Some(GuiDimensionLabel {
            role: GuiDimensionLabelRole::Preview,
            edit: None,
            ..shown
        })
    }

    fn owns(&self, label: &SketchDimensionLabel, dimension: u64) -> bool {
        self.open == Some(label.sketch) && label.constraint == dimension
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
        let shown = *shown || of_selection || self.created.shows(*sketch, *constraint);
        let in_open = self.open == Some(*sketch) && shown;
        if !in_open && !self.spatial.shows(*sketch, *constraint, text) {
            return None;
        }
        Some(GuiConstraintGlyph {
            sketch: DocumentSketchId(*sketch),
            constraint: SketchConstraintId(*constraint),
            related: related.iter().copied().map(SketchLocalEntityId).collect(),
            pixel: self.pixel(*at)?,
            text: (*text).to_owned(),
            selected: self.chosen.contains(constraint)
                || self.spatial.is_selected(*sketch, *constraint),
            hovered: self.hovered == Some(*constraint),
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

fn add(point: [i32; 2], offset: [i32; 2]) -> [i32; 2] {
    [0, 1].map(|axis| point[axis] + offset[axis])
}

/// A dimension line follows its label only across its own direction.
fn shifted_line(line: [[i32; 2]; 2], offset: [i32; 2]) -> [[i32; 2]; 2] {
    let Some([x, y]) = screen_axis(line[0], line[1]) else {
        return line;
    };
    let across = offset[1] as f32 * x - offset[0] as f32 * y;
    let shift = [-y * across, x * across].map(|side| side.round() as i32);
    line.map(|end| add(end, shift))
}

/// An axis that points at the user has no direction in the window.
fn screen_axis(from: [i32; 2], to: [i32; 2]) -> Option<[f32; 2]> {
    let [x, y] = [0, 1].map(|axis| (to[axis] - from[axis]) as f32);
    let length = x.hypot(y);
    (length >= 1.0).then(|| [x / length, y / length])
}
