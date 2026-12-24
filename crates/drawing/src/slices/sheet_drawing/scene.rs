// SPDX-License-Identifier: GPL-2.0-only
//! The sheet as the display shows it.

use super::{
    SheetPen, annotations::ViewBounds, centred_text, draw_annotations, draw_callouts,
    draw_dimension, draw_sheet_sketches, draw_view, frame::draw_frame,
};
use crate::{
    model::{
        DrawingAnnotationDefinition, DrawingBaseViewDefinition, DrawingDocument,
        drawing_view_bounds,
    },
    projection::ProjectedDrawingView,
    slices::{
        followed_dimensions::followed_dimensions,
        wire::wire_err,
        wire_view_geom::{ViewArc, ViewGeometry, view_geometry},
    },
};
use oblikovati_foundation::{
    Defect, DomainError, PlanarArc, PlanarCurve, SheetInk, SheetScene, SheetText,
};
use oblikovati_part::EvaluatedPart;

const LABEL_GAP_MM: f64 = 6.0;

impl SheetPen for SheetScene {
    fn line(&mut self, ink: SheetInk, start: [f64; 2], end: [f64; 2]) {
        self.strokes.push((ink, vec![start, end]));
    }

    fn arc(&mut self, ink: SheetInk, arc: ViewArc) {
        let points = exact_arc(arc).display_points(crate::DISPLAY_MESH.chord_error);
        self.strokes.push((ink, points));
    }

    fn polyline(&mut self, ink: SheetInk, points: &[[f64; 2]]) {
        self.strokes.push((ink, points.to_vec()));
    }

    fn text(&mut self, text: SheetText) {
        self.texts.push(text);
    }
}

/// Draw the active sheet. `projected` has the views of the sheet in their order, as the host made
/// them from the model; without a model it is empty.
pub(in crate::slices) fn sheet_scene(
    doc: &DrawingDocument,
    projected: &[ProjectedDrawingView],
    part: Option<&EvaluatedPart>,
) -> Result<SheetScene, DomainError> {
    let index = doc.active_sheet();
    let sheet = &doc.sheets()[index];
    let size = sheet.dimensions_mm();
    let size = size.map_err(|cause| wire_err("sheetScene", cause))?;
    let mut scene = SheetScene::empty(sheet.name.as_str(), size);
    scene.revision.clone_from(&sheet.revision);
    draw_frame(&mut scene, doc, index, size);
    draw_views(&mut scene, &sheet.views, projected);
    draw_callouts(&mut scene, &sheet.views);
    draw_sheet_sketches(&mut scene, sheet);
    let bounds: ViewBounds = scene.views.iter().cloned().collect();
    draw_annotations(&mut scene, doc, index, &bounds);
    draw_dimensions(&mut scene, doc, index, part);
    let refused = sheet.annotations.iter().filter_map(refusal);
    scene.defects.extend(refused);
    Ok(scene)
}

fn draw_dimensions(
    scene: &mut SheetScene,
    doc: &DrawingDocument,
    sheet: usize,
    part: Option<&EvaluatedPart>,
) {
    let expected = "an edge of the model for the dimension";
    for now in followed_dimensions(doc, sheet, part) {
        let lost = now.lost.is_some();
        let ink = if lost {
            SheetInk::Lost
        } else {
            SheetInk::Dimension
        };
        draw_dimension(scene, doc, &now.dimension, ink);
        let name = &now.dimension.name;
        let at = now.dimension.text_position_mm;
        scene.dimensions.push((name.clone(), at));
        let defect = |cause| Defect::new("drawing.dimension.lost", name, cause, expected);
        scene.defects.extend(now.lost.map(defect));
    }
}

fn draw_views(
    scene: &mut SheetScene,
    views: &[DrawingBaseViewDefinition],
    projected: &[ProjectedDrawingView],
) {
    for (index, view) in views.iter().enumerate() {
        let shown = projected.get(index);
        let geometry = view_geometry(view, shown);
        draw_view(scene, &geometry);
        if let Some(shown) = shown {
            scene.defects.extend(shown.defects.iter().cloned());
        }
        if let Some(bounds) = drawing_view_bounds(points_of(&geometry)) {
            label_view(scene, view, bounds);
            let index = scene.views.len();
            let curves = exact_curves(&geometry).map(|curve| (index, curve));
            scene.curves.extend(curves);
            scene.views.push((view.name.clone(), bounds));
        } else {
            scene.defects.push(Defect::new(
                "drawing.view.empty",
                &view.name,
                "no curves",
                "a model that the view can show",
            ));
        }
    }
}

/// The curves of a view without its symbols: a user cannot pick hatching.
fn exact_curves(geometry: &ViewGeometry) -> impl Iterator<Item = PlanarCurve> {
    let segments = geometry.segments.iter().map(|line| PlanarCurve::Segment {
        start: line.start,
        end: line.end,
    });
    let arcs = geometry.arcs.iter().map(|arc| exact_arc(*arc));
    let paths = geometry.polylines.iter();
    let paths = paths.map(|path| PlanarCurve::Path(path.points.clone()));
    segments.chain(arcs).chain(paths)
}

fn exact_arc(arc: ViewArc) -> PlanarCurve {
    PlanarCurve::Arc(PlanarArc {
        center: arc.center_mm,
        axis: [1.0, 0.0],
        radii: [arc.radius_mm; 2],
        start: arc.start_angle_rad,
        sweep: arc.sweep_rad,
    })
}

/// Points of the curves of a view, sufficient for its corners.
pub(in crate::slices) fn points_of(geometry: &ViewGeometry) -> Vec<[f64; 2]> {
    let error = crate::DISPLAY_MESH.chord_error;
    exact_curves(geometry)
        .flat_map(|curve| curve.display_points(error))
        .collect()
}

fn label_view(scene: &mut SheetScene, view: &DrawingBaseViewDefinition, [low, _]: [[f64; 2]; 2]) {
    let label = view.label();
    if label.is_empty() {
        return;
    }
    // A label that the user did not move keeps [0, 0] and goes below the view.
    let place = match view.label_position_mm() {
        [0.0, 0.0] => [view.center_x_mm, low[1] - LABEL_GAP_MM],
        moved => moved,
    };
    scene.text(centred_text(SheetInk::Annotation, place, label));
}

/// What the sheet cannot show from the document only.
fn refusal(annotation: &DrawingAnnotationDefinition) -> Option<Defect> {
    let name = annotation.name();
    match annotation {
        DrawingAnnotationDefinition::PartsList { .. } => Some(Defect::new(
            "drawing.partsList.rows",
            name,
            "no rows",
            "the bill of materials of an assembly",
        )),
        DrawingAnnotationDefinition::GeneralTable(table) if table.rotation_deg != 0 => {
            Some(Defect::new(
                "drawing.table.rotation",
                name,
                format!("{}°", table.rotation_deg),
                "0°; the text of a turned table stays horizontal",
            ))
        }
        _ => None,
    }
}
