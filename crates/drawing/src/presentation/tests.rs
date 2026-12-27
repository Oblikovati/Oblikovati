// SPDX-License-Identifier: GPL-2.0-only
//! Each saved edit of a view changes what the view shows, on the exact curves (#4427).
use crate::{
    DrawingBaseViewDefinition as View, DrawingProjectionService as Proj, ProjectedDrawingView,
    model::{
        DrawingBreakOutSpec, DrawingBreakSpec, DrawingCropSpec, DrawingDetailSpec,
        DrawingSectionSpec, DrawingSliceSpec,
    },
    projection_tests::add_box,
};
use oblikovati_api::types::*;
use oblikovati_foundation::{DocumentId, PlanarCurve};
use oblikovati_part::{EvaluatedPart, PartDocument, PartEvaluationService};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

const TOL: f64 = 1e-6;

/// A plate 0..4 x 0..3 x 0..2 cm and a cube at 5..6 x 4..5 x 2..3 cm. The centre of the front
/// view is at x = 3, z = 1.5 cm.
fn part() -> EvaluatedPart {
    let mut part = PartDocument::new(DocumentId::new(804).unwrap(), "Asymmetric");
    let mut service = PartEvaluationService::new();
    add_box(&mut part, &mut service, 10, [0., 0., 0., 4., 3., 2.]);
    add_box(&mut part, &mut service, 30, [2., 5., 4., 1., 1., 1.]);
    service.evaluate(&mut part).unwrap()
}

pub(super) fn spec<T: DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).unwrap()
}

pub(super) fn front() -> View {
    View::new("Front", BASE_VIEW_FRONT, 1., [100., 100.]).unwrap()
}

pub(super) fn show(views: &[View], name: &str) -> ProjectedDrawingView {
    let view = views.iter().find(|view| view.name == name).unwrap();
    Proj::project_part_on_sheet(views, view, &part()).unwrap()
}

/// The lowest and the highest sheet coordinates of the model curves.
pub(super) fn bounds(shown: &ProjectedDrawingView) -> [[f64; 2]; 2] {
    let points = shown
        .curves
        .iter()
        .flat_map(|c| c.curve.display_points(0.01));
    crate::model::drawing_view_bounds(points).unwrap()
}

fn assert_bounds(shown: &ProjectedDrawingView, expected: [[f64; 2]; 2]) {
    let found = bounds(shown);
    let near = found
        .iter()
        .flatten()
        .zip(expected.iter().flatten())
        .all(|(a, b)| (a - b).abs() < TOL);
    assert!(near, "{found:?} != {expected:?}");
}

fn hatching(shown: &ProjectedDrawingView) -> Vec<[[f64; 2]; 2]> {
    let is_lining = |curve: &PlanarCurve| match curve {
        PlanarCurve::Segment { start, end } => {
            let along = [end[0] - start[0], end[1] - start[1]];
            ((along[0] - along[1]).abs() < TOL).then_some([*start, *end])
        }
        _ => None,
    };
    shown.symbols.iter().filter_map(is_lining).collect()
}

fn section_view(line_x_mm: f64) -> View {
    let line = [[line_x_mm, -40.], [line_x_mm, 40.]];
    let section: DrawingSectionSpec = spec(json!({
        "identifier": "A", "sketchName": "Cut", "linePointsMm": line
    }));
    let style = HIDDEN_LINE_REMOVED_VIEW_STYLE;
    let at = [300., 100.];
    View::new_section("Section", &front(), 1., style, at, section).unwrap()
}

#[test]
fn a_section_cuts_where_its_line_is() {
    // The cube is at 20..30 mm from the centre of the parent view: only it is cut.
    let shown = show(&[front(), section_view(25.)], "Section");
    // The view is upright as its parent is, and it looks to the right: the depth goes to the left.
    assert_bounds(&shown, [[275., 105.], [285., 115.]]);
    assert!(!hatching(&shown).is_empty());
    assert!(shown.defects.is_empty());
}

#[test]
fn the_hatching_stays_in_the_material() {
    // The line through the plate, at the left of the cube.
    let shown = show(&[front(), section_view(-20.)], "Section");
    let lining = hatching(&shown);
    assert!(lining.len() > 5, "{lining:?}");
    let inside = |p: [f64; 2]| {
        (295. - TOL..=325. + TOL).contains(&p[0]) && (85. - TOL..=105. + TOL).contains(&p[1])
    };
    assert!(lining.iter().flatten().all(|p| inside(*p)), "{lining:?}");
}

#[test]
fn a_section_without_its_parent_is_refused() {
    let refused = Proj::project_part(&section_view(0.), &part()).unwrap_err();
    assert!(
        refused.to_string().contains("parent of view \"Section\""),
        "{refused}"
    );
}

