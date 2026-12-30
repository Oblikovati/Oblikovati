// SPDX-License-Identifier: GPL-2.0-only
//! Shared live-panel helpers for solid-model `sweep` BDD scenarios (#4305, #4432).

use crate::{
    steps::{
        expect,
        part::{panel, patterns_work_group::ops::body_volume_cm3, preview_view},
    },
    world::BddWorld,
};

pub(super) const COMMAND: &str = "Create.Sweep";
pub(super) const TITLE: &str = "Sweep";
pub(super) const SOLID: &str = "Sweep1";
pub(super) const SURFACE: &str = "SweepSrf1";
pub(super) const ORIENTATION: &str = "Orientation";
pub(super) const TAPER: &str = "Taper";
pub(super) const TWIST: &str = "Twist";
pub(super) const BOOLEAN: &str = "Boolean";
pub(super) const GUIDE: &str = "Guide";
pub(super) const OPT_SINGLE: &str = "Optimize for Single Selection";

pub(super) fn select_profile(world: &mut BddWorld, sketch: &str) {
    panel::make_empty(world, "Profile");
    panel::pick_row(world, "Profile", sketch);
    expect::field_value(world, "Profile", "1/1");
}

pub(super) fn select_path(world: &mut BddWorld, sketch: &str) {
    panel::make_empty(world, "Path");
    panel::pick_row(world, "Path", sketch);
    expect::field_value(world, "Path", "1");
}

pub(super) fn open_with_sketches(world: &mut BddWorld, profile: &str, path: &str) {
    panel::open(world, COMMAND, TITLE);
    select_profile(world, profile);
    select_path(world, path);
}

pub(super) fn accept_solid(world: &mut BddWorld) {
    panel::accept(world, TITLE);
    panel::healthy(world, SOLID);
}

pub(super) fn reopen_solid(world: &mut BddWorld) {
    panel::reopen(world, SOLID, TITLE);
}

pub(super) fn create_tapered_sweep(world: &mut BddWorld) {
    open_with_sketches(world, "Sketch1", "Sketch2");
    panel::choose(world, ORIENTATION, "Follow Path");
    panel::enter(world, TAPER, "5 deg");
    accept_solid(world);
    expect::solid_count(world, 1);
}

pub(super) fn create_joined_boss(world: &mut BddWorld) {
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
    open_with_sketches(world, "Sketch2", "Sketch3");
    panel::choose(world, BOOLEAN, "Join");
    accept_solid(world);
    expect::solid_count(world, 1);
}

pub(super) fn create_inward_cut(world: &mut BddWorld) {
    let before = body_volume_cm3(world, 0);
    world.part.last_volume_cm3 = Some(before);
    open_with_sketches(world, "Sketch2", "Sketch3");
    panel::choose(world, BOOLEAN, "Cut");
    accept_solid(world);
    expect::solid_count(world, 1);
    let after = body_volume_cm3(world, 0);
    assert!(
        after < before,
        "expected Cut sweep to reduce volume (before={before}, after={after})"
    );
}

pub(super) fn keep_preview(world: &mut BddWorld) {
    world.part.last_preview = Some(preview_view::shown(world).numbers());
}

pub(super) fn preview_changed(world: &mut BddWorld) {
    let before = world.part.last_preview.expect("the preview before");
    let now = preview_view::wait_until(world, "a changed sweep preview", |now| {
        now.pixels >= preview_view::FACE_PIXELS && now.numbers() != before
    });
    world.part.last_preview = Some(now.numbers());
}
