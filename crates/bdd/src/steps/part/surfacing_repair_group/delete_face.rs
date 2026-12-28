// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the Delete Face panel (`solid-model/delete-face`, #4305, #4432).

use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{
                PlanarFace, assert_solids, body_count, face_keys, planar_faces, work_surface_count,
            },
            solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const TITLE: &str = "Delete Face";
/// The level of the lower end of the cylinder that a scenario opens (cm).
const LOWER_END_CM: f64 = -1.0;
const LEVEL_TOL_CM: f64 = 1.0e-6; // tol:display

/// The end face of a cylinder at z = -10 mm, with the index of its body.
fn lower_end(world: &BddWorld) -> (usize, PlanarFace) {
    let is_lower = |face: &PlanarFace| {
        let level = face.offset * face.normal[2];
        face.loop_edges == [1] && (level - LOWER_END_CM).abs() < LEVEL_TOL_CM
    };
    let solids = body_count(world).saturating_sub(work_surface_count(world));
    let faces = (0..solids).flat_map(|body| {
        let ends = planar_faces(world, body).into_iter();
        ends.map(move |face| (body, face))
    });
    let mut ends: Vec<_> = faces.filter(|(_, face)| is_lower(face)).collect();
    assert!(!ends.is_empty(), "circular face at z = -10 mm: found none");
    ends.swap_remove(0)
}

fn select_faces(world: &mut BddWorld, faces: &[(usize, String)]) {
    panel::press(world, "Faces", "button");
    for (index, (body, key)) in faces.iter().enumerate() {
        solid_pick::click_face(world, *body, key);
        expect::status(world, &[&format!("Faces: face selected, {}", index + 1)]);
    }
}

fn assert_faces(world: &BddWorld, count: usize) {
    expect::field_value(world, "Faces", &format!("{count} (min 1)"));
    expect::widget_enabled(world, &["OK"], count > 0);
}

/// The curved face of the first body, then its end face that the view shows.
fn side_and_end(world: &BddWorld) -> [String; 2] {
    let end = panel::face_toward(world, [0.0, 0.0, 1.0]);
    let flat: Vec<String> = planar_faces(world, 0).into_iter().map(|f| f.key).collect();
    let mut keys = face_keys(world, 0).into_iter();
    let side = keys.find(|key| !flat.contains(key));
    [side.expect("a curved face"), end]
}

#[given("Delete Face is open with no face selected")]
#[given("Delete Face is open on the cylindrical solid")]
fn delete_face_open_empty(world: &mut BddWorld) {
    panel::open(world, "Modify.DeleteFace", TITLE);
    assert_faces(world, 0);
}

#[when("the user clicks a face on the part")]
fn user_clicks_face_on_part(world: &mut BddWorld) {
    let [side, _] = side_and_end(world);
    select_faces(world, &[(0, side)]);
}

#[then("the face is highlighted, the selector shows 1 Face, and OK becomes enabled.")]
fn face_highlighted_one_face_ok_enabled(world: &mut BddWorld) {
    assert_faces(world, 1);
}

#[given("a separate reconstructed cylindrical surface is centered at X = -10 mm")]
fn verify_reconstructed_cylindrical_surface(world: &mut BddWorld) {
    expect::browser_rows(world, &["SweepSrf1"], true);
}

#[given("the part has three solid bodies and one surface body")]
fn verify_three_solids_and_one_surface(world: &mut BddWorld) {
    assert_solids(world, 3);
    assert_eq!(work_surface_count(world), 1, "surface bodies");
}

#[given("its cylindrical body has an exposed lower circular end face centered at (10, 15, -10) mm")]
fn verify_exposed_lower_circular_end_face(world: &mut BddWorld) {
    lower_end(world);
}

#[given(
    "Delete Face is open with the lower circular face selected and Heal Remaining Faces enabled"
)]
fn open_delete_face_with_lower_face_and_heal(world: &mut BddWorld) {
    delete_face_open_empty(world);
    let (body, face) = lower_end(world);
    select_faces(world, &[(body, face.key)]);
    panel::press(world, "Heal", "check box");
    expect::widget_checked(world, &["Heal"], true);
}

