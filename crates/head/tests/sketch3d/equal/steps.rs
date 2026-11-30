// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Equal (`sketch3d/equal`).
#[path = "helpers.rs"]
mod helpers;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_viewport::ViewportPhysicalKey;

#[given(
    "the user creates separate lines from (-50, -30, 0) to (-10, -30, 0) mm and from (10, -30, 0) to (25, -30, 0) mm"
)]
fn create_separate_unequal_lines(world: &mut ApplicationWorld) {
    frame_front_view(world);
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, SEP_LONG_A);
    click_model_point(world, SEP_LONG_B);
    press_key(world, ViewportPhysicalKey::Escape);
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, SEP_SHORT_A);
    click_model_point(world, SEP_SHORT_B);
    press_key(world, ViewportPhysicalKey::Escape);
    assert_eq!(active_spatial_sketch(world).lines().len(), 2);
}

#[given(
    "the user creates connected lines from (-30, -20, 0) to (0, 0, 0) mm and from (0, 0, 0) to (20, 0, 0) mm"
)]
fn create_connected_unequal_lines(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, CONN_DIAG_A);
    click_model_point(world, CONN_SHARED);
    click_model_point(world, CONN_HORIZ_B);
    press_key(world, ViewportPhysicalKey::Escape);
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 4);
    assert_eq!(
        sketch.lines()[2].endpoints[1],
        sketch.lines()[3].endpoints[0]
    );
}

#[given(
    "the user creates three-point arcs through (20, -10, 0), (30, 10, 0), (40, -10, 0) mm and through (50, -10, 0), (55, 0, 0), (60, -10, 0) mm"
)]
fn create_two_unequal_arcs(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::StartArcThreePoint);
    click_model_point(world, ARC_LARGE_START);
    click_model_point(world, ARC_LARGE_END);
    click_model_point(world, ARC_LARGE_THROUGH);
    click_model_point(world, ARC_SMALL_START);
    click_model_point(world, ARC_SMALL_END);
    click_model_point(world, ARC_SMALL_THROUGH);
    while spatial_state(world).arc_mode.is_some() {
        press_key(world, ViewportPhysicalKey::Escape);
    }
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.arcs().len(), 2);
    world.observed_counts = vec![sketch.lines().len(), sketch.arcs().len()];
}

#[when("the user clicks Command Search and types \"Equal\"")]
fn click_command_search_and_type_equal(world: &mut ApplicationWorld) {
    click_command_search_and_type(world, "Equal");
}

#[then("the top visible result is \"Equal\" under \"3D Sketch > Constrain > Equal\"")]
fn top_result_is_3d_equal(world: &mut ApplicationWorld) {
    let y_3d = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("3DSketch>Constrain>Equal"))
        .unwrap_or_else(|| {
            panic!(
                "expected 3D Sketch > Constrain > Equal in {:?}",
                world.frame.runs
            )
        })
        .minimum[1];
    let y_other = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            (!run.text.contains("3DSketch>Constrain>Equal")
                && run.text.contains("Sketch>Constrain>Equal"))
                || run.text.contains("3DModel>Pattern>Mirror")
        })
        .map(|run| run.minimum[1])
        .fold(f32::INFINITY, f32::min);
    assert!(
        y_3d < y_other,
        "expected 3D Sketch > Constrain > Equal first ({y_3d} < {y_other})"
    );
}

#[then("the next visible result is \"Equal\" under \"Sketch > Constrain > Equal\"")]
fn next_result_is_2d_equal(world: &mut ApplicationWorld) {
    let y_3d = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("3DSketch>Constrain>Equal"))
        .expect("3D Sketch > Constrain > Equal")
        .minimum[1];
    let y_2d = world
        .frame
        .runs
        .iter()
        .find(|run| {
            !run.text.contains("3DSketch>Constrain>Equal")
                && run.text.contains("Sketch>Constrain>Equal")
        })
        .unwrap_or_else(|| {
            panic!(
                "expected Sketch > Constrain > Equal in {:?}",
                world.frame.runs
            )
        })
        .minimum[1];
    assert!(
        y_2d > y_3d,
        "expected 2D Equal after 3D Equal ({y_2d} > {y_3d})"
    );
}

