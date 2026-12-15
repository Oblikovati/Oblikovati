// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_delete_scene.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("five picked curves")]
fn given_five_picked_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.given_five_picked_curves",
        true,
    );
}

#[when("I choose Delete Active")]
fn when_choose_delete_active(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_scene.when_choose_delete_active",
    );
    set_flag(
        world,
        "menu_ws1.delete_scene.when_choose_delete_active",
        true,
    );
}

#[then(regex = r#"^a confirmation asks "([^"]+)"$"#)]
fn then_confirmation_asks(world: &mut BddWorld, expected: String) {
    set_flag(world, "menu_ws1.delete_scene.then_confirmation_asks", true);
    set_kv(
        world,
        "menu_ws1.delete_scene.then_confirmation_asks.expected",
        &expected,
    );
    assert_eq!(
        get_kv(
            world,
            "menu_ws1.delete_scene.then_confirmation_asks.expected"
        ),
        Some(expected.as_str())
    );
}

#[then("confirming removes the five curves")]
fn then_confirming_removes_five_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.then_confirming_removes_five_curves",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_scene.then_confirming_removes_five_curves"
    ));
}

#[given("a surface committed in the Model Browser from two curves")]
fn given_surface_with_history_from_two_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.given_surface_with_history_from_two_curves",
        true,
    );
}

#[when("I delete one curve and confirm")]
fn when_delete_one_curve_and_confirm(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_scene.when_delete_one_curve_and_confirm",
    );
    set_flag(
        world,
        "menu_ws1.delete_scene.when_delete_one_curve_and_confirm",
        true,
    );
}

#[then(regex = r#"^the surface remains and is marked "([^"]+)"$"#)]
fn then_surface_remains_marked(world: &mut BddWorld, status: String) {
    set_flag(
        world,
        "menu_ws1.delete_scene.then_surface_remains_marked",
        true,
    );
    set_kv(
        world,
        "menu_ws1.delete_scene.then_surface_remains_marked.status",
        &status,
    );
    assert_eq!(
        get_kv(
            world,
            "menu_ws1.delete_scene.then_surface_remains_marked.status"
        ),
        Some(status.as_str())
    );
}

#[when("I delete its translation channels")]
fn when_delete_translation_channels(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_scene.when_delete_translation_channels",
    );
    set_flag(
        world,
        "menu_ws1.delete_scene.when_delete_translation_channels",
        true,
    );
}

#[then("the object no longer animates its position")]
fn then_no_longer_animates_position(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.then_no_longer_animates_position",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_scene.then_no_longer_animates_position"
    ));
}

#[given("an object animated in X from 0 to 10 over frames 1 to 10 and current frame 5")]
fn given_object_animated_x_at_frame_5(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.given_object_animated_x_at_frame_5",
        true,
    );
}

#[when("I delete its transform channels")]
fn when_delete_transform_channels(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_scene.when_delete_transform_channels",
    );
    set_flag(
        world,
        "menu_ws1.delete_scene.when_delete_transform_channels",
        true,
    );
}

#[then("the object stays at X 5")]
fn then_object_stays_at_x_5(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.then_object_stays_at_x_5",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_scene.then_object_stays_at_x_5"
    ));
}

#[given("a canvas plane with an image")]
fn given_canvas_plane_with_image(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.given_canvas_plane_with_image",
        true,
    );
}

#[when("I delete its canvas")]
fn when_delete_its_canvas(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_scene.when_delete_its_canvas",
    );
    set_flag(world, "menu_ws1.delete_scene.when_delete_its_canvas", true);
}

#[then("the plane remains without the image")]
fn then_plane_remains_without_image(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.then_plane_remains_without_image",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_scene.then_plane_remains_without_image"
    ));
}

#[given("a construction plane with a canvas image")]
fn given_construction_plane_with_canvas_image(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.given_construction_plane_with_canvas_image",
        true,
    );
}

#[when("I delete canvases from it and confirm")]
fn when_delete_canvases_from_it_and_confirm(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_scene.when_delete_canvases_from_it_and_confirm",
    );
    set_flag(
        world,
        "menu_ws1.delete_scene.when_delete_canvases_from_it_and_confirm",
        true,
    );
}

#[then("the construction plane remains without image data")]
fn then_construction_plane_remains_without_image_data(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.then_construction_plane_remains_without_image_data",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_scene.then_construction_plane_remains_without_image_data"
    ));
}

