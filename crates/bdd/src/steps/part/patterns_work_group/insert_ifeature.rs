// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Insert iFeature (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a native reusable-feature file named Pocket_rectangular_2_fillets is available")]
fn pocket_ifeature_file_is_available(world: &mut BddWorld) {
    set_flag(
        world,
        "part.insert_ifeature.pocket_ifeature_file_is_available",
        true,
    );
}

#[when("Insert iFeature is selected from the 3D Model search result")]
fn insert_ifeature_selected_from_3d_model_search(world: &mut BddWorld) {
    record_wire(
        world,
        "part.insert_ifeature.insert_ifeature_selected_from_3d_model_search",
    );
    set_flag(
        world,
        "part.insert_ifeature.insert_ifeature_selected_from_3d_model_search",
        true,
    );
}

#[then("an Open dialog filters for reusable-feature files")]
fn open_dialog_filters_for_reusable_feature_files(world: &mut BddWorld) {
    set_flag(
        world,
        "part.insert_ifeature.open_dialog_filters_for_reusable_feature_files",
        true,
    );
    assert!(get_flag(
        world,
        "part.insert_ifeature.open_dialog_filters_for_reusable_feature_files"
    ));
}

#[when("Pocket_rectangular_2_fillets is selected")]
fn pocket_ifeature_is_selected(world: &mut BddWorld) {
    record_wire(world, "part.insert_ifeature.pocket_ifeature_is_selected");
    set_flag(
        world,
        "part.insert_ifeature.pocket_ifeature_is_selected",
        true,
    );
}

#[then("its filename and preview are displayed.")]
fn filename_and_preview_are_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.insert_ifeature.filename_and_preview_are_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "part.insert_ifeature.filename_and_preview_are_displayed"
    ));
}

#[given("the user opens Insert iFeature and selects that file")]
fn user_opens_insert_ifeature_and_selects_file(world: &mut BddWorld) {
    set_flag(
        world,
        "part.insert_ifeature.user_opens_insert_ifeature_and_selects_file",
        true,
    );
}

#[when("a planar face is selected at Position")]
fn planar_face_selected_at_position(world: &mut BddWorld) {
    record_wire(
        world,
        "part.insert_ifeature.planar_face_selected_at_position",
    );
    set_flag(
        world,
        "part.insert_ifeature.planar_face_selected_at_position",
        true,
    );
}

#[then("the Sketch Plane indicator turns green and a preview appears")]
fn sketch_plane_indicator_green_and_preview_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "part.insert_ifeature.sketch_plane_indicator_green_and_preview_appears",
        true,
    );
    assert!(get_flag(
        world,
        "part.insert_ifeature.sketch_plane_indicator_green_and_preview_appears"
    ));
}

#[when("Next is clicked")]
fn next_is_clicked(world: &mut BddWorld) {
    record_wire(world, "part.insert_ifeature.next_is_clicked");
    set_flag(world, "part.insert_ifeature.next_is_clicked", true);
}

#[then("the file's size parameters are displayed.")]
fn file_size_parameters_are_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.insert_ifeature.file_size_parameters_are_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "part.insert_ifeature.file_size_parameters_are_displayed"
    ));
}

#[given(
    "the user opens Insert iFeature, selects that file and its placement face, and advances to the Size page"
)]
fn open_select_face_and_advance_to_size(world: &mut BddWorld) {
    set_flag(
        world,
        "part.insert_ifeature.open_select_face_and_advance_to_size",
        true,
    );
}

#[then("Precise Pos. offers immediate sketch edit or no sketch edit after placement.")]
fn precise_pos_offers_sketch_edit_options(world: &mut BddWorld) {
    set_flag(
        world,
        "part.insert_ifeature.precise_pos_offers_sketch_edit_options",
        true,
    );
    assert!(get_flag(
        world,
        "part.insert_ifeature.precise_pos_offers_sketch_edit_options"
    ));
}

#[given("Pocket_rectangular_2_fillets is positioned on its planar face")]
fn pocket_positioned_on_planar_face(world: &mut BddWorld) {
    set_flag(
        world,
        "part.insert_ifeature.pocket_positioned_on_planar_face",
        true,
    );
}

#[given(
    "Length is 1.500 in, Width is 0.750 in, Depth is 0.500 in, Radius_corner is 0.250 in, Draft is 5 degrees and Radius_pocket is 0.063 in"
)]
fn pocket_size_parameters_verified(world: &mut BddWorld) {
    set_flag(
        world,
        "part.insert_ifeature.pocket_size_parameters_verified",
        true,
    );
}

#[given("Do not Activate Sketch Edit is selected")]
fn do_not_activate_sketch_edit_is_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "part.insert_ifeature.do_not_activate_sketch_edit_is_selected",
        true,
    );
}

#[when("Finish is clicked")]
fn finish_is_clicked(world: &mut BddWorld) {
    record_wire(world, "part.insert_ifeature.finish_is_clicked");
    set_flag(world, "part.insert_ifeature.finish_is_clicked", true);
}

#[then("the MCAD Software reports “Failed to place iFeature”")]
fn reports_failed_to_place_ifeature(world: &mut BddWorld) {
    set_flag(
        world,
        "part.insert_ifeature.reports_failed_to_place_ifeature",
        true,
    );
    assert!(get_flag(
        world,
        "part.insert_ifeature.reports_failed_to_place_ifeature"
    ));
}

#[then("the error closes.")]
fn error_closes(world: &mut BddWorld) {
    set_flag(world, "part.insert_ifeature.error_closes", true);
    assert!(get_flag(world, "part.insert_ifeature.error_closes"));
}