#[then("a further visible result is \"Mirror\" under \"3D Model > Pattern > Mirror\"")]
fn further_result_is_mirror(world: &mut ApplicationWorld) {
    let y_2d = world
        .frame
        .runs
        .iter()
        .find(|run| {
            !run.text.contains("3DSketch>Constrain>Equal")
                && run.text.contains("Sketch>Constrain>Equal")
        })
        .expect("Sketch > Constrain > Equal")
        .minimum[1];
    let y_mirror = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("Mirror") && run.text.contains("3DModel>Pattern>Mirror"))
        .unwrap_or_else(|| {
            panic!(
                "expected Mirror under 3D Model > Pattern > Mirror in {:?}",
                world.frame.runs
            )
        })
        .minimum[1];
    assert!(
        y_mirror > y_2d,
        "expected Mirror after Sketch > Constrain > Equal ({y_mirror} > {y_2d})"
    );
}

#[when("the user clicks the result under \"3D Sketch > Constrain > Equal\"")]
fn click_3d_equal_search_result(world: &mut ApplicationWorld) {
    let center = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("3DSketch>Constrain>Equal"))
        .expect("3D Sketch > Constrain > Equal")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[given("the active 3D sketch contains two separate straight line segments")]
#[given(
    "the active 3D sketch contains two separate straight line segments of visibly different lengths"
)]
fn active_sketch_has_separate_lines(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(sketch.lines().len() >= 2);
    assert!((line_len(&sketch, 0) - line_len(&sketch, 1)).abs() > 1.0);
}

#[given("the active 3D sketch contains visible straight segments")]
#[given("the active 3D sketch contains a visible straight segment")]
fn active_sketch_has_visible_straight_segments(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(!sketch.lines().is_empty());
}

#[given("no constraint already relates the two segments")]
#[given("no relation already constrains their lengths to be equal")]
#[given("no Equal relation already links the arcs")]
fn no_equal_constraint_exists(world: &mut ApplicationWorld) {
    assert!(active_spatial_sketch(world).equal_constraints().is_empty());
}

#[given(
    "the active 3D sketch contains two connected straight segments with visibly different projected lengths"
)]
fn active_sketch_has_connected_lines(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(sketch.lines().len() >= 4);
    assert_eq!(
        sketch.lines()[2].endpoints[1],
        sketch.lines()[3].endpoints[0]
    );
    assert!(line_len(&sketch, 2) > line_len(&sketch, 3) + 1.0);
}

#[given("the viewport shows the sketch in the Front view")]
fn viewport_shows_front_view(world: &mut ApplicationWorld) {
    frame_front_view(world);
}

#[given(
    "the active 3D sketch contains two separate three-point arcs of visibly different projected sizes"
)]
fn active_sketch_has_two_unequal_arcs(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.arcs().len(), 2);
    assert!(sketch.arcs()[0].radius > sketch.arcs()[1].radius * 1.5);
}

#[when("the user clicks the Constrain panel dropdown on the 3D Sketch ribbon")]
#[when("the user clicks the Constrain gallery on the 3D Sketch ribbon")]
fn open_constrain_gallery(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    if !world.window_text("##application-ribbon").contains("Equal") {
        let center = world
            .run_in_window("##application-ribbon", "Constrain")
            .center();
        click_pixel(world, diagnostics::pointer_pixels(center));
    }
    world.run_in_window("##application-ribbon", "Equal");
}

#[when("the user clicks Equal in the gallery")]
#[when("the user clicks Equal")]
fn click_equal_in_gallery(world: &mut ApplicationWorld) {
    let center = world
        .run_in_window("##application-ribbon", "Equal")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("the status prompt reads \"Select first line or arc to make equal\"")]
