// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Perpendicular (`sketch3d/perpendicular`).
#[path = "helpers.rs"]
mod helpers;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportPhysicalKey};

#[given("the user creates and enters a 3D sketch named \"FreeLines\"")]
fn create_and_enter_free_lines(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    let doc = active_doc(world);
    world
        .app()
        .owner
        .rename_active_spatial_sketch_for_test(doc, "FreeLines");
    world.pump(Vec::new());
    assert_eq!(active_spatial_sketch(world).name(), Some("FreeLines"));
}

#[given(
    "the user creates separate lines from (-50, -20, 80) to (-20, -20, 80) mm and from (20, -20, 80) to (40, 10, 90) mm"
)]
fn create_free_lines_segments(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_line_for_test(doc, FREE_LINE_ONE_START, FREE_LINE_ONE_END);
    world
        .app()
        .owner
        .add_spatial_line_for_test(doc, FREE_LINE_TWO_START, FREE_LINE_TWO_END);
    frame_view(world, [-0.5, -0.5, 8.5], [-0.5, 3.0, 22.0]);
}

#[when("the user clicks Command Search and types \"Perpendicular\"")]
fn click_command_search_and_type_perpendicular(world: &mut ApplicationWorld) {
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
    let events: Vec<_> = "Perpendicular"
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

#[then("the first command result is Perpendicular under 3D Sketch > Constrain")]
fn first_result_perpendicular_3d_sketch(world: &mut ApplicationWorld) {
    let y_first = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("3DSketch>Constrain>Perpendicular"))
        .map(|run| run.minimum[1])
        .unwrap_or_else(|| {
            panic!(
                "expected 3D Sketch > Constrain > Perpendicular in {:?}",
                world.frame.runs
            )
        });
    let y_other = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            run.text.contains("Route>Constrain>Perpendicular")
                || (run.text.contains("Sketch>Constrain>Perpendicular")
                    && !run.text.contains("3DSketch"))
        })
        .map(|run| run.minimum[1])
        .fold(f32::INFINITY, f32::min);
    assert!(
        y_first < y_other,
        "expected 3D Sketch > Constrain > Perpendicular first ({y_first} < {y_other})"
    );
}

#[then("another result is Perpendicular under Route > Constrain")]
fn another_result_route_constrain(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text.contains("Route>Constrain>Perpendicular")),
        "expected Route > Constrain > Perpendicular in {:?}",
        world.frame.runs
    );
}

#[then("another result is Perpendicular under Sketch > Constrain")]
fn another_result_sketch_constrain(world: &mut ApplicationWorld) {
    assert!(
        world.frame.runs.iter().any(|run| {
            run.text.contains("Sketch>Constrain>Perpendicular") && !run.text.contains("3DSketch")
        }),
        "expected Sketch > Constrain > Perpendicular in {:?}",
        world.frame.runs
    );
}

#[when("the user clicks the 3D Sketch result")]
fn click_3d_sketch_search_result(world: &mut ApplicationWorld) {
    let center = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("3DSketch>Constrain>Perpendicular"))
        .map(|run| run.center())
        .unwrap_or_else(|| {
            panic!(
                "expected 3D Sketch > Constrain > Perpendicular in {:?}",
                world.frame.runs
            )
        });
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("the Perpendicular command is active")]
fn perpendicular_command_is_active(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).perpendicular_active,
        "expected Perpendicular command active"
    );
}

#[when("the user clicks Perpendicular")]
fn click_perpendicular_in_gallery(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world
        .run_in_window("##application-ribbon", "Perpendicular")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
    assert!(
        spatial_state(world).perpendicular_active,
        "expected Perpendicular command active"
    );
}

#[then("the Constrain gallery remains open")]
fn constrain_gallery_remains_open(world: &mut ApplicationWorld) {
    world.run_in_window("##application-ribbon", "Perpendicular");
}

#[then("the selected segment appears green")]
fn selected_segment_appears_green(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).perpendicular_has_first,
        "expected first segment picked in Perpendicular mode"
    );
    let sketch = active_spatial_sketch(world);
    let ((a, b), _) = two_line_endpoints(&sketch);
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        has_green_segment(&overlay, a, b),
        "expected selected segment highlighted green"
    );
}

#[then("the status prompt still reads \"Select line, plane or axis\"")]
fn status_prompt_still_select_second(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt;
    assert_eq!(prompt.as_deref(), Some("Select line, plane or axis"));
    world.expect_text("Select line, plane or axis");
}

#[then("the segment appears blue")]
#[then("the first segment appears blue")]
fn segment_appears_blue(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    if !st.perpendicular_active {
        assert!(st.selected_line.is_some(), "expected first segment selected blue");
        return;
    }
    assert!(
        st.perpendicular_has_first,
        "expected first segment picked in Perpendicular mode"
    );
    let sketch = active_spatial_sketch(world);
    let ((a, b), _) = two_line_endpoints(&sketch);
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        has_blue_segment(&overlay, a, b),
        "expected selected segment highlighted blue"
    );
}

#[then("no Perpendicular relation is created")]
fn no_perpendicular_relation_created(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(
        sketch.perpendicular_constraints().is_empty(),
        "expected no 3D Perpendicular constraints"
    );
}

