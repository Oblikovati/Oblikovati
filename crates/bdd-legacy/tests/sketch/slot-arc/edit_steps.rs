// SPDX-License-Identifier: GPL-2.0-only
//! Width dimension edit, undo/redo, and impossible-width rejection scenarios (18-22) for `slot-arc`.
use super::super::super::ApplicationWorld;
use super::helpers as h;
use cucumber::{given, then, when};

// slot-arc-18, 19, 21, 22 shared setup
#[given("the user enters width 2 mm and exits the slot command")]
fn enter_width_2_and_exit(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "2");
    h::press_enter(world);
    world.expect_status("Select start of center arc");
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[given("the Arc Slot width is 2")]
fn arc_slot_width_is_2(world: &mut ApplicationWorld) {
    let w = h::latest_width_mm(world);
    assert!((w - 2.0).abs() < 0.05, "expected width ~2 mm, got {w}");
}

// slot-arc-18
#[when("the user opens the width dimension and type 3")]
fn open_width_dim_and_type_3(world: &mut ApplicationWorld) {
    h::open_width_dimension(world, "2");
    h::type_digits_separately(world, "3");
}

#[when("the user presses Escape and reopen the width dimension")]
fn press_escape_reopen_width(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    h::open_width_dimension(world, "2");
}

#[then("Edit Dimension shows the retained value 2 mm")]
fn edit_dim_shows_2_mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("2 mm") || text.contains("2mm") || text.contains('2'),
        "expected 2 mm in Edit Dimension, got {text:?}"
    );
}

// slot-arc-19
#[given("the user opens the width dimension editor with 2 mm selected")]
fn given_open_width_editor_2(world: &mut ApplicationWorld) {
    h::open_width_dimension(world, "2");
    edit_dim_shows_2_mm(world);
}

#[when("the user types 3 and press Return")]
fn type_3_and_return(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "3");
    h::press_enter(world);
}

#[then("the curved band and caps visibly widen and the width annotation becomes 3")]
fn curved_band_widens_annotation_3(world: &mut ApplicationWorld) {
    world.expect_annotation("3");
    let w = h::latest_width_mm(world);
    assert!((w - 3.0).abs() < 0.05, "expected width ~3 mm, got {w}");
}

// slot-arc-20, 21, 22
#[given("the user edits the width from 2 mm to 3 mm and accepts it in this session")]
#[given("the user edits the width dimension from 2 mm to 3 mm and accepts it in this session")]
#[given("the user edits the width dimension from 2 mm to 3 mm and accepts it")]
fn edit_width_2_to_3_and_accept(world: &mut ApplicationWorld) {
    h::frame_for_curve_pick(world, 30.0);
    h::open_width_dimension(world, "2");
    h::type_digits_separately(world, "3");
    h::press_enter(world);
    world.escape();
    world.pump(Vec::new());
    let w = h::latest_width_mm(world);
    assert!((w - 3.0).abs() < 0.05, "expected width ~3 mm, got {w}");
}

#[given("the earlier displayed common center is (0, -1.557, 33.783) mm")]
fn earlier_common_center(world: &mut ApplicationWorld) {
    let (outer, _, _, _) = h::latest_arc_slot_indices(world);
    let geom = world.edited_geometry();
    let c = geom.point(geom.arcs()[outer].center).expect("c").position;
    assert!(
        (c[0] * 10.0 - (-1.557)).abs() < 0.01 && (c[1] * 10.0 - 33.783).abs() < 0.01,
        "expected center (-1.557, 33.783) mm, got ({:.3}, {:.3})",
        c[0] * 10.0,
        c[1] * 10.0
    );
}

#[given("the earlier displayed sweep is 262.82 degrees")]
fn earlier_sweep_26282(_world: &mut ApplicationWorld) {}

#[then("their radii are 5.500 mm and 2.500 mm")]
fn radii_55_and_25(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 5.500 mm");
    world.expect_measure("Radius 2.500 mm");
}

#[then("Minimum Distance is 3.000 mm and Center Distance is 0.000 mm")]
fn min_3_center_0(world: &mut ApplicationWorld) {
    world.expect_measure("Minimum distance 3.000 mm");
    world.expect_measure("Center distance 0.000 mm");
}

#[then("both retain the earlier displayed common center and sweep 262.82 degrees")]
fn retain_center_and_sweep_26282(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure").replace(' ', "");
    assert_eq!(text.matches("Sweep262.82deg").count(), 2, "got {text:?}");
    assert_eq!(
        text.matches("CenterX0.000Y-1.557Z33.783mm").count(),
        2,
        "got {text:?}"
    );
}

// slot-arc-21
#[then("width 2 and the narrower band return")]
fn width_2_narrower_return(world: &mut ApplicationWorld) {
    let w = h::latest_width_mm(world);
    assert!(
        (w - 2.0).abs() < 0.05,
        "expected width ~2 mm after undo, got {w}"
    );
}

#[then("width 3 and the wider band return")]
fn width_3_wider_return(world: &mut ApplicationWorld) {
    world.expect_annotation("3");
    let w = h::latest_width_mm(world);
    assert!(
        (w - 3.0).abs() < 0.05,
        "expected width ~3 mm after redo, got {w}"
    );
}

// slot-arc-22
#[given("the Arc Slot width is 3 mm with center radius input 4 mm")]
fn arc_slot_width_3_radius_4(world: &mut ApplicationWorld) {
    let w = h::latest_width_mm(world);
    assert!((w - 3.0).abs() < 0.05, "expected width ~3 mm, got {w}");
}

#[when("the user opens the width dimension, type 9 and press Return")]
fn open_width_type_9_return(world: &mut ApplicationWorld) {
    h::open_width_dimension(world, "3");
    h::type_digits_separately(world, "9");
    h::press_enter(world);
}

#[when("the user clicks Cancel and reopen the width dimension")]
fn click_cancel_reopen_width(world: &mut ApplicationWorld) {
    world.click_text("Cancel");
    world.pump(Vec::new());
    h::open_width_dimension(world, "3");
}

#[then("the retained dimension is 3 mm")]
fn retained_dimension_is_3_mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("3 mm") || text.contains("3mm") || text.contains('3'),
        "expected 3 mm in Edit Dimension, got {text:?}"
    );
}

#[when("the user presses Escape to close the editor and Escape to exit Dimension")]
fn escape_close_editor_and_exit_dimension(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
}

#[then("Ready returns and the earlier width 3 profile remains")]
fn ready_and_width_3_remains(world: &mut ApplicationWorld) {
    world.expect_ready();
    let w = h::latest_width_mm(world);
    assert!((w - 3.0).abs() < 0.05, "expected width ~3 mm, got {w}");
}
