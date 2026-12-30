// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box helpers for 3D Sketch constraint & surface-curve BDD step modules (#4303),
//! delegating core sketch/a11y/input operations to [`super::shared_live`].

use crate::steps::shell::live_shell::{
    capture_and_verify_vulkan_frame, open_document_wire, open_pinned_in_live_window,
};
use crate::steps::sketch3d::shared_live::{active_sketch3d_index, sketch3d_entities};
use crate::world::BddWorld;
use cucumber as _;
use oblikovati_api::types::{Point, Vector};
use oblikovati_api::wire::{SetCameraArgs, Sketch3DEntityInfo};

pub fn current_sketch3d(world: &BddWorld) -> i64 {
    active_sketch3d_index(world)
}

pub fn entities3d(world: &BddWorld, sid: i64) -> Vec<Sketch3DEntityInfo> {
    sketch3d_entities(world, sid)
}

pub fn ids_of_kind(world: &BddWorld, sid: i64, kind: &str) -> Vec<u64> {
    entities3d(world, sid)
        .into_iter()
        .filter(|e| e.kind == kind)
        .map(|e| e.id)
        .collect()
}

pub fn pt3(p: [f64; 3]) -> Point {
    Point {
        x: p[0],
        y: p[1],
        z: p[2],
    }
}

pub fn set_camera_view(world: &mut BddWorld, eye: [f64; 3], target: [f64; 3], tag: &str) {
    let args = SetCameraArgs {
        eye: pt3(eye),
        target: pt3(target),
        up: Vector {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        fov: 45.0_f64.to_radians(),
        ..Default::default()
    };
    let c = world.client().expect("wire client");
    let _ = c.view().set_camera(&args).expect("view.setCamera");
    capture_and_verify_vulkan_frame(world, tag);
}

pub fn aim_and_click_3d_point(world: &mut BddWorld, target: [f64; 3]) {
    let eye = [target[0], target[1], target[2] + 15.0];
    set_camera_view(world, eye, target, "aim-3d-target");
    super::pick_colour::note(world);
    super::shared_live::click_viewport_offset(world, 0, 0);
}

pub fn tap_key_live(world: &mut BddWorld, key: &str) {
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key}) failed: {e}"));
}

pub fn given_mcad_software_is_running(world: &mut BddWorld) {
    if world.app().is_err() {
        world
            .launch_app(&[])
            .expect("launch live oblikovati window");
    }
}

pub fn given_mcad_has_part_document_open(world: &mut BddWorld) {
    if world.app().is_err() {
        open_pinned_in_live_window(world, "fixtures/cad/blank-metric-part.opd");
        return;
    }
    let has_docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .is_some_and(|d| !d.is_empty());
    if !has_docs {
        let f = world
            .copy_pinned_fixture("fixtures/cad/blank-metric-part.opd")
            .unwrap();
        let _ = open_document_wire(world, &f);
    }
}
