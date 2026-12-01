// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Construction (`sketch3d/construction`).
#[path = "helpers.rs"]
mod helpers;
#[path = "spline_and_axis.rs"]
mod spline_and_axis;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_viewport::{ViewportEvent, ViewportInput};

#[given("the 3D Sketch ribbon is active")]
fn sketch3d_ribbon_active(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let ribbon = world.window_text("##application-ribbon");
    assert!(
        ribbon.contains("Finish3DSketch") || ribbon.contains("Exit"),
        "expected 3D Sketch Exit/Finish in ribbon, got {ribbon:?}"
    );
    assert!(
        ribbon.contains("FORMAT") || ribbon.contains("Format"),
        "expected 3D Sketch Format panel in ribbon, got {ribbon:?}"
    );
    let sketch = active_spatial_sketch(world);
    world.observed_counts = vec![sketch.lines().len(), sketch.arcs().len()];
}

#[when("the user clicks Command Search and types \"Construction\"")]
fn click_command_search_and_type_construction(world: &mut ApplicationWorld) {
    let (pos, size) = diagnostics::window_geometry("##application-ribbon")
        .expect("expected ##application-ribbon geometry");
    let title_y = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("Oblikovati"))
        .map(|run| run.center()[1])
        .unwrap_or(pos[1] + 14.0);
    let button = diagnostics::pointer_pixels([pos[0] + size[0] - 168.0, title_y]);
    wayland_click(world, button);
    let events: Vec<_> = "Construction"
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

#[then("the first visible result is \"Construction\" under \"3D Sketch > Format > Construction\"")]
fn first_search_result_is_3d_construction(world: &mut ApplicationWorld) {
    let runs: Vec<_> = world
        .frame
        .runs
        .iter()
        .filter(|run| run.text.contains("3DSketch>Format>Construction"))
        .collect();
    assert!(
        !runs.is_empty(),
        "expected 3D Sketch > Format > Construction in {:?}",
        world.frame.runs
    );
    let first_y = runs[0].minimum[1];
    let other_y = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            run.text.contains("View>Visibility>ObjectVisibility")
                || (!run.text.contains("3DSketch>Format>Construction")
                    && run.text.contains("Sketch>Format>Construction"))
        })
        .map(|run| run.minimum[1])
        .fold(f32::INFINITY, f32::min);
    assert!(
        first_y < other_y,
        "expected 3D Sketch > Format > Construction first ({first_y} < {other_y})"
    );
}

#[then(
    "another visible result is \"Construction Surfaces\" under a path beginning \"View > Visibility > Object Visibility\""
)]
fn search_shows_construction_surfaces(world: &mut ApplicationWorld) {
    assert!(
        world.frame.runs.iter().any(|run| {
            run.text.contains("ConstructionSurfaces")
                && run.text.contains("View>Visibility>ObjectVisibility")
        }),
        "expected Construction Surfaces under View > Visibility > Object Visibility in {:?}",
        world.frame.runs
    );
}

#[then("the \"Sketch > Format > Construction\" result appears disabled")]
fn search_shows_disabled_2d_construction(world: &mut ApplicationWorld) {
    assert!(
        world.frame.runs.iter().any(|run| {
            !run.text.contains("3DSketch>Format>Construction")
                && run.text.contains("Sketch>Format>Construction")
        }),
        "expected disabled Sketch > Format > Construction in {:?}",
        world.frame.runs
    );
    assert!(
        world.state().active_sketch.is_none(),
        "expected 2D sketch inactive so Sketch > Format > Construction is disabled"
    );
}

#[then("Command Search closes")]
fn command_search_closes(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(
        !world.frame.runs.iter().any(|run| {
            run.text.contains("3DSketch>Format>Construction")
                || run.text.contains("3DSketch>Constrain>Coincident")
                || run.text.contains("3DSketch>Constrain>Colinear")
                || run.text.contains("3DSketch>Constrain>Dimension")
                || run.text.contains("3DSketch>Constrain>Equal")
                || run.text.contains("3DSketch>Constrain>Fix")
                || run.text.contains("3DSketch>Constrain>Parallel")
                || run.text.contains("3DSketch>Constrain>XParallel")
                || run.text.contains("3DSketch>Constrain>XYParallel")
                || run.text.contains("3DSketch>Constrain>XZParallel")
                || run.text.contains("3DSketch>Constrain>YZParallel")
                || run.text.contains("3DSketch>Constrain>Tangent")
                || run.text.contains("3DSketch>Constrain>Smooth(G2)")
                || run.text.contains("3DSketch>Constrain>OnFace")
        }),
        "expected Command Search popup closed"
    );
}