fn status_prompt_first_equal(world: &mut ApplicationWorld) {
    expect_equal_prompt(world, "Select first line or arc to make equal");
}

#[then(
    "the status prompt reads \"Select second line or arc, or select multiple lines or arcs by pressing Ctrl or Shift\""
)]
#[then(
    "the status prompt still reads \"Select second line or arc, or select multiple lines or arcs by pressing Ctrl or Shift\""
)]
fn status_prompt_second_equal(world: &mut ApplicationWorld) {
    expect_equal_prompt(
        world,
        "Select second line or arc, or select multiple lines or arcs by pressing Ctrl or Shift",
    );
}

#[when("the user clicks the longer segment")]
#[when("the user clicks the straight segment")]
fn click_longer_separate_segment(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let (a, b) = sketch.line_endpoints(&sketch.lines()[0]).expect("line 0");
    click_model_point(world, midpoint(a, b));
}

#[when("the user clicks the shorter segment")]
fn click_shorter_separate_segment(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let (a, b) = sketch.line_endpoints(&sketch.lines()[1]).expect("line 1");
    click_model_point(world, midpoint(a, b));
}

#[then("the shorter segment visibly changes length to match the longer segment")]
fn shorter_matches_longer(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let len0 = line_len(&sketch, 0);
    let len1 = line_len(&sketch, 1);
    assert!(
        len0 > 3.5,
        "expected longer segment length ~4.0 cm, got {len0}"
    );
    assert!(
        (len1 - len0).abs() < 1e-3,
        "expected shorter segment to match longer ({len1} vs {len0})"
    );
    assert_eq!(sketch.equal_constraints().len(), 1);
}

#[when("the user clicks the longer diagonal segment")]
fn click_longer_diagonal(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let (a, b) = sketch.line_endpoints(&sketch.lines()[2]).expect("line 2");
    click_model_point(world, midpoint(a, b));
}

#[when("the user clicks the shorter horizontal segment")]
fn click_shorter_horizontal(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let (a, b) = sketch.line_endpoints(&sketch.lines()[3]).expect("line 3");
    click_model_point(world, midpoint(a, b));
}

#[then("the two segments appear equal in projected length")]
fn connected_segments_equal_length(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let d_len = line_len(&sketch, 2);
    let h_len = line_len(&sketch, 3);
    assert!(
        (d_len - h_len).abs() < 1e-3,
        "expected equal lengths ({d_len} vs {h_len})"
    );
    assert_eq!(sketch.equal_constraints().len(), 1);
}

#[then("the first-selected diagonal appears shorter than it did before the relation")]
fn diagonal_shortened(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let before = dist3(CONN_DIAG_A, CONN_SHARED);
    let after = line_len(&sketch, 2);
    assert!(
        after < before - 1.0,
        "expected diagonal shorter ({after} < {before})"
    );
}

#[given("Equal has accepted a relation and is asking for a first line or arc again")]
fn equal_accepted_relation_from_search(world: &mut ApplicationWorld) {
    open_equal_from_search(world);
    click_longer_separate_segment(world);
    click_shorter_separate_segment(world);
    expect_equal_prompt(world, "Select first line or arc to make equal");
}

#[then("the status prompt remains active for another selection")]
fn status_prompt_remains_active(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).equal_active);
    expect_equal_prompt(world, "Select first line or arc to make equal");
}

#[then("the existing straight segments remain unchanged")]
fn existing_segments_unchanged(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    if sketch.name() == Some("FreeLines") {
        let len0 = line_len(&sketch, 0);
        let len1 = line_len(&sketch, 1);
        assert!(
            (len0 - 3.0).abs() < 1e-6,
            "expected line 0 unchanged, got {len0}"
        );
        assert!(
            (len1 - 14.0_f64.sqrt()).abs() < 1e-6,
            "expected line 1 unchanged, got {len1}"
        );
        assert!(sketch.perpendicular_constraints().is_empty());
        return;
    }
    let len0 = line_len(&sketch, 0);
    let len1 = line_len(&sketch, 1);
    assert!(
        (len0 - 4.0).abs() < 0.15,
        "expected line 0 unchanged (~4.0 cm), got {len0}"
    );
    assert!(
        (len1 - 1.5).abs() < 0.15,
        "expected line 1 unchanged (~1.5 cm), got {len1}"
    );
    assert!(
        (len0 - len1).abs() > 2.0,
        "expected lines still visibly unequal ({len0} vs {len1})"
    );
    assert!(sketch.equal_constraints().is_empty());
}

