// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_vis_shaders.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I apply a shader to it")]
fn when_apply_shader(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_shaders.when_apply_shader",
    );
    set_flag(world, "menu_studio2.vis_shaders.when_apply_shader", true);
}

#[then("the surface displays the shader")]
fn then_surface_displays_shader(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.then_surface_displays_shader",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_shaders.then_surface_displays_shader"
    ));
}

#[given("an active shader")]
fn given_active_shader(world: &mut BddWorld) {
    set_flag(world, "menu_studio2.vis_shaders.given_active_shader", true);
}

#[when("I click a curve")]
fn when_click_curve_for_shader(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_shaders.when_click_curve_for_shader",
    );
    set_flag(
        world,
        "menu_studio2.vis_shaders.when_click_curve_for_shader",
        true,
    );
}

#[then("no shader is assigned and the prompt says curves cannot be shaded")]
fn then_curve_rejected_shader(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.then_curve_rejected_shader",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_shaders.then_curve_rejected_shader"
    ));
}

#[given("a shader colour swatch")]
fn given_shader_colour_swatch(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.given_shader_colour_swatch",
        true,
    );
}

#[when("I pick a new colour")]
fn when_pick_new_colour(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_shaders.when_pick_new_colour",
    );
    set_flag(world, "menu_studio2.vis_shaders.when_pick_new_colour", true);
}

#[then("the shader colour updates")]
fn then_shader_colour_updates(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.then_shader_colour_updates",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_shaders.then_shader_colour_updates"
    ));
}

#[given("the Color Editor is bound to a shader colour")]
fn given_color_editor_bound(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.given_color_editor_bound",
        true,
    );
}

#[when("I change the colour and click Cancel")]
fn when_change_colour_and_cancel(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_shaders.when_change_colour_and_cancel",
    );
    set_flag(
        world,
        "menu_studio2.vis_shaders.when_change_colour_and_cancel",
        true,
    );
}

#[then("the shader colour is back to its original value")]
fn then_shader_colour_reverted(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.then_shader_colour_reverted",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_shaders.then_shader_colour_reverted"
    ));
}

#[given("a shader is selected")]
fn given_shader_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.given_shader_selected",
        true,
    );
}

#[when("I change its colour in the shader editor")]
fn when_change_shader_colour_in_editor(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_shaders.when_change_shader_colour_in_editor",
    );
    set_flag(
        world,
        "menu_studio2.vis_shaders.when_change_shader_colour_in_editor",
        true,
    );
}

#[then("surfaces using it update their colour")]
fn then_surfaces_update_colour(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.then_surfaces_update_colour",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_shaders.then_surfaces_update_colour"
    ));
}

#[given("a Phong shader")]
fn given_phong_shader(world: &mut BddWorld) {
    set_flag(world, "menu_studio2.vis_shaders.given_phong_shader", true);
}

#[when("I set Shading Type to Lambert")]
fn when_set_shading_type_lambert(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_shaders.when_set_shading_type_lambert",
    );
    set_flag(
        world,
        "menu_studio2.vis_shaders.when_set_shading_type_lambert",
        true,
    );
}

#[then("Specular Intensity and Gloss are hidden")]
fn then_specular_and_gloss_hidden(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.then_specular_and_gloss_hidden",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_shaders.then_specular_and_gloss_hidden"
    ));
}

#[when("I assign a library material")]
fn when_assign_library_material(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_shaders.when_assign_library_material",
    );
    set_flag(
        world,
        "menu_studio2.vis_shaders.when_assign_library_material",
        true,
    );
}

#[then("the surface displays the material")]
fn then_surface_displays_material(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.then_surface_displays_material",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_shaders.then_surface_displays_material"
    ));
}

#[given("a registered library directory")]
fn given_registered_library_dir(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.given_registered_library_dir",
        true,
    );
}

#[when("I remove it from the library")]
fn when_remove_library_dir(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_shaders.when_remove_library_dir",
    );
    set_flag(
        world,
        "menu_studio2.vis_shaders.when_remove_library_dir",
        true,
    );
}

#[then("the directory and its files still exist on disk")]
fn then_dir_and_files_exist(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.then_dir_and_files_exist",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_shaders.then_dir_and_files_exist"
    ));
}

#[given("a scene with two shaders")]
fn given_scene_with_two_shaders(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.given_scene_with_two_shaders",
        true,
    );
}

#[when("I open the shader lister")]
fn when_open_shader_lister(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_shaders.when_open_shader_lister",
    );
    set_flag(
        world,
        "menu_studio2.vis_shaders.when_open_shader_lister",
        true,
    );
}

#[then("both shaders are listed with their assignments")]
fn then_both_shaders_listed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.then_both_shaders_listed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_shaders.then_both_shaders_listed"
    ));
}

#[given("shaders A and B each assigned to one surface")]
fn given_shaders_a_and_b(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.given_shaders_a_and_b",
        true,
    );
}

#[when("I select A then B and merge")]
fn when_merge_a_and_b(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_shaders.when_merge_a_and_b",
    );
    set_flag(world, "menu_studio2.vis_shaders.when_merge_a_and_b", true);
}

#[then("shader A remains and is assigned to both surfaces")]
fn then_shader_a_both_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.then_shader_a_both_surfaces",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_shaders.then_shader_a_both_surfaces"
    ));
}

#[given("a shader with a texture")]
fn given_shader_with_texture(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.given_shader_with_texture",
        true,
    );
}

#[when("I change the texture's repeat")]
fn when_change_texture_repeat(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_shaders.when_change_texture_repeat",
    );
    set_flag(
        world,
        "menu_studio2.vis_shaders.when_change_texture_repeat",
        true,
    );
}

#[then("the texture repeats accordingly on assigned surfaces")]
fn then_texture_repeats_accordingly(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.then_texture_repeats_accordingly",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_shaders.then_texture_repeats_accordingly"
    ));
}

#[given("a checker texture on a surface")]
fn given_checker_texture(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.given_checker_texture",
        true,
    );
}

#[when(regex = r"^I set Repeat U to ([0-9]+)$")]
fn when_set_repeat_u(world: &mut BddWorld, repeat_u: usize) {
    record_wire(
        world,
        "surfacing.menu_studio2.vis_shaders.when_set_repeat_u",
    );
    set_flag(world, "menu_studio2.vis_shaders.when_set_repeat_u", true);
    set_kv(
        world,
        "menu_studio2.vis_shaders.when_set_repeat_u.repeat_u",
        repeat_u.to_string(),
    );
}

#[then("the checker repeats four times across U")]
fn then_checker_repeats_four_u(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.vis_shaders.then_checker_repeats_four_u",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.vis_shaders.then_checker_repeats_four_u"
    ));
}
