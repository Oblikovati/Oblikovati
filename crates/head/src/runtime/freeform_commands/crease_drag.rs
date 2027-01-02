// SPDX-License-Identifier: GPL-2.0-only
//! Crease Edges: the user drags a selected edge to change its sharpness (#4405). The change comes
//! with the release of the button as one undo step.
use super::crease::{FULL_WEIGHT, crease_of};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::SelectorKind;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Freeform.Crease";
/// A shorter movement is a click.
const LEAST_DRAG: i32 = 4;
/// The pixels for a sharpness of 1, to the right and up.
const STEP: [f64; 2] = [10.0, 20.0];

/// The edge that the pointer holds.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::runtime) struct CreaseDrag {
    id: u64,
    edge: [i64; 2],
    /// The name of the edge in the selection of the panel.
    item: String,
    from: [i32; 2],
    /// The sharpness at the start, and the one for the present place of the pointer.
    start: f64,
    now: Option<f64>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give the event to the drag; `true` when it must not go to other consumers.
    pub(in crate::runtime) fn try_route_crease_drag(&mut self, event: &ViewportEvent) -> bool {
        match event {
            ViewportEvent::Focus(false) | ViewportEvent::Mapped(false) => {
                self.frame.crease_drag = None;
                false
            }
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                self.drag_crease_to(*position)
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed,
                position,
                ..
            }) => self.press_crease(*pressed, *position),
            _ => false,
        }
    }

    fn press_crease(&mut self, is_pressed: bool, position: [i32; 2]) -> bool {
        match is_pressed {
            true => self.hold_crease_at(position),
            false => self.drop_crease(position),
        }
    }

    fn hold_crease_at(&mut self, position: [i32; 2]) -> bool {
        let spec = self.shell.property_panel().active_spec();
        let is_open = spec.is_some_and(|spec| spec.command_id == COMMAND);
        let has_edges = !self.frame.pending_freeform_refs.is_empty();
        if !is_open || !has_edges || self.view_is_covered(position) {
            return false;
        }
        self.frame.crease_drag = self.selected_edge_at(position);
        self.frame.crease_drag.is_some()
    }

    fn selected_edge_at(&mut self, from: [i32; 2]) -> Option<CreaseDrag> {
        let item = self.cage_part_at(SelectorKind::Edge, from).ok()??;
        if !self.frame.pending_freeform_refs.contains(&item) {
            return None;
        }
        let spec = self.shell.property_panel().active_spec()?;
        let initial = super::crease::panel_weight(spec).ok()?;
        let (id, edge, cage) = self.cage_edge(&item)?;
        Some(CreaseDrag {
            id,
            edge,
            item,
            from,
            start: crease_of(&cage, edge).map_or(initial, |weight| weight * FULL_WEIGHT),
            now: None,
        })
    }

    fn drag_crease_to(&mut self, position: [i32; 2]) -> bool {
        let Some(drag) = &mut self.frame.crease_drag else {
            return false;
        };
        let [right, down] = [0, 1].map(|axis| position[axis] - drag.from[axis]);
        if drag.now.is_some() || right.abs().max(down.abs()) > LEAST_DRAG {
            let weight = dragged(drag.start, [right, -down]);
            drag.now = Some(weight);
            self.status_message = format!("Sharpness {weight:.2}");
        }
        true
    }

    /// The edge has its sharpness after the drag, thus OK must not change it again.
    fn drop_crease(&mut self, position: [i32; 2]) -> bool {
        let Some(drag) = self.frame.crease_drag.take() else {
            return false;
        };
        let Some(weight) = drag.now else {
            return self.offer_click_to_freeform_panel(position);
        };
        match self.set_crease(drag.id, vec![drag.edge], weight / FULL_WEIGHT) {
            Ok(()) => {
                self.toggle_freeform_ref(drag.item);
                self.status_message = format!("Set sharpness {weight:.2}");
            }
            Err(reason) => self.status_message = reason,
        }
        true
    }
}

/// The sharpness after a movement to the right and up. The larger part of the movement counts.
fn dragged(start: f64, moved: [i32; 2]) -> f64 {
    let axis = usize::from(moved[1].abs() > moved[0].abs());
    (start + f64::from(moved[axis]) / STEP[axis]).clamp(0.0, FULL_WEIGHT)
}

#[cfg(test)]
#[path = "crease_drag_tests.rs"]
mod tests;
