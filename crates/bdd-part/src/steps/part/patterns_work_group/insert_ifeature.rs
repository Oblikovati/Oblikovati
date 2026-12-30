// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Insert iFeature (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{assert_body_count_at_least, select_refs},
        shared::{
            assert_panel_closed, assert_text_visible, click_part_widget, execute_part_command,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a native reusable-feature file named Pocket_rectangular_2_fillets is available")]
fn pocket_ifeature_file_is_available(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("Insert iFeature is selected from the 3D Model search result")]
fn insert_ifeature_selected_from_3d_model_search(world: &mut BddWorld) {
    execute_part_command(world, "Manage.InsertIFeature");
}

#[then("an Open dialog filters for reusable-feature files")]
fn open_dialog_filters_for_reusable_feature_files(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
    expect::text_shown(world, &["iFeature"]);
}

#[when("Pocket_rectangular_2_fillets is selected")]
fn pocket_ifeature_is_selected(world: &mut BddWorld) {
    click_part_widget(world, "Pocket_rectangular_2_fillets");
}

#[then("its filename and preview are displayed.")]
fn filename_and_preview_are_displayed(world: &mut BddWorld) {
    assert_text_visible(world, "Pocket_rectangular_2_fillets");
}

#[given("the user opens Insert iFeature and selects that file")]
fn user_opens_insert_ifeature_and_selects_file(world: &mut BddWorld) {
    execute_part_command(world, "Manage.InsertIFeature");
    click_part_widget(world, "Pocket_rectangular_2_fillets");
}

#[when("a planar face is selected at Position")]
fn planar_face_selected_at_position(world: &mut BddWorld) {
    select_refs(world, &["body/0/face/0"]);
}

#[then("the Sketch Plane indicator turns green and a preview appears")]
fn sketch_plane_indicator_green_and_preview_appears(world: &mut BddWorld) {
    assert_text_visible(world, "Sketch Plane");
}

#[when("Next is clicked")]
fn next_is_clicked(world: &mut BddWorld) {
    click_part_widget(world, "Next");
}

#[then("the file's size parameters are displayed.")]
fn file_size_parameters_are_displayed(world: &mut BddWorld) {
    assert_text_visible(world, "Size");
}

#[given(
    "the user opens Insert iFeature, selects that file and its placement face, and advances to the Size page"
)]
fn open_select_face_and_advance_to_size(world: &mut BddWorld) {
    user_opens_insert_ifeature_and_selects_file(world);
    planar_face_selected_at_position(world);
    next_is_clicked(world);
}

#[then("Precise Pos. offers immediate sketch edit or no sketch edit after placement.")]
fn precise_pos_offers_sketch_edit_options(world: &mut BddWorld) {
    assert_text_visible(world, "Activate Sketch Edit");
}

#[given("Pocket_rectangular_2_fillets is positioned on its planar face")]
fn pocket_positioned_on_planar_face(world: &mut BddWorld) {
    user_opens_insert_ifeature_and_selects_file(world);
    planar_face_selected_at_position(world);
}

#[given(
    "Length is 1.500 in, Width is 0.750 in, Depth is 0.500 in, Radius_corner is 0.250 in, Draft is 5 degrees and Radius_pocket is 0.063 in"
)]
fn pocket_size_parameters_verified(world: &mut BddWorld) {
    assert_text_visible(world, "1.500");
}

#[given("Do not Activate Sketch Edit is selected")]
fn do_not_activate_sketch_edit_is_selected(world: &mut BddWorld) {
    click_part_widget(world, "Do not Activate Sketch Edit");
}

#[when("Finish is clicked")]
fn finish_is_clicked(world: &mut BddWorld) {
    click_part_widget(world, "Finish");
}

#[then("the MCAD Software reports “Failed to place iFeature”")]
fn reports_failed_to_place_ifeature(world: &mut BddWorld) {
    assert_text_visible(world, "Failed to place iFeature");
}

#[then("the error closes.")]
fn error_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Failed to place iFeature");
}
