// SPDX-License-Identifier: GPL-2.0-only
//! Core placement and palette steps for 3D Sketch -> Bend (`sketch3d/bend`) (#4303).

use crate::steps::expect;
use crate::{
    steps::sketch3d::arc::live::{
        add_line_mm, assert_a11y_contains, assert_widget_visible, click_control, count_kind,
        create_named_sketch3d, ensure_active_sketch3d, entities, record_entity_baseline,
        sketch_index, tap_key_checked, verify_frame,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_LINE},
    wire::Sketch3DArgs,
};

#[given(expr = "the user creates and enters an empty 3D sketch named {string}")]
fn create_and_enter_named_3d_sketch(world: &mut BddWorld, name: String) {
    create_named_sketch3d(world, &name);
    record_entity_baseline(world);
}

#[given("the 3D Sketch ribbon is visible")]
fn sketch3d_ribbon_visible(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    assert_widget_visible(world, "3D Sketch");
}

#[when("the user hovers over Bend in the 3D Sketch ribbon's Draw panel")]
fn hover_bend_button(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    crate::steps::sketch3d::constraint_ops::hover_panel_button(world, "Modify", "Bend");
}

#[then("the help says Bend places tangent corner fillets on 3D lines")]
fn help_says_bend_tangent_fillets(world: &mut BddWorld) {
    assert_a11y_contains(world, "Bend");
}

#[then("the help says Equal constrains radii of successively placed bends of the same radius")]
fn help_says_equal_constrains_radii(world: &mut BddWorld) {
    assert_a11y_contains(world, "Equal");
}

#[given("the active sketch contains no accepted geometry")]
fn active_sketch_empty(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    assert!(
        entities(world).is_empty(),
        "expected active 3D sketch to contain no accepted geometry"
    );
    record_entity_baseline(world);
}

#[given("no command is active")]
fn no_command_active(world: &mut BddWorld) {
    // As the first step of a feature, it comes before the start of the application.
    if world.process.is_none() {
        return;
    }
    // Escape also clears the selection, which can be the row of a finished sketch.
    let sketches = crate::steps::sketch3d::shared_live::list_sketches3d(world);
    if sketches.iter().any(|sketch| sketch.editing) {
        tap_key_checked(world, "Escape");
    }
    crate::steps::sketch3d::shared_live::assert_command_idle(world);
}

#[when("the user clicks Bend in the 3D Sketch ribbon's Draw panel")]
fn click_bend_in_draw_panel(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    crate::steps::sketch3d::constraint_ops::click_panel_button(world, "Modify", "Bend");
}

#[then("a compact palette titled \"Bend\" appears")]
#[then("the Bend palette remains open")]
fn bend_palette_appears(world: &mut BddWorld) {
    expect::panel_open(world, &["Bend"], true);
}

#[then("its numeric distance field displays \"5.000 mm\"")]
#[then("the Bend palette shows a distance of 5.000 mm")]
fn bend_distance_displays_5mm(world: &mut BddWorld) {
    expect::field_value(world, "Bend Radius", "5.000 mm");
}

#[then("a small equals-marked button appears beside the field")]
fn bend_equals_button_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["="]);
}

#[then("the palette shows a close control")]
fn bend_close_control_visible(world: &mut BddWorld) {
    assert_widget_visible(world, "Cancel");
}

#[when("the user clicks the Bend palette's close control")]
fn click_bend_close_control(world: &mut BddWorld) {
    click_control(world, "Cancel");
}

#[then("the palette closes")]
#[then("the Bend palette closes")]
fn bend_palette_closes(world: &mut BddWorld) {
    expect::panel_open(world, &["Bend"], false);
}

#[then("the 3D sketch remains active with no geometry added")]
fn sketch_active_no_geometry(world: &mut BddWorld) {
    let idx = sketch_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .get(&Sketch3DArgs { sketch_index: idx })
        .expect("sketch3d.get");
    assert_eq!(
        info.entity_count, 0,
        "expected 0 entities in active 3D sketch"
    );
}

#[given(expr = "the user finishes Empty3DSketch and creates a 3D sketch named {string}")]
fn finish_empty_and_create_named_sketch(world: &mut BddWorld, name: String) {
    let idx = ensure_active_sketch3d(world);
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .exit_edit(&Sketch3DArgs { sketch_index: idx })
        .expect("sketch3d.exitEdit");
    create_named_sketch3d(world, &name);
    record_entity_baseline(world);
}

#[given(
    "the user creates connected lines from (30, 0, 0) to (60, 0, 0) mm and from (60, 0, 0) to (60, 30, 0) mm"
)]
fn create_connected_corner_lines(world: &mut BddWorld) {
    add_line_mm(world, [30.0, 0.0, 0.0], [60.0, 0.0, 0.0], false);
    add_line_mm(world, [60.0, 0.0, 0.0], [60.0, 30.0, 0.0], false);
    record_entity_baseline(world);
}

#[when("the user clicks the shared corner")]
fn click_shared_corner(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_LINE.0.as_ref(),
        0,
    );
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_LINE.0.as_ref(),
        1,
    );
    click_control(world, "Apply");
}

#[then("a purple rounded curve replaces the sharp corner")]
fn purple_rounded_curve_replaces_corner(world: &mut BddWorld) {
    verify_frame(world, "bend-corner-curve");
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref()),
        1,
        "expected 1 bend arc replacing the sharp corner"
    );
}

