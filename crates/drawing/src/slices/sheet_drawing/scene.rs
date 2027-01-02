// SPDX-License-Identifier: GPL-2.0-only
//! The sheet as the display shows it.

use super::{
    SheetPen, annotations::ViewBounds, draw_annotations, draw_callouts, draw_dimension,
    draw_ordinates, draw_parts_lists, draw_sheet_sketches, draw_view, frame::draw_frame, items,
};
use crate::{
    model::{DrawingAnnotationDefinition, DrawingBaseViewDefinition, DrawingDocument},
    models::DrawingModels,
    projection::ProjectedDrawingView,
    slices::{
        DrawingSheetModel,
        followed_dimensions::followed_dimensions,
        followed_ordinates::{LostOrdinates, shown_ordinates},
        wire::wire_err,
        wire_view_geom::{ViewArc, ViewGeometry, view_geometry},
    },
};
use oblikovati_foundation::{
    Defect, DomainError, PlanarArc, PlanarCurve, SheetInk, SheetScene, SheetText,
};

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

/// Draw the active sheet with the model as the host knows it.
pub(in crate::slices) fn sheet_scene(
    doc: &DrawingDocument,
    model: &DrawingSheetModel<'_>,
) -> Result<SheetScene, DomainError> {
    let index = doc.active_sheet();
    let (doc, lost) = shown_ordinates(doc, index, &model.models);
    let sheet = &doc.sheets()[index];
    let size = sheet
        .dimensions_mm()
        .map_err(|e| wire_err("sheetScene", e))?;
    let mut scene = SheetScene::empty(sheet.name.as_str(), size);
    scene.revision.clone_from(&sheet.revision);
    draw_frame(&mut scene, &doc, index, size);
    populate_sheet_scene(&mut scene, &doc, index, model, &lost);
    Ok(scene)
}

fn populate_sheet_scene(
    scene: &mut SheetScene,
    doc: &DrawingDocument,
    index: usize,
    model: &DrawingSheetModel<'_>,
    lost: &LostOrdinates,
) {
    let sheet = &doc.sheets()[index];
    draw_views(scene, &sheet.views, &model.projected);
    let bounds: ViewBounds = scene.views.iter().cloned().collect();
    scene.items = items::items(&sheet.views, &bounds);
    draw_callouts(scene, &sheet.views, &bounds);
    draw_sheet_sketches(scene, sheet);
    draw_annotations(scene, doc, index, &bounds);
    draw_parts_lists(scene, sheet, model);
    draw_dimensions(scene, doc, index, &model.models);
    add_ordinates(scene, doc, index, lost);
    let defects = sheet.annotations.iter().filter_map(|a| refusal(a, model));
    scene.defects.extend(defects);
}

const EDGE_OF_DIMENSION: &str = "an edge of the model for the dimension";

fn lost_dimension(name: &str, cause: &str) -> Defect {
    Defect::new("drawing.dimension.lost", name, cause, EDGE_OF_DIMENSION)
}

fn add_ordinates(
    scene: &mut SheetScene,
    doc: &DrawingDocument,
    sheet: usize,
    lost: &LostOrdinates,
) {
    draw_ordinates(scene, doc, sheet, lost);
    let ordinates = doc.ordinate_dimensions_on_sheet(sheet).into_iter();
    let ordinates = ordinates.map(|own| (own.name.clone(), own.text_position_mm));
    scene.dimensions.extend(ordinates);
    let lost = lost.iter();
    let defects = lost.map(|(name, cause)| lost_dimension(name, cause));
    scene.defects.extend(defects);
}

fn draw_dimensions(
    scene: &mut SheetScene,
    doc: &DrawingDocument,
    sheet: usize,
    models: &DrawingModels<'_>,
) {
    for now in followed_dimensions(doc, sheet, models) {
        record_followed_dimension(scene, doc, now);
    }
}

fn record_followed_dimension(
    scene: &mut SheetScene,
    doc: &DrawingDocument,
    now: crate::slices::followed_dimensions::FollowedDimension,
) {
    let ink = if now.lost.is_some() {
        SheetInk::Lost
    } else {
        SheetInk::Dimension
    };
    draw_dimension(scene, doc, &now.dimension, ink);
    let name = &now.dimension.name;
    scene
        .dimensions
        .push((name.clone(), now.dimension.text_position_mm));
    scene
        .defects
        .extend(now.lost.map(|cause| lost_dimension(name, &cause)));
}

fn draw_views(
    scene: &mut SheetScene,
    views: &[DrawingBaseViewDefinition],
    projected: &[Result<Option<ProjectedDrawingView>, String>],
) {
    for (index, view) in views.iter().enumerate() {
        let shown = projected.get(index);
        if let Some(Err(cause)) = shown {
            scene.defects.push(lost_view(view, cause));
            continue;
        }
        draw_shown_view(scene, view, shown_curves(shown));
    }
}

fn draw_shown_view(
    scene: &mut SheetScene,
    view: &DrawingBaseViewDefinition,
    shown: Option<&ProjectedDrawingView>,
) {
    let geometry = view_geometry(view, shown);
    if let Some(shown) = shown {
        scene.defects.extend(shown.defects.iter().cloned());
        scene.fills.extend(shown.fills.iter().cloned());
    }
    if let Some(bounds) = draw_view(scene, view, &geometry) {
        let index = scene.views.len();
        let curves = exact_curves(&geometry).map(|curve| (index, curve));
        scene.curves.extend(curves);
        scene.views.push((view.name.clone(), bounds));
    }
    if points_of(&geometry).is_empty() {
        scene.defects.push(empty_view(view));
    }
}

fn empty_view(view: &DrawingBaseViewDefinition) -> Defect {
    Defect::new(
        "drawing.view.empty",
        &view.name,
        "no edges of the model in the view",
        "a part of the model with at least one edge",
    )
}

fn lost_view(view: &DrawingBaseViewDefinition, cause: &str) -> Defect {
    let expected = "an open model without faults that the view can show";
    Defect::new("drawing.view.model", &view.name, cause, expected)
}

/// The curves of a view that shows its model.
pub(in crate::slices) fn shown_curves(
    projected: Option<&Result<Option<ProjectedDrawingView>, String>>,
) -> Option<&ProjectedDrawingView> {
    projected?.as_ref().ok()?.as_ref()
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
pub(super) fn points_of(geometry: &ViewGeometry) -> Vec<[f64; 2]> {
    let error = crate::DISPLAY_MESH.chord_error;
    exact_curves(geometry)
        .flat_map(|curve| curve.display_points(error))
        .collect()
}

/// What the sheet cannot show from the document only.
fn refusal(
    annotation: &DrawingAnnotationDefinition,
    model: &DrawingSheetModel<'_>,
) -> Option<Defect> {
    let name = annotation.name();
    match annotation {
        DrawingAnnotationDefinition::PartsList { .. } => parts_list_refusal(name, model),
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

fn parts_list_refusal(name: &str, model: &DrawingSheetModel<'_>) -> Option<Defect> {
    let cause = match &model.parts {
        Ok(rows) if !rows.is_empty() => return None,
        Ok(_) => "no rows",
        Err(cause) => cause,
    };
    Some(Defect::new(
        "drawing.partsList.rows",
        name,
        cause,
        "the bill of materials of an assembly",
    ))
}
