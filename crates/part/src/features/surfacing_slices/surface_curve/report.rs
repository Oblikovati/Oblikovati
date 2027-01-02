// SPDX-License-Identifier: GPL-2.0-only
//! The state of a curve on a surface, and the trims that must not use it (#4405).
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingGeometryRef, SurfacingOperation},
    },
    features::{
        surfacing_slices::achieved::current_operation, wire_ext::body_key_and_topo,
        wire_surfacing_refs::feature_of_edge,
    },
    history::DocumentEditHistory,
    kernel::body_queries::hex_key,
};
use oblikovati_api::wire::{CurveOnSurfaceReport, SurfaceReport};

/// The report of a curve on a surface; nothing for each other feature.
///
/// # Example
/// `let report = curve_report(doc, evaluated, id).and_then(|it| it.curve_on_surface);`
pub(crate) fn curve_report(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: FeatureId,
) -> Option<SurfaceReport> {
    let drawn = usage_and_distance(doc, evaluated, id);
    let (usage, max_distance) = drawn.or_else(|| projected_distance(doc, evaluated, id))?;
    let report = CurveOnSurfaceReport {
        surface_key: surface_key(doc, id)?,
        usage: usage.into(),
        visible: is_visible(doc, evaluated, id),
        used_by_trim: is_trim_tool(doc, id),
        max_distance,
    };
    Some(SurfaceReport {
        curve_on_surface: Some(Box::new(report)),
        ..SurfaceReport::default()
    })
}

fn usage_and_distance(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: FeatureId,
) -> Option<(&'static str, f64)> {
    let is_curve = |made: &_| matches!(made, SurfacingOperation::CurveOnSurface { .. });
    match current_operation(doc, Some(evaluated), (id, is_curve))? {
        SurfacingOperation::CurveOnSurface {
            shape,
            max_distance,
            ..
        } => Some((
            if shape.visual { "visual" } else { "geometry" },
            max_distance,
        )),
        _ => None,
    }
}

/// A projection that belongs to the surface is always geometry, and it can trim.
fn projected_distance(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    id: FeatureId,
) -> Option<(&'static str, f64)> {
    let PartFeatureDefinition::Surfacing(made) = doc.features().get(id).ok()?.definition() else {
        return None;
    };
    let SurfacingOperation::ProjectedCurves {
        on_surface: true, ..
    } = made.operation()
    else {
        return None;
    };
    let target = made.input_refs().body_refs.first()?;
    let place: (&DocumentEditHistory, _) = (evaluated.scope(), evaluated.document_guid());
    let gap = evaluated.evaluation().projection_gap(place, id, target);
    gap.ok().map(|gap| ("geometry", gap))
}

fn surface_key(doc: &PartDocument, id: FeatureId) -> Option<String> {
    let PartFeatureDefinition::Surfacing(made) = doc.features().get(id).ok()?.definition() else {
        return None;
    };
    match made.input_refs().body_refs.first()? {
        SurfacingGeometryRef::SurfaceBody { reference_key, .. } => reference_key.clone(),
        _ => None,
    }
}

fn is_visible(doc: &PartDocument, evaluated: &EvaluatedPart, id: FeatureId) -> bool {
    let mut slots = evaluated.evaluation().ordered_body_slots();
    let body = slots.find(|((feature, _), _)| *feature == id);
    let key = body.and_then(|(_, body)| body_key_and_topo(body, evaluated, "body").ok());
    key.is_none_or(|(key, _)| doc.body_visible(&hex_key(key)))
}

/// Whether a trim that is not suppressed cuts along the curve `id`.
fn is_trim_tool(doc: &PartDocument, id: FeatureId) -> bool {
    let cuts_along = |definition: &PartFeatureDefinition| {
        let PartFeatureDefinition::Surfacing(made) = definition else {
            return false;
        };
        let is_trim = matches!(made.operation(), SurfacingOperation::TrimSurface { .. });
        let mut tools = made.input_refs().sketch_curve_refs.iter();
        is_trim && tools.any(|tool| is_edge_of(tool, id))
    };
    let mut features = doc.features().features().iter();
    features.any(|feature| {
        cuts_along(feature.definition()) && !doc.feature_suppressed(feature.id()).unwrap_or(false)
    })
}

fn is_edge_of(tool: &SurfacingGeometryRef, id: FeatureId) -> bool {
    matches!(tool, SurfacingGeometryRef::ModelEdge { feature_id, .. } if *feature_id == Some(id))
}

/// Why the curve of the feature `id` cannot trim, or nothing when it can.
///
/// # Example
/// `assert!(visual_curve_refusal(doc, id).is_none());`
pub(crate) fn visual_curve_refusal(doc: &PartDocument, id: FeatureId) -> Option<String> {
    let feature = doc.features().get(id).ok()?;
    let is_visual = super::curve_shape(feature.definition())?.visual;
    is_visual.then(|| {
        format!(
            "{} is a visual curve, and a visual curve cannot trim",
            feature.name()
        )
    })
}

impl PartDocument {
    /// Why one of the selected `items` cannot be the cutting tool of a trim (#4405).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Panel");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(part.trim_tool_refusal(&evaluated, &["origin/plane/xy".into()]).is_none());
    /// ```
    pub fn trim_tool_refusal(&self, evaluated: &EvaluatedPart, items: &[String]) -> Option<String> {
        let feature = |item: &String| {
            let number = item.strip_prefix("feature:").or(item.strip_prefix("body:"));
            match (number, item.strip_prefix("edge:")) {
                (Some(number), _) => number.parse().ok().map(FeatureId),
                (_, Some(key)) => feature_of_edge(self, evaluated, key),
                _ => None,
            }
        };
        let mut features = items.iter().filter_map(feature);
        features.find_map(|id| visual_curve_refusal(self, id))
    }
}
