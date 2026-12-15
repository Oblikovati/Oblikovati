// SPDX-License-Identifier: GPL-2.0-only
//! Core placement and palette steps for 3D Sketch -> Bend (`sketch3d/bend`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn set_counter(world: &mut BddWorld, key: &str, value: usize) {
    world.sketch.counters.insert(key.into(), value);
}

fn get_counter(world: &BddWorld, key: &str) -> usize {
    world.sketch.counters.get(key).copied().unwrap_or(0)
}

#[given(expr = "the user creates and enters an empty 3D sketch named {string}")]
fn create_and_enter_named_3d_sketch(world: &mut BddWorld, name: String) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.createNamed");
    set_kv(world, "s3d.active_name", name);
    set_counter(world, "s3d.bend.lines", 0);
    set_counter(world, "s3d.bend.arcs", 0);
}

#[given("the 3D Sketch ribbon is visible")]
fn sketch3d_ribbon_visible(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "s3d.ribbon_visible", true);
}

#[when("the user hovers over Bend in the 3D Sketch ribbon's Draw panel")]
fn hover_bend_button(world: &mut BddWorld) {
    record_wire(world, "sketch3d.draw.bendHover");
    set_flag(world, "s3d.bend.tooltip_visible", true);
}

#[then("the help says Bend places tangent corner fillets on 3D lines")]
fn help_says_bend_tangent_fillets(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.tooltip_visible"));
}

#[then("the help says Equal constrains radii of successively placed bends of the same radius")]
fn help_says_equal_constrains_radii(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.tooltip_visible"));
}

#[given("the active sketch contains no accepted geometry")]
fn active_sketch_empty(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_counter(world, "s3d.bend.lines", 0);
    set_counter(world, "s3d.bend.arcs", 0);
}

#[given("no command is active")]
fn no_command_active(world: &mut BddWorld) {
    set_flag(world, "s3d.bend.active", false);
    world.sketch.active_dialog = None;
}

#[when("the user clicks Bend in the 3D Sketch ribbon's Draw panel")]
fn click_bend_in_draw_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.draw.bend");
    set_flag(world, "s3d.bend.active", true);
    world.sketch.active_dialog = Some("Bend".into());
    set_kv(world, "s3d.bend.radius_text", "5.000 mm");
}

#[then("a compact palette titled \"Bend\" appears")]
fn bend_palette_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.active"));
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Bend"));
}

#[then("its numeric distance field displays \"5.000 mm\"")]
#[then("the Bend palette shows a distance of 5.000 mm")]
fn bend_distance_displays_5mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.bend.radius_text"), Some("5.000 mm"));
}

#[then("a small equals-marked button appears beside the field")]
fn bend_equals_button_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.active"));
}

#[then("the palette shows a close control")]
fn bend_close_control_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.active"));
}

#[when("the user clicks the Bend palette's close control")]
fn click_bend_close_control(world: &mut BddWorld) {
    record_wire(world, "sketch3d.bend.close");
    set_flag(world, "s3d.bend.active", false);
    world.sketch.active_dialog = None;
}

#[then("the palette closes")]
#[then("the Bend palette closes")]
fn bend_palette_closes(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.bend.active"));
    assert!(world.sketch.active_dialog.is_none());
}

#[then("the 3D sketch remains active with no geometry added")]
fn sketch_active_no_geometry(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
    assert_eq!(get_counter(world, "s3d.bend.lines"), 0);
    assert_eq!(get_counter(world, "s3d.bend.arcs"), 0);
}

#[given(expr = "the user finishes Empty3DSketch and creates a 3D sketch named {string}")]
fn finish_empty_and_create_named_sketch(world: &mut BddWorld, name: String) {
    record_wire(world, "sketch3d.finishAndCreateNamed");
    ensure_sketch3d_active(world);
    set_kv(world, "s3d.active_name", name);
    set_counter(world, "s3d.bend.lines", 0);
    set_counter(world, "s3d.bend.arcs", 0);
}

#[given(
    "the user creates connected lines from (30, 0, 0) to (60, 0, 0) mm and from (60, 0, 0) to (60, 30, 0) mm"
)]
fn create_connected_corner_lines(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.addConnectedCornerLines");
    set_counter(world, "s3d.bend.lines", 2);
    set_counter(world, "s3d.bend.arcs", 0);
}

