// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{HeadDimensionAnnotation, HeadDimensionAnnotations};
use oblikovati_gui::GuiDimensionLabelRole;
use oblikovati_model::{document_sketch::PlacedSketch, history::DocumentSnapshot};
#[path = "dimension_line.rs"]
pub(in crate::owner) mod dimension_line;
#[path = "dimension_tolerance_text.rs"]
mod dimension_tolerance_text;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(crate) fn dimension_annotations(&self) -> Result<HeadDimensionAnnotations, String> {
        let mut output = HeadDimensionAnnotations::default();
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(output);
        };
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let snapshot = session.snapshot();
        let visible = self.sketch_scenes.overlays_visible();
        let called_up = if visible {
            let mut selected = session.selected_browser_sketches();
            selected.extend(self.sketch_opened_while_hidden());
            selected
        } else {
            self.active_sketch_edit()
                .map(|edit| edit.sketch)
                .into_iter()
                .collect()
        };
        for sketch in snapshot
            .sketches
            .sketches()
            .iter()
            .filter(|sketch| crate::sketch_scene::sketch_shows(sketch, &called_up, visible))
            .filter(|sketch| !sketch.line_style().dimensions_hidden)
        {
            collect_dimension_annotations(snapshot, sketch, self.decimal_comma, &mut output);
        }
        if let Some((_, feature)) = self
            .shown_feature_dimensions
            .filter(|(id, _)| *id == document)
        {
            collect_feature_annotations(snapshot, feature, self.decimal_comma, &mut output);
        }
        match self.dimension_preview_annotation() {
            Ok(Some(label)) => output.labels.push(label),
            Ok(None) => {}
            Err(cause) => output.declines.push(cause),
        }
        output
            .labels
            .extend(self.loft_placement_annotations(document, session.generation()));
        Ok(output)
    }
}
fn fallback_dimension_text_point(
    geometry: &oblikovati_model::sketch::Sketch2D,
    id: oblikovati_model::sketch::SketchConstraintId,
) -> Option<[f64; 2]> {
    let relation = &geometry
        .constraints()
        .iter()
        .find(|row| row.id == id)?
        .relation;
    let curve = match relation {
        oblikovati_model::sketch::PlanarConstraint::Diameter { curve, .. }
        | oblikovati_model::sketch::PlanarConstraint::Radius { curve, .. } => *curve,
        _ => return None,
    };
    let arc = geometry.arc(curve).ok()?;
    let center = geometry.point(arc.center).ok()?.position;
    let start = geometry.point(arc.start).ok()?.position;
    let radius = (start[0] - center[0]).hypot(start[1] - center[1]).max(0.2);
    Some([center[0] + radius * 1.4, center[1] + radius * 1.4])
}
/// How far beside the sketch's last dimension the depth reads, in working units.
const DEPTH_LABEL_STEP: f64 = 1.5;
/// The stored text; a bare typed number reads with the unit the document gave it.
fn stored_expression(
    snapshot: &DocumentSnapshot,
    state: &oblikovati_model::parameter::ParameterState<u64>,
    dimension: oblikovati_model::quantity::Dimension,
) -> String {
    snapshot
        .parameters
        .find(&state.name)
        .and_then(|id| {
            snapshot
                .parameters
                .scalar_editor_expression(id, dimension)
                .ok()
        })
        .unwrap_or_else(|| state.source.clone())
}
/// A sketch reads a length without its document unit and an angle with two decimals.
fn annotation_value(quantity: oblikovati_model::quantity::Quantity, shown: String) -> String {
    if quantity.dimension == oblikovati_model::quantity::Dimension::Angle {
        return format!("{:.2}", quantity.value.to_degrees());
    }
    let number = shown.split_whitespace().next().unwrap_or(&shown);
    if !number.contains('.') {
        return number.to_owned();
    }
    number
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}
/// A feature's own dimensions: those of the sketch it used, then its depth beside them.
fn collect_feature_annotations(
    snapshot: &DocumentSnapshot,
    feature: oblikovati_model::feature::FeatureId,
    decimal_comma: bool,
    output: &mut HeadDimensionAnnotations,
) {
    let source = snapshot
        .sketches
        .sketches()
        .iter()
        .find(|sketch| sketch_used_by(snapshot, sketch, feature));
    let Some(sketch) = source else {
        return;
    };
    collect_dimension_annotations(snapshot, sketch, decimal_comma, output);
    let Some(last) = output.labels.last().cloned() else {
        return;
    };
    if let Some(text) = feature_depth_text(snapshot, feature) {
        output.labels.push(HeadDimensionAnnotation {
            position: [last.position[0] + DEPTH_LABEL_STEP, last.position[1]],
            line: None,
            witnesses: None,
            unit: Some(
                snapshot
                    .parameters
                    .units()
                    .preferred_name(oblikovati_model::quantity::Dimension::Length),
            ),
            text,
            edit: None,
            ..last
        });
    }
}
fn sketch_used_by(
    snapshot: &DocumentSnapshot,
    sketch: &PlacedSketch,
    feature: oblikovati_model::feature::FeatureId,
) -> bool {
    use oblikovati_model::feature::part::PartFeatureDefinition::SketchPrism;
    snapshot.work_geometry.features().iter().any(|row| {
        row.id() == feature
            && matches!(row.definition(), SketchPrism(prism) if prism.sketch() == sketch.id())
    })
}
fn feature_depth_text(
    snapshot: &DocumentSnapshot,
    feature: oblikovati_model::feature::FeatureId,
) -> Option<String> {
    use oblikovati_model::feature::part::PartFeatureDefinition::SketchPrism;
    use oblikovati_model::quantity::{Dimension, Quantity};
    let row = snapshot
        .work_geometry
        .features()
        .iter()
        .find(|row| row.id() == feature)?;
    let SketchPrism(definition) = row.definition() else {
        return None;
    };
    if definition.extent().is_some() {
        return None;
    }
    let depth = definition.displacement()[2]
        .resolve(&snapshot.parameters)
        .ok()?;
    let quantity = Quantity::new(depth.abs(), Dimension::Length);
    let shown = snapshot
        .parameters
        .units()
        .display_rounded_expression(quantity)
        .ok()?;
    Some(annotation_value(quantity, shown))
}
fn collect_dimension_annotations(
    snapshot: &DocumentSnapshot,
    sketch: &PlacedSketch,
    decimal_comma: bool,
    output: &mut HeadDimensionAnnotations,
) {
    for (constraint, parameter) in sketch.geometry().dimensional_constraints() {
        match dimension_annotation(snapshot, sketch, constraint.id, parameter, decimal_comma) {
            Ok(Some(label)) => output.labels.push(label),
            Ok(None) => {}
            Err(cause) => output.declines.push(format!(
                "sketch {:?}, dimension {:?}: {cause}",
                sketch.id(),
                constraint.id
            )),
        }
    }
}
pub(super) fn dimension_annotation(
    snapshot: &DocumentSnapshot,
    sketch: &PlacedSketch,
    id: oblikovati_model::sketch::SketchConstraintId,
    parameter: u64,
    decimal_comma: bool,
) -> Result<Option<HeadDimensionAnnotation>, String> {
    let geometry = sketch.geometry();
    if is_collapsed_arc_length(geometry, id) {
        return Ok(None);
    }
    let Some(position) = geometry
        .dimension_text_point(id)
        .map_err(|cause| cause.to_string())?
        .or_else(|| fallback_dimension_text_point(geometry, id))
    else {
        return Ok(None);
    };
    let plane = snapshot
        .resolve_sketch_plane(sketch.id())
        .map_err(|cause| cause.to_string())?;
    let quantity = geometry
        .measure_dimension(id)
        .map_err(|cause| cause.to_string())?;
    let value = snapshot
        .parameters
        .units()
        .format_display(quantity)
        .map_err(|cause| cause.to_string())?;
    let measured_value = value.clone();
    let state = snapshot
        .parameters
        .get(parameter)
        .ok_or_else(|| format!("dimension parameter {parameter}: expected an owned source"))?;
    let role = if geometry
        .dimension_is_reference(id)
        .map_err(|cause| cause.to_string())?
    {
        GuiDimensionLabelRole::Driven
    } else {
        GuiDimensionLabelRole::Driving
    };
    let linear_diameter = is_linear_diameter(geometry, id);
    let stored = stored_expression(snapshot, state, quantity.dimension);
    let (text, basic_box) = match (&role, &state.health) {
        (GuiDimensionLabelRole::Driven, _) => {
            use oblikovati_api::types::{
                DIMENSION_DISPLAY_EXPRESSION, DIMENSION_DISPLAY_NAME,
                DIMENSION_DISPLAY_PRECISE_VALUE,
            };
            let display_mode = snapshot.parameters.settings().dimension_display_type;
            let value = dimension_tolerance_text::apply_decimal_sep(
                annotation_value(quantity, value),
                decimal_comma,
            );
            let shown = if display_mode == DIMENSION_DISPLAY_NAME {
                format!("({})", state.name)
            } else if display_mode == DIMENSION_DISPLAY_EXPRESSION {
                format!("({} = {value})", state.name)
            } else if display_mode == DIMENSION_DISPLAY_PRECISE_VALUE {
                let precise = snapshot
                    .parameters
                    .units()
                    .format_precise(quantity)
                    .unwrap_or_else(|_| value.clone());
                format!(
                    "({})",
                    dimension_tolerance_text::apply_decimal_sep(precise, decimal_comma)
                )
            } else if linear_diameter {
                format!("(\u{2300}{value})")
            } else {
                format!("({value})")
            };
            (shown, false)
        }
        (_, oblikovati_model::parameter::ParameterHealth::Healthy) => {
            let has_drivers = !snapshot
                .parameters
                .drivers(parameter)
                .map_err(|cause| cause.to_string())?
                .is_empty();
            let formatted = dimension_tolerance_text::format_driving_annotation(
                snapshot,
                quantity,
                state,
                &stored,
                has_drivers,
                decimal_comma,
            );
            let text = if linear_diameter {
                format!("\u{2300}{}", formatted.text)
            } else {
                formatted.text
            };
            (text, formatted.basic_box)
        }
        (_, oblikovati_model::parameter::ParameterHealth::Failed(_)) => (
            format!("{}: {value} (source unavailable)", state.name),
            false,
        ),
    };
    let edit = Some(oblikovati_gui::GuiDimensionEdit {
        sketch: sketch.id().0,
        constraint: id.0,
        name: state.name.clone(),
        expression: if role == GuiDimensionLabelRole::Driven {
            measured_value
        } else {
            stored
        },
        driven: role == GuiDimensionLabelRole::Driven,
    });
    let measurement = dimension_line::distance_line(geometry, id, position);
    let unit = if quantity.dimension == oblikovati_model::quantity::Dimension::Angle {
        "°"
    } else {
        snapshot
            .parameters
            .units()
            .preferred_name(quantity.dimension)
    };
    Ok(Some(HeadDimensionAnnotation {
        plane,
        position,
        line: measurement.as_ref().map(|shape| shape.line),
        witnesses: measurement.and_then(|shape| shape.witnesses),
        unit: (!unit.is_empty()).then_some(unit),
        text,
        basic_box,
        role,
        edit,
    }))
}
fn is_collapsed_arc_length(
    geometry: &oblikovati_model::sketch::Sketch2D,
    id: oblikovati_model::sketch::SketchConstraintId,
) -> bool {
    geometry.constraints().iter().any(|row| {
        row.id == id
            && matches!(row.relation, oblikovati_model::sketch::PlanarConstraint::ArcLength { arc, .. }
                if geometry.arc(arc).ok().is_some_and(|a| {
                    let (Ok(c), Ok(s)) = (geometry.point(a.center), geometry.point(a.start)) else {
                        return false;
                    };
                    (s.position[0] - c.position[0]).hypot(s.position[1] - c.position[1]) <= 1e-6
                }))
    })
}
fn is_linear_diameter(
    geometry: &oblikovati_model::sketch::Sketch2D,
    id: oblikovati_model::sketch::SketchConstraintId,
) -> bool {
    geometry.constraints().iter().any(|row| {
        row.id == id
            && matches!(
                row.relation,
                oblikovati_model::sketch::PlanarConstraint::Offset {
                    linear_diameter: true,
                    ..
                } | oblikovati_model::sketch::PlanarConstraint::TangentDistance {
                    options: oblikovati_model::sketch::TangentDistanceOptions {
                        linear_diameter: true,
                        ..
                    },
                    ..
                }
            )
    })
}
