// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Bend (`sketch3d/bend`).
#[path = "helpers.rs"]
mod helpers;
#[path = "selection.rs"]
mod selection;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_viewport::ViewportPhysicalKey;

#[given(expr = "the user creates and enters an empty 3D sketch named {string}")]
fn create_and_enter_named_3d_sketch(world: &mut ApplicationWorld, name: String) {
    click_start_3d_sketch_named(world, &name);
    assert_eq!(active_spatial_sketch(world).name(), Some(name.as_str()));
}

#[given("no modal command dialog is open")]
fn no_modal_command_dialog_open(_world: &mut ApplicationWorld) {
    assert!(window_geometry("Bend").is_none());
    assert!(window_geometry("Helical Curve").is_none());
}

#[given("the 3D Sketch ribbon is visible")]
fn sketch3d_ribbon_visible(world: &mut ApplicationWorld) {
    world.run_in_window("##application-ribbon", "Bend");
}

#[when("the user hovers over Bend in the 3D Sketch ribbon's Draw panel")]
fn hover_bend_button(world: &mut ApplicationWorld) {
    let center = world.run_in_window("##application-ribbon", "Bend").center();
    let pixel = diagnostics::pointer_pixels(center);
    world.hover(pixel);
    world.pump(Vec::new());
    world.hover(pixel);
    world.pump(Vec::new());
}

#[then("the help says Bend places tangent corner fillets on 3D lines")]
fn help_says_bend_tangent_fillets(world: &mut ApplicationWorld) {
    world.expect_text("tangent corner fillets on 3D lines");
}

#[then("the help says Equal constrains radii of successively placed bends of the same radius")]
fn help_says_equal_constrains_radii(world: &mut ApplicationWorld) {
    world.expect_text("Equal constrains radii of successively placed bends of the same radius");
}

#[given("the active sketch contains no accepted geometry")]
fn active_sketch_empty(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(sketch.lines().is_empty() && sketch.arcs().is_empty());
}

#[given("no command is active")]
fn no_command_active(world: &mut ApplicationWorld) {
    if let Some(st) = world.state().spatial_line {
        assert!(
            !st.active
                && st.arc_mode.is_none()
                && !st.bend_active
                && !st.coincident_active
                && !st.colinear_active
                && !st.equal_active
                && !st.fix_active
                && !st.parallel_active
                && !st.perpendicular_active
                && !st.tangent_active
                && !st.smooth_active
                && !st.on_face_active
                && !st.show_constraints_pick
        );
    }
}

#[when("the user clicks Bend in the 3D Sketch ribbon's Draw panel")]
fn click_bend_in_draw_panel(world: &mut ApplicationWorld) {
    click_bend_button(world);
}

#[then("a compact palette titled \"Bend\" appears")]
fn bend_palette_appears(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).bend_active);
    assert!(
        window_geometry("Bend").is_some(),
        "expected floating Bend palette window"
    );
}

#[then("its numeric distance field displays \"5.000 mm\"")]
#[then("the Bend palette shows a distance of 5.000 mm")]
fn bend_distance_displays_5mm(world: &mut ApplicationWorld) {
    assert_eq!(spatial_state(world).bend_radius_text, "5.000 mm");
    assert!(
        world.window_text("Bend").contains("5.000mm")
            || world.window_text("Bend").contains("5.000 mm"),
        "expected 5.000 mm in Bend palette, saw {:?}",
        world.window_text("Bend")
    );
}

#[then("a small equals-marked button appears beside the field")]
fn bend_equals_button_visible(world: &mut ApplicationWorld) {
    world.run_in_window("Bend", "=");
}

#[then("the palette shows a close control")]
fn bend_close_control_visible(world: &mut ApplicationWorld) {
    world.run_in_window("Bend", "X");
}

#[when("the user clicks the Bend palette's close control")]
fn click_bend_close_control(world: &mut ApplicationWorld) {
    let center = world.run_in_window("Bend", "X").center();
    wayland_click(world, diagnostics::pointer_pixels(center));
}

#[then("the palette closes")]
#[then("the Bend palette closes")]
fn bend_palette_closes(world: &mut ApplicationWorld) {
    assert!(!spatial_state(world).bend_active);
    assert!(window_geometry("Bend").is_none());
}

#[then("the 3D sketch remains active with no geometry added")]
fn sketch_active_no_geometry(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
    let sketch = active_spatial_sketch(world);
    assert!(sketch.lines().is_empty() && sketch.arcs().is_empty());
}

#[given(expr = "the user finishes Empty3DSketch and creates a 3D sketch named {string}")]
fn finish_empty_and_create_named_sketch(world: &mut ApplicationWorld, name: String) {
    dispatch_spatial(world, GuiSpatialSketchAction::Finish);
    assert!(world.state().active_spatial_sketch.is_none());
    click_start_3d_sketch_named(world, &name);
    assert_eq!(active_spatial_sketch(world).name(), Some(name.as_str()));
}