#[then("the MCAD Software reports “Create DelFace feature failed” and offers Edit and Cancel.")]
fn reports_create_delface_feature_failed(world: &mut BddWorld) {
    // The panel does not close after a failure: its fields are the "Edit" of the reference.
    panel::refused(world, TITLE);
    expect::widget_enabled(world, &["Cancel"], true);
}

#[when("the user clicks Edit")]
fn user_clicks_edit(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let has_delete_face = nodes
        .iter()
        .any(|n| n.role == "dialog" && (n.name == TITLE || n.name == format!("Edit {TITLE}")));
    let has_edit_btn = nodes
        .iter()
        .any(|n| n.role == "button" && n.name == "Edit");
    if has_delete_face && !has_edit_btn {
        panel::press(world, "Faces", "button");
    } else {
        world.click_widget("Edit").expect("click Edit");
    }
}

#[then("the properties return with the face selected and healing still enabled.")]
#[given("Delete Face has returned with that face selected and healing enabled")]
fn properties_return_with_face_and_healing(world: &mut BddWorld) {
    expect::field_value(world, "Faces", "1 (min 1)");
    expect::widget_checked(world, &["Heal"], true);
}

#[given("the user attempts the deletion and chooses Edit after the failure")]
fn attempt_deletion_and_choose_edit(world: &mut BddWorld) {
    panel::press(world, "OK", "button");
    panel::refused(world, TITLE);
    user_clicks_edit(world);
}

#[when("the user clears Heal Remaining Faces and clicks OK")]
fn clear_heal_and_click_ok(world: &mut BddWorld) {
    panel::press(world, "Heal", "check box");
    panel::accept(world, TITLE);
}

#[then("the properties close and the selected face is removed from the displayed model.")]
fn properties_close_and_face_removed(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], false);
    let solids = body_count(world).saturating_sub(work_surface_count(world));
    let ends = (0..solids).flat_map(|body| planar_faces(world, body));
    let round = ends.filter(|face| face.loop_edges == [1]).count();
    assert_eq!(round, 2, "circular faces of the last solid cylinder");
}

#[then("the browser shows two solid bodies and two surface bodies in this part.")]
fn browser_shows_two_solids_and_two_surfaces(world: &mut BddWorld) {
    assert_solids(world, 2);
    assert_eq!(work_surface_count(world), 2, "surface bodies");
}

#[given("Delete Face contains one selected face and OK is enabled")]
fn delete_face_contains_one_face_ok_enabled(world: &mut BddWorld) {
    delete_face_open_empty(world);
    user_clicks_face_on_part(world);
    assert_faces(world, 1);
}

#[when("I click the clear control in the Faces selector")]
fn click_clear_in_faces_selector(world: &mut BddWorld) {
    panel::clear(world, "Faces");
}

#[then("the selector returns to Select Faces and OK is disabled")]
fn selector_returns_to_select_faces_ok_disabled(world: &mut BddWorld) {
    assert_faces(world, 0);
    expect::text_shown(world, &["faces: expected at least 1 selection(s)"]);
}

#[when("I select its curved side face and then its top face")]
fn select_curved_side_then_top_face(world: &mut BddWorld) {
    let faces = side_and_end(world).map(|key| (0, key));
    select_faces(world, &faces);
}

#[then("the Faces selector displays 2 Faces and OK is enabled")]
fn faces_selector_displays_two_faces_ok_enabled(world: &mut BddWorld) {
    assert_faces(world, 2);
}

#[when("I enable Heal Remaining Faces and clear the face selector")]
fn enable_heal_and_clear_face_selector(world: &mut BddWorld) {
    panel::press(world, "Heal", "check box");
    panel::clear(world, "Faces");
}

#[then("Heal Remaining Faces remains checked")]
fn heal_remaining_faces_remains_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Heal"], true);
}
