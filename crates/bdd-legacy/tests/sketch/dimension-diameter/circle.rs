// SPDX-License-Identifier: GPL-2.0-only
//! Circle diameter scenarios (01-04, 06-09, 18) for `features/sketch/dimension-diameter`.
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    circle_geometry, circle_pixel, circle_placement_pixel, exit_to_ready, expect_editor_selected,
    hover, left_click, reopen_annotation_with_d, type_separate_keys_and_return, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

fn zoom_to_circle(world: &mut ApplicationWorld) {
    let (center, radius) = circle_geometry(world);
    let mut camera = world.app().window.native.view.camera_state().unwrap();
    let offset: [f64; 3] = std::array::from_fn(|i| camera.eye[i] - camera.target[i]);
    let plane = world.app().owner.active_sketch_edit().unwrap().plane;
    let world_center = plane.to_model(center).unwrap();
    camera.target = world_center;
    camera.eye = std::array::from_fn(|i| camera.target[i] + offset[i]);
    camera.scale = (radius * 10.0).max(0.5);
    world.app().window.native.view.set_camera(camera).unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn place_circle_diameter(world: &mut ApplicationWorld) {
    if !world.state().dimension_tool_active {
        world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
        world.key(ViewportPhysicalKey::D, false);
        world.pump(Vec::new());
    }
    let hit = circle_pixel(world);
    hover(world, hit);
    left_click(world, hit);
    let place = circle_placement_pixel(world);
    hover(world, place);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("the separate circle is available")]
fn separate_circle_available(world: &mut ApplicationWorld) {
    let (_, radius) = circle_geometry(world);
    with_state(|s| s.recorded_radius = Some(radius));
    assert!((radius * 20.0 - 7.907975).abs() < 1e-3);
}

#[when("D selects its curve and places the annotation")]
fn d_selects_circle_and_places(world: &mut ApplicationWorld) {
    place_circle_diameter(world);
}

#[when("6 then Return are performed")]
fn six_then_return(world: &mut ApplicationWorld) {
    type_separate_keys_and_return(world, &["6"]);
}

#[then("annotation 6 remains and the circle shrinks")]
#[then("the circle visibly shrinks and its annotation shows 6")]
fn annotation_6_and_circle_shrinks(world: &mut ApplicationWorld) {
    world.expect_annotation("6");
    let before = with_state(|s| s.recorded_radius.unwrap_or(0.39539875));
    let (_, after) = circle_geometry(world);
    assert!(
        after < before - 0.05 && (after - 0.3).abs() < 1e-4,
        "expected circle to shrink from {before} to 0.3 cm, got {after}"
    );
}

#[when("Measure selects the circle")]
#[when("the user open Measure and select that circle")]
fn measure_selects_circle(world: &mut ApplicationWorld) {
    exit_to_ready(world);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let hit = circle_pixel(world);
    left_click(world, hit);
    world.pump(Vec::new());
}

#[then("Diameter is 6.000 mm and Radius is 3.000 mm")]
#[then("its diameter is 6.000 mm and its radius is 3.000 mm")]
fn measure_diameter_6_radius_3(world: &mut ApplicationWorld) {
    world.expect_measure("Diameter 6.000 mm");
    world.expect_measure("Radius 3.000 mm");
}

#[given("the circle already has a driving diameter")]
#[given("the circle already has driving diameter d45 equal to 6 mm")]
#[given("diameter d45 equals 6 mm")]
fn circle_has_driving_diameter_6(world: &mut ApplicationWorld) {
    let (_, radius) = circle_geometry(world);
    assert!((radius - 0.3).abs() < 1e-4);
    world.expect_annotation("6");
}

#[when("another diameter placement is attempted")]
fn another_diameter_attempted(world: &mut ApplicationWorld) {
    zoom_to_circle(world);
    if !world.state().dimension_tool_active {
        world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
        world.key(ViewportPhysicalKey::D, false);
        world.pump(Vec::new());
    }
    let (center, radius) = circle_geometry(world);
    let hit = world.sketch_pixel_of([center[0] + radius, center[1]]);
    hover(world, hit);
    left_click(world, hit);
    let place = world.sketch_pixel_of([center[0] + radius * 2.2, center[1] - radius * 1.6]);
    hover(world, place);
    left_click(world, place);
    world.pump(Vec::new());
}

#[then("Create Diameter Dimension reports Sketch dimension already exists with Cancel")]
fn create_diameter_reports_duplicate_with_cancel(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Create Diameter Dimension").is_some(),
        "expected Create Diameter Dimension modal"
    );
    world.expect_text("Sketch dimension already exists");
    world.expect_text("Cancel");
}