#[then("the active 3D sketch remains visible without geometry changes")]
fn active_3d_sketch_unchanged(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
    let sketch = active_spatial_sketch(world);
    assert!(sketch.visible());
    assert_eq!(sketch.lines().len(), world.observed_counts[0]);
    assert_eq!(sketch.arcs().len(), world.observed_counts[1]);
}

#[given("the straight segment appears as a solid purple curve and is not selected")]
fn straight_segment_solid_purple_unselected(world: &mut ApplicationWorld) {
    let (sketch, line) = first_line(world);
    assert!(!line.construction);
    assert!(spatial_state(world).selected_line.is_none());
    let (a, b) = sketch.line_endpoints(&line).expect("endpoints");
    let overlay = world.app().owner.datum_overlay_for_test();
    let segs: Vec<_> = overlay
        .axes
        .iter()
        .filter(|ax| segment_matches_endpoints(&ax.endpoints, a, b))
        .collect();
    assert_eq!(segs.len(), 1, "expected 1 solid segment");
    assert!(is_purple(&segs[0].color), "expected purple segment");
}

#[when("the user clicks Construction in the 3D Sketch ribbon's Format panel")]
#[when("the user clicks Construction in the Format panel")]
fn click_construction_in_format_panel(world: &mut ApplicationWorld) {
    click_format_construction(world);
}

#[then("the segment changes to a cyan dashed curve")]
fn segment_changes_to_cyan_dashed(world: &mut ApplicationWorld) {
    let (sketch, line) = first_line(world);
    assert!(line.construction, "expected line construction enabled");
    let (a, b) = sketch.line_endpoints(&line).expect("endpoints");
    let overlay = world.app().owner.datum_overlay_for_test();
    let segs: Vec<_> = overlay
        .axes
        .iter()
        .filter(|ax| segment_matches_endpoints(&ax.endpoints, a, b))
        .collect();
    assert!(
        segs.len() >= 4,
        "expected dashed line segments, got {}",
        segs.len()
    );
    assert!(
        segs.iter().all(|s| is_cyan(&s.color)),
        "expected cyan dashes"
    );
}

#[when(
    "the user clicks Construction again in the 3D Sketch ribbon's Format panel while the segment is selected"
)]
fn click_construction_again_for_segment(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_line.is_some());
    click_format_construction(world);
}

#[then("the segment returns to a solid curve")]
fn segment_returns_to_solid(world: &mut ApplicationWorld) {
    let (sketch, line) = first_line(world);
    assert!(!line.construction, "expected line construction disabled");
    let (a, b) = sketch.line_endpoints(&line).expect("endpoints");
    let overlay = world.app().owner.datum_overlay_for_test();
    let segs: Vec<_> = overlay
        .axes
        .iter()
        .filter(|ax| segment_matches_endpoints(&ax.endpoints, a, b))
        .collect();
    assert_eq!(segs.len(), 1, "expected solid line segment");
}

#[then("the selected segment appears blue")]
fn selected_segment_appears_blue(world: &mut ApplicationWorld) {
    let (sketch, line) = first_line(world);
    assert!(spatial_state(world).selected_line.is_some());
    let (a, b) = sketch.line_endpoints(&line).expect("endpoints");
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay
            .axes
            .iter()
            .any(|ax| segment_matches_endpoints(&ax.endpoints, a, b)
                && ax.selected
                && is_blue(&ax.color)),
        "expected selected blue segment"
    );
}

#[then("the segment returns to its neutral purple appearance")]
fn segment_returns_to_neutral_purple(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_line.is_none());
    let (sketch, line) = first_line(world);
    let (a, b) = sketch.line_endpoints(&line).expect("endpoints");
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay
            .axes
            .iter()
            .any(|ax| segment_matches_endpoints(&ax.endpoints, a, b)
                && !ax.selected
                && is_purple(&ax.color)),
        "expected neutral purple segment"
    );
}

#[then("the segment remains at its original geometry location")]
fn segment_remains_at_original_location(world: &mut ApplicationWorld) {
    let (sketch, line) = first_line(world);
    let (a, b) = sketch.line_endpoints(&line).expect("endpoints");
    assert!(
        (a[0] - (-4.0)).abs() < 0.1 && (a[1] - (-2.0)).abs() < 0.1 && a[2].abs() < 0.1,
        "unexpected start endpoint {a:?}"
    );
    assert!(
        (b[0] - (-1.0)).abs() < 0.1 && (b[1] - (-2.0)).abs() < 0.1 && b[2].abs() < 0.1,
        "unexpected end endpoint {b:?}"
    );
}

#[given("the active 3D sketch contains an accepted three-point arc that appears solid purple")]
fn active_sketch_has_solid_purple_arc(world: &mut ApplicationWorld) {
    let (_, arc) = first_arc(world);
    assert!(!arc.construction);
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(overlay.axes.iter().any(|ax| is_purple(&ax.color)));
}

