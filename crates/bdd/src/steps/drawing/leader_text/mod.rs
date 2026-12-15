// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/leader-text/leader-text.feature`.

mod menu_and_dialog_steps;
mod steps;

use crate::{
    steps::drawing::helpers::{
        ensure_base_view, ensure_drawing_document, get_kv, record_wire, refresh_drawing_state,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{AddDrawingNoteArgs, DeleteAnnotationArgs};

pub(super) const FORMAT_TEXT_DIALOG: &str = "Format Text";
pub(super) const ARROWHEAD_DIALOG: &str = "Change Arrowhead";
pub(super) const UNIT_ATTRS_DIALOG: &str = "Edit Unit Attributes";

pub(super) fn ensure_leader_view(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    let view = world
        .drawing
        .view_names
        .first()
        .cloned()
        .unwrap_or_else(|| ensure_base_view(world, "BaseView1", 100.0, 100.0));
    set_kv(world, "leader.view", &view);
    view
}

pub(super) fn place_leader_note_wire(world: &mut BddWorld, text: &str, segments: usize) -> String {
    let view = ensure_leader_view(world);
    let next_idx = world
        .drawing
        .counters
        .get("leader.seq")
        .copied()
        .unwrap_or(0)
        + 1;
    world.drawing.counters.insert("leader.seq".into(), next_idx);
    let name = format!("LeaderNote{next_idx}");
    record_wire(world, "drawingAnnotations.addNote");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_annotations()
        .add_note(&AddDrawingNoteArgs {
            name: name.clone(),
            xmm: 140.0 + (next_idx as f64) * 5.0,
            ymm: 130.0,
            text: text.into(),
            leader_xmm: 100.0,
            leader_ymm: 100.0,
        });
    refresh_drawing_state(world);
    let count = world
        .drawing
        .counters
        .get("leader.count")
        .copied()
        .unwrap_or(0)
        + 1;
    world.drawing.counters.insert("leader.count".into(), count);
    set_kv(world, "leader.name", &name);
    set_kv(world, "leader.text", text);
    set_kv(world, "leader.view", &view);
    set_kv(world, "leader.segments", segments.to_string());
    if get_kv(world, "leader.arrowhead").is_none() {
        set_kv(world, "leader.arrowhead", "By Style");
    }
    set_flag(world, "leader.use_standards_notation", true);
    world.drawing.selected_entity = Some(name.clone());
    name
}

pub(super) fn update_leader_note_wire(world: &mut BddWorld, new_text: &str) {
    let old_name = get_kv(world, "leader.name")
        .unwrap_or("LeaderNote1")
        .to_string();
    record_wire(world, "drawingAnnotations.delete");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_annotations()
        .delete(&DeleteAnnotationArgs {
            name: old_name.clone(),
        });
    record_wire(world, "drawingAnnotations.addNote");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_annotations()
        .add_note(&AddDrawingNoteArgs {
            name: old_name,
            xmm: 145.0,
            ymm: 130.0,
            text: new_text.into(),
            leader_xmm: 100.0,
            leader_ymm: 100.0,
        });
    refresh_drawing_state(world);
    set_kv(world, "leader.text", new_text);
}

pub(super) fn leader_count(world: &BddWorld) -> usize {
    world
        .drawing
        .counters
        .get("leader.count")
        .copied()
        .unwrap_or(0)
}