#[test]
fn a_stepped_section_cuts_the_plate_and_the_cube() {
    let mut view = section_view(-20.);
    view.section.as_mut().unwrap().line_points_mm =
        vec![[-20., -40.], [-20., 5.], [25., 5.], [25., 40.]];
    let shown = show(&[front(), view.clone()], "Section");
    assert_eq!(shown.defects, []);
    let lining = hatching(&shown);
    let heights = || lining.iter().flatten().map(|point| point[1]);
    assert!(heights().any(|y| y < 104.) && heights().any(|y| y > 106.));

    // A half section of the plate only: the line ends below the cube.
    let half = view.section.as_mut().unwrap();
    half.line_points_mm.truncate(2);
    view.section_type = Some("half".into());
    let shown = show(&[front(), view], "Section");
    let lining = hatching(&shown);
    assert!(!lining.is_empty());
    assert!(lining.iter().flatten().all(|point| point[1] < 105. + TOL));
}

#[test]
fn an_oblique_leg_of_a_section_line_cuts_the_model_and_a_line_that_turns_back_is_reported() {
    let mut view = section_view(-20.);
    // Up through the lower half of the plate, and then at 45 degrees to its right side.
    view.section.as_mut().unwrap().line_points_mm = vec![[-20., -40.], [-20., -5.], [0., 15.]];
    let shown = show(&[front(), view.clone()], "Section");
    assert_eq!(shown.defects, []);
    let heights = hatching(&shown).into_iter().flatten().map(|point| point[1]);
    let [low, high] = heights.fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], y| {
        [low.min(y), high.max(y)]
    });
    assert!(low < 90. && high > 100., "hatching from {low} to {high}");
    let line = &mut view.section.as_mut().unwrap().line_points_mm;
    line.push([0., -30.]);
    let shown = show(&[front(), view], "Section");
    assert_eq!(shown.defects.len(), 1);
    assert_eq!(shown.defects[0].code, "drawing.section.line");
}

#[test]
fn a_break_moves_the_two_sides_together() {
    let mut view = front();
    let gap: DrawingBreakSpec = spec(json!({
        "name": "Break1", "startOffsetMm": -20., "endOffsetMm": 5., "gapMm": 5.
    }));
    view.breaks.push(gap);
    let shown = show(&[view], "Front");
    // 60 mm is the full width; the break removes 25 mm and keeps a gap of 5 mm.
    assert_bounds(&shown, [[80., 85.], [120., 115.]]);
    let symbols = shown.symbols.iter();
    assert_eq!(
        symbols
            .filter(|s| matches!(s, PlanarCurve::Path(_)))
            .count(),
        2
    );
}

#[test]
fn a_crop_shows_only_its_window() {
    let mut view = front();
    let crop: DrawingCropSpec = spec(json!({
        "boundary": {"shape": "rectangular", "min_mm": [-20., -10.], "max_mm": [0., 0.]}
    }));
    view.crop = Some(crop);
    let shown = show(&[view], "Front");
    assert_eq!(shown.symbols.len(), 4, "the outline of the crop");
    let lines = shown.lines.iter().flat_map(|line| line.points.iter());
    let mut points = lines.copied();
    assert!(points.all(|p| (80. - TOL..=100. + TOL).contains(&p[0])));
}

#[test]
fn a_detail_enlarges_a_part_of_its_parent() {
    let detail: DrawingDetailSpec = spec(json!({
        "identifier": "B", "fenceShape": "rectangular", "fenceCenterMm": [25., 10.],
        "fenceExtentsMm": [7., 7.]
    }));
    let style = FROM_BASE_VIEW_STYLE;
    let at = [300., 200.];
    let view = View::new_detail(
        "Detail",
        "Front",
        BASE_VIEW_FRONT,
        4.,
        style,
        at,
        detail,
        None,
    )
    .unwrap();
    let shown = show(&[front(), view], "Detail");
    // The cube is a square of 10 mm around the fence centre; its enlargement is 40 mm.
    assert_bounds(&shown, [[280., 180.], [320., 220.]]);
}

fn break_out(depth_mode: &str, depth_mm: f64) -> DrawingBreakOutSpec {
    spec(json!({
        "name": "Break Out1", "sourceSketch": "Sketch1",
        "boundary": {"shape": "circular", "center_mm": [-10., -5.], "radius_mm": 5.},
        "depthMode": depth_mode, "depthMm": depth_mm
    }))
}

#[test]
fn a_break_out_shows_the_cut_face_at_its_depth() {
    let mut view = front();
    view.break_outs.push(break_out("fromPoint", 10.));
    let shown = show(&[view], "Front");
    let lining = hatching(&shown);
    assert!(!lining.is_empty());
    let from_center = |p: &[f64; 2]| (p[0] - 90.).hypot(p[1] - 95.);
    assert!(lining.iter().flatten().all(|p| from_center(p) < 5. + 1e-2));
    let circles = shown.curves.iter().filter(
        |placed| matches!(placed.curve, PlanarCurve::Arc(arc) if (arc.radii[0] - 5.).abs() < TOL),
    );
    assert!(circles.count() > 0, "the border of the pocket");
}

#[test]
fn a_break_out_through_the_part_has_no_cut_face() {
    let mut view = front();
    view.break_outs.push(break_out("throughPart", 0.));
    assert!(hatching(&show(&[view], "Front")).is_empty());
}

