// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Parallel (`sketch3d/parallel`).
#[path = "helpers.rs"]
mod helpers;

use super::super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportPhysicalKey};

#[given(
    "the user creates two separate unconstrained 3D lines from (0, 0, 0) to (10, 20, 30) mm and from (30, 0, 0) to (45, 5, 10) mm"
)]
fn create_two_nonparallel_3d_lines(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_line_for_test(doc, LINE_ONE_START, LINE_ONE_END);
    world
        .app()
        .owner
        .add_spatial_line_for_test(doc, LINE_TWO_START, LINE_TWO_END);
    frame_parallel_view(world);
}

#[given("it contains two separate unconstrained line segments with different directions")]
fn contains_two_separate_unconstrained_nonparallel_lines(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 2, "expected 2 3D line segments");
    assert!(
        sketch.parallel_constraints().is_empty(),
        "expected no parallel constraints initially"
    );
    let ((a, b), (c, d)) = two_line_endpoints(&sketch);
    let u1 = unit_dir(a, b);
    let u2 = unit_dir(c, d);
    assert!(
        cross_norm(u1, u2) > 0.1,
        "expected nonparallel line directions"
    );
}

#[when("the user clicks Parallel in the 3D Sketch ribbon's Constrain panel")]
fn click_parallel_in_constrain_panel(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world
        .run_in_window("##application-ribbon", "Parallel")
        .center();
    click_pixel(world, diagnostics::pointer_pixels(center));
    assert!(
        spatial_state(world).parallel_active,
        "expected Parallel command active"
    );
}

#[then("the first segment is highlighted blue")]
fn first_segment_highlighted_blue(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).parallel_has_first,
        "expected first line picked in Parallel mode"
    );
    let sketch = active_spatial_sketch(world);
    let ((a, b), _) = two_line_endpoints(&sketch);
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        has_blue_segment(&overlay, a, b),
        "expected first segment highlighted blue"
    );
}

#[then("the line directions change until the segments appear parallel")]
#[then("the parallel relation remains applied to the two lines")]
fn lines_are_parallel(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(
        sketch.parallel_constraints().len(),
        1,
        "expected one 3D Parallel constraint"
    );
    let ((a, b), (c, d)) = two_line_endpoints(&sketch);
    let u1 = unit_dir(a, b);
    let u2 = unit_dir(c, d);
    let cross = cross_norm(u1, u2);
    assert!(
        cross < 1e-6,
        "expected parallel line directions, cross norm = {cross}"
    );
}

#[then("the Parallel command remains active for another selection")]
fn parallel_remains_active(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.parallel_active, "expected Parallel command active");
    assert!(
        !st.parallel_has_first,
        "expected Parallel ready for a fresh first selection"
    );
}

#[given("the user applies Parallel to the two lines and exits the command")]
fn apply_parallel_and_exit(world: &mut ApplicationWorld) {
    click_parallel_in_constrain_panel(world);
    let sketch = active_spatial_sketch(world);
    let ((a, b), (c, d)) = two_line_endpoints(&sketch);
    click_model_point(world, midpoint(a, b));
    click_model_point(world, midpoint(c, d));
    press_key(world, ViewportPhysicalKey::Escape);
}

#[given("its two lines are constrained parallel")]
fn two_lines_are_constrained_parallel(world: &mut ApplicationWorld) {
    lines_are_parallel(world);
}

#[when("the user clicks Show Constraints in the 3D Sketch ribbon's Constrain panel")]
fn click_show_constraints_in_constrain_panel(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    if !world
        .frame
        .runs
        .iter()
        .any(|run| run.text.contains("ShowConstraints"))
    {
        let constrain = world
            .run_in_window("##application-ribbon", "Constrain")
            .center();
        click_pixel(world, diagnostics::pointer_pixels(constrain));
    }
    let center = world.run("ShowConstraints").center();
    click_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("the status reports \"1 constraints\"")]
fn status_reports_one_constraint(world: &mut ApplicationWorld) {
    let prompt = spatial_state(world).status_prompt;
    assert_eq!(prompt.as_deref(), Some("1 constraints"));
    world.expect_text("1 constraints");
}

#[then("both related lines are highlighted")]
fn both_related_lines_highlighted(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let ((a, b), (c, d)) = two_line_endpoints(&sketch);
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        has_blue_segment(&overlay, a, b),
        "expected first parallel line highlighted"
    );
    assert!(
        has_blue_segment(&overlay, c, d),
        "expected second parallel line highlighted"
    );
}

#[then("a red double-slash glyph appears beside the relation")]
fn red_double_slash_glyph_appears(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let st = spatial_state(world);
    assert!(
        !st.visible_parallel_glyphs.is_empty(),
        "expected visible parallel glyph"
    );
    let ((a, b), _) = two_line_endpoints(&sketch);
    let mid = midpoint(a, b);
    let expected = [mid[0], mid[1] + 0.30, mid[2]];
    let overlay = world.app().owner.datum_overlay_for_test();
    let red_slashes = overlay
        .axes
        .iter()
        .filter(|ax| {
            let m = midpoint(ax.endpoints[0], ax.endpoints[1]);
            ax.color.r > 0.85 && ax.color.g < 0.35 && ax.color.b < 0.35 && dist3(m, expected) < 0.35
        })
        .count();
    assert_eq!(
        red_slashes, 2,
        "expected red double-slash glyph (2 segments) beside parallel relation, saw {red_slashes}"
    );
}

