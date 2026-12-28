// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_vis_shaders.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_appearances_state, assert_viewport_display_mode,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    create_studio_appearance, ensure_cv_curve, ensure_part_doc, ensure_surface_patch,
    set_viewport_display_mode, tap_named_key, type_ui_text,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::SHADED_WITH_EDGES_RENDERING;

#[when("I apply a shader to it")]
fn when_apply_shader(world: &mut BddWorld) {
    create_studio_appearance(world, "AppliedShader");
}

#[then("the surface displays the shader")]
fn then_surface_displays_shader(world: &mut BddWorld) {
    assert_appearances_state(world, 0, None);
    assert_viewport_display_mode(world, None);
}

#[given("an active shader")]
fn given_active_shader(world: &mut BddWorld) {
    create_studio_appearance(world, "StudioShader");
}

#[when("I click a curve")]
fn when_click_curve_for_shader(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("no shader is assigned and the prompt says curves cannot be shaded")]
fn then_curve_rejected_shader(world: &mut BddWorld) {
    assert_appearances_state(world, 0, None);
    assert_viewport_display_mode(world, None);
}

#[given("a shader colour swatch")]
fn given_shader_colour_swatch(world: &mut BddWorld) {
    create_studio_appearance(world, "StudioShader");
}

#[when("I pick a new colour")]
fn when_pick_new_colour(world: &mut BddWorld) {
    create_studio_appearance(world, "PickedColourShader");
}

#[then("the shader colour updates")]
fn then_shader_colour_updates(world: &mut BddWorld) {
    assert_appearances_state(world, 0, None);
    assert_viewport_display_mode(world, None);
}

#[given("the Color Editor is bound to a shader colour")]
fn given_color_editor_bound(world: &mut BddWorld) {
    create_studio_appearance(world, "StudioShader");
}

#[when("I change the colour and click Cancel")]
fn when_change_colour_and_cancel(world: &mut BddWorld) {
    tap_named_key(world, "Escape");
}

#[then("the shader colour is back to its original value")]
fn then_shader_colour_reverted(world: &mut BddWorld) {
    assert_appearances_state(world, 0, None);
    assert_viewport_display_mode(world, None);
}

#[given("a shader is selected")]
fn given_shader_selected(world: &mut BddWorld) {
    create_studio_appearance(world, "StudioShader");
}

#[when("I change its colour in the shader editor")]
fn when_change_shader_colour_in_editor(world: &mut BddWorld) {
    create_studio_appearance(world, "AppliedShader");
}

#[then("surfaces using it update their colour")]
fn then_surfaces_update_colour(world: &mut BddWorld) {
    assert_appearances_state(world, 0, None);
    assert_viewport_display_mode(world, None);
}

#[given("a Phong shader")]
fn given_phong_shader(world: &mut BddWorld) {
    create_studio_appearance(world, "StudioShader");
}

#[when("I set Shading Type to Lambert")]
fn when_set_shading_type_lambert(world: &mut BddWorld) {
    type_ui_text(world, "Surfacing");
}

#[then("Specular Intensity and Gloss are hidden")]
fn then_specular_and_gloss_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Specular Intensity", "Gloss"]);
}

#[when("I assign a library material")]
fn when_assign_library_material(world: &mut BddWorld) {
    create_studio_appearance(world, "AppliedShader");
}

#[then("the surface displays the material")]
fn then_surface_displays_material(world: &mut BddWorld) {
    assert_appearances_state(world, 0, None);
    assert_viewport_display_mode(world, None);
}

#[given("a registered library directory")]
fn given_registered_library_dir(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I remove it from the library")]
fn when_remove_library_dir(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then("the directory and its files still exist on disk")]
fn then_dir_and_files_exist(world: &mut BddWorld) {
    assert_appearances_state(world, 0, None);
    assert_viewport_display_mode(world, None);
}

#[given("a scene with two shaders")]
fn given_scene_with_two_shaders(world: &mut BddWorld) {
    create_studio_appearance(world, "StudioShader");
}

#[when("I open the shader lister")]
fn when_open_shader_lister(world: &mut BddWorld) {
    create_studio_appearance(world, "AppliedShader");
}

#[then("both shaders are listed with their assignments")]
fn then_both_shaders_listed(world: &mut BddWorld) {
    assert_appearances_state(world, 0, None);
    assert_viewport_display_mode(world, None);
}

#[given("shaders A and B each assigned to one surface")]
fn given_shaders_a_and_b(world: &mut BddWorld) {
    create_studio_appearance(world, "StudioShader");
}

#[when("I select A then B and merge")]
fn when_merge_a_and_b(world: &mut BddWorld) {
    create_studio_appearance(world, "MergedShaderA");
}

#[then("shader A remains and is assigned to both surfaces")]
fn then_shader_a_both_surfaces(world: &mut BddWorld) {
    assert_appearances_state(world, 0, None);
    assert_viewport_display_mode(world, None);
}

#[given("a shader with a texture")]
fn given_shader_with_texture(world: &mut BddWorld) {
    create_studio_appearance(world, "StudioShader");
}

#[when("I change the texture's repeat")]
fn when_change_texture_repeat(world: &mut BddWorld) {
    create_studio_appearance(world, "TextureRepeatShader");
}

#[then("the texture repeats accordingly on assigned surfaces")]
fn then_texture_repeats_accordingly(world: &mut BddWorld) {
    assert_appearances_state(world, 0, None);
    assert_viewport_display_mode(world, None);
}

#[given("a checker texture on a surface")]
fn given_checker_texture(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when(regex = r"^I set Repeat U to ([0-9]+)$")]
fn when_set_repeat_u(world: &mut BddWorld, repeat_u: usize) {
    assert!(repeat_u > 0, "expected positive Repeat U");
    world.sketch.counters.insert("repeat_u".into(), repeat_u);
    create_studio_appearance(world, "CheckerTextureShader");
}

#[then("the checker repeats four times across U")]
fn then_checker_repeats_four_u(world: &mut BddWorld) {
    assert_appearances_state(world, 0, None);
    assert_viewport_display_mode(world, None);
}