#[then("Ready is displayed with the original annotation retained")]
#[then("the MCAD Software returns to Ready with the original annotation retained")]
fn ready_with_original_annotation(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_annotation("6");
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 1);
}

#[given("d45 is reopened with 6 mm selected")]
fn d45_reopened_6_selected(world: &mut ApplicationWorld) {
    reopen_annotation_with_d(world, "6");
    expect_editor_selected(world, "d45", "6 mm");
}

#[when("8 then Escape are performed")]
fn eight_then_escape(world: &mut ApplicationWorld) {
    world.type_text("8");
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
}

#[then("the tentative value is discarded and the editor closes")]
fn tentative_discarded_editor_closes(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    world.expect_annotation("6");
    let (_, radius) = circle_geometry(world);
    assert!((radius - 0.3).abs() < 1e-4);
}

#[when("d45 is reopened")]
#[when("the user click the annotation again")]
fn d45_reopened(world: &mut ApplicationWorld) {
    reopen_annotation_with_d(world, "6");
}

#[then("6 mm is selected")]
fn six_mm_selected(world: &mut ApplicationWorld) {
    expect_editor_selected(world, "d45", "6 mm");
}

#[when("Escape twice is performed")]
fn escape_twice(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
}

#[given(
    "the user places d45 at its initial 7.9079750 mm value and then edits it to 6 mm in this session"
)]
fn place_d45_initial_then_edit_6(world: &mut ApplicationWorld) {
    let (_, radius) = circle_geometry(world);
    with_state(|s| s.recorded_radius = Some(radius));
    place_circle_diameter(world);
    expect_editor_selected(world, "d45", "7.9079750 mm");
    type_separate_keys_and_return(world, &["6"]);
    exit_to_ready(world);
    world.expect_annotation("6");
}

#[then("annotation 7.908 and the larger circle return")]
#[then("the circle enlarges and the annotation reads 7.908")]
fn annotation_7908_and_larger_circle(world: &mut ApplicationWorld) {
    world.expect_annotation("7.908");
    let (_, radius) = circle_geometry(world);
    assert!((radius - 0.39539875).abs() < 1e-4, "radius {radius}");
}

#[then("the annotation disappears while the circle remains")]
#[then("the annotation disappears while the larger circle remains")]
fn annotation_disappears_circle_remains(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 0);
    assert_eq!(world.edited_geometry().circles().len(), 1);
    world.expect_no_annotation("7.908");
}

#[then("annotation 7.908 returns")]
fn annotation_7908_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("7.908");
}

#[then("annotation 6 and the smaller circle return")]
#[then("the smaller circle and annotation 6 return")]
fn annotation_6_and_smaller_circle(world: &mut ApplicationWorld) {
    world.expect_annotation("6");
    let (_, radius) = circle_geometry(world);
    assert!((radius - 0.3).abs() < 1e-4, "radius {radius}");
}

// Scenario 06
#[given("a separate point lies 3.9539875 mm to the right of the sketch origin")]
fn separate_radius_target_point(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let found = geometry
        .points()
        .iter()
        .any(|p| (p.position[0] - 0.39539875).abs() < 1e-6 && p.position[1].abs() < 1e-6);
    assert!(found, "expected separate target point at (3.9539875, 0) mm");
    with_state(|s| s.recorded_radius = Some(0.39539875));
}

