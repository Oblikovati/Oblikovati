// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch blocks & projection (#4306).

use crate::world::BddWorld;
use oblikovati_api::wire::{AddSketchImageArgs, ProjectGeometryArgs, SketchArgs};

pub(super) use super::super::shared::*;
pub(super) use super::super::shared_asserts::*;

pub(super) fn project_geometry(world: &mut BddWorld, mode: &str) {
    let idx = ensure_active_sketch(world);
    let client = world.client().expect("wire client");
    let sketch_refs = other_sketch_curve_refs(world, idx);
    if !sketch_refs.is_empty()
        && client
            .sketch()
            .project(&ProjectGeometryArgs {
                sketch_index: idx,
                refs: Some(sketch_refs),
                mode: mode.into(),
            })
            .is_ok()
    {
        return;
    }
    if client
        .sketch()
        .project(&ProjectGeometryArgs {
            sketch_index: idx,
            refs: Some(vec!["edge/0".into()]),
            mode: mode.into(),
        })
        .is_ok()
    {
        return;
    }
    client
        .sketch()
        .project(&ProjectGeometryArgs {
            sketch_index: idx,
            refs: Some(vec!["origin".into()]),
            mode: mode.into(),
        })
        .expect("sketch.project");
}

fn other_sketch_curve_refs(world: &BddWorld, active_idx: i64) -> Vec<String> {
    let client = world.client().expect("wire client");
    let mut out = Vec::new();
    if let Ok(sketches) = client.sketch().list() {
        for (i, _) in sketches.sketches.unwrap_or_default().iter().enumerate() {
            let s_idx = i as i64;
            if s_idx == active_idx {
                continue;
            }
            if let Ok(listed) = client.sketch().entities(&SketchArgs {
                sketch_index: s_idx,
            }) {
                out.extend(
                    listed
                        .entities
                        .unwrap_or_default()
                        .into_iter()
                        .filter(|e| !e.reference && e.kind != "point")
                        .map(|e| e.id.to_string()),
                );
            }
        }
    }
    out
}

pub(super) fn add_image(world: &mut BddWorld, path: &str) {
    let idx = ensure_active_sketch(world);
    world
        .client()
        .expect("wire client")
        .sketch()
        .add_image(&AddSketchImageArgs {
            sketch_index: idx,
            ref_: path.into(),
            anchor: Some(vec![0.0, 0.0]),
            width: "50 mm".into(),
            height: "50 mm".into(),
            ..Default::default()
        })
        .expect("sketch.addImage");
}
