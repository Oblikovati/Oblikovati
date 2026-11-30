// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Colinear (`sketch3d/colinear`).
#[path = "helpers.rs"]
mod helpers;
#[path = "../parallel/steps.rs"]
mod sketch3d_parallel;
#[path = "../perpendicular/steps.rs"]
mod sketch3d_perpendicular;
#[path = "../tangent/steps.rs"]
mod sketch3d_tangent;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportPhysicalKey};

#[given("the active 3D Sketch ribbon is visible")]
fn active_3d_sketch_ribbon_visible(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.run_in_window("##application-ribbon", "Finish3DSketch");
    world.run_in_window("##application-ribbon", "Colinear");
    let sketch = active_spatial_sketch(world);
    world.observed_counts = vec![sketch.lines().len(), sketch.arcs().len()];
}

#[when("the user clicks Command Search and types \"Colinear\"")]
fn click_command_search_and_type_colinear(world: &mut ApplicationWorld) {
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
    click_pixel(world, button);
    let events: Vec<_> = "Colinear"
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

#[then("the first visible result is \"Colinear\" under \"3D Sketch > Constrain > Colinear\"")]
fn first_result_is_3d_colinear(world: &mut ApplicationWorld) {
    let y_3d = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("3DSketch>Constrain>Colinear"))
        .map(|run| run.minimum[1])
        .unwrap_or_else(|| {
            panic!(
                "expected 3D Sketch > Constrain > Colinear in {:?}",
                world.frame.runs
            )
        });
    let y_other = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            run.text.contains("Route>Constrain>Colinear")
                || run.text.contains("3DModel>WorkFeatures>Axis>OnLineorEdge")
        })
        .map(|run| run.minimum[1])
        .fold(f32::INFINITY, f32::min);
    assert!(
        y_3d < y_other,
        "expected 3D Sketch > Constrain > Colinear first ({y_3d} < {y_other})"
    );
}

#[then("the next visible result is \"Colinear\" under \"Route > Constrain > Colinear\"")]
fn next_result_is_route_colinear(world: &mut ApplicationWorld) {
    let y_3d = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("3DSketch>Constrain>Colinear"))
        .expect("expected 3D Sketch > Constrain > Colinear")
        .minimum[1];
    let y_route = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("Route>Constrain>Colinear"))
        .unwrap_or_else(|| {
            panic!(
                "expected Route > Constrain > Colinear in {:?}",
                world.frame.runs
            )
        })
        .minimum[1];
    assert!(
        y_route > y_3d,
        "expected Route > Constrain > Colinear after 3D Sketch ({y_route} > {y_3d})"
    );
}

#[then(
    "another visible result is \"On Line or Edge\" under \"3D Model > Work Features > Axis > On Line or Edge\""
)]
fn another_result_is_on_line_or_edge(world: &mut ApplicationWorld) {
    let y_route = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("Route>Constrain>Colinear"))
        .expect("expected Route > Constrain > Colinear")
        .minimum[1];
    let y_axis = world
        .frame
        .runs
        .iter()
        .find(|run| {
            run.text.contains("OnLineorEdge")
                && run.text.contains("3DModel>WorkFeatures>Axis>OnLineorEdge")
        })
        .unwrap_or_else(|| {
            panic!(
                "expected On Line or Edge under 3D Model > Work Features > Axis > On Line or Edge in {:?}",
                world.frame.runs
            )
        })
        .minimum[1];
    assert!(
        y_axis > y_route,
        "expected On Line or Edge after Route > Constrain > Colinear ({y_axis} > {y_route})"
    );
}

#[given(
    "the user creates 3D Sketch1 with two separate offset straight segments and finishes the sketch"
)]
fn create_two_offset_segments_and_finish(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    assert_eq!(active_spatial_sketch(world).name(), Some("3D Sketch1"));
    frame_isometric_view(world);
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, LINE_ONE_START);
    click_model_point(world, LINE_ONE_END);
    press_key(world, ViewportPhysicalKey::Escape);
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, LINE_TWO_START);
    click_model_point(world, LINE_TWO_END);
    press_key(world, ViewportPhysicalKey::Escape);
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 2, "expected 2 offset segments");
    dispatch_spatial(world, GuiSpatialSketchAction::Finish);
    assert!(world.state().active_spatial_sketch.is_none());
}

#[given("the Browser shows its 3D Sketch1 entry")]
fn browser_shows_3d_sketch1_entry(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.run_in_window("Model", "3DSketch1");
}

#[when("the user double-clicks the 3D Sketch1 Browser entry")]
fn double_click_3d_sketch1_browser_entry(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world.run_in_window("Model", "3DSketch1").center();
    world.double_click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    assert!(
        world.state().active_spatial_sketch.is_some(),
        "expected double-click on 3D Sketch1 Browser entry to enter 3D sketch edit mode"
    );
}

