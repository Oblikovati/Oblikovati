// SPDX-License-Identifier: GPL-2.0-only
//! Steps that make and edit a Thicken or an offset surface (`solid-model/thicken-offset`, #4305,
//! #4432).

use super::thicken_offset::{TITLE, assert_one_face, open_thicken, thicken_top};
use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{
                PlanarFace, assert_body_count, body_count, body_volume_cm3, planar_faces,
                work_surface_count,
            },
            solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The block of 40 mm by 25 mm by 20 mm, with 5 mm more on its top face (cm3).
const THICK_BLOCK_CM3: f64 = 24.0;

fn level(face: &PlanarFace) -> f64 {
    face.offset * face.normal[2]
}

/// Click the free end of the cylinder in the open panel.
fn select_free_end(world: &mut BddWorld) {
    let (body, face) = (0..body_count(world))
        .flat_map(|body| {
            planar_faces(world, body)
                .into_iter()
                .map(move |f| (body, f))
        })
        .filter(|(_, face)| face.loop_edges == [1])
        .max_by(|(_, a), (_, b)| level(a).total_cmp(&level(b)))
        .expect("a planar face with one circular edge");
    panel::press(world, "Faces", "button");
    solid_pick::click_face(world, body, &face.key);
    expect::field_value(world, "Faces", "1 (min 1)");
}

#[when("the user disables Automatic Blending")]
fn disable_automatic_blending(world: &mut BddWorld) {
    panel::press(world, "Automatic Blending", "check box");
}

#[then("the Boolean controls and third direction choice reappear")]
fn boolean_and_third_direction_reappear(world: &mut BddWorld) {
    panel::reveal(world, "Symmetric");
    expect::text_shown(world, &["Symmetric"]);
    panel::reveal(world, "Intersect");
    expect::text_shown(world, &["Join", "Cut", "Intersect"]);
}

#[given("the two-body part has an exposed circular planar end face")]
fn two_body_has_circular_end_face(world: &mut BddWorld) {
    let (_, cylinders) = panel::block_and_cylinders(world);
    assert_eq!(
        (body_count(world), cylinders.len()),
        (2, 1),
        "bodies, cylinders"
    );
}

#[when("the user opens Thicken/Offset and selects that face")]
fn open_thicken_and_select_circular_face(world: &mut BddWorld) {
    open_thicken(world);
    select_free_end(world);
}

#[then("the panel displays 1 Face and enables OK")]
fn panel_displays_one_face_and_enables_ok(world: &mut BddWorld) {
    expect::field_value(world, "Faces", "1 (min 1)");
    expect::widget_enabled(world, &["OK"], true);
}

#[when("the user chooses New Solid and accepts a 1 mm distance")]
fn choose_new_solid_and_accept_1mm(world: &mut BddWorld) {
    panel::reveal(world, "New Solid");
    panel::press(world, "New Solid", "radio button");
    panel::reveal(world, "Distance");
    panel::enter(world, "Distance", "1 mm");
    panel::accept(world, TITLE);
}

#[then("Thicken1 appears in the browser and the solid body count becomes three")]
fn thicken1_appears_and_three_solids(world: &mut BddWorld) {
    expect::browser_rows(world, &["Thicken1"], true);
    panel::healthy(world, "Thicken1");
    assert_body_count(world, 3);
}

#[given("the user creates Thicken1 as a 1 mm New Solid from the exposed circular planar end face")]
fn create_thicken1_new_solid(world: &mut BddWorld) {
    open_thicken_and_select_circular_face(world);
    choose_new_solid_and_accept_1mm(world);
}

#[given("Thicken1 is open for editing with Allow Approximation enabled")]
fn reopen_thicken1_with_allow_approx(world: &mut BddWorld) {
    panel::reopen(world, "Thicken1", TITLE);
    panel::reveal(world, "Allow Approximation");
    panel::press(world, "Allow Approximation", "check box");
}

#[then("the options include Never too thin, Never too thick, and Mean")]
fn approx_type_options_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["Never too thin", "Never too thick", "Mean"]);
}

#[when("the user chooses Specified tolerance")]
fn choose_specified_tolerance(world: &mut BddWorld) {
    panel::pick_option(world, "Mean");
    expect::text_absent(world, &["Never too thin"]);
    panel::reveal(world, "Tolerance");
    panel::choose(world, "Tolerance", "Specified");
    panel::reveal(world, "Tolerance %");
}

