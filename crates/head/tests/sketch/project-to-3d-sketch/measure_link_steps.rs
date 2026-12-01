// SPDX-License-Identifier: GPL-2.0-only
//! Measurement, Break Link, and Undo/Redo steps for `project-to-3d-sketch`.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers as h;
use cucumber::{given, then, when};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};

#[given(
    "the user projects Sketch3 onto the circular target face at Z -9.617 mm and finishes the sketch"
)]
fn given_project_sketch3_and_finish(world: &mut ApplicationWorld) {
    h::project_sketch3_and_finish(world);
}

#[given("3D Sketch2 is expanded")]
fn given_3d_sketch2_expanded(world: &mut ApplicationWorld) {
    world.expect_text("3D Sketch2");
    world.expect_text("Project from Sketch3");
}

#[when("the user hides `Sketch3` and `Solid1` and enlarges the remaining curves")]
fn when_hide_sketch3_and_solid1_and_enlarge(world: &mut ApplicationWorld) {
    h::set_sketch_visibility(world, "Sketch3", false);
    h::set_solid1_visibility(world, false);
    world.pump(Vec::new());
}

#[given("the user hides `Sketch3` and `Solid1`")]
fn given_hide_sketch3_and_solid1(world: &mut ApplicationWorld) {
    h::set_sketch_visibility(world, "Sketch3", false);
    h::set_solid1_visibility(world, false);
    world.pump(Vec::new());
}

#[when("the user selects `Project from Sketch3`")]
fn when_select_project_from_sketch3(world: &mut ApplicationWorld) {
    world.click_text("Project from Sketch3");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("both remaining circular outlines highlight")]
fn then_both_circular_outlines_highlight(world: &mut ApplicationWorld) {
    let selected_child = world
        .state()
        .browser
        .as_ref()
        .and_then(|b| {
            b.projected_2d_sketches
                .iter()
                .find(|r| r.label == "Project from Sketch3")
        })
        .is_some_and(|r| r.selected);
    assert!(selected_child, "expected Project from Sketch3 row selected");
    assert_eq!(
        h::spatial_circle_count(world, "3D Sketch2"),
        2,
        "expected 2 circular curves in 3D Sketch2"
    );
    let overlays = world
        .app()
        .owner
        .datum_planes_for_view_test()
        .expect("datum overlays");
    let highlighted_segments = overlays.axes.iter().filter(|a| a.selected).count();
    assert!(
        highlighted_segments >= 128,
        "expected both 64-segment circular outlines highlighted, got {highlighted_segments}"
    );
}

#[when("the user measures the outer and inner curves")]
fn when_measure_outer_and_inner_curves(world: &mut ApplicationWorld) {
    h::start_part_measure(world);
    h::click_model_point(world, h::OUTER_CIRCLE_POINT_CM);
    h::click_model_point(world, h::INNER_CIRCLE_POINT_CM);
}

#[then("their diameters are 8.000 mm and 4.000 mm")]
fn then_diameters_8_and_4(world: &mut ApplicationWorld) {
    let rows = world
        .state()
        .measure
        .as_ref()
        .expect("expected active Measure panel")
        .rows
        .join("\n");
    assert!(
        rows.contains("Diameter 8.000 mm") && rows.contains("Diameter 4.000 mm"),
        "expected diameters 8.000 mm and 4.000 mm, got:\n{rows}"
    );
}

#[then("both global centers are (5.000, 6.200, -9.617) mm within displayed precision")]
fn then_global_centers_match(world: &mut ApplicationWorld) {
    let rows = world
        .state()
        .measure
        .as_ref()
        .expect("expected active Measure panel")
        .rows
        .clone();
    let count = rows
        .iter()
        .filter(|r| r.contains("Center (5.000, 6.200, -9.617) mm"))
        .count();
    assert_eq!(
        count, 2,
        "expected two centers at (5.000, 6.200, -9.617) mm, got: {rows:?}"
    );
}

#[then("center distance is 0.000 mm and minimum curve distance is 2.000 mm")]
fn then_center_and_min_distance(world: &mut ApplicationWorld) {
    let rows = world
        .state()
        .measure
        .as_ref()
        .expect("expected active Measure panel")
        .rows
        .join("\n");
    assert!(
        rows.contains("Center Distance 0.000 mm") && rows.contains("Minimum Distance 2.000 mm"),
        "expected Center Distance 0.000 mm and Minimum Distance 2.000 mm, got:\n{rows}"
    );
}

#[given("the user is editing 3D Sketch2")]
fn given_editing_3d_sketch2(world: &mut ApplicationWorld) {
    h::edit_spatial_sketch(world, "3D Sketch2");
}

#[given("its `Project from Sketch3` child is present")]
fn given_project_from_sketch3_present(world: &mut ApplicationWorld) {
    assert!(
        h::has_projection_child(world, "Project from Sketch3"),
        "expected `Project from Sketch3` child present"
    );
}

#[when("the user chooses Break Link from that child's context menu")]
fn when_choose_break_link_from_context_menu(world: &mut ApplicationWorld) {
    let center = world.run("Project from Sketch3").center();
    let pos = diagnostics::pointer_pixels(center);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: pos,
            modifiers: Default::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: true,
            position: pos,
            modifiers: Default::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: false,
            position: pos,
            modifiers: Default::default(),
        }),
    ]);
    world.pump(Vec::new());
    world.click_text("Break Link");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the child disappears and both circular curves remain visible")]
#[then("the child disappears again while the curves remain visible")]
fn then_child_disappears_curves_remain(world: &mut ApplicationWorld) {
    assert!(
        !h::has_projection_child(world, "Project from Sketch3"),
        "expected `Project from Sketch3` child removed after Break Link"
    );
    assert_eq!(
        h::spatial_circle_count(world, "3D Sketch2"),
        2,
        "expected both circular curves retained after Break Link"
    );
}

#[when("the user undoes the change")]
fn when_undo_change(world: &mut ApplicationWorld) {
    h::send_undo(world);
}

#[then("the projection child returns")]
#[then("`Project from Sketch3` is present again")]
fn then_projection_child_returns(world: &mut ApplicationWorld) {
    assert!(
        h::has_projection_child(world, "Project from Sketch3"),
        "expected `Project from Sketch3` child restored"
    );
    world.expect_text("Project from Sketch3");
}

#[when("the user undoes the change and expands `3D Sketch2`")]
fn when_undo_and_expand_3d_sketch2(world: &mut ApplicationWorld) {
    h::send_undo(world);
    world.expect_text("3D Sketch2");
}

#[then("the restored linked output remains visible with the source sketch and body hidden")]
fn then_restored_linked_output_visible_with_sources_hidden(world: &mut ApplicationWorld) {
    {
        let state = world.state();
        let browser = state.browser.as_ref().expect("expected browser");
        assert!(
            browser
                .sketches
                .iter()
                .any(|s| s.name == "Sketch3" && !s.visible),
            "expected Sketch3 to remain hidden"
        );
        assert!(
            browser.bodies.first().is_some_and(|b| !b.visible),
            "expected Solid1 to remain hidden"
        );
        assert!(
            browser
                .sketches
                .iter()
                .any(|s| s.name == "3D Sketch2" && s.visible),
            "expected 3D Sketch2 to remain visible"
        );
    }
    assert!(
        h::has_projection_child(world, "Project from Sketch3"),
        "expected `Project from Sketch3` link restored"
    );
    assert_eq!(
        h::spatial_circle_count(world, "3D Sketch2"),
        2,
        "expected both projected circles visible"
    );
}