#[when(
    "the user create a center-point circle using separate canvas clicks on the origin and that point"
)]
fn create_circle_on_origin_and_target(world: &mut ApplicationWorld) {
    let mut camera = world.app().window.native.view.camera_state().unwrap();
    let saved = camera;
    let offset: [f64; 3] = std::array::from_fn(|i| camera.eye[i] - camera.target[i]);
    camera.target = [0.2, 0.0, 0.0];
    camera.eye = std::array::from_fn(|i| camera.target[i] + offset[i]);
    camera.scale *= 0.05;
    world.app().window.native.view.set_camera(camera).unwrap();
    world.pump(Vec::new());

    let circle_btn = diagnostics::pointer_pixels(world.run("Circle").center());
    left_click(world, circle_btn);
    world.pump(Vec::new());
    world.expect_status("Select center of circle");
    let origin = world.sketch_pixel_of([0.0, 0.0]);
    hover(world, origin);
    left_click(world, origin);
    let target = world.sketch_pixel_of([0.39539875, 0.0]);
    hover(world, target);
    left_click(world, target);
    world.pump(Vec::new());

    world.app().window.native.view.set_camera(saved).unwrap();
    world.pump(Vec::new());
}

#[when("the user press Escape and invoke General Dimension with D")]
fn escape_and_invoke_d(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
}

#[when("the user select the circle edge and place its annotation")]
fn select_circle_edge_and_place(world: &mut ApplicationWorld) {
    let hit = circle_pixel(world);
    left_click(world, hit);
    let place = circle_placement_pixel(world);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Edit Dimension d45 initially shows 7.9079750 mm")]
fn d45_shows_79079750(world: &mut ApplicationWorld) {
    expect_editor_selected(world, "d45", "7.9079750 mm");
}

#[when("the user type 6 and press Enter then Escape")]
fn type_6_enter_escape(world: &mut ApplicationWorld) {
    type_separate_keys_and_return(world, &["6"]);
    exit_to_ready(world);
}

// Scenario 07
#[then("the indicator reads 113 dimensions needed")]
fn indicator_113(world: &mut ApplicationWorld) {
    assert_eq!(world.state().dimensions_needed, Some(113));
}

#[then("the 7.908 annotation returns and the indicator reads 112 dimensions needed")]
fn annotation_7908_and_112(world: &mut ApplicationWorld) {
    world.expect_annotation("7.908");
    assert_eq!(world.state().dimensions_needed, Some(112));
}

// Scenario 08
#[when("the user invoke General Dimension and select that circle")]
fn invoke_d_and_select_circle(world: &mut ApplicationWorld) {
    zoom_to_circle(world);
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let hit = circle_pixel(world);
    left_click(world, hit);
    world.pump(Vec::new());
}

#[when("the user click to place another diameter annotation")]
fn click_to_place_another_diameter(world: &mut ApplicationWorld) {
    let place = circle_placement_pixel(world);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Create Diameter Dimension reports Sketch dimension already exists")]
fn create_diameter_reports_duplicate(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Diameter Dimension").is_some());
    world.expect_text("Sketch dimension already exists");
}

#[then("Cancel is offered")]
fn cancel_is_offered(world: &mut ApplicationWorld) {
    world.expect_text("Cancel");
}

#[then("General Dimension requests geometry again")]
fn general_dimension_requests_geometry_again(world: &mut ApplicationWorld) {
    assert!(world.state().dimension_tool_active);
    world.expect_status("Dimension: select");
}

// Scenario 09
#[when("the user invoke General Dimension and click the d45 annotation")]
fn invoke_d_and_click_d45(world: &mut ApplicationWorld) {
    reopen_annotation_with_d(world, "6");
}

#[when("the user type 8 in place of its selected expression")]
fn type_8_replacing_expression(world: &mut ApplicationWorld) {
    world.type_text("8");
    world.pump(Vec::new());
}

#[then("the editor closes and General Dimension requests geometry")]
fn editor_closes_and_d_requests_geometry(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    assert!(world.state().dimension_tool_active);
    world.expect_status("Dimension: select");
}

#[then("the editor shows 6 mm")]
fn editor_shows_6_mm(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry("Edit Dimension").is_some());
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("6mm"),
        "expected Edit Dimension to show 6 mm, got {text:?}"
    );
}

#[then("the editor and General Dimension close and the MCAD Software is Ready")]
fn editor_and_d_close_ready(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
    assert!(!world.state().dimension_tool_active);
    world.expect_ready();
}

// Scenario 18
#[given("the MCAD Software uses an isolated application settings profile")]
fn isolated_settings_profile(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_options.is_some());
}

