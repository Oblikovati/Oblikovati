// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Dimension (`sketch3d/dimension`).
#[path = "helpers.rs"]
mod helpers;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_model::spatial_sketch::{connected_lines_shared_vertex, format_rounded_mm};

#[when("The MCAD Software clicks Command Search and types \"Dimension\"")]
fn click_command_search_and_type_dimension(world: &mut ApplicationWorld) {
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
    type_text(world, "Dimension");
}

#[then("the first visible result is \"Dimension\" under \"3D Sketch > Constrain > Dimension\"")]
fn first_result_is_3d_dimension(world: &mut ApplicationWorld) {
    let first = world
        .frame
        .runs
        .iter()
        .find(|r| r.text.contains("3DSketch>Constrain>Dimension"))
        .unwrap_or_else(|| {
            panic!(
                "expected 3D Sketch > Constrain > Dimension in {:?}",
                world.frame.runs
            )
        });
    let next = world
        .frame
        .runs
        .iter()
        .find(|r| r.text.contains("3DSketch>Format>DrivenDimension"))
        .expect("expected Driven Dimension result");
    assert!(
        first.minimum[1] < next.minimum[1],
        "expected 3D Sketch > Constrain > Dimension above Driven Dimension"
    );
}

#[then(
    "the next visible result is \"Driven Dimension\" under \"3D Sketch > Format > Driven Dimension\""
)]
fn next_result_is_driven_dimension(world: &mut ApplicationWorld) {
    let driven = world
        .frame
        .runs
        .iter()
        .find(|r| r.text.contains("3DSketch>Format>DrivenDimension"))
        .unwrap_or_else(|| {
            panic!(
                "expected 3D Sketch > Format > Driven Dimension in {:?}",
                world.frame.runs
            )
        });
    let route = world
        .frame
        .runs
        .iter()
        .find(|r| r.text.contains("Route>Constrain>Dimension"))
        .expect("expected Route > Constrain > Dimension result");
    assert!(
        driven.minimum[1] < route.minimum[1],
        "expected Driven Dimension above Route > Constrain > Dimension"
    );
}

#[then("another visible result is \"Dimension\" under \"Route > Constrain > Dimension\"")]
fn another_result_is_route_dimension(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|r| r.text.contains("Route>Constrain>Dimension")),
        "expected Route > Constrain > Dimension in {:?}",
        world.frame.runs
    );
}

#[given(
    "the user creates connected lines from (-50, 40, 80) to (-20, 40, 80) mm and from (-20, 40, 80) to (-10, 70, 90) mm"
)]
fn create_dimension_chain_lines(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_line_for_test(doc, LINE1_START, LINE1_END);
    let end_id = active_spatial_sketch(world).lines()[0].endpoints[1];
    world
        .app()
        .owner
        .add_spatial_connected_line_for_test(doc, end_id, LINE2_END);
    world.pump(Vec::new());
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 2);
}

#[given("the user creates a three-point arc through (20, 40, 80), (40, 60, 80), and (60, 40, 80) mm")]
fn create_dimension_chain_arc(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_three_point_arc_for_test(doc, ARC_START, ARC_THROUGH, ARC_END);
    world.pump(Vec::new());
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.arcs().len(), 1);
}

#[given("it contains an undimensioned straight segment")]
fn contains_undimensioned_segment(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(!sketch.lines().is_empty());
    assert!(sketch.dimensions().is_empty());
    world.observed_counts = vec![segment_length_mm(&sketch, 0).round() as usize];
}

#[given("its two straight segments are connected")]
fn two_straight_segments_connected(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(sketch.lines().len() >= 2);
    assert!(
        connected_lines_shared_vertex(sketch.lines()[0], sketch.lines()[1]).is_some(),
        "expected first two lines to share a vertex"
    );
}

#[given("the arc is undimensioned")]
fn arc_is_undimensioned(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.arcs().len(), 1);
    assert!(sketch.dimensions().is_empty());
}

#[given(
    "the 3D sketch named \"DimensionChain\" is active with an undimensioned straight segment"
)]
fn dimension_chain_active_with_segment(world: &mut ApplicationWorld) {
    ensure_dimension_chain_active(world);
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.name(), Some("DimensionChain"));
    assert!(!sketch.lines().is_empty());
    assert!(sketch.dimensions().is_empty());
    world.observed_counts = vec![segment_length_mm(&sketch, 0).round() as usize];
}

#[given("Driven Dimension is enabled")]
fn driven_dimension_enabled(world: &mut ApplicationWorld) {
    if !spatial_state(world).dimension.driven_mode {
        click_ribbon_button(world, "Format", "DrivenDimension");
    }
    assert!(
        spatial_state(world).dimension.driven_mode,
        "expected Driven Dimension mode enabled"
    );
}