#[then("the selected curve appears blue")]
fn selected_curve_appears_blue(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).equal_has_first);
    let sketch = active_spatial_sketch(world);
    let (a, b) = sketch.line_endpoints(&sketch.lines()[0]).expect("line 0");
    let overlay = world.app().owner.datum_overlay_for_test();
    let has_blue = overlay.axes.iter().any(|axis| {
        axis.selected
            && axis.color.b > 0.8
            && axis.color.r < 0.35
            && ((dist3(axis.endpoints[0], a) < 1e-4 && dist3(axis.endpoints[1], b) < 1e-4)
                || (dist3(axis.endpoints[0], b) < 1e-4 && dist3(axis.endpoints[1], a) < 1e-4))
    });
    assert!(has_blue, "expected selected first curve highlighted blue");
}

#[then("the pick cue identifies \"1. Curve (3D Sketch1)\"")]
fn pick_cue_identifies_curve(world: &mut ApplicationWorld) {
    let sketch_name = active_spatial_sketch(world)
        .name()
        .unwrap_or("3D Sketch1")
        .to_owned();
    let expected = format!("1. Curve ({sketch_name})");
    assert_eq!(
        spatial_state(world).pick_cue.as_deref(),
        Some(expected.as_str())
    );
    world.expect_text(&expected);
}

#[then("the curve returns to its unselected appearance")]
fn curve_returns_unselected(world: &mut ApplicationWorld) {
    assert!(!spatial_state(world).equal_active);
    assert!(!spatial_state(world).equal_has_first);
    let sketch = active_spatial_sketch(world);
    let (a, b) = sketch.line_endpoints(&sketch.lines()[0]).expect("line 0");
    let overlay = world.app().owner.datum_overlay_for_test();
    let has_purple = overlay.axes.iter().any(|axis| {
        !axis.selected
            && axis.color.r > 0.5
            && axis.color.b > 0.7
            && ((dist3(axis.endpoints[0], a) < 1e-4 && dist3(axis.endpoints[1], b) < 1e-4)
                || (dist3(axis.endpoints[0], b) < 1e-4 && dist3(axis.endpoints[1], a) < 1e-4))
    });
    assert!(has_purple, "expected curve returned to unselected purple");
}

#[then("no Equal relation is created")]
fn no_equal_relation_created(world: &mut ApplicationWorld) {
    assert!(active_spatial_sketch(world).equal_constraints().is_empty());
}

#[when("the user clicks the larger arc")]
fn click_larger_arc(world: &mut ApplicationWorld) {
    click_model_point(world, ARC_LARGE_THROUGH);
}

#[when("the user clicks the smaller arc")]
fn click_smaller_arc(world: &mut ApplicationWorld) {
    click_model_point(world, ARC_SMALL_THROUGH);
}

#[then("the smaller arc visibly grows")]
fn smaller_arc_visibly_grows(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let r_small = sketch.arcs()[1].radius;
    assert!(
        r_small > 1.0,
        "expected smaller arc radius grown > 1.0 cm, got {r_small}"
    );
}

#[then("the arcs appear to have matching projected radii")]
fn arcs_have_matching_radii(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let r0 = sketch.arcs()[0].radius;
    let r1 = sketch.arcs()[1].radius;
    assert!(
        (r0 - r1).abs() < 1e-3,
        "expected matching arc radii ({r0} vs {r1})"
    );
    assert_eq!(sketch.equal_constraints().len(), 1);
}