#[given("the arc is not selected")]
fn arc_not_selected(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_arc.is_none());
}

#[when("the user clicks the arc")]
#[when("the user clicks the arc body away from its endpoints")]
fn click_the_arc(world: &mut ApplicationWorld) {
    let body = arc_body_point(world);
    click_model_point(world, body);
}

#[then("the arc changes to a cyan dashed curve")]
#[given("the arc is visible as a cyan dashed curve")]
fn arc_is_cyan_dashed(world: &mut ApplicationWorld) {
    let (_, arc) = first_arc(world);
    assert!(arc.construction, "expected arc construction enabled");
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.axes.iter().filter(|ax| is_cyan(&ax.color)).count() >= 6,
        "expected cyan dashed arc segments"
    );
}

#[when(
    "the user clicks Construction again in the 3D Sketch ribbon's Format panel while the arc is selected"
)]
fn click_construction_again_for_arc(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_arc.is_some());
    click_format_construction(world);
}

#[then("the arc returns to a solid blue selected curve")]
fn arc_returns_to_solid_blue(world: &mut ApplicationWorld) {
    let (_, arc) = first_arc(world);
    assert!(!arc.construction);
    assert!(spatial_state(world).selected_arc.is_some());
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay
            .axes
            .iter()
            .filter(|ax| ax.selected && is_blue(&ax.color))
            .count()
            >= 20,
        "expected solid blue arc segments"
    );
}

#[then("the arc returns to its neutral purple appearance")]
fn arc_returns_to_neutral_purple(world: &mut ApplicationWorld) {
    let (_, arc) = first_arc(world);
    assert!(!arc.construction);
    assert!(spatial_state(world).selected_arc.is_none());
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay
            .axes
            .iter()
            .filter(|ax| !ax.selected && is_purple(&ax.color))
            .count()
            >= 20,
        "expected neutral purple arc segments"
    );
}

#[then("the arc remains at its original geometry location")]
fn arc_remains_at_original_location(world: &mut ApplicationWorld) {
    let (sketch, arc) = first_arc(world);
    let (center, start, end) = sketch.arc_points(&arc).expect("arc points");
    assert!((center[0] - 2.0).abs() < 0.05 && center[1].abs() < 0.05);
    assert!((start[0] - 1.0).abs() < 0.05 && start[1].abs() < 0.05);
    assert!((end[0] - 3.0).abs() < 0.05 && end[1].abs() < 0.05);
}

#[given("the user selects the three-point arc and applies Construction format")]
fn select_arc_and_apply_construction(world: &mut ApplicationWorld) {
    let body = arc_body_point(world);
    click_model_point(world, body);
    assert!(spatial_state(world).selected_arc.is_some());
    click_format_construction(world);
    assert!(first_arc(world).1.construction);
}

#[given("the user clears the selection in empty viewport space")]
fn clear_selection_in_empty_space(world: &mut ApplicationWorld) {
    let empty = viewport_entity_selection::empty_viewport_point(world);
    wayland_click(world, empty);
    assert!(spatial_state(world).selected_arc.is_none());
}

#[then("the arc is the selected sketch object")]
fn arc_is_selected_sketch_object(world: &mut ApplicationWorld) {
    let (_, arc) = first_arc(world);
    let st = spatial_state(world);
    assert_eq!(st.selected_arc.map(|(_, id)| id), Some(arc.id));
    assert!(st.selected_line.is_none() && st.selected_point.is_none());
}

#[then("the arc is highlighted blue with its dashed construction pattern")]
fn arc_highlighted_blue_dashed(world: &mut ApplicationWorld) {
    let (_, arc) = first_arc(world);
    assert!(arc.construction);
    assert!(spatial_state(world).selected_arc.is_some());
    let overlay = world.app().owner.datum_overlay_for_test();
    let blue_count = overlay
        .axes
        .iter()
        .filter(|ax| ax.selected && is_blue(&ax.color))
        .count();
    assert!(
        (6..20).contains(&blue_count),
        "expected blue dashed arc segments (6..20), got {blue_count}"
    );
}

#[then("the marking menu shows Construction checked")]
fn marking_menu_shows_construction_checked(world: &mut ApplicationWorld) {
    world.expect_text("Construction");
    let st = spatial_state(world);
    assert!(
        st.selected_arc_construction
            || st.selected_line_construction
            || st.selected_spline_construction
            || st.spline.selected_polygon_segment.is_some()
            || st.spline.selected_handle.is_some()
            || st.helix.selected_helix_axis.is_some()
            || st.helix.selected_helix_construction
    );
}

#[then("the context list offers Display Curvature")]
fn context_list_offers_display_curvature(world: &mut ApplicationWorld) {
    world.expect_text("Display Curvature");
}