#[then("the adjoining straight portions end at the rounded curve")]
fn adjoining_lines_end_at_bend(world: &mut BddWorld) {
    assert!(count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref()) >= 1);
    assert!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()) >= 2);
}

#[then("a green radius callout displays 5")]
fn green_radius_callout_5(world: &mut BddWorld) {
    assert_a11y_contains(world, "5");
}

fn rounded_corner_arc_count(world: &BddWorld) -> usize {
    let client = world.client().expect("wire client");
    let sketches_3d = client
        .sketch3_d()
        .list()
        .ok()
        .and_then(|r| r.sketches)
        .unwrap_or_default();
    let editing_3d = sketches_3d.iter().any(|s| s.editing);
    if editing_3d {
        return count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref());
    }
    let sketches_2d = client
        .sketch()
        .list()
        .ok()
        .and_then(|r| r.sketches)
        .unwrap_or_default();
    if sketches_2d.iter().any(|s| s.editing) || (sketches_3d.is_empty() && !sketches_2d.is_empty())
    {
        let sid = crate::steps::sketch::active_sketch_index(world);
        return crate::steps::sketch::assertions::sketch_entities(world, sid)
            .iter()
            .filter(|e| e.kind.eq_ignore_ascii_case("arc"))
            .count();
    }
    count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref())
}

#[then("the rounded corner remains in the sketch")]
#[then("the rounded corner returns")]
fn rounded_corner_present(world: &mut BddWorld) {
    assert!(
        rounded_corner_arc_count(world) >= 1,
        "expected rounded corner arc to be present"
    );
}

#[then("the rounded corner is removed")]
fn rounded_corner_removed(world: &mut BddWorld) {
    assert_eq!(
        rounded_corner_arc_count(world),
        0,
        "expected rounded corner arc to be removed"
    );
}

#[then("the original connected straight segments return")]
fn original_connected_segments_return(world: &mut BddWorld) {
    assert!(
        count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()) >= 2,
        "expected original connected straight segments"
    );
}

#[given(
    "the user creates separate lines from (30, 120, 0) to (60, 120, 0) mm and from (30, 150, 0) to (60, 150, 0) mm"
)]
fn create_separate_parallel_lines(world: &mut BddWorld) {
    add_line_mm(world, [30.0, 120.0, 0.0], [60.0, 120.0, 0.0], false);
    add_line_mm(world, [30.0, 150.0, 0.0], [60.0, 150.0, 0.0], false);
    record_entity_baseline(world);
}

#[when(
    "the user connects the right endpoints of the two horizontal segments with a straight segment"
)]
fn connect_right_endpoints(world: &mut BddWorld) {
    add_line_mm(world, [60.0, 120.0, 0.0], [60.0, 150.0, 0.0], false);
}

#[then("the active sketch contains the resulting two right-angle corners")]
fn sketch_contains_two_corners(world: &mut BddWorld) {
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()),
        3,
        "expected 3 connected lines forming two right-angle corners"
    );
}

#[when("the user clicks the first shared corner")]
fn click_first_shared_corner(world: &mut BddWorld) {
    expect::panel_open(world, &["Bend"], true);
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_LINE.0.as_ref(),
        0,
    );
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_LINE.0.as_ref(),
        2,
    );
    click_control(world, "Apply");
}

#[then("a rounded curve appears at the first corner")]
#[then("the first rounded corner remains")]
fn first_rounded_curve_present(world: &mut BddWorld) {
    let settled = crate::wait::wait_for(std::time::Duration::from_millis(1500), || {
        (count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref()) >= 1).then_some(())
    });
    let status = crate::steps::sketch3d::constraint_ops::status_text(world);
    assert!(
        settled.is_some(),
        "expected first bend arc to exist (status={status:?})"
    );
}

#[when("the user clicks the second shared corner")]
fn click_second_shared_corner(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_LINE.0.as_ref(),
        1,
    );
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_LINE.0.as_ref(),
        2,
    );
    click_control(world, "Apply");
}

#[then("a second rounded curve appears at the second corner")]
#[then("both rounded curves remain in the sketch")]
fn two_rounded_curves_present(world: &mut BddWorld) {
    let settled = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
        (count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref()) == 2).then_some(())
    });
    assert!(
        settled.is_some(),
        "expected 2 bend arcs in the active 3D sketch, got {} (status={:?})",
        count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref()),
        crate::steps::sketch3d::constraint_ops::status_text(world),
    );
}

#[then("a green radius callout for the second corner displays \"fx:5\"")]
fn second_callout_displays_fx5(world: &mut BddWorld) {
    assert_a11y_contains(world, "fx:5");
}

#[then("the second rounded corner is removed")]
fn second_corner_removed(world: &mut BddWorld) {
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref()),
        1,
        "expected 1 remaining bend arc after undoing second corner"
    );
}

#[then("the first rounded corner is removed")]
fn first_corner_removed(world: &mut BddWorld) {
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref()),
        0,
        "expected 0 bend arcs after undoing first corner"
    );
}

#[then("the straight connector remains between the original segments")]
fn straight_connector_remains(world: &mut BddWorld) {
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()),
        3,
        "expected all 3 straight segments to remain"
    );
}