#[given(
    "the user creates connected lines from (30, 0, 0) to (60, 0, 0) mm and from (60, 0, 0) to (60, 30, 0) mm"
)]
fn create_connected_corner_lines(world: &mut ApplicationWorld) {
    frame_front_view(world, [4.5, 1.5, 0.0], 14.0);
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, [3.0, 0.0, 0.0]);
    click_model_point(world, [6.0, 0.0, 0.0]);
    click_model_point(world, [6.0, 3.0, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape);
    assert_eq!(active_spatial_sketch(world).lines().len(), 2);
}

#[when("the user clicks the shared corner")]
fn click_shared_corner(world: &mut ApplicationWorld) {
    click_model_point(world, [6.0, 0.0, 0.0]);
}

#[then("a purple rounded curve replaces the sharp corner")]
fn purple_rounded_curve_replaces_corner(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.arcs().len(), 1, "expected 1 bend arc");
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay
            .axes
            .iter()
            .any(|a| !a.selected && a.color.r > 0.5 && a.color.b > 0.8),
        "expected purple bend curve segments"
    );
}

#[then("the adjoining straight portions end at the rounded curve")]
fn adjoining_lines_end_at_bend(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let arc = sketch.arcs()[0];
    let endpoints: Vec<_> = sketch.lines().iter().flat_map(|l| l.endpoints).collect();
    assert!(endpoints.contains(&arc.start));
    assert!(endpoints.contains(&arc.end));
}

#[then("a green radius callout displays 5")]
fn green_radius_callout_5(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.radius_annotations().len(), 1);
    assert_eq!(sketch.radius_annotations()[0].display_label(), "5");
    world.expect_text("5");
}

#[then("the rounded corner remains in the sketch")]
#[then("the rounded corner returns")]
fn rounded_corner_present(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        assert_eq!(world.edited_geometry().arcs().len(), 1);
        return;
    }
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.arcs().len(), 1);
    assert_eq!(sketch.radius_annotations().len(), 1);
}

#[then("the rounded corner is removed")]
fn rounded_corner_removed(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(sketch.arcs().is_empty());
    assert!(sketch.radius_annotations().is_empty());
}

#[then("the original connected straight segments return")]
fn original_connected_segments_return(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 2);
    let l0 = sketch.lines()[0].endpoints;
    let l1 = sketch.lines()[1].endpoints;
    assert!(
        l0.iter().any(|p| l1.contains(p)),
        "expected original shared corner restored"
    );
}

#[given(
    "the user creates separate lines from (30, 120, 0) to (60, 120, 0) mm and from (30, 150, 0) to (60, 150, 0) mm"
)]
fn create_separate_parallel_lines(world: &mut ApplicationWorld) {
    frame_front_view(world, [4.5, 13.5, 0.0], 14.0);
    create_line_segment(world, [3.0, 12.0, 0.0], [6.0, 12.0, 0.0]);
    create_line_segment(world, [3.0, 15.0, 0.0], [6.0, 15.0, 0.0]);
    assert_eq!(active_spatial_sketch(world).lines().len(), 2);
}

#[when(
    "the user connects the right endpoints of the two horizontal segments with a straight segment"
)]
fn connect_right_endpoints(world: &mut ApplicationWorld) {
    click_model_point(world, [6.0, 12.0, 0.0]);
    click_model_point(world, [6.0, 15.0, 0.0]);
}

#[then("the active sketch contains the resulting two right-angle corners")]
fn sketch_contains_two_corners(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 3);
    let shared_corners = sketch
        .points()
        .iter()
        .filter(|pt| {
            sketch
                .lines()
                .iter()
                .filter(|l| l.endpoints.contains(&pt.id))
                .count()
                >= 2
        })
        .count();
    assert_eq!(shared_corners, 2);
}

#[when("the user clicks the first shared corner")]
fn click_first_shared_corner(world: &mut ApplicationWorld) {
    click_model_point(world, [6.0, 12.0, 0.0]);
}

#[then("a rounded curve appears at the first corner")]
#[then("the first rounded corner remains")]
fn first_rounded_curve_present(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).arcs().len(), 1);
}

#[then("the Bend palette remains open")]
fn bend_palette_remains_open(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).bend_active);
    assert!(window_geometry("Bend").is_some());
}

#[when("the user clicks the second shared corner")]
fn click_second_shared_corner(world: &mut ApplicationWorld) {
    click_model_point(world, [6.0, 15.0, 0.0]);
}

#[then("a second rounded curve appears at the second corner")]
#[then("both rounded curves remain in the sketch")]
fn two_rounded_curves_present(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).arcs().len(), 2);
}

#[then("a green radius callout for the second corner displays \"fx:5\"")]
fn second_callout_displays_fx5(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.radius_annotations().len(), 2);
    assert_eq!(sketch.radius_annotations()[1].display_label(), "fx:5");
    world.expect_text("fx:5");
}

#[then("the second rounded corner is removed")]
fn second_corner_removed(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).arcs().len(), 1);
}

#[then("the first rounded corner is removed")]
fn first_corner_removed(world: &mut ApplicationWorld) {
    assert!(active_spatial_sketch(world).arcs().is_empty());
}

#[then("the straight connector remains between the original segments")]
fn straight_connector_remains(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).lines().len(), 3);
}