#[when("The MCAD Software clicks Dimension in the 3D Sketch ribbon's Constrain panel")]
fn click_dimension_in_constrain_panel(world: &mut ApplicationWorld) {
    click_ribbon_button(world, "Constrain", "Dimension");
    assert!(
        spatial_state(world).dimension.active,
        "expected 3D Sketch Dimension command active"
    );
}

#[then("the status prompt reads \"Select geometry to dimension\"")]
#[then("the status prompt still reads \"Select geometry to dimension\"")]
fn status_prompt_select_geometry_to_dimension(world: &mut ApplicationWorld) {
    let bar = world.window_text("##status-bar");
    assert!(
        bar.contains("Selectgeometrytodimension"),
        "expected 'Select geometry to dimension' in status bar, got {bar:?}"
    );
}

#[when("The MCAD Software clicks the segment")]
#[when("The MCAD Software clicks the straight segment")]
#[when("The MCAD Software clicks the first segment")]
fn click_first_segment(world: &mut ApplicationWorld) {
    click_model_point(world, LINE1_MID);
}

#[when("The MCAD Software clicks the second segment")]
fn click_second_segment(world: &mut ApplicationWorld) {
    click_model_point(world, LINE2_MID);
}

#[when("The MCAD Software clicks the arc")]
fn click_arc(world: &mut ApplicationWorld) {
    click_model_point(world, ARC_THROUGH);
}

#[then("the segment is highlighted")]
fn segment_is_highlighted(world: &mut ApplicationWorld) {
    let update = world.app().owner.datum_overlay_for_test();
    assert!(
        update.axes.iter().any(|axis| axis.selected),
        "expected selected segment highlighted in datum overlay"
    );
}

#[when("The MCAD Software clicks a location for the dimension annotation")]
fn click_length_annotation_location(world: &mut ApplicationWorld) {
    click_model_point(world, LENGTH_ANNOTATION_POS);
}

#[when("The MCAD Software clicks a location for the angular annotation")]
fn click_angular_annotation_location(world: &mut ApplicationWorld) {
    click_model_point(world, ANGLE_ANNOTATION_POS);
}

#[when("The MCAD Software clicks a location for the radius annotation")]
fn click_radius_annotation_location(world: &mut ApplicationWorld) {
    click_model_point(world, RADIUS_ANNOTATION_POS);
}

#[then("an inline editor titled \"Edit Dimension : d0\" appears")]
fn inline_editor_edit_dimension_d0_appears(world: &mut ApplicationWorld) {
    let editor = spatial_state(world).dimension.editor;
    assert!(editor.open, "expected inline dimension editor open");
    assert_eq!(editor.title, "Edit Dimension : d0");
}

#[then("the inline editor title is \"Driven Dimension : d0\"")]
fn inline_editor_driven_dimension_d0_appears(world: &mut ApplicationWorld) {
    let editor = spatial_state(world).dimension.editor;
    assert!(editor.open, "expected inline driven dimension editor open");
    assert_eq!(editor.title, "Driven Dimension : d0");
}

#[then("the editor contains a generated value in millimeters")]
#[then("the inline editor contains a generated radius value in millimeters")]
fn editor_contains_generated_mm(world: &mut ApplicationWorld) {
    let editor = spatial_state(world).dimension.editor;
    assert!(editor.open);
    assert!(
        editor.value_text.ends_with("mm"),
        "expected millimeter value in editor, got {:?}",
        editor.value_text
    );
}

#[then("the inline editor contains a generated value in degrees")]
fn editor_contains_generated_deg(world: &mut ApplicationWorld) {
    let editor = spatial_state(world).dimension.editor;
    assert!(editor.open);
    assert!(
        editor.value_text.ends_with("deg"),
        "expected degree value in editor, got {:?}",
        editor.value_text
    );
}

#[then("the inline editor opens with a generated value selected")]
#[then("the inline editor opens with the current value selected")]
fn inline_editor_opens_with_value_selected(world: &mut ApplicationWorld) {
    let editor = spatial_state(world).dimension.editor;
    assert!(editor.open, "expected inline editor open");
    assert!(
        !editor.value_text.is_empty(),
        "expected non-empty value in inline editor"
    );
}

#[when("The MCAD Software clicks the green check control to confirm the generated value")]
fn click_green_check_confirm(world: &mut ApplicationWorld) {
    click_editor_button(world, "OK");
}

#[when(expr = "The MCAD Software enters {string} and clicks the green check control")]
fn enter_value_and_click_green_check(world: &mut ApplicationWorld, value: String) {
    clear_and_type_in_editor(world, &value);
    click_editor_button(world, "OK");
}

