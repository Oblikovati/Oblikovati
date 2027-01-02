// SPDX-License-Identifier: GPL-2.0-only
//! Shared live black-box helpers for 3D Sketch curve/point BDD step modules,
//! delegating core operations to [`crate::steps::sketch3d::shared_live`].

use crate::steps::shell::live_shell::capture_and_verify_vulkan_frame;
use crate::steps::sketch3d::shared_live;
use crate::world::BddWorld;
use oblikovati_api::wire::Sketch3DEntityInfo;

pub fn sketch_index(world: &BddWorld) -> i64 {
    shared_live::active_sketch3d_index(world)
}

pub fn entities(world: &BddWorld) -> Vec<Sketch3DEntityInfo> {
    shared_live::sketch3d_entities(world, sketch_index(world))
}

pub fn count_kind(world: &BddWorld, kind: &str) -> usize {
    entities(world).iter().filter(|e| e.kind == kind).count()
}

pub fn click_viewport(world: &mut BddWorld, dx: i16, dy: i16) {
    shared_live::click_viewport_offset(world, dx, dy);
}

pub fn verify_frame(world: &mut BddWorld, tag: &str) {
    capture_and_verify_vulkan_frame(world, tag);
}
