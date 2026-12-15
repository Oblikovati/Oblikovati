// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/leader-text/leader-text.feature`.

mod menu_and_dialog_steps;
mod steps;

use crate::{
    steps::drawing::helpers::{
        click_widget_live, ensure_base_view, ensure_drawing_document, list_annotations, list_views,
        record_wire, refresh_drawing_state, wait_for_widget,
    },
    world::BddWorld,
};
use oblikovati_api::wire::AddDrawingNoteArgs;

pub(super) const FORMAT_TEXT_DIALOG: &str = "Format Text";
pub(super) const ARROWHEAD_DIALOG: &str = "Change Arrowhead";
pub(super) const UNIT_ATTRS_DIALOG: &str = "Edit Unit Attributes";

pub(super) fn ensure_leader_view(world: &mut BddWorld) -> String {
    ensure_drawing_document(world);
    let views = list_views(world);
    if let Some(existing) = views.first() {
        return existing.name.clone();
    }
    ensure_base_view(world, "BaseView1", 100.0, 100.0)
}

pub(super) fn place_leader_note_wire(world: &mut BddWorld, text: &str) -> String {
    let _ = ensure_leader_view(world);
    let next_idx = list_annotations(world).len() + 1;
    let name = format!("LeaderNote{next_idx}");
    record_wire(world, "drawingAnnotations.addNote");
    world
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
        })
        .expect("drawingAnnotations.addNote should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_entity = Some(name.clone());
    name
}

pub(super) fn start_leader_text_ribbon(world: &mut BddWorld) {
    let _ = ensure_leader_view(world);
    let _ = click_widget_live(world, "Annotate");
    let _ = click_widget_live(world, "Leader Text");
}

pub(super) fn assert_widget_enabled(world: &BddWorld, query: &str, expected: bool) {
    let node = wait_for_widget(world, query);
    assert_eq!(
        node.enabled, expected,
        "expected accessible widget {query:?} enabled={expected}, got {}",
        node.enabled
    );
}