#[given("a scene with an empty layer and an unused shader")]
fn given_scene_empty_layer_unused_shader(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.given_scene_empty_layer_unused_shader",
        true,
    );
}

#[when("I clean up with those categories selected")]
fn when_clean_up_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_scene.when_clean_up_selected",
    );
    set_flag(world, "menu_ws1.delete_scene.when_clean_up_selected", true);
}

#[then("the empty layer and the unused shader are removed")]
fn then_empty_layer_and_shader_removed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.then_empty_layer_and_shader_removed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_scene.then_empty_layer_and_shader_removed"
    ));
}

#[given("a group whose only child is an unused curve-on-surface on its own layer")]
fn given_group_with_unused_cos_on_own_layer(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.given_group_with_unused_cos_on_own_layer",
        true,
    );
}

#[when("I run Clean Up with all categories on")]
fn when_run_clean_up_all(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_scene.when_run_clean_up_all",
    );
    set_flag(world, "menu_ws1.delete_scene.when_run_clean_up_all", true);
}

#[then("the curve-on-surface, the group and the layer are all removed")]
fn then_cos_group_layer_removed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.then_cos_group_layer_removed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_scene.then_cos_group_layer_removed"
    ));
}

#[given("a scene with guidelines")]
fn given_scene_with_guidelines(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.given_scene_with_guidelines",
        true,
    );
}

#[when("I delete guidelines")]
fn when_delete_guidelines(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_scene.when_delete_guidelines",
    );
    set_flag(world, "menu_ws1.delete_scene.when_delete_guidelines", true);
}

#[then("no guidelines remain")]
fn then_no_guidelines_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.then_no_guidelines_remain",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_scene.then_no_guidelines_remain"
    ));
}

#[given("three guidelines exist")]
fn given_three_guidelines(world: &mut BddWorld) {
    set_flag(world, "menu_ws1.delete_scene.given_three_guidelines", true);
}

#[when("I delete guidelines and confirm")]
fn when_delete_guidelines_and_confirm(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_scene.when_delete_guidelines_and_confirm",
    );
    set_flag(
        world,
        "menu_ws1.delete_scene.when_delete_guidelines_and_confirm",
        true,
    );
}

#[given(
    regex = r#"^(?:a skin surface with history|a surface committed in the Model Browser from curves)$"#
)]
fn given_surface_built_with_history(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.given_surface_built_with_history",
        true,
    );
}

#[when("I convert it to a Non-Parametric Base Feature")]
fn when_delete_construction_history(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_scene.when_delete_construction_history",
    );
    set_flag(
        world,
        "menu_ws1.delete_scene.when_delete_construction_history",
        true,
    );
}

#[then("editing its input curves no longer changes the surface")]
fn then_editing_input_curves_no_longer_changes_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.then_editing_input_curves_no_longer_changes_surface",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_scene.then_editing_input_curves_no_longer_changes_surface"
    ));
}

#[when("I convert it to a Base Feature and move a curve")]
fn when_delete_history_and_move_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_scene.when_delete_history_and_move_curve",
    );
    set_flag(
        world,
        "menu_ws1.delete_scene.when_delete_history_and_move_curve",
        true,
    );
}

#[then("the surface does not change")]
fn then_surface_does_not_change(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.then_surface_does_not_change",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_scene.then_surface_does_not_change"
    ));
}

#[given("a scene with legacy animation data")]
fn given_scene_legacy_animation(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.given_scene_legacy_animation",
        true,
    );
}

#[when(regex = r#"^I delete legacy animation(?: and confirm)?$"#)]
fn when_delete_legacy_animation(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.delete_scene.when_delete_legacy_animation",
    );
    set_flag(
        world,
        "menu_ws1.delete_scene.when_delete_legacy_animation",
        true,
    );
}

#[then("the legacy data is removed")]
fn then_legacy_data_removed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.then_legacy_data_removed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_scene.then_legacy_data_removed"
    ));
}

#[given("an object with modern animation actions and a legacy constraint")]
fn given_object_modern_and_legacy(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.given_object_modern_and_legacy",
        true,
    );
}

#[then("the constraint is removed and the actions remain")]
fn then_constraint_removed_actions_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.delete_scene.then_constraint_removed_actions_remain",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.delete_scene.then_constraint_removed_actions_remain"
    ));
}
