// SPDX-License-Identifier: GPL-2.0-only
//! Dimension labels, relation marks, and freedom marks of the committed sketches (#4308).

mod anchors;
mod dimension_line;
mod dimension_text;
mod fixes;
mod placement;
mod preview;
mod relation_marks;
mod spatial_marks;

#[cfg(test)]
mod annotation_tests;
#[cfg(test)]
mod dimension_label_tests;
#[cfg(test)]
mod document_mark_tests;
#[cfg(test)]
mod fixes_tests;
#[cfg(test)]
mod preview_tests;

use crate::document_sketch::{DocumentSketches, PlacedSketch};
use crate::presentation::ResolvedFrame;
use crate::sketch::{FreedomIndicatorKind, PlanarConstraint, SketchConstraintId};
pub(crate) use anchors::{half_axis, line_ends};
use dimension_line::measurement_line;
pub(crate) use dimension_line::sector_signs;
use dimension_text::{DimensionReading, DimensionText};
use oblikovati_command_core::{SketchAnnotation, SketchDimensionLabel};
use oblikovati_parameters::ParameterSheet;
pub(crate) use relation_marks::held_axis;
use relation_marks::{is_fix, relation_mark};

/// The diameter sign, for a diameter that is measured between lines.
const DIAMETER_SIGN: char = '\u{2300}';

/// One sketch with the map to model space and the values that its texts need.
struct SketchAnnotator<'a> {
    sketch: &'a PlacedSketch,
    parameters: &'a ParameterSheet,
    frame: ResolvedFrame,
}

impl DocumentSketches {
    /// The labels and marks of each visible 2D sketch and of the open 3D sketch, in model space.
    ///
    /// `resolve` gives the frame of a sketch. An item that cannot be shown becomes a
    /// `SketchAnnotation::Declined` with its reason.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::{DocumentSketches, SketchPlane};
    /// fn labels(sketches: &DocumentSketches, parameters: &oblikovati_parameters::ParameterSheet) {
    ///     let frame = |_: &_| Ok((SketchPlane::xy(), Vec::new(), None));
    ///     let _ = sketches.annotations(parameters, frame);
    /// }
    /// ```
    pub fn annotations(
        &self,
        parameters: &ParameterSheet,
        resolve: impl Fn(&PlacedSketch) -> Result<ResolvedFrame, String>,
    ) -> Vec<SketchAnnotation> {
        let mut annotations = Vec::new();
        for sketch in self.sketches().iter().filter(|sketch| sketch.visible()) {
            match resolve(sketch) {
                Ok(frame) => SketchAnnotator {
                    sketch,
                    parameters,
                    frame,
                }
                .collect(&mut annotations),
                Err(cause) => annotations.push(declined(sketch, cause)),
            }
        }
        annotations.extend(self.spatial_marks());
        annotations
    }
}

fn declined(sketch: &PlacedSketch, cause: String) -> SketchAnnotation {
    SketchAnnotation::Declined {
        sketch: sketch.id().0,
        cause,
    }
}