#[when("The MCAD Software closes the editor with its close control without changing the value")]
#[when("The MCAD Software closes the editor with its X control without changing the generated value")]
fn close_editor_with_x(world: &mut ApplicationWorld) {
    click_editor_button(world, "X");
}

#[when("The MCAD Software double-clicks the dimension annotation")]
fn double_click_dimension_annotation(world: &mut ApplicationWorld) {
    let ann = spatial_state(world)
        .dimension
        .annotations
        .first()
        .cloned()
        .expect("expected a visible dimension annotation");
    let center = world
        .run_in_window("##spatial-dimension-labels", &ann.label)
        .center();
    world.double_click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

#[then("the dimension annotation displays its rounded value")]
fn dimension_annotation_displays_rounded_value(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let dim = sketch
        .dimensions()
        .first()
        .expect("expected committed dimension");
    let expected = format_rounded_mm(dim.value);
    assert_eq!(dim.display_label(), expected);
    assert!(
        world
            .window_text("##spatial-dimension-labels")
            .contains(&expected),
        "expected {expected:?} in dimension labels"
    );
}

#[then("the dimension annotation displays 10")]
#[then("the dimension annotation still displays 10")]
fn dimension_annotation_displays_10(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let dim = sketch
        .dimensions()
        .first()
        .expect("expected committed dimension");
    assert_eq!(dim.display_label(), "10");
    assert!(
        world
            .window_text("##spatial-dimension-labels")
            .contains("10"),
        "expected '10' in dimension labels"
    );
}

#[then("the angular annotation displays 90.00")]
fn angular_annotation_displays_90_00(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let dim = sketch
        .dimensions()
        .first()
        .expect("expected committed angular dimension");
    assert_eq!(dim.display_label(), "90.00");
    assert!(
        world
            .window_text("##spatial-dimension-labels")
            .contains("90.00"),
        "expected '90.00' in dimension labels"
    );
}

#[then("the radius annotation displays 5")]
fn radius_annotation_displays_5(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let dim = sketch
        .dimensions()
        .first()
        .expect("expected committed radius dimension");
    assert_eq!(dim.display_label(), "5");
    assert!(
        world
            .window_text("##spatial-dimension-labels")
            .contains('5'),
        "expected '5' in dimension labels"
    );
}

#[then("the segment changes to satisfy the dimension")]
fn segment_changes_to_satisfy_dimension(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let len = segment_length_mm(&sketch, 0);
    assert!(
        (len - 10.0).abs() < 1e-3,
        "expected segment length 10 mm, got {len}"
    );
    world.observed_counts = vec![len.round() as usize];
}

#[then("the segment remains unchanged")]
#[then("the segment remains visibly unchanged")]
fn segment_remains_unchanged(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let len = segment_length_mm(&sketch, 0);
    let expected = world.observed_counts.first().copied().unwrap_or(30) as f64;
    assert!(
        (len - expected).abs() < 1e-2,
        "expected segment length ~{expected} mm, got {len}"
    );
}

#[then("the connected segments adjust to satisfy the angle")]
fn connected_segments_adjust_angle(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let angle = connected_angle_deg(&sketch);
    assert!(
        (angle - 90.0).abs() < 1e-2,
        "expected included angle 90 deg, got {angle}"
    );
}

#[then("the arc changes to satisfy the radius")]
fn arc_changes_to_satisfy_radius(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let arc = sketch.arcs().first().expect("expected arc");
    let radius_mm = arc.radius * 10.0;
    assert!(
        (radius_mm - 5.0).abs() < 1e-3,
        "expected arc radius 5 mm, got {radius_mm}"
    );
}

#[then("Dimension remains active for another selection")]
fn dimension_remains_active(world: &mut ApplicationWorld) {
    let dim = spatial_state(world).dimension;
    assert!(dim.active, "expected Dimension tool still active");
    assert!(!dim.editor.open, "expected inline editor closed");
}

#[then("the dimension annotation remains visible")]
fn dimension_annotation_remains_visible(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(!sketch.dimensions().is_empty());
    assert!(!spatial_state(world).dimension.annotations.is_empty());
}

#[then("a green parenthesized dimension annotation appears on the segment")]
#[then("the parenthesized dimension annotation remains visible")]
fn green_parenthesized_annotation_visible(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let dim = sketch
        .dimensions()
        .first()
        .expect("expected committed driven dimension");
    assert!(dim.driven, "expected dimension marked driven");
    let label = dim.display_label();
    assert!(
        label.starts_with('(') && label.ends_with(')'),
        "expected parenthesized label, got {label:?}"
    );
    assert!(
        world
            .window_text("##spatial-dimension-labels")
            .contains(&label),
        "expected {label:?} in dimension labels"
    );
}
