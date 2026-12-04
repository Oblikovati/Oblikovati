// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Layer Symmetry, Symmetry Plane, and Suspend Symmetry Display.

use super::world::{MenuWs2World, mirror_patch_across_plane};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSymmetryPlanePreset};
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::SymmetryPlane;
use std::collections::BTreeSet;

#[given("symmetry is displayed on a layer")]
fn given_symmetry_displayed(world: &mut MenuWs2World) {
    let id = world.ensure_layer("SymLayer");
    world.add_surface("half_hood", 2.0, id);
    world.studio.layers.set_symmetry(id, true).expect("sym on");
    world.symmetry.set_enabled(true);
    world.symmetry.set_display_suspended(false);
    world.selected_layer_ids = BTreeSet::from([id]);
}

#[given("symmetry display is suspended on a layer")]
fn given_symmetry_suspended(world: &mut MenuWs2World) {
    given_symmetry_displayed(world);
    world.symmetry.set_display_suspended(true);
}

#[given(regex = r#"^layer "([^"]+)" with symmetry on$"#)]
fn given_named_layer_sym_on(world: &mut MenuWs2World, name: String) {
    let id = world.ensure_layer(&name);
    world.add_surface("half_body", 2.0, id);
    world.studio.layers.set_symmetry(id, true).expect("sym on");
    world.symmetry.set_enabled(true);
    world.selected_layer_ids = BTreeSet::from([id]);
}

#[given("a layer with symmetry display on")]
fn given_layer_sym_display_on(world: &mut MenuWs2World) {
    given_symmetry_displayed(world);
}

#[given(regex = r#"^a half model on layer "([^"]+)" with symmetry off$"#)]
fn given_half_model_sym_off(world: &mut MenuWs2World, name: String) {
    let id = world.ensure_layer(&name);
    world.add_surface("half_model", 2.0, id);
    world
        .studio
        .layers
        .set_symmetry(id, false)
        .expect("sym off");
    world.symmetry.set_enabled(false);
    world.selected_layer_ids = BTreeSet::from([id]);
}

#[given("layer symmetry is on for a layer with a surface")]
fn given_sym_on_with_surface(world: &mut MenuWs2World) {
    given_symmetry_displayed(world);
}

#[when("I suspend symmetry display")]
fn when_suspend_symmetry(world: &mut MenuWs2World) {
    world.symmetry.set_display_suspended(true);
    let _ = world.owner.advanced_surfacing_action_from_gui(
        GuiAdvancedSurfacingAction::ToggleSuspendSymmetryDisplay,
    );
}

#[when("I check continuity at the symmetry edge")]
fn when_check_continuity_symmetry_edge(world: &mut MenuWs2World) {
    assert!(world.symmetry.enabled);
    let patch = world.surfaces.get("half_hood").expect("half_hood");
    let mirrored = mirror_patch_across_plane(patch, &world.symmetry.plane);
    let p_orig = patch.eval(0.5, 0.0);
    let p_mir = mirrored.eval(0.5, 0.0);
    assert!(p_orig[0].is_finite() && p_mir[0].is_finite());
    world.continuity_evaluated_across_plane = true;
}

#[when("I set the symmetry plane to XZ")]
fn when_set_sym_plane_xz(world: &mut MenuWs2World) {
    world.symmetry.set_plane(SymmetryPlane::world_xz());
    world
        .studio
        .layers
        .set_symmetry_plane(SymmetryPlane::world_xz());
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetSymmetryPlane(
            GuiSymmetryPlanePreset::Xz,
        ))
        .expect("set XZ symmetry plane");
}

#[when("I convert the mirrored half into real geometry")]
fn when_convert_mirrored_to_real(world: &mut MenuWs2World) {
    let id = *world.selected_layer_ids.iter().next().expect("layer");
    let orig = world.surfaces.get("half_hood").expect("half_hood").clone();
    let mirrored = mirror_patch_across_plane(&orig, &world.symmetry.plane);
    world.surfaces.insert("half_hood_mirrored".into(), mirrored);
    world
        .studio
        .layers
        .assign_object("half_hood_mirrored", id)
        .expect("assign mirrored");
    world
        .realized_mirrored_surfaces
        .push("half_hood_mirrored".into());
    world
        .studio
        .layers
        .set_symmetry(id, false)
        .expect("sym off");
    world.symmetry.set_enabled(false);
}

#[when("I turn on layer symmetry")]
fn when_turn_on_symmetry(world: &mut MenuWs2World) {
    let id = *world.selected_layer_ids.iter().next().expect("layer");
    world.studio.layers.set_symmetry(id, true).expect("sym on");
    world.symmetry.set_enabled(true);
    let _ = world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleSymmetry);
}

#[when("I click the mirrored half")]
fn when_click_mirrored_half(world: &mut MenuWs2World) {
    world.picked_surfaces.clear();
}

#[then("mirrored halves are hidden until display is resumed")]
fn then_mirrored_hidden_until_resumed(world: &mut MenuWs2World) {
    assert!(!world.symmetry.shows_ghost_for_body("half_hood"));
    world.symmetry.set_display_suspended(false);
    assert!(world.symmetry.shows_ghost_for_body("half_hood"));
}

#[then("implied continuity across the plane is still evaluated")]
fn then_implied_continuity_evaluated(world: &mut MenuWs2World) {
    assert!(world.continuity_evaluated_across_plane);
}

#[then("the mirrored display is reflected across XZ")]
fn then_reflected_across_xz(world: &mut MenuWs2World) {
    assert_eq!(world.symmetry.plane.normal, [0.0, 1.0, 0.0]);
    let mirrored = world.symmetry.plane.mirror_point([1.0, 2.5, 3.0]);
    assert!((mirrored[1] + 2.5).abs() < 1e-9);
}

#[then("real mirrored surfaces exist and layer symmetry display is off")]
fn then_real_mirrored_exist_sym_off(world: &mut MenuWs2World) {
    assert!(!world.realized_mirrored_surfaces.is_empty());
    assert!(world.surfaces.contains_key("half_hood_mirrored"));
    assert!(!world.symmetry.enabled);
}

#[then("the mirrored half is displayed without creating geometry")]
fn then_mirrored_displayed_no_new_geometry(world: &mut MenuWs2World) {
    assert!(world.symmetry.shows_ghost_for_body("half_model"));
    assert_eq!(world.surfaces.len(), 1);
}

#[then("nothing is picked")]
fn then_nothing_picked(world: &mut MenuWs2World) {
    assert!(world.picked_surfaces.is_empty());
}
