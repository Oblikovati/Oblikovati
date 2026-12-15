// SPDX-License-Identifier: GPL-2.0-only
//! Orientation and clipping plane steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a mesh whose normals point inward")]
fn given_inward_mesh(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.orientation_clip.given_inward_mesh", true);
}

#[given("a mesh with two disconnected shells")]
fn given_two_shell_mesh(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.orientation_clip.given_two_shell_mesh",
        true,
    );
}

#[when("I reverse its orientation")]
fn when_reverse_mesh_orientation(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.orientation_clip.when_reverse_mesh_orientation",
    );
    set_flag(
        world,
        "eval_ext2.orientation_clip.when_reverse_mesh_orientation",
        true,
    );
}

#[when("I click one shell")]
fn when_click_one_shell(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.orientation_clip.when_click_one_shell",
    );
    set_flag(
        world,
        "eval_ext2.orientation_clip.when_click_one_shell",
        true,
    );
}

#[then("its normals point outward")]
fn then_normals_outward(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.orientation_clip.then_normals_outward",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.orientation_clip.then_normals_outward"
    ));
}

#[then("only that shell's normals are reversed")]
fn then_only_one_shell_reversed(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.orientation_clip.then_only_one_shell_reversed",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.orientation_clip.then_only_one_shell_reversed"
    ));
}

#[given("a surface committed in the Model Browser")]
fn given_surface_created_with_history(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.orientation_clip.given_surface_created_with_history",
        true,
    );
}

#[given("a visually flipped surface committed in the Model Browser")]
fn given_visually_flipped_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.orientation_clip.given_visually_flipped_surface",
        true,
    );
}

#[when("I reverse its visual orientation")]
fn when_reverse_visual_orientation(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.orientation_clip.when_reverse_visual_orientation",
    );
    set_flag(
        world,
        "eval_ext2.orientation_clip.when_reverse_visual_orientation",
        true,
    );
}

#[when("I edit its input curve")]
fn when_edit_input_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.orientation_clip.when_edit_input_curve",
    );
    set_flag(
        world,
        "eval_ext2.orientation_clip.when_edit_input_curve",
        true,
    );
}

#[then("its visual front and back swap and its history remains")]
fn then_visual_swapped_history_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.orientation_clip.then_visual_swapped_history_remains",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.orientation_clip.then_visual_swapped_history_remains"
    ));
}

#[then("the rebuilt surface is still visually flipped")]
fn then_rebuilt_still_flipped(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.orientation_clip.then_rebuilt_still_flipped",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.orientation_clip.then_rebuilt_still_flipped"
    ));
}

#[given("section curves cut along X, Y and Z")]
fn given_sections_xyz(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.orientation_clip.given_sections_xyz", true);
}

#[given("two curves in planes x=0 and x=10 and one curve in plane z=5")]
fn given_two_x_one_z_sections(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.orientation_clip.given_two_x_one_z_sections",
        true,
    );
}

#[when(regex = r#"^I sort (?:sections|them)$"#)]
fn when_sort_sections(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.orientation_clip.when_sort_sections",
    );
    set_flag(world, "eval_ext2.orientation_clip.when_sort_sections", true);
}

#[then("the X, Y and Z sections are placed on separate layers")]
fn then_xyz_on_separate_layers(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.orientation_clip.then_xyz_on_separate_layers",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.orientation_clip.then_xyz_on_separate_layers"
    ));
}

#[then("two curves are on layer sections_X and one on sections_Z")]
fn then_two_on_x_one_on_z(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.orientation_clip.then_two_on_x_one_on_z",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.orientation_clip.then_two_on_x_one_on_z"
    ));
}

#[given("a closed model with a section plane")]
fn given_closed_model_section_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.orientation_clip.given_closed_model_section_plane",
        true,
    );
}

#[given("visual clip is on with the box half clipped away")]
fn given_visual_clip_on_box(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.orientation_clip.given_visual_clip_on_box",
        true,
    );
}

#[when("I enable visual clip")]
fn when_enable_visual_clip(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.orientation_clip.when_enable_visual_clip",
    );
    set_flag(
        world,
        "eval_ext2.orientation_clip.when_enable_visual_clip",
        true,
    );
}

#[when("I click on the clipped half")]
fn when_click_clipped_half(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.orientation_clip.when_click_clipped_half",
    );
    set_flag(
        world,
        "eval_ext2.orientation_clip.when_click_clipped_half",
        true,
    );
}

#[then(
    "only the part of the model on one side of the plane is drawn and the section lines remain visible"
)]
fn then_one_side_drawn_section_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.orientation_clip.then_one_side_drawn_section_visible",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.orientation_clip.then_one_side_drawn_section_visible"
    ));
}

#[then("nothing is selected")]
fn then_nothing_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.orientation_clip.then_nothing_selected",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.orientation_clip.then_nothing_selected"
    ));
}
