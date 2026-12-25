// SPDX-License-Identifier: GPL-2.0-only
//! Dimension labels, relation marks, and freedom marks of the committed sketches (#4308).

mod anchors;
mod dimension_line;
mod dimension_text;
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
mod preview_tests;

use crate::document_sketch::{DocumentSketches, PlacedSketch};
use crate::presentation::ResolvedFrame;
use crate::sketch::{FreedomIndicatorKind, PlanarConstraint, SketchConstraintId};
pub(crate) use anchors::line_ends;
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
        let visible = self.sketches().iter().filter(|sketch| sketch.visible());
        let mut annotations = Vec::new();
        for sketch in visible {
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
        let geometry = self.sketch.geometry();
        let at = self.label_position(id)?;
        let line = measurement_line(geometry, id, at);
        let bend = line.iter().flat_map(|shape| &shape.bend);
        let to_model = |[a, b]: [[f64; 2]; 2]| Ok::<_, String>([self.model(a)?, self.model(b)?]);
        let mut label = SketchDimensionLabel {
            sketch: self.sketch.id().0,
            constraint: id.0,
            at: self.model(at)?,
            line: line
                .as_ref()
                .map(|shape| to_model(shape.line))
                .transpose()?,
            bend: bend.map(|at| self.model(*at)).collect::<Result<_, _>>()?,
            witnesses: line
                .and_then(|shape| shape.witnesses)
                .map(to_model)
                .transpose()?,
            ..Default::default()
        };
        self.write_text(id, parameter, &mut label)?;
        Ok(SketchAnnotation::Dimension(Box::new(label)))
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
        let geometry = self.sketch.geometry();
        let measured = geometry.measure_dimension(id).map_err(|e| e.to_string())?;
        let driven = geometry.dimension_is_reference(id);
        let state = self.parameters.get(parameter);
        let state = state.ok_or_else(|| format!("parameter {parameter}: expected a sheet row"))?;
        let expression = self
            .parameters
            .scalar_editor_expression(parameter, measured.dimension)
            .unwrap_or_else(|_| state.source.clone());
        let drivers = self.parameters.drivers(parameter);
        let reading = DimensionReading {
            parameters: self.parameters,
            state,
            measured,
            expression: &expression,
            has_drivers: !drivers.map_err(|e| e.to_string())?.is_empty(),
        };
        label.driven = driven.map_err(|e| e.to_string())?;
        let DimensionText { text, basic_box } = reading.text(label.driven)?;
        label.text = if self.is_linear_diameter(id) {
            format!("{DIAMETER_SIGN}{text}")
        } else {
            text
        };
        label.basic_box = basic_box;
        label.unit = reading.unit();
        // The parameter of a driven dimension keeps its old source, thus only the size is true.
        let expression = if label.driven {
            let shown = self.parameters.units().format_display(measured);
            shown.map_err(|cause| cause.to_string())?
        } else {
            expression
        };
        label.parameter = state.name.clone();
        label.expression = expression;
        Ok(())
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
        let marks = match marks {
            Ok(marks) => marks,
            Err(cause) => {
                annotations.push(declined(self.sketch, format!("freedom marks: {cause}")));
                return;
            }
        };
        annotations.extend(marks.into_iter().filter_map(|mark| {
            let [x, y] = mark.position;
            let tips = mark.axes.iter();
            let tips = tips.filter_map(|[dx, dy]| self.model([x + dx, y + dy]).ok());
            Some(SketchAnnotation::Freedom {
                sketch: self.sketch.id().0,
                at: self.model(mark.position).ok()?,
                tips: tips.collect(),
                rotation: mark.kind == FreedomIndicatorKind::Rotation,
            })
        }));
    }

    fn model(&self, point: [f64; 2]) -> Result<[f64; 3], String> {
        let (plane, _, wrapped) = &self.frame;
        if let Some(cylinder) = wrapped {
            return Ok(cylinder.evaluate_developed(point[0], point[1]).0);
        }
        plane.to_model(point).map_err(|cause| cause.to_string())
    }
}
