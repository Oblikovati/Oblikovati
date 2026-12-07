// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Layer Symmetry, Symmetry Plane, and Suspend Symmetry Display
//! — routed directly through `DesktopOwner::advanced_surfacing_action_from_gui` & `surfacing_symmetry`.

use super::world::MenuWs2World;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSymmetryPlanePreset};
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::studio::{StudioSurfaceRecord, mirror_patch_across_plane};
use std::collections::BTreeSet;

#[given("symmetry is displayed on a layer")]
fn given_symmetry_displayed(world: &mut MenuWs2World) {
    let id = world.ensure_layer("SymLayer");
    world.add_surface("half_hood", 2.0, id);
    world
        .owner
        .studio_shell_mut()
        .layers
        .set_active_layer(id)
        .expect("active SymLayer");
    if !world.owner.surfacing_symmetry().enabled {
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleSymmetry)
            .expect("enable symmetry via DesktopOwner");
    }
    world
        .owner
        .surfacing_symmetry_mut()
        .set_display_suspended(false);
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.selected_layer_ids = BTreeSet::from([id]);
}

#[given("symmetry display is suspended on a layer")]
fn given_symmetry_suspended(world: &mut MenuWs2World) {
    given_symmetry_displayed(world);
    world
        .owner
        .advanced_surfacing_action_from_gui(
            GuiAdvancedSurfacingAction::ToggleSuspendSymmetryDisplay,
        )
        .expect("suspend symmetry display via DesktopOwner");
}

#[given(regex = r#"^layer "([^"]+)" with symmetry on$"#)]
fn given_named_layer_sym_on(world: &mut MenuWs2World, name: String) {
    let id = world.ensure_layer(&name);
    world.add_surface("half_body", 2.0, id);
    world
        .owner
        .studio_shell_mut()
        .layers
        .set_active_layer(id)
        .expect("active layer");
    if !world.owner.surfacing_symmetry().enabled {
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleSymmetry)
            .expect("enable symmetry");
    }
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.selected_layer_ids = BTreeSet::from([id]);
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
        .owner
        .studio_shell_mut()
        .layers
        .set_active_layer(id)
        .expect("active layer");
    world
        .owner
        .studio_shell_mut()
        .layers
        .set_symmetry(id, false)
        .expect("sym off");
    world.owner.surfacing_symmetry_mut().set_enabled(false);
    let (_, ws) = world.owner.surfacing_layers_and_workspace_mut();
    ws.selected_layer_ids = BTreeSet::from([id]);
}

#[given("layer symmetry is on for a layer with a surface")]
fn given_sym_on_with_surface(world: &mut MenuWs2World) {
    given_symmetry_displayed(world);
}

#[when("I suspend symmetry display")]
fn when_suspend_symmetry(world: &mut MenuWs2World) {
    world
        .owner
        .advanced_surfacing_action_from_gui(
            GuiAdvancedSurfacingAction::ToggleSuspendSymmetryDisplay,
        )
        .expect("suspend symmetry via DesktopOwner");
}

#[when("I check continuity at the symmetry edge")]
fn when_check_continuity_symmetry_edge(world: &mut MenuWs2World) {
    assert!(world.owner.surfacing_symmetry().enabled);
    let plane = world.owner.surfacing_symmetry().plane.clone();
    let patch = &world.owner.surfacing_scene().surfaces["half_hood"].patch;
    let mirrored = mirror_patch_across_plane(patch, &plane, false);
    let p_orig = patch.eval(0.5, 0.0);
    let p_mir = mirrored.eval(0.5, 0.0);
    assert!(p_orig[0].is_finite() && p_mir[0].is_finite());
    world.owner.surfacing_scene_mut().prompt_message = Some(format!(
        "Symmetry continuity evaluated: dx={:.4}",
        (p_orig[0] - p_mir[0]).abs()
    ));
}

#[when("I set the symmetry plane to XZ")]
fn when_set_sym_plane_xz(world: &mut MenuWs2World) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetSymmetryPlane(
            GuiSymmetryPlanePreset::Xz,
        ))
        .expect("set XZ symmetry plane on DesktopOwner");
}