#[then("the 3D sketch enters edit mode with two separate offset line segments visible")]
fn sketch_enters_edit_mode_with_two_offset_segments(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
    assert_two_segments_separate(world);
}

#[when("the user expands the Constrain panel")]
fn expand_constrain_panel(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    if !world
        .window_text("##application-ribbon")
        .contains("Colinear")
    {
        let center = world
            .run_in_window("##application-ribbon", "Constrain")
            .center();
        click_pixel(world, diagnostics::pointer_pixels(center));
    }
    world.run_in_window("##application-ribbon", "Colinear");
}

#[when("the user clicks the Colinear icon")]
fn click_colinear_icon(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world
        .run_in_window("##application-ribbon", "Colinear")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("the status prompt reads \"Select line\"")]
fn status_prompt_select_line(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt;
    assert_eq!(prompt.as_deref(), Some("Select line"));
    world.expect_text("Select line");
}

#[when("the user clicks the first line segment")]
fn click_first_line_segment(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let ((a, b), _) = two_line_endpoints(&sketch);
    click_model_point(world, midpoint(a, b));
}

#[then("the first line appears blue")]
fn first_line_appears_blue(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    if st.mirror.active {
        assert!(
            st.mirror.selected_source_count >= 1,
            "expected first line picked in Mirror mode"
        );
    } else {
        assert!(
            st.colinear_has_first,
            "expected first line picked in Colinear mode"
        );
    }
    let sketch = active_spatial_sketch(world);
    let ((a, b), _) = two_line_endpoints(&sketch);
    let overlay = world.app().owner.datum_overlay_for_test();
    let has_blue_first = overlay.axes.iter().any(|axis| {
        axis.selected
            && axis.color.b > 0.8
            && axis.color.r < 0.35
            && ((dist3(axis.endpoints[0], a) < 1e-4 && dist3(axis.endpoints[1], b) < 1e-4)
                || (dist3(axis.endpoints[0], b) < 1e-4 && dist3(axis.endpoints[1], a) < 1e-4))
    });
    assert!(has_blue_first, "expected first line highlighted blue");
}

#[then("the status prompt reads \"Select line, plane or axis\"")]
fn status_prompt_select_second(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt;
    assert_eq!(prompt.as_deref(), Some("Select line, plane or axis"));
    world.expect_text("Select line, plane or axis");
}

#[when("the user clicks the second line segment")]
fn click_second_line_segment(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let (_, (c, d)) = two_line_endpoints(&sketch);
    click_model_point(world, midpoint(c, d));
}

#[then("the two line segments align as one straight connected chain in the current isometric view")]
#[then("the two line segments remain aligned as one straight connected chain")]
#[then("the aligned line geometry remains visible")]
fn two_segments_aligned_as_straight_chain(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(
        !sketch.colinear_constraints().is_empty(),
        "expected a 3D Colinear constraint"
    );
    let ((a, b), (c, d)) = two_line_endpoints(&sketch);
    assert!(
        point_to_line_distance(c, a, b) < 1e-6 && point_to_line_distance(d, a, b) < 1e-6,
        "expected second segment collinear with first: first=({a:?},{b:?}), second=({c:?},{d:?})"
    );
    let min_endpoint_gap = [dist3(a, c), dist3(a, d), dist3(b, c), dist3(b, d)]
        .into_iter()
        .fold(f64::INFINITY, f64::min);
    assert!(
        min_endpoint_gap < 0.05,
        "expected endpoints to meet as a connected chain, gap={min_endpoint_gap}"
    );
}

#[then("the Colinear command remains active for another selection")]
fn colinear_remains_active(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.colinear_active, "expected Colinear command active");
    assert!(
        !st.colinear_has_first,
        "expected Colinear ready for a fresh first selection"
    );
}

#[then("both line segments return to their separate starting positions")]
#[then("the two line segments remain separate")]
fn assert_two_segments_separate(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(
        sketch.colinear_constraints().is_empty(),
        "expected no active 3D Colinear constraint"
    );
    let ((a, b), (c, d)) = two_line_endpoints(&sketch);
    let offset = point_to_line_distance(c, a, b).max(point_to_line_distance(d, a, b));
    assert!(
        offset > 0.5,
        "expected two separate offset segments, offset={offset}"
    );
}

#[then("no command is active")]
fn no_command_active(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(!st.active);
    assert!(!st.coincident_active);
    assert!(!st.colinear_active);
    assert!(!st.parallel_active);
    assert!(!st.perpendicular_active);
    assert!(!st.tangent_active);
    assert!(!st.bend_active);
    assert!(st.arc_mode.is_none());
}