impl SketchAnnotator<'_> {
    fn collect(&self, annotations: &mut Vec<SketchAnnotation>) {
        if !self.sketch.line_style().dimensions_hidden {
            let rows = self.sketch.geometry().dimensional_constraints();
            annotations.extend(rows.map(|(row, parameter)| {
                let label = self.dimension(row.id, parameter);
                label.unwrap_or_else(|cause| {
                    declined(self.sketch, format!("dimension {}: {cause}", row.id.0))
                })
            }));
        }
        self.collect_relations(annotations);
        self.collect_projections(annotations);
        if self.sketch.degrees_of_freedom_shown() {
            self.collect_freedoms(annotations);
        }
    }

    fn dimension(
        &self,
        id: SketchConstraintId,
        parameter: u64,
    ) -> Result<SketchAnnotation, String> {
        let at = self.label_position(id)?;
        let mut label = self.build_dimension_label(id, at)?;
        self.write_text(id, parameter, &mut label)?;
        Ok(SketchAnnotation::Dimension(Box::new(label)))
    }

    fn build_dimension_label(
        &self,
        id: SketchConstraintId,
        at: [f64; 2],
    ) -> Result<SketchDimensionLabel, String> {
        let shape = measurement_line(self.sketch.geometry(), id, at);
        let to_model = |[a, b]: [[f64; 2]; 2]| Ok::<_, String>([self.model(a)?, self.model(b)?]);
        let bend = shape.iter().flat_map(|s| &s.bend);
        Ok(SketchDimensionLabel {
            sketch: self.sketch.id().0,
            constraint: id.0,
            at: self.model(at)?,
            placed: matches!(self.sketch.geometry().dimension_text_point(id), Ok(Some(_))),
            line: shape.as_ref().map(|s| to_model(s.line)).transpose()?,
            bend: bend.map(|p| self.model(*p)).collect::<Result<_, _>>()?,
            witnesses: shape.and_then(|s| s.witnesses).map(to_model).transpose()?,
            ..Default::default()
        })
    }

    /// The position that the user selected, else a position near the measured geometry.
    fn label_position(&self, id: SketchConstraintId) -> Result<[f64; 2], String> {
        let geometry = self.sketch.geometry();
        let chosen = geometry.dimension_text_point(id);
        let chosen = chosen.map_err(|cause| cause.to_string())?;
        chosen
            .or_else(|| placement::default_position(geometry, id))
            .ok_or_else(|| "expected measurable geometry for the label position".into())
    }

    fn write_text(
        &self,
        id: SketchConstraintId,
        parameter: u64,
        label: &mut SketchDimensionLabel,
    ) -> Result<(), String> {
        let measured = self.measure_dimension(id)?;
        let state = self.parameter_state(parameter)?;
        let expression = self.editor_expression(parameter, state, measured);
        let has_drivers = !self.parameter_drivers(parameter)?.is_empty();
        label.driven = self.dimension_is_reference(id)?;
        let reading = DimensionReading {
            parameters: self.parameters,
            state,
            measured,
            expression: &expression,
            has_drivers,
        };
        self.apply_reading_text(id, &reading, label)
    }

    fn measure_dimension(
        &self,
        id: SketchConstraintId,
    ) -> Result<crate::quantity::Quantity, String> {
        self.sketch
            .geometry()
            .measure_dimension(id)
            .map_err(|e| e.to_string())
    }

    fn parameter_state(
        &self,
        parameter: u64,
    ) -> Result<&oblikovati_parameters::ParameterState<u64>, String> {
        self.parameters
            .get(parameter)
            .ok_or_else(|| format!("parameter {parameter}: expected a sheet row"))
    }

    fn dimension_is_reference(&self, id: SketchConstraintId) -> Result<bool, String> {
        self.sketch
            .geometry()
            .dimension_is_reference(id)
            .map_err(|e| e.to_string())
    }

    fn parameter_drivers(&self, parameter: u64) -> Result<Vec<u64>, String> {
        self.parameters
            .drivers(parameter)
            .map_err(|e| e.to_string())
    }

    fn editor_expression(
        &self,
        parameter: u64,
        state: &oblikovati_parameters::ParameterState<u64>,
        measured: crate::quantity::Quantity,
    ) -> String {
        self.parameters
            .scalar_editor_expression(parameter, measured.dimension)
            .unwrap_or_else(|_| state.source.clone())
    }

    fn apply_reading_text(
        &self,
        id: SketchConstraintId,
        reading: &DimensionReading<'_>,
        label: &mut SketchDimensionLabel,
    ) -> Result<(), String> {
        let DimensionText { text, basic_box } = reading.text(label.driven)?;
        label.text = self.prefixed_dimension_text(id, text);
        label.basic_box = basic_box;
        label.unit = reading.unit();
        label.parameter = reading.state.name.clone();
        // The parameter of a driven dimension keeps its old source, thus only the size is true.
        label.expression =
            self.label_expression(label.driven, reading.measured, reading.expression)?;
        Ok(())
    }

    fn prefixed_dimension_text(&self, id: SketchConstraintId, text: String) -> String {
        if self.is_linear_diameter(id) {
            format!("{DIAMETER_SIGN}{text}")
        } else {
            text
        }
    }

    fn label_expression(
        &self,
        driven: bool,
        measured: crate::quantity::Quantity,
        expression: &str,
    ) -> Result<String, String> {
        if !driven {
            return Ok(expression.to_owned());
        }
        self.parameters
            .units()
            .format_display(measured)
            .map_err(|e| e.to_string())
    }

    fn is_linear_diameter(&self, id: SketchConstraintId) -> bool {
        let mut rows = self.sketch.geometry().constraints().iter();
        rows.find(|row| row.id == id)
            .is_some_and(|row| match &row.relation {
                PlanarConstraint::Offset {
                    linear_diameter, ..
                } => *linear_diameter,
                PlanarConstraint::TangentDistance { options, .. } => options.linear_diameter,
                _ => false,
            })
    }

    fn collect_relations(&self, annotations: &mut Vec<SketchAnnotation>) {
        let geometry = self.sketch.geometry();
        for row in geometry.geometric_constraints() {
            let Some(mark) = relation_mark(geometry, row) else {
                continue;
            };
            let hidden = self.sketch.hidden_constraint_glyphs().contains(&row.id);
            let shown = !hidden && (self.sketch.constraints_shown() || is_fix(&row.relation));
            let places = mark.places.iter().filter_map(|at| self.model(*at).ok());
            annotations.extend(places.map(|at| SketchAnnotation::Relation {
                sketch: self.sketch.id().0,
                constraint: row.id.0,
                at,
                text: mark.text,
                related: mark.related.iter().map(|id| id.0).collect(),
                shown,
            }));
        }
    }

    /// A projected work point has no relation, thus its mark has the constraint number 0.
    fn collect_projections(&self, annotations: &mut Vec<SketchAnnotation>) {
        let rows = self.sketch.point_projections().iter();
        let anchors = rows.map(|projection| projection.anchor);
        let places = anchors.filter_map(|anchor| {
            let place = anchors::point_at(self.sketch.geometry(), anchor)?;
            Some((anchor, self.model(place).ok()?))
        });
        annotations.extend(places.map(|(anchor, at)| SketchAnnotation::Relation {
            sketch: self.sketch.id().0,
            constraint: 0,
            at,
            text: "Proj",
            related: vec![anchor.0],
            shown: self.sketch.constraints_shown(),
        }));
    }

    fn collect_freedoms(&self, annotations: &mut Vec<SketchAnnotation>) {
        let geometry = self.sketch.geometry();
        let marks = geometry.freedom_indicators(self.parameters, &self.frame.1, Default::default());
        match marks {
            Ok(marks) => annotations.extend(
                marks
                    .into_iter()
                    .filter_map(|m| self.freedom_mark(m.position, &m.axes, m.kind)),
            ),
            Err(cause) => {
                annotations.push(declined(self.sketch, format!("freedom marks: {cause}")))
            }
        }
    }

    fn freedom_mark(
        &self,
        position: [f64; 2],
        axes: &[[f64; 2]],
        kind: FreedomIndicatorKind,
    ) -> Option<SketchAnnotation> {
        let [x, y] = position;
        let tips = axes
            .iter()
            .filter_map(|[dx, dy]| self.model([x + dx, y + dy]).ok())
            .collect();
        Some(SketchAnnotation::Freedom {
            sketch: self.sketch.id().0,
            at: self.model(position).ok()?,
            tips,
            rotation: kind == FreedomIndicatorKind::Rotation,
        })
    }

    fn model(&self, point: [f64; 2]) -> Result<[f64; 3], String> {
        let (plane, _, wrapped) = &self.frame;
        if let Some(cylinder) = wrapped {
            return Ok(cylinder.evaluate_developed(point[0], point[1]).0);
        }
        plane.to_model(point).map_err(|cause| cause.to_string())
    }
}