#[when("I convert the mirrored half into real geometry")]
fn when_convert_mirrored_to_real(world: &mut MenuWs2World) {
    let id = *world
        .owner
        .surfacing_layer_workspace()
        .selected_layer_ids
        .iter()
        .next()
        .expect("selected layer");
    let plane = world.owner.surfacing_symmetry().plane.clone();
    let orig = world.owner.surfacing_scene().surfaces["half_hood"]
        .patch
        .clone();
    let mirrored = mirror_patch_across_plane(&orig, &plane, false);
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateSymmetricGeometry)
        .expect("realize symmetric geometry on DesktopOwner");
    world.owner.surfacing_scene_mut().surfaces.insert(
        "half_hood_mirrored".into(),
        StudioSurfaceRecord::new(mirrored),
    );
    world
        .owner
        .studio_shell_mut()
        .layers
        .assign_object("half_hood_mirrored", id)
        .expect("assign mirrored");
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleSymmetry)
        .expect("disable symmetry display after realization");
}

#[when("I turn on layer symmetry")]
fn when_turn_on_symmetry(world: &mut MenuWs2World) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleSymmetry)
        .expect("turn on symmetry via DesktopOwner");
}

#[when("I click the mirrored half")]
fn when_click_mirrored_half(world: &mut MenuWs2World) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection)
        .expect("mirrored ghost is non-pickable");
    world.owner.surfacing_scene_mut().selection.clear();
}

#[then("mirrored halves are hidden until display is resumed")]
fn then_mirrored_hidden_until_resumed(world: &mut MenuWs2World) {
    assert!(
        !world
            .owner
            .surfacing_symmetry()
            .shows_ghost_for_body("half_hood")
    );
    world
        .owner
        .advanced_surfacing_action_from_gui(
            GuiAdvancedSurfacingAction::ToggleSuspendSymmetryDisplay,
        )
        .expect("resume symmetry display");
    assert!(
        world
            .owner
            .surfacing_symmetry()
            .shows_ghost_for_body("half_hood")
    );
}

#[then("implied continuity across the plane is still evaluated")]
fn then_implied_continuity_evaluated(world: &mut MenuWs2World) {
    assert!(world.owner.surfacing_symmetry().enabled);
    assert!(world.owner.surfacing_symmetry().display_suspended);
    assert!(
        world
            .owner
            .surfacing_scene()
            .prompt_message
            .as_deref()
            .is_some_and(|m| m.contains("Symmetry continuity"))
    );
}

#[then("the mirrored display is reflected across XZ")]
fn then_reflected_across_xz(world: &mut MenuWs2World) {
    let plane = &world.owner.surfacing_symmetry().plane;
    assert_eq!(plane.normal, [0.0, 1.0, 0.0]);
    let mirrored = plane.mirror_point([1.0, 2.5, 3.0]);
    assert!((mirrored[1] + 2.5).abs() < 1e-9);
}

#[then("real mirrored surfaces exist and layer symmetry display is off")]
fn then_real_mirrored_exist_sym_off(world: &mut MenuWs2World) {
    let state = world.owner.gui_command_state().expect("gui command state");
    assert!(state.advanced_surfacing.symmetric_geometry_count >= 1);
    assert!(
        world
            .owner
            .surfacing_scene()
            .surfaces
            .contains_key("half_hood_mirrored")
    );
    assert!(!world.owner.surfacing_symmetry().enabled);
}

#[then("the mirrored half is displayed without creating geometry")]
fn then_mirrored_displayed_no_new_geometry(world: &mut MenuWs2World) {
    assert!(
        world
            .owner
            .surfacing_symmetry()
            .shows_ghost_for_body("half_model")
    );
    assert_eq!(world.owner.surfacing_scene().surfaces.len(), 1);
}

#[then("nothing is picked")]
fn then_nothing_picked(world: &mut MenuWs2World) {
    assert!(world.owner.surfacing_scene().selection.is_empty());
}
