// SPDX-License-Identifier: GPL-2.0-only
//! `drawingViews.curves`: the lines of a view, each with the key of its model edge (#4399).

use super::wire::{decode_json, encode_json, find_view};
use crate::{
    model::{DrawingBaseViewDefinition, DrawingDocument},
    models::DrawingModels,
    presentation::EdgeTraces,
};
use oblikovati_api::wire::{
    DrawingCurveSegment, METHOD_DRAWING_VIEWS_CURVES, ViewCurvesArgs, ViewCurvesResult,
};
use oblikovati_foundation::DomainError;

/// Dispatch read-only `drawingViews.curves` query without mutating `doc`.
pub(super) fn handle_view_curves(
    doc: &DrawingDocument,
    models: &DrawingModels<'_>,
    json: &str,
) -> Result<String, DomainError> {
    let args: ViewCurvesArgs = decode_json(METHOD_DRAWING_VIEWS_CURVES, json)?;
    let view = find_view(doc, doc.active_sheet(), &args.view)?;
    let segments = if let Some([w, h]) = view.draft_size_mm {
        draft_box_segments(view.center_x_mm, view.center_y_mm, w, h)
    } else {
        project_view_segments(&doc.sheets()[doc.active_sheet()].views, view, models)?
    };
    encode_json(&ViewCurvesResult {
        segments: Some(segments),
    })
}

fn draft_box_segments(cx: f64, cy: f64, w: f64, h: f64) -> Vec<DrawingCurveSegment> {
    crate::slices::wire_view_geom::rect_corner_segments(cx, cy, w, h)
        .into_iter()
        .map(|(a, b)| DrawingCurveSegment {
            kind: "edge".into(),
            ..segment([a, b], true)
        })
        .collect()
}

fn project_view_segments(
    views: &[DrawingBaseViewDefinition],
    view: &DrawingBaseViewDefinition,
    models: &DrawingModels<'_>,
) -> Result<Vec<DrawingCurveSegment>, DomainError> {
    let shown = models.project(views, view)?;
    let edges = models.edges(views, view)?;
    let traces = edges.as_ref().map(EdgeTraces::of);
    let mut segments = Vec::new();
    for line in shown.into_iter().flat_map(|shown| shown.lines) {
        for pair in line.points.windows(2) {
            let mut shown = segment([pair[0], pair[1]], !line.hidden);
            let key = traces.as_ref().and_then(|traces| key_of(traces, pair));
            shown.edge_key = key.unwrap_or_default().to_owned();
            segments.push(shown);
        }
    }
    Ok(segments)
}

/// The middle is a point too: the chord between the ends of an arc has both ends on the arc.
fn key_of<'a>(traces: &EdgeTraces<'a>, pair: &[[f64; 2]]) -> Option<&'a str> {
    let middle = [0, 1].map(|k| 0.5 * (pair[0][k] + pair[1][k]));
    traces.key_under(&[pair[0], middle, pair[1]])
}

fn segment([a, b]: [[f64; 2]; 2], visible: bool) -> DrawingCurveSegment {
    DrawingCurveSegment {
        ax: a[0],
        ay: a[1],
        bx: b[0],
        by: b[1],
        visible,
        ..DrawingCurveSegment::default()
    }
}