#[given("the active 3D sketch contains two separate line segments with different directions")]
fn contains_two_separate_nonperp_lines(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 2, "expected 2 3D line segments");
    assert!(
        sketch.perpendicular_constraints().is_empty(),
        "expected no perpendicular constraints initially"
    );
    let ((a, b), (c, d)) = two_line_endpoints(&sketch);
    let u1 = unit_dir(a, b);
    let u2 = unit_dir(c, d);
    assert!(
        dot3(u1, u2).abs() > 0.1,
        "expected non-perpendicular starting directions"
    );
}

#[given("Perpendicular is active")]
fn perpendicular_is_active(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::StartPerpendicularFromSearch);
    assert!(
        spatial_state(world).perpendicular_active,
        "expected Perpendicular command active"
    );
}

#[then("the line geometry changes position and direction")]
fn line_geometry_changes_position_and_direction(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(
        sketch.perpendicular_constraints().len(),
        1,
        "expected one 3D Perpendicular constraint"
    );
    let ((a, b), (c, d)) = two_line_endpoints(&sketch);
    let u1 = unit_dir(a, b);
    let u2 = unit_dir(c, d);
    assert!(
        dot3(u1, u2).abs() < 1e-6,
        "expected perpendicular directions, dot = {}",
        dot3(u1, u2)
    );
    assert!(
        dist3(c, FREE_LINE_TWO_START) > 0.1 && dist3(d, FREE_LINE_TWO_END) > 0.1,
        "expected second segment endpoints to move"
    );
}

#[then("the command remains active for another selection")]
fn perpendicular_remains_active(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.perpendicular_active, "expected Perpendicular active");
    assert!(
        !st.perpendicular_has_first,
        "expected Perpendicular ready for a fresh first selection"
    );
}

#[then("the perpendicular relation remains applied to both lines")]
fn perpendicular_relation_remains_applied(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(
        sketch.perpendicular_constraints().len(),
        1,
        "expected one 3D Perpendicular constraint"
    );
    let ((a, b), (c, d)) = two_line_endpoints(&sketch);
    let u1 = unit_dir(a, b);
    let u2 = unit_dir(c, d);
    assert!(
        dot3(u1, u2).abs() < 1e-6,
        "expected perpendicular relation preserved, dot = {}",
        dot3(u1, u2)
    );
}

#[given("the user finishes FreeLines and creates a 3D sketch named \"PerpendicularPair\"")]
fn finish_free_lines_and_create_perpendicular_pair(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Finish);
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    let doc = active_doc(world);
    world
        .app()
        .owner
        .rename_active_spatial_sketch_for_test(doc, "PerpendicularPair");
    world.pump(Vec::new());
    assert_eq!(
        active_spatial_sketch(world).name(),
        Some("PerpendicularPair")
    );
}

#[given(
    "the user creates connected lines from (80, 40, 80) to (110, 40, 80) mm and from (80, 40, 80) to (80, 70, 80) mm"
)]
fn create_connected_perpendicular_pair(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_line_for_test(doc, PAIR_CORNER, PAIR_LINE_ONE_END);
    world
        .app()
        .owner
        .add_spatial_line_for_test(doc, PAIR_CORNER, PAIR_LINE_TWO_END);
    frame_view(world, [9.5, 5.5, 8.0], [9.5, 8.5, 22.0]);
}

#[given("the user applies Perpendicular to those two lines and exits the command")]
fn apply_perpendicular_and_exit(world: &mut ApplicationWorld) {
    click_perpendicular_in_gallery(world);
    let sketch = active_spatial_sketch(world);
    let ((a, b), (c, d)) = two_line_endpoints(&sketch);
    click_model_point(world, midpoint(a, b));
    click_model_point(world, midpoint(c, d));
    press_key(world, ViewportPhysicalKey::Escape);
}

#[when("the user clicks one of the related lines")]
fn click_one_of_related_lines(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let ((a, b), _) = two_line_endpoints(&sketch);
    click_model_point(world, midpoint(a, b));
}

#[then("the status reports one constraint")]
fn status_reports_one_constraint_perp(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt;
    assert_eq!(prompt.as_deref(), Some("1 constraints"));
    world.expect_text("1 constraints");
}

#[then("both related lines are highlighted green")]
fn both_related_lines_highlighted_green(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let ((a, b), (c, d)) = two_line_endpoints(&sketch);
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        has_green_segment(&overlay, a, b),
        "expected first perpendicular line highlighted green"
    );
    assert!(
        has_green_segment(&overlay, c, d),
        "expected second perpendicular line highlighted green"
    );
}

#[then("a red angular relation glyph appears beside the geometry")]
fn red_angular_relation_glyph_appears(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let st = spatial_state(world);
    assert!(
        !st.visible_perpendicular_glyphs.is_empty(),
        "expected visible perpendicular glyph"
    );
    let ((a, b), _) = two_line_endpoints(&sketch);
    let mid = midpoint(a, b);
    let expected = [mid[0], mid[1] + 0.30, mid[2]];
    let overlay = world.app().owner.datum_overlay_for_test();
    let red_glyph_segs = overlay
        .axes
        .iter()
        .filter(|ax| {
            let m = midpoint(ax.endpoints[0], ax.endpoints[1]);
            ax.color.r > 0.85 && ax.color.g < 0.35 && ax.color.b < 0.35 && dist3(m, expected) < 0.35
        })
        .count();
    assert_eq!(
        red_glyph_segs, 2,
        "expected red angular perpendicular glyph (2 segments) beside relation, saw {red_glyph_segs}"
    );
}