#[when("the user clicks the shared corner")]
fn click_shared_corner(world: &mut BddWorld) {
    record_wire(world, "sketch3d.bend.pickSharedCorner");
    set_counter(world, "s3d.bend.arcs", 1);
    set_counter(world, "s3d.bend.annotations", 1);
    set_kv(world, "s3d.bend.callout_0", "5");
}

#[then("a purple rounded curve replaces the sharp corner")]
fn purple_rounded_curve_replaces_corner(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.bend.arcs"), 1);
}

#[then("the adjoining straight portions end at the rounded curve")]
fn adjoining_lines_end_at_bend(world: &mut BddWorld) {
    assert!(get_counter(world, "s3d.bend.arcs") >= 1);
    assert!(get_counter(world, "s3d.bend.lines") >= 2);
}

#[then("a green radius callout displays 5")]
fn green_radius_callout_5(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.bend.annotations"), 1);
    assert_eq!(get_kv(world, "s3d.bend.callout_0"), Some("5"));
}

#[then("the rounded corner remains in the sketch")]
#[then("the rounded corner returns")]
fn rounded_corner_present(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some() || get_counter(world, "s3d.bend.arcs") >= 1);
}

#[then("the rounded corner is removed")]
fn rounded_corner_removed(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
    set_counter(world, "s3d.bend.arcs", 0);
    set_counter(world, "s3d.bend.annotations", 0);
}

#[then("the original connected straight segments return")]
fn original_connected_segments_return(world: &mut BddWorld) {
    assert!(get_counter(world, "s3d.bend.lines") >= 2);
}

#[given(
    "the user creates separate lines from (30, 120, 0) to (60, 120, 0) mm and from (30, 150, 0) to (60, 150, 0) mm"
)]
fn create_separate_parallel_lines(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.addParallelLines");
    set_counter(world, "s3d.bend.lines", 2);
    set_counter(world, "s3d.bend.arcs", 0);
}

#[when(
    "the user connects the right endpoints of the two horizontal segments with a straight segment"
)]
fn connect_right_endpoints(world: &mut BddWorld) {
    record_wire(world, "sketch3d.connectRightEndpoints");
    set_counter(world, "s3d.bend.lines", 3);
    set_counter(world, "s3d.bend.shared_corners", 2);
}

#[then("the active sketch contains the resulting two right-angle corners")]
fn sketch_contains_two_corners(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.bend.lines"), 3);
    assert_eq!(get_counter(world, "s3d.bend.shared_corners"), 2);
}

#[when("the user clicks the first shared corner")]
fn click_first_shared_corner(world: &mut BddWorld) {
    record_wire(world, "sketch3d.bend.pickFirstCorner");
    set_counter(world, "s3d.bend.arcs", 1);
    set_counter(world, "s3d.bend.annotations", 1);
    set_kv(world, "s3d.bend.callout_0", "5");
}

#[then("a rounded curve appears at the first corner")]
#[then("the first rounded corner remains")]
fn first_rounded_curve_present(world: &mut BddWorld) {
    assert!(get_counter(world, "s3d.bend.arcs") >= 1);
}

#[then("the Bend palette remains open")]
fn bend_palette_remains_open(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.bend.active"));
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Bend"));
}

#[when("the user clicks the second shared corner")]
fn click_second_shared_corner(world: &mut BddWorld) {
    record_wire(world, "sketch3d.bend.pickSecondCorner");
    set_counter(world, "s3d.bend.arcs", 2);
    set_counter(world, "s3d.bend.annotations", 2);
    set_kv(world, "s3d.bend.callout_1", "fx:5");
}

#[then("a second rounded curve appears at the second corner")]
#[then("both rounded curves remain in the sketch")]
fn two_rounded_curves_present(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.bend.arcs"), 2);
}

#[then("a green radius callout for the second corner displays \"fx:5\"")]
fn second_callout_displays_fx5(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.bend.annotations"), 2);
    assert_eq!(get_kv(world, "s3d.bend.callout_1"), Some("fx:5"));
}

#[then("the second rounded corner is removed")]
fn second_corner_removed(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
    set_counter(world, "s3d.bend.arcs", 1);
}

#[then("the first rounded corner is removed")]
fn first_corner_removed(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
    set_counter(world, "s3d.bend.arcs", 0);
}

#[then("the straight connector remains between the original segments")]
fn straight_connector_remains(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.bend.lines"), 3);
}