#[test]
fn a_break_out_depth_without_a_reference_is_reported() {
    let mut view = front();
    view.break_outs.push(break_out("toHole", 0.));
    let shown = show(&[view], "Front");
    assert_eq!(shown.defects.len(), 1);
    assert_eq!(shown.defects[0].offending, "To Hole");
    assert_eq!(shown.defects[0].entity, "Front/Break Out1");
}

#[test]
fn a_break_out_goes_as_deep_as_the_sketch_or_the_hole_in_a_related_view() {
    // In the top view the back of the model is high: a line above it is behind all the material.
    for (mode, y, is_cut) in [
        ("toSketch", 0., true),
        ("toSketch", 500., false),
        ("toHole", 0., true),
        ("toHole", 500., false),
    ] {
        let mut top = View::new_projected("Top", "Front", BASE_VIEW_TOP, 1., [100., 200.]).unwrap();
        let line = json!({"kind": "line", "start_mm": [-9., y], "end_mm": [9., y]});
        top.sketches = vec![spec(json!({"name": "Sketch2", "entities": [line]}))];
        let mut pocket = break_out(mode, 0.);
        pocket.depth_view = Some("Top".into());
        match mode {
            "toSketch" => pocket.depth_sketch = Some("Sketch2".into()),
            _ => pocket.depth_point_mm = Some([0., y]),
        }
        let mut view = front();
        view.break_outs.push(pocket);
        let shown = show(&[view, top], "Front");
        assert!(shown.defects.is_empty(), "{:?}", shown.defects);
        assert_eq!(!hatching(&shown).is_empty(), is_cut, "{mode} at {y}");
    }
}

#[test]
fn shading_and_the_target_part_of_a_break_out_are_reported() {
    let mut view = front();
    view.style = oblikovati_api::types::SHADED_VIEW_STYLE;
    let mut pocket = break_out("fromPoint", 10.);
    pocket.target_part = Some("Bracket:1".into());
    view.break_outs.push(pocket);
    let shown = show(&[view], "Front");
    let codes = shown.defects.iter().map(|defect| defect.code.as_str());
    let expected = ["drawing.breakOut.targetPart", "drawing.view.shading"];
    assert!(codes.eq(expected), "{:?}", shown.defects);
    assert!(!hatching(&shown).is_empty());
}

#[test]
fn a_slice_shows_only_the_faces_on_its_plane() {
    let top = View::new_projected("Top", "Front", BASE_VIEW_TOP, 1., [100., 200.]).unwrap();
    let mut target = front();
    // In the top view, y = 20 mm is 4.5 cm on the model: the plane cuts only the cube.
    let slice: DrawingSliceSpec = spec(json!({
        "name": "Slice1", "sourceView": "Top", "sourceSketch": "Sketch1",
        "sliceLineMm": [[-50., 20.], [50., 20.]]
    }));
    target.slices.push(slice);
    let shown = show(&[target, top], "Front");
    assert_bounds(&shown, [[120., 105.], [130., 115.]]);
    assert!(!hatching(&shown).is_empty());
}

#[test]
fn a_slice_beside_the_model_is_reported_and_changes_nothing() {
    let top = View::new_projected("Top", "Front", BASE_VIEW_TOP, 1., [100., 200.]).unwrap();
    let whole = show(&[front()], "Front");
    let mut target = front();
    target.slices.push(spec(json!({
        "name": "Slice1", "sourceView": "Top", "sourceSketch": "Sketch1",
        "sliceLineMm": [[-50., 90.], [50., 90.]]
    })));
    let shown = show(&[target, top], "Front");
    assert_eq!(shown.lines, whole.lines);
    assert_eq!(shown.defects[0].code, "drawing.slice.line");
}

#[test]
fn a_draft_view_shows_its_frame_and_not_the_model() {
    let mut view = front();
    view.draft_size_mm = Some([30., 20.]);
    let shown = show(&[view], "Front");
    assert_bounds(&shown, [[85., 90.], [115., 110.]]);
    assert_eq!(shown.visible_count, 4);
}

#[test]
fn an_overlay_has_its_own_style_and_keeps_the_curves_of_its_view() {
    let alone = show(&[front()], "Front");
    let mut view = front();
    let mut overlay = crate::model::DrawingOverlaySpec::new("VIEW:2");
    overlay.style = oblikovati_api::types::HIDDEN_LINE_REMOVED_VIEW_STYLE;
    (overlay.tangent_edges, overlay.foreshortened) = (true, true);
    view.overlays.push(overlay);
    let shown = show(&[view], "Front");
    assert_eq!(shown.curves, alone.curves);
    let [curves] = &shown.overlays[..] else {
        panic!("one overlay, got {}", shown.overlays.len());
    };
    assert!(!curves.is_empty() && curves.iter().all(|placed| !placed.hidden));
    assert_eq!(shown.defects[0].code, "drawing.overlay.foreshortened");
}
