// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig drawing projection bridge over legacy `NamedSolid` part
//! evaluations for `oblikovati-head` and `oblikovati-cli` until T09/T10 (#4272/#4273).

use crate::DrawingViewProjectionAccess;
use oblikovati_api::types::{
    DrawingViewStyle, FROM_BASE_VIEW_STYLE, HIDDEN_LINE_REMOVED_VIEW_STYLE, HIDDEN_LINE_VIEW_STYLE,
    SHADED_HIDDEN_LINE_VIEW_STYLE, SHADED_VIEW_STYLE, WIREFRAME_VIEW_STYLE,
};
use oblikovati_drawing::{
    DISPLAY_MESH, DrawingProjectionService as BcProjectionService, SavedDrawingLine,
    SectionProjectionOutput, ShadedDrawingTriangle, modelling_policy,
};
use oblikovati_martensite::{
    BodyPresentationSource, DrawingBaseProjection, EvaluationFailure, NamedSolid,
    PrismResolutionPolicy,
};
use oblikovati_model::{
    drawing::{DrawingBaseViewDefinition, DrawingSectionSpec},
    feature::{FeatureEvaluationStatus, part::PartFeatureEvaluation},
    history::DocumentEditHistory,
    identity::DocumentGuid,
};

/// Legacy `DrawingViewProjectionAccess` implementation delegating math to `oblikovati-drawing`.
pub struct LegacyDrawingProjectionService;
pub use LegacyDrawingProjectionService as DrawingProjectionService;

impl DrawingViewProjectionAccess for LegacyDrawingProjectionService {
    fn resolution_policy(&self) -> PrismResolutionPolicy {
        modelling_policy()
    }

    fn accepts_policy(&self, policy: Option<PrismResolutionPolicy>) -> bool {
        policy == Some(modelling_policy())
    }

    fn counts_current(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        view: &DrawingBaseViewDefinition,
        part: &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
    ) -> Result<[usize; 2], String> {
        let projection = project_evaluated_part(history, document, view, part)?;
        Ok([
            projection.curves.visible.len(),
            projection.curves.hidden.len(),
        ])
    }

    fn saved_lines_current(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        view: &DrawingBaseViewDefinition,
        part: &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
    ) -> Result<Vec<SavedDrawingLine>, String> {
        let projection = project_evaluated_part(history, document, view, part)?;
        sample_projection(&projection, view.style, history, document)
    }
}

/// Project one legacy `NamedSolid` part evaluation using `oblikovati-martensite`.
pub fn project_evaluated_part(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    view: &DrawingBaseViewDefinition,
    part: &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
) -> Result<DrawingBaseProjection, String> {
    require_healthy(part)?;
    let bodies: Vec<_> = part.ordered_bodies().collect();
    oblikovati_martensite::drawing_base_view_solids(history, document, &bodies, view)
}

/// Sample one legacy projected view into sheet-mm polylines.
pub fn sample_projection(
    view: &DrawingBaseProjection,
    style: DrawingViewStyle,
    history: &DocumentEditHistory,
    document: DocumentGuid,
) -> Result<Vec<SavedDrawingLine>, String> {
    let include_hidden = style_includes_hidden(style)?;
    let mut lines = Vec::new();
    append_view_curves(view, (true, false), (history, document), &mut lines)?;
    if include_hidden {
        let flags = (false, style != WIREFRAME_VIEW_STYLE);
        append_view_curves(view, flags, (history, document), &mut lines)?;
    }
    Ok(lines)
}

fn style_includes_hidden(style: DrawingViewStyle) -> Result<bool, String> {
    match style {
        HIDDEN_LINE_REMOVED_VIEW_STYLE | SHADED_VIEW_STYLE => Ok(false),
        HIDDEN_LINE_VIEW_STYLE
        | WIREFRAME_VIEW_STYLE
        | SHADED_HIDDEN_LINE_VIEW_STYLE
        | FROM_BASE_VIEW_STYLE => Ok(true),
        _ => Err(format!(
            "drawing view style {style:?}: expected canonical style"
        )),
    }
}

fn append_view_curves(
    view: &DrawingBaseProjection,
    (visible, hidden_flag): (bool, bool),
    (history, doc): (&DocumentEditHistory, DocumentGuid),
    out: &mut Vec<SavedDrawingLine>,
) -> Result<(), String> {
    let count = if visible {
        view.curves.visible.len()
    } else {
        view.curves.hidden.len()
    };
    for index in 0..count {
        let points = view.sheet_polyline(visible, index, history, doc, DISPLAY_MESH.chord_error)?;
        out.push(SavedDrawingLine {
            points,
            hidden: hidden_flag,
        });
    }
    Ok(())
}

/// Project display triangles of a legacy `NamedSolid` part evaluation by delegating to `oblikovati-drawing`.
pub fn sample_shaded_triangles(
    view: &DrawingBaseViewDefinition,
    part: &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
) -> Result<Vec<ShadedDrawingTriangle>, String> {
    let tris = collect_legacy_triangles(part)?;
    BcProjectionService::sample_shaded_from_meshes(view, &tris)
}

/// Slice and project a legacy `NamedSolid` part evaluation by delegating to `oblikovati-drawing`.
pub fn project_section_view(
    view: &DrawingBaseViewDefinition,
    parent_scale: f64,
    spec: &DrawingSectionSpec,
    style: DrawingViewStyle,
    part: &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
) -> Result<SectionProjectionOutput, String> {
    let tris = collect_legacy_triangles(part)?;
    BcProjectionService::project_section_from_meshes(view, parent_scale, spec, style, &tris)
}

fn collect_legacy_triangles(
    part: &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
) -> Result<Vec<[[f64; 3]; 3]>, String> {
    let mut tris = Vec::new();
    for body in part.ordered_bodies() {
        append_body_triangles(body, &mut tris)?;
    }
    Ok(tris)
}

fn append_body_triangles(body: &NamedSolid, out: &mut Vec<[[f64; 3]; 3]>) -> Result<(), String> {
    for face in body.body_face_display_triangles(DISPLAY_MESH)? {
        out.extend(face.into_iter().map(|tri| tri.positions));
    }
    Ok(())
}

fn require_healthy(
    result: &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
) -> Result<(), String> {
    for health in result.health() {
        if matches!(
            health.status,
            FeatureEvaluationStatus::Failed(_)
                | FeatureEvaluationStatus::Blocked { .. }
                | FeatureEvaluationStatus::ConditionFailed(_)
        ) {
            return Err(format!(
                "drawing source feature {:?}: {:?}",
                health.feature, health.status
            ));
        }
    }
    Ok(())
}
