// SPDX-License-Identifier: GPL-2.0-only

//! Dimension labels, relation marks, and freedom marks of the sketches at their pixels (#4308).

use super::{
    DesktopRuntime,
    dimension_pick::DimensionText,
    shell_actions::{created_marks::CreatedMarks, spatial_marks::SpatialMarks},
};
use oblikovati_command_core::{SketchAnnotation, SketchDimensionLabel};
use oblikovati_foundation::{DocumentSketchId, SketchConstraintId, SketchLocalEntityId};
use oblikovati_gui::{
    GuiCommandState, GuiConstraintGlyph, GuiDimensionEdit, GuiDimensionLabel,
    GuiDimensionLabelRole, GuiFreedomMark,
    declarative::{
        sketch3d_panels::transform_bar::GuiTransformBar,
        view_models::sketch::GuiFreedomIndicatorKind,
    },
    with_decimal_comma,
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
        self.refresh_auto_dimension_panel();
        self.report_missing_label();
    }

    fn report_missing_label(&mut self) {
        let mut rows = self.frame.annotations.iter();
        let declined = rows.find_map(|row| match row {
            SketchAnnotation::Declined { sketch, cause } => Some((sketch, cause)),
            _ => None,
        });
        if let Some((sketch, cause)) = declined {
            self.status_message = format!("Sketch {sketch}: a label is missing: {cause}");
        }
    }

    /// Only one command with a triad runs at a time.
    fn triad_of_active_command(&self) -> Option<GuiTransformBar> {
        let of_transform = self.spatial_transform_bar();
        let of_point = of_transform.or_else(|| self.grounded_point_bar());
        of_point.or_else(|| self.sketch_frame_bar())
    }

    pub(super) fn apply_sketch_annotations(&self, commands: &mut GuiCommandState) {
        commands.spatial_transform = self.triad_of_active_command();
        let marks = self.mark_projection();
        let chosen = marks.chosen.iter();
        commands.selected_sketch_dimensions = marks.open.map_or_else(Vec::new, |sketch| {
            chosen.map(|constraint| (sketch, *constraint)).collect()
        });
        let spatial = self.selected_spatial_dimensions();
        commands.selected_sketch_dimensions.extend(spatial);
        let rows = &self.frame.annotations;
        commands.dimension_labels = self.shown_dimension_labels(&marks);
        commands.constraint_glyphs = rows.iter().filter_map(|row| marks.glyph(row)).collect();
        commands.freedom_marks = rows.iter().filter_map(|row| marks.freedom(row)).collect();
        [
            commands.sketch_constraints_shown,
            commands.degrees_of_freedom_shown,
        ] = self.workspace.sketch_marks_shown();
    }

    /// The labels of the sketch, of the dimension below the cursor, and of the open pattern.
    fn shown_dimension_labels(&self, marks: &MarkProjection<'_>) -> Vec<GuiDimensionLabel> {
        let labels = self.frame.annotations.iter();
        let labels = labels.filter_map(|row| marks.label(row));
        let preview = self.dimension_under_cursor();
        let preview = preview.and_then(|label| marks.preview(label));
        let patterns = self.pattern_labels().into_iter();
        let patterns = patterns.filter_map(|label| marks.preview(label));
        labels.chain(preview).chain(patterns).collect()
    }

    fn mark_projection(&self) -> MarkProjection<'_> {
        let open = self.active_sketch();
        MarkProjection {
            camera: self.current_camera,
            extent: self.frame.pick.extent.unwrap_or_default(),
            open: open.map(|sketch| sketch.0),
            open_spatial: self.edited_spatial_sketch().map(|sketch| sketch.0),
            selected: self.marks_of_selection(),
            chosen: self.workspace.selected_sketch_constraints(),
            hovered: self.hovered_mark().or(self.hovered_spatial_mark()),
            dragged: self.dragged_label(),
            released: &self.frame.sketch_move_released,
            spatial: &self.frame.spatial_marks,
            created: &self.frame.created_marks,
            decimal_comma: self.workspace.sketch_options().decimal_comma,
        }
    }

    /// The lines of the dimensions of the open sketch, in pixels, each with its dimension. The two
    /// extension lines also belong to a dimension.
    pub(super) fn dimension_lines(&self) -> Vec<(u64, [[i32; 2]; 2])> {
        self.lines_of_labels(|_| true)
    }

    /// The lines of the dimensions without extension lines, such as a radius.
    pub(super) fn leader_lines(&self) -> Vec<(u64, [[i32; 2]; 2])> {
        self.lines_of_labels(|label| label.witnesses.is_none())
    }

    fn lines_of_labels(
        &self,
        fits: impl Fn(&GuiDimensionLabel) -> bool,
    ) -> Vec<(u64, [[i32; 2]; 2])> {
        let marks = self.mark_projection();
        let labels = self.frame.annotations.iter();
        let labels = labels.filter_map(|row| marks.label(row));
        let mut lines = Vec::new();
        for label in labels.filter(fits) {
            let Some(edit) = &label.edit else { continue };
            let extensions = extension_lines(&label);
            let parts = label.segments().chain(extensions);
            lines.extend(parts.map(|line| (edit.constraint, line)));
        }
        lines
    }

    /// The dimensions in the view that have a parameter.
    pub(super) fn dimension_texts(&self) -> Vec<DimensionText> {
        let marks = self.mark_projection();
        let rows = self.frame.annotations.iter();
        let texts = rows.filter_map(|row| {
            let SketchAnnotation::Dimension(label) = row else {
                return None;
            };
            let shown = marks.label(row).filter(|_| !label.parameter.is_empty())?;
            Some(DimensionText {
                pixel: shown.pixel,
                text: shown.text,
                parameter: label.parameter.clone(),
                in_open_sketch: marks.open == Some(label.sketch),
            })
        });
        texts.collect()
    }

    /// The relation marks of the open sketch that the window shows now.
    pub(super) fn sketch_relation_glyphs(&self) -> Vec<GuiConstraintGlyph> {
        let marks = self.mark_projection();
        let rows = self.frame.annotations.iter();
        rows.filter_map(|row| marks.glyph(row)).collect()
    }

    /// The Coincident relations of the open sketch with their places. The view can hide their marks,
    /// but the user can still select them at their point (#4430).
    pub(super) fn coincident_relation_places(&self) -> Vec<(u64, [i32; 2])> {
        let marks = self.mark_projection();
        let rows = self.frame.annotations.iter();
        let places = rows.filter_map(|row| match row {
            SketchAnnotation::Relation {
                sketch,
                constraint,
                at,
                text: "C",
                ..
            } if marks.open == Some(*sketch) && *constraint != 0 => {
                Some((*constraint, marks.pixel(*at)?))
            }
            _ => None,
        });
        places.collect()
    }

    /// True for a geometric relation of the open sketch, also with a hidden mark. A dimension is none.
    pub(super) fn is_open_sketch_relation(&self, id: u64) -> bool {
        let open = self.active_sketch().map(|sketch| sketch.0);
        self.frame.annotations.iter().any(|row| match row {
            SketchAnnotation::Relation {
                sketch, constraint, ..
            } => Some(*sketch) == open && *constraint == id,
            _ => false,
        })
    }

    /// The entities whose relations are visible because the user selected them.
    fn marks_of_selection(&self) -> Vec<u64> {
        let options = self.workspace.sketch_options();
        if !options.show_constraints_for_selected_objects {
            return Vec::new();
        }
        self.workspace.selected_sketch_entities()
    }

    /// Show or hide all marks. An open pattern ends, because the user looks at the relations now.
    fn show_all_marks(&mut self, visible: bool) -> Result<(), String> {
        let was_pattern = self.leave_sketch_pattern();
        self.set_all_constraint_marks(visible)?;
        if was_pattern {
            self.status_message = "Ready".into();
        }
        Ok(())
    }

    /// Run a command for the marks of the open 2D sketch; false for other commands.
    pub(super) fn try_toggle_sketch_marks(&mut self, command: &str) -> Result<bool, String> {
        if let Some(visible) = all_marks_command(command) {
            return self.show_all_marks(visible).map(|()| true);
        }
        let Some(shown) = self
            .workspace
            .toggle_sketch_marks(command)
            .map_err(|c| c.to_string())?
        else {
            return Ok(false);
        };
        // The view shows the freedom marks, and the status bar keeps "Ready" (degrees-of-freedom-01).
        match command {
            "Sketch.ShowConstraints" => self.note_constraint_marks(shown),
            "Sketch.ShowFormat" => self.note_formats(shown),
            _ => {}
        }
        self.sync_display_from_workspace()?;
        Ok(true)
    }

    fn note_constraint_marks(&mut self, shown: bool) {
        if !shown {
            self.frame.created_marks.hide_all();
        }
        let state = if shown { "visible" } else { "hidden" };
        self.status_message = format!("Constraint marks are {state}");
    }

    fn note_formats(&mut self, shown: bool) {
        let state = if shown { "on" } else { "off" };
        self.status_message = format!("Show Format is {state}");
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

type PlacedLabel = ([i32; 2], Option<[[i32; 2]; 2]>);

/// The first pixels of an extension line are at the end of the measured curve. A click there is for
/// the curve and its point, not for the dimension.
const EXTENSION_START_PIXELS: f64 = 12.0;

/// The two lines from the measured points to the ends of the dimension line, as the window draws
/// them, without their start.
fn extension_lines(label: &GuiDimensionLabel) -> impl Iterator<Item = [[i32; 2]; 2]> + use<> {
    let pairs = label.witnesses.zip(label.line);
    let pairs = pairs.map(|([a, b], [from, to])| [[a, from], [b, to]]);
    pairs.into_iter().flatten().filter_map(without_start)
}

fn without_start([from, to]: [[i32; 2]; 2]) -> Option<[[i32; 2]; 2]> {
    let [x, y] = [0, 1].map(|axis| f64::from(to[axis] - from[axis]));
    let part = EXTENSION_START_PIXELS / x.hypot(y);
    let start = [(0, x), (1, y)].map(|(axis, side)| from[axis] + (side * part).round() as i32);
    (part < 1.0).then_some([start, to])
}

/// The view that shows the marks, and the conditions for the marks of the open sketch.
struct MarkProjection<'a> {
    camera: ViewportCamera,
    extent: [u32; 2],
    open: Option<u64>,
    open_spatial: Option<u64>,
    selected: Vec<u64>,
    /// The selected dimensions and relations.
    chosen: Vec<u64>,
    hovered: Option<u64>,
    dragged: Option<(u64, [i32; 2])>,
    /// The relations that an approved move removes.
    released: &'a [u64],
    spatial: &'a SpatialMarks,
    created: &'a CreatedMarks,
    decimal_comma: bool,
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
        let (pixel, line) = self.placed_label(label)?;
        let is_dragged = self.dragged.is_some_and(|(id, _)| self.owns(label, id));
        Some(GuiDimensionLabel {
            pixel,
            placed: label.placed || is_dragged,
            line,
            bend: label.bend.iter().filter_map(|at| self.pixel(*at)).collect(),
            witnesses: self.segment(label.witnesses),
            unit: Some(label.unit.clone()).filter(|unit| !unit.is_empty()),
            text: self.localized(&label.text),
            basic_box: label.basic_box,
            role: dimension_label_role(label.driven),
            edit: self.editor(label),
        })
    }

    fn localized(&self, text: &str) -> String {
        if self.decimal_comma {
            return with_decimal_comma(text);
        }
        text.to_owned()
    }

    fn placed_label(&self, label: &SketchDimensionLabel) -> Option<PlacedLabel> {
        let mut line = self.segment(label.line);
        let mut pixel = self.pixel(label.at)?;
        if let Some((_, offset)) = self.dragged.filter(|(id, _)| self.owns(label, *id)) {
            pixel = add(pixel, offset);
            let moves = label.witnesses.is_some() && label.bend.is_empty();
            line = line.map(|l| if moves { shifted_line(l, offset) } else { l });
        }
        Some((pixel, line))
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

    /// Only a dimension of the open 2D sketch takes a click there. While a 3D sketch is open, a click
    /// selects each visible dimension.
    fn editor(&self, label: &SketchDimensionLabel) -> Option<GuiDimensionEdit> {
        (self.open == Some(label.sketch) || self.open_spatial.is_some()).then(|| GuiDimensionEdit {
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
        if !self.is_relation_shown(*sketch, *constraint, text, related, *shown) {
            return None;
        }
        self.build_constraint_glyph(*sketch, *constraint, *at, text, related)
    }

    fn build_constraint_glyph(
        &self,
        sketch: u64,
        constraint: u64,
        at: [f64; 3],
        text: &str,
        related: &[u64],
    ) -> Option<GuiConstraintGlyph> {
        let selected =
            self.chosen.contains(&constraint) || self.spatial.is_selected(sketch, constraint);
        Some(GuiConstraintGlyph {
            sketch: DocumentSketchId(sketch),
            constraint: SketchConstraintId(constraint),
            related: related.iter().copied().map(SketchLocalEntityId).collect(),
            pixel: self.pixel(at)?,
            text: text.to_owned(),
            selected,
            hovered: self.hovered == Some(constraint),
        })
    }

    fn is_relation_shown(
        &self,
        sketch: u64,
        constraint: u64,
        text: &str,
        related: &[u64],
        shown: bool,
    ) -> bool {
        let of_selection = related.iter().any(|id| self.selected.contains(id));
        let shown = shown || of_selection || self.created.shows(sketch, constraint);
        let stays = !self.released.contains(&constraint);
        let in_open = self.open == Some(sketch) && shown && stays;
        in_open || self.spatial.shows(sketch, constraint, text)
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
        let pixel = (*sketch == self.open?).then(|| self.pixel(*at)).flatten()?;
        let axes = tips
            .iter()
            .filter_map(|t| screen_axis(pixel, self.pixel(*t)?))
            .collect();
        let kind = freedom_indicator_kind(*rotation);
        Some(GuiFreedomMark { kind, pixel, axes })
    }
}

const fn dimension_label_role(driven: bool) -> GuiDimensionLabelRole {
    if driven {
        GuiDimensionLabelRole::Driven
    } else {
        GuiDimensionLabelRole::Driving
    }
}

const fn freedom_indicator_kind(rotation: bool) -> GuiFreedomIndicatorKind {
    if rotation {
        GuiFreedomIndicatorKind::Rotation
    } else {
        GuiFreedomIndicatorKind::Translation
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
    (length >= 1.0).then_some([x / length, y / length])
}