#[then("the relation glyph remains visible")]
fn relation_glyph_remains_visible(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let st = spatial_state(world);
    if !st.visible_axis_glyphs.is_empty() && sketch.lines().len() == 1 {
        let (a, b) = sketch
            .line_endpoints(&sketch.lines()[0])
            .expect("line endpoints");
        let mid = midpoint(a, b);
        let expected = [mid[0], mid[1] + 0.35, mid[2]];
        let overlay = world.app().owner.datum_overlay_for_test();
        let glyph_segs = overlay
            .axes
            .iter()
            .filter(|ax| {
                let m = midpoint(ax.endpoints[0], ax.endpoints[1]);
                ax.color.r > 0.85 && ax.color.g > 0.70 && dist3(m, expected) < 0.35
            })
            .count();
        assert!(
            glyph_segs >= 2,
            "expected axis relation glyph to remain visible near {expected:?}, saw {glyph_segs}"
        );
        return;
    }
    let has_glyph =
        !st.visible_parallel_glyphs.is_empty() || !st.visible_perpendicular_glyphs.is_empty();
    assert!(
        has_glyph,
        "expected relation glyph to remain visible after Escape"
    );
    let ((a, b), _) = two_line_endpoints(&sketch);
    let mid = midpoint(a, b);
    let expected = [mid[0], mid[1] + 0.30, mid[2]];
    let overlay = world.app().owner.datum_overlay_for_test();
    let glyph_segs = overlay
        .axes
        .iter()
        .filter(|ax| {
            let m = midpoint(ax.endpoints[0], ax.endpoints[1]);
            ax.color.r > 0.85 && ax.color.g > 0.85 && ax.color.b > 0.85 && dist3(m, expected) < 0.25
        })
        .count();
    assert_eq!(
        glyph_segs, 2,
        "expected relation glyph (2 segments) to remain visible after Escape, saw {glyph_segs}"
    );
}

#[when("the user clicks Command Search and types \"Parallel\"")]
fn click_command_search_and_type_parallel(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    world.observed_counts = vec![sketch.lines().len(), sketch.arcs().len()];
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
    let events: Vec<_> = "Parallel"
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

#[then("the first \"Parallel\" command result appears under \"3D Sketch > Constrain > Parallel\"")]
fn first_parallel_command_result(world: &mut ApplicationWorld) {
    let y_first = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("3DSketch>Constrain>Parallel"))
        .map(|run| run.minimum[1])
        .unwrap_or_else(|| {
            panic!(
                "expected 3D Sketch > Constrain > Parallel in {:?}",
                world.frame.runs
            )
        });
    let y_other = world
        .frame
        .runs
        .iter()
        .filter(|run| run.text.contains("ParalleltoLinethroughPoint"))
        .map(|run| run.minimum[1])
        .fold(f32::INFINITY, f32::min);
    assert!(
        y_first < y_other,
        "expected 3D Sketch > Constrain > Parallel first ({y_first} < {y_other})"
    );
}

#[then("two additional command results are named \"Parallel to Line through Point\"")]
fn two_additional_parallel_axis_results(world: &mut ApplicationWorld) {
    let count = world
        .frame
        .runs
        .iter()
        .filter(|run| run.text.contains("ParalleltoLinethroughPoint"))
        .count();
    assert_eq!(
        count, 2,
        "expected 2 Parallel to Line through Point results, saw {count}"
    );
}

#[then("one additional result path begins with \"3D Model > Work Features > Axis\"")]
fn one_result_3d_model_work_axis(world: &mut ApplicationWorld) {
    assert!(
        world.frame.runs.iter().any(|run| {
            run.text.contains("ParalleltoLinethroughPoint")
                && run.text.contains("3DModel>WorkFeatures>Axis")
        }),
        "expected 3D Model > Work Features > Axis result in {:?}",
        world.frame.runs
    );
}

#[then("the other additional result path begins with \"3D Sketch > Work Features > Axis\"")]
fn other_result_3d_sketch_work_axis(world: &mut ApplicationWorld) {
    assert!(
        world.frame.runs.iter().any(|run| {
            run.text.contains("ParalleltoLinethroughPoint")
                && run.text.contains("3DSketch>WorkFeatures>Axis")
        }),
        "expected 3D Sketch > Work Features > Axis result in {:?}",
        world.frame.runs
    );
}

#[given("the user creates and edits 3D Sketch1 with the 3D Sketch ribbon visible")]
#[given("the user creates and edits 3D Sketch1 with the 3D Sketch ribbon active")]
fn create_and_edit_3d_sketch1_with_ribbon(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    assert_eq!(active_spatial_sketch(world).name(), Some("3D Sketch1"));
    world.pump(Vec::new());
    world.run_in_window("##application-ribbon", "Finish3DSketch");
    world.run_in_window("##application-ribbon", "Parallel");
}

#[when("the user hovers over Parallel in the 3D Sketch ribbon's Constrain panel")]
fn hover_parallel_in_constrain_panel(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world
        .run_in_window("##application-ribbon", "Parallel")
        .center();
    hover_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("the tooltip says Parallel constrains selected linear geometry to lie parallel")]
fn tooltip_describes_parallel(world: &mut ApplicationWorld) {
    world.expect_text("Parallel");
    world.expect_text("Constrains selected linear geometry to lie parallel");
}

#[then(
    "the tooltip lists sketch geometry, axes, planes, spline handles, and model geometry as possible inputs"
)]
fn tooltip_lists_parallel_inputs(world: &mut ApplicationWorld) {
    world.expect_text("sketch geometry, axes, planes, spline handles, or model geometry");
}