#[then("a percentage field appears with a red validation indicator and OK is disabled")]
fn percentage_field_invalid_and_ok_disabled(world: &mut BddWorld) {
    expect::text_shown(world, &["%"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[given("Thicken/Offset is open")]
fn thicken_offset_is_open(world: &mut BddWorld) {
    open_thicken(world);
}

#[when("the user switches the output type control")]
#[when("the user switches to Offset Surface")]
fn switch_to_offset_surface(world: &mut BddWorld) {
    panel::reveal(world, "New Solid");
    panel::press(world, "Surface", "radio button");
    expect::radio_chosen(world, "Surface");
}

#[then("the panel changes to OffsetSrf and displays a surface body name")]
fn panel_shows_offsetsrf_and_surface_name(world: &mut BddWorld) {
    panel::reveal(world, "Body Name");
    expect::text_shown(world, &["OffsetSrf"]);
    expect::field_value(world, "Body Name", "Srf1");
}

#[when("the user selects a planar face and accepts a 1 mm offset")]
fn select_planar_face_and_accept_1mm_offset(world: &mut BddWorld) {
    let top = panel::top_face(world);
    panel::pick_faces(world, "Faces", &[top]);
    panel::enter(world, "Distance", "1 mm");
    panel::accept(world, TITLE);
}

#[then("OffsetSrf1 and Surface Bodies (1) appear in the browser")]
fn offsetsrf1_and_surface_bodies_appear(world: &mut BddWorld) {
    expect::browser_rows(world, &["OffsetSrf1"], true);
    assert_eq!(work_surface_count(world), 1, "surface bodies");
}

#[then("an offset surface is visible alongside the selected face")]
fn offset_surface_visible(world: &mut BddWorld) {
    panel::healthy(world, "OffsetSrf1");
    assert_eq!(work_surface_count(world), 1, "surface bodies");
}

#[given("Thicken/Offset is open on the part with one solid and a selectable planar face")]
fn open_thicken_on_single_solid(world: &mut BddWorld) {
    assert_body_count(world, 1);
    open_thicken(world);
}

// The middle direction of the reference adds material outside the body: here this is "Positive".
#[when(
    "the user selects that face, enters 5 mm for Distance, selects the middle Direction and accepts the first Boolean option"
)]
fn select_face_5mm_middle_dir_join(world: &mut BddWorld) {
    let top = panel::top_face(world);
    panel::pick_faces(world, "Faces", &[top]);
    panel::enter(world, "Distance", "5 mm");
    panel::press(world, "Positive", "radio button");
    panel::press(world, "Join", "radio button");
    panel::accept(world, TITLE);
}

#[then("Thicken1 appears and the solid body count remains one")]
fn thicken1_appears_and_count_remains_one(world: &mut BddWorld) {
    expect::browser_rows(world, &["Thicken1"], true);
    assert_body_count(world, 1);
    panel::healthy(world, "Thicken1");
    panel::volume_near(world, THICK_BLOCK_CM3);
}

#[when("the user reopens Thicken1")]
#[given("Thicken1 is open for editing")]
fn reopen_thicken1(world: &mut BddWorld) {
    panel::reopen(world, "Thicken1", TITLE);
}

#[then("the panel shows 1 Face and Distance 5 mm")]
fn panel_shows_one_face_and_5mm(world: &mut BddWorld) {
    assert_one_face(world, "5 mm");
}

#[given(
    "the user creates Thicken1 from a planar face at 5 mm using the middle Direction and first Boolean option"
)]
fn create_thicken1_5mm_join(world: &mut BddWorld) {
    thicken_top(world, "5 mm", "Join");
    panel::accept(world, TITLE);
    panel::volume_near(world, THICK_BLOCK_CM3);
}

#[when("the user selects the second Boolean option and clicks OK")]
fn select_cut_and_click_ok(world: &mut BddWorld) {
    panel::reveal(world, "Cut");
    panel::press(world, "Cut", "radio button");
    panel::press(world, "OK", "button");
}

#[then("the MCAD Software reports a problem executing Edit Thicken feature")]
fn reports_edit_thicken_error(world: &mut BddWorld) {
    panel::refused(world, TITLE);
}

#[when("the user cancels the error")]
fn cancel_edit_thicken_error(world: &mut BddWorld) {
    panel::cancel_open(world);
}

#[then("the model view returns with Thicken1 in the browser")]
fn model_returns_with_thicken1(world: &mut BddWorld) {
    expect::browser_rows(world, &["Thicken1"], true);
    panel::healthy(world, "Thicken1");
    let volume = body_volume_cm3(world, 0);
    assert!(
        (volume - THICK_BLOCK_CM3).abs() < 1.0e-6 * volume,
        "{volume} cm3"
    ); // tol:volume
}