#[given(
    "the user opens Application Options, selects Sketch, enables Auto scale sketch geometries on initial dimension, and applies the setting"
)]
fn enable_auto_scale_in_application_options(world: &mut ApplicationWorld) {
    world.open_application_options();
    world.pump(Vec::new());
    if let Some((pos, size)) = diagnostics::window_geometry("Application Options") {
        let center = [
            (pos[0] + size[0] * 0.5) as i32,
            (pos[1] + size[1] * 0.5) as i32,
        ];
        for _ in 0..8 {
            if world
                .window_text("Application Options")
                .contains("Autoscalesketchgeometriesoninitialdimension")
            {
                break;
            }
            world.pump(vec![
                oblikovati_viewport::ViewportEvent::Input(
                    oblikovati_viewport::ViewportInput::Motion {
                        position: center,
                        modifiers: Default::default(),
                    },
                ),
                oblikovati_viewport::ViewportEvent::Input(
                    oblikovati_viewport::ViewportInput::Wheel {
                        notches: -3,
                        position: center,
                    },
                ),
            ]);
        }
    }
    let checkbox = world
        .run_in_window(
            "Application Options",
            "Autoscalesketchgeometriesoninitialdimension",
        )
        .center();
    left_click(world, diagnostics::pointer_pixels(checkbox));
    world.pump(Vec::new());
    let apply = world.run_in_window("Application Options", "Apply").center();
    left_click(world, diagnostics::pointer_pixels(apply));
    world.pump(Vec::new());
    world.close_application_options();
    assert!(
        world
            .state()
            .sketch_options
            .as_ref()
            .is_some_and(|o| o.auto_scale_on_initial_dimension),
        "expected Auto scale sketch geometries on initial dimension to be enabled"
    );
}

#[given("the sketch contains a center-point circle and other geometry")]
fn sketch_contains_circle_and_line(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 1);
    assert_eq!(geometry.lines().len(), 1);
    let circle = geometry.circles()[0];
    let center = geometry.point(circle.center).unwrap().position;
    let line = geometry.lines()[0];
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    with_state(|s| {
        s.recorded_radius = Some(circle.radius);
        s.recorded_circle_center = Some(center);
        s.recorded_line = Some([a, b]);
    });
}

#[when("General Dimension selects the circle edge and places a diameter annotation")]
fn d_selects_circle_and_places_diameter(world: &mut ApplicationWorld) {
    place_circle_diameter(world);
}

#[then("Edit Dimension d0 opens with its value selected")]
fn d0_opens_selected(world: &mut ApplicationWorld) {
    expect_editor_selected(world, "d0", "6 mm");
}

#[when("8 then Enter are pressed")]
fn eight_then_enter_pressed(world: &mut ApplicationWorld) {
    type_separate_keys_and_return(world, &["8"]);
}

#[then("the 8 mm diameter is accepted")]
fn eight_mm_diameter_accepted(world: &mut ApplicationWorld) {
    world.expect_annotation("8");
    let (_, radius) = circle_geometry(world);
    assert!(
        (radius - 0.4).abs() < 1e-4,
        "expected 4 mm radius, got {radius}"
    );
}

#[then("existing sketch geometry visibly changes scale and placement")]
fn existing_geometry_scales_and_moves(world: &mut ApplicationWorld) {
    let before_line = with_state(|s| s.recorded_line.unwrap());
    let before_center = with_state(|s| s.recorded_circle_center.unwrap());
    let geometry = world.edited_geometry();
    let line = geometry.lines()[0];
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    let len_before =
        (before_line[1][0] - before_line[0][0]).hypot(before_line[1][1] - before_line[0][1]);
    let len_after = (b[0] - a[0]).hypot(b[1] - a[1]);
    assert!(
        (len_after / len_before - 8.0 / 6.0).abs() < 1e-3,
        "expected line to scale by 8/6: {len_before} -> {len_after}"
    );
    let (after_center, _) = circle_geometry(world);
    assert!(
        (after_center[0] - before_center[0]).hypot(after_center[1] - before_center[1]) > 0.1,
        "expected circle center to shift: {before_center:?} -> {after_center:?}"
    );
}
