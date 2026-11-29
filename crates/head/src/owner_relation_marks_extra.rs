// SPDX-License-Identifier: GPL-2.0-only
//! Extra relation-mark helpers (Symmetric glyphs and viewport pick input filters).
use super::{RelationMark, circular_center_radius, line_fraction, line_middle, point_at};
use oblikovati_model::sketch::{Sketch2D, SketchConstraintId, SketchEntityId};

pub(super) fn symmetric_marks(
    geometry: &Sketch2D,
    id: SketchConstraintId,
    elements: [SketchEntityId; 2],
    axis: SketchEntityId,
) -> Vec<RelationMark> {
    let related = vec![elements[0], elements[1], axis];
    [
        entity_anchor(geometry, elements[0]),
        entity_anchor(geometry, elements[1]),
        line_fraction(geometry, axis, 0.35),
    ]
    .into_iter()
    .flatten()
    .map(|at| RelationMark {
        id,
        at,
        text: "Sym".into(),
        related: related.clone(),
    })
    .collect()
}

fn entity_anchor(geometry: &Sketch2D, id: SketchEntityId) -> Option<[f64; 2]> {
    if let Some(pos) = point_at(geometry, id) {
        return Some(pos);
    }
    if let Some(mid) = line_middle(geometry, id) {
        return Some(mid);
    }
    let (center, radius) = circular_center_radius(geometry, id)?;
    let offset = radius * std::f64::consts::FRAC_1_SQRT_2;
    Some([center[0] + offset, center[1] + offset])
}

pub(in super::super) fn cancels_pick(event: oblikovati_viewport::ViewportEvent) -> bool {
    use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey, ViewportPhysicalKey};
    matches!(
        event,
        ViewportEvent::Input(
            ViewportInput::PhysicalKey {
                key: ViewportPhysicalKey::Escape,
                pressed: true,
                ..
            } | ViewportInput::Key {
                key: ViewportKey::Cancel,
                pressed: true,
            }
        )
    )
}

pub(in super::super) fn left_press(event: oblikovati_viewport::ViewportEvent) -> Option<[i32; 2]> {
    use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
    match event {
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            ..
        }) => Some(position),
        _ => None,
    }
}
