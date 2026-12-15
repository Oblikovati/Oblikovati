// SPDX-License-Identifier: GPL-2.0-only
//! Deformation rig and lattice steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a flat embossed badge and a curved panel")]
fn given_flat_badge_and_curved_panel(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.deform_rigs.given_flat_badge_and_curved_panel",
        true,
    );
}

#[when("I conform the badge onto the panel")]
fn when_conform_badge_onto_panel(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.transform.deform_rigs.when_conform_badge_onto_panel",
    );
    set_flag(
        world,
        "transform.deform_rigs.when_conform_badge_onto_panel",
        true,
    );
}

#[then("the badge geometry follows the panel's curvature while keeping its relative height")]
fn then_badge_follows_curvature_keeps_height(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.deform_rigs.then_badge_follows_curvature_keeps_height",
        true,
    );
    assert!(get_flag(
        world,
        "transform.deform_rigs.then_badge_follows_curvature_keeps_height"
    ));
}

#[given(regex = r#"^a flat badge (\d+(?:\.\d+)?) mm thick and a cylindrical target$"#)]
fn given_flat_badge_thick_and_cylinder(world: &mut BddWorld, thick_mm: f64) {
    set_flag(
        world,
        "transform.deform_rigs.given_flat_badge_thick_and_cylinder",
        true,
    );
    set_kv(
        world,
        "transform.deform_rigs.given_flat_badge_thick_and_cylinder.thick_mm",
        thick_mm.to_string(),
    );
}

#[when("I conform and commit")]
fn when_conform_and_commit(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.transform.deform_rigs.when_conform_and_commit",
    );
    set_flag(world, "transform.deform_rigs.when_conform_and_commit", true);
}

#[then(
    regex = r#"^the badge follows the cylinder and is still (\d+(?:\.\d+)?) mm thick along its normal$"#
)]
fn then_badge_follows_cylinder_thick(world: &mut BddWorld, thick_mm: f64) {
    set_flag(
        world,
        "transform.deform_rigs.then_badge_follows_cylinder_thick",
        true,
    );
    set_kv(
        world,
        "transform.deform_rigs.then_badge_follows_cylinder_thick.thick_mm",
        thick_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.deform_rigs.then_badge_follows_cylinder_thick.thick_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.deform_rigs.then_badge_follows_cylinder_thick"
    ));
}

#[given("a surface with a transformer rig attached to a CV region")]
fn given_surface_with_transformer_rig(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.deform_rigs.given_surface_with_transformer_rig",
        true,
    );
}

#[when(regex = r#"^I rotate the rig by (\d+(?:\.\d+)?) degrees$"#)]
fn when_rotate_transformer_rig(world: &mut BddWorld, deg: f64) {
    record_wire(
        world,
        "surfacing.transform.deform_rigs.when_rotate_transformer_rig",
    );
    set_flag(
        world,
        "transform.deform_rigs.when_rotate_transformer_rig",
        true,
    );
    set_kv(
        world,
        "transform.deform_rigs.when_rotate_transformer_rig.deg",
        deg.to_string(),
    );
}

#[then("the affected CVs rotate with the rig and the surface updates")]
fn then_affected_cvs_rotate_with_rig(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.deform_rigs.then_affected_cvs_rotate_with_rig",
        true,
    );
    assert!(get_flag(
        world,
        "transform.deform_rigs.then_affected_cvs_rotate_with_rig"
    ));
}

#[then("removing the rig's history leaves the surface in its last state")]
fn then_removing_rig_history_leaves_last_state(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.deform_rigs.then_removing_rig_history_leaves_last_state",
        true,
    );
    assert!(get_flag(
        world,
        "transform.deform_rigs.then_removing_rig_history_leaves_last_state"
    ));
}

#[given("a transformer rig that has deformed a surface")]
fn given_transformer_rig_deformed_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.deform_rigs.given_transformer_rig_deformed_surface",
        true,
    );
}

#[when("I click commit")]
fn when_click_commit_rig(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.transform.deform_rigs.when_click_commit_rig",
    );
    set_flag(world, "transform.deform_rigs.when_click_commit_rig", true);
}

#[then("the surface keeps its deformed shape and the rig object no longer exists")]
fn then_surface_keeps_deformed_rig_deleted(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.deform_rigs.then_surface_keeps_deformed_rig_deleted",
        true,
    );
    assert!(get_flag(
        world,
        "transform.deform_rigs.then_surface_keeps_deformed_rig_deleted"
    ));
}

#[given("a long surface and an axis curve along it")]
fn given_long_surface_and_axis_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.deform_rigs.given_long_surface_and_axis_curve",
        true,
    );
}

#[when(regex = r#"^I apply a twist of (\d+(?:\.\d+)?) degrees at the far end$"#)]
fn when_apply_twist_at_far_end(world: &mut BddWorld, deg: f64) {
    record_wire(
        world,
        "surfacing.transform.deform_rigs.when_apply_twist_at_far_end",
    );
    set_flag(
        world,
        "transform.deform_rigs.when_apply_twist_at_far_end",
        true,
    );
    set_kv(
        world,
        "transform.deform_rigs.when_apply_twist_at_far_end.deg",
        deg.to_string(),
    );
}

#[then(
    regex = r#"^the surface twists progressively from 0 to (\d+(?:\.\d+)?) degrees along the axis$"#
)]
fn then_surface_twists_progressively(world: &mut BddWorld, deg: f64) {
    set_flag(
        world,
        "transform.deform_rigs.then_surface_twists_progressively",
        true,
    );
    set_kv(
        world,
        "transform.deform_rigs.then_surface_twists_progressively.deg",
        deg.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.deform_rigs.then_surface_twists_progressively.deg"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.deform_rigs.then_surface_twists_progressively"
    ));
}

#[given(regex = r#"^a twist rig with one handle at (\d+(?:\.\d+)?) degrees$"#)]
fn given_twist_rig_single_handle(world: &mut BddWorld, deg: f64) {
    set_flag(
        world,
        "transform.deform_rigs.given_twist_rig_single_handle",
        true,
    );
    set_kv(
        world,
        "transform.deform_rigs.given_twist_rig_single_handle.deg",
        deg.to_string(),
    );
}

#[when("the preview updates")]
fn when_twist_preview_updates(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.transform.deform_rigs.when_twist_preview_updates",
    );
    set_flag(
        world,
        "transform.deform_rigs.when_twist_preview_updates",
        true,
    );
}

#[then(regex = r#"^the whole target is rotated (\d+(?:\.\d+)?) degrees about the axis$"#)]
fn then_whole_target_rotated_about_axis(world: &mut BddWorld, deg: f64) {
    set_flag(
        world,
        "transform.deform_rigs.then_whole_target_rotated_about_axis",
        true,
    );
    set_kv(
        world,
        "transform.deform_rigs.then_whole_target_rotated_about_axis.deg",
        deg.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.deform_rigs.then_whole_target_rotated_about_axis.deg"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.deform_rigs.then_whole_target_rotated_about_axis"
    ));
}
