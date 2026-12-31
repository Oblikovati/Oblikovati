// SPDX-License-Identifier: GPL-2.0-only

//! The rows of the list beside a click in the open sketch, and the curves of the visible 3D
//! sketches among them (#4430).

use super::{
    DesktopRuntime,
    model_selection::ClickMode,
    sketch_pick_cue::{NearEntities, PickedItem},
};
use oblikovati_api::types::SketchEntityKind;
use oblikovati_workspace::DocumentFiles;

/// The text of a sketch curve in the selection of the window.
const CURVE: &str = "entity:";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The curves of the visible 3D sketches at a click on an entity. They come last, because the
    /// user works in the open sketch. A tool of the 2D sketch cannot use them.
    pub(super) fn spatial_curve_items(
        &self,
        pixel: [i32; 2],
        entities: &NearEntities,
    ) -> Vec<(PickedItem, String)> {
        if entities.is_empty() || self.takes_only_entities() {
            return Vec::new();
        }
        let curves = self.closed_curve_names_at(pixel).into_iter();
        curves
            .map(|(id, name)| (PickedItem::Spatial(id), name))
            .collect()
    }

    /// The open sketch and the model have one selection, thus the item replaces both.
    pub(super) fn select_picked_item(&mut self, item: PickedItem) {
        self.clear_model_items();
        match item {
            PickedItem::Entity(id) => self.workspace.select_sketch_entity(id, false),
            PickedItem::Constraint(id) => self.workspace.select_sketch_constraint(id, false),
            PickedItem::SplinePart(part) => self.workspace.select_spline_part(part, false),
            PickedItem::Spatial(id) => {
                return self.click_model_item(format!("{CURVE}{id}"), ClickMode::Replace);
            }
        };
        self.report_sketch_selection();
    }

    pub(super) fn selected_spatial_curve(&self) -> Option<u64> {
        let [only] = self.selected_model_items() else {
            return None;
        };
        only.strip_prefix(CURVE)?.parse().ok()
    }
}

/// The status line tells why the tool keeps the pick that it has.
pub(super) fn refused_candidate(item: PickedItem) -> String {
    match item {
        PickedItem::SplinePart((spline, segment)) => format!(
            "Segment {} of the control polygon of spline {}: expected a curve or a point of the sketch",
            segment + 1,
            spline.0
        ),
        _ => format!("sketch candidate {item:?}: expected an entity for a tool"),
    }
}

pub(super) fn mark_pick_item(id: u64, dimension: bool) -> (PickedItem, String) {
    let word = if dimension { "Dimension" } else { "Constraint" };
    (PickedItem::Constraint(id), word.to_owned())
}

pub(super) fn pick_entity_row(
    (id, kind): &(u64, SketchEntityKind),
    sketch: &str,
    midpoint: Option<u64>,
) -> (PickedItem, String) {
    let word = if Some(*id) == midpoint && matches!(kind.0.as_ref(), "line" | "arc") {
        "Middle Point"
    } else {
        entity_word(kind)
    };
    (PickedItem::Entity(*id), format!("{word} ({sketch})"))
}

fn entity_word(kind: &SketchEntityKind) -> &'static str {
    match kind.0.as_ref() {
        "point" => "Point",
        "ellipse" | "ellipticalArc" => "Ellipse",
        "text" => "Text",
        "image" => "Image",
        _ => "Curve",
    }
}
