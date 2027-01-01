// SPDX-License-Identifier: GPL-2.0-only
//! The marker of an arc length locator: a drag moves it along its curve (#4405).

use super::DesktopRuntime;
use oblikovati_foundation::DocumentId;
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Inspect.MeasureArcLength";
/// The pointer can be this far from a marker, in pixels.
const REACH: i32 = 8;
/// The place below the pointer has the depth of the curve after some steps, also when the curve goes
/// away from the user.
const DEPTH_STEPS: usize = 4;

/// The marker that follows the mouse.
pub(super) struct MarkerDrag {
    document: DocumentId,
    locator: u64,
    at: [f64; 3],
    /// The part of the length of the curve, after the first motion.
    part: Option<f64>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Take the marker at the pointer while its tool runs. A click elsewhere measures a new curve.
    pub(super) fn press_locator_marker(&mut self, position: [i32; 2]) -> bool {
        let tool = self.running_locator_tool();
        let document = tool
            .filter(|it| it.command == COMMAND)
            .map(|it| it.document);
        let held = document.zip(self.marker_below(position));
        self.frame.locators.marker = held.map(|(document, (locator, at))| MarkerDrag {
            document,
            locator,
            at,
            part: None,
        });
        self.frame.locators.marker.is_some()
    }

    fn marker_below(&self, position: [i32; 2]) -> Option<(u64, [f64; 3])> {
        let locators = self.visible_locators();
        let markers = locators.filter_map(|it| Some((it.row.id, it.marker?)));
        let near = markers.filter_map(|marker| {
            let pixel = self.badge_pixel(marker.1)?;
            let away = [0, 1].map(|axis| (position[axis] - pixel[axis]).pow(2));
            Some((away[0] + away[1], marker))
        });
        let nearest = near.min_by_key(|(far, _)| *far)?;
        (nearest.0 <= REACH.pow(2)).then_some(nearest.1)
    }

    /// The partial length follows the pointer.
    pub(in crate::runtime) fn drag_locator_marker(&mut self, position: [i32; 2]) {
        self.drag_view_point(position);
        let Some((part, at)) = self.marker_place_below(position) else {
            return;
        };
        if let Some(drag) = &mut self.frame.locators.marker {
            (drag.part, drag.at) = (Some(part), at);
        }
        self.frame.locators.key = None;
        self.refresh_locators();
    }

    fn marker_place_below(&mut self, position: [i32; 2]) -> Option<(f64, [f64; 3])> {
        let drag = self.frame.locators.marker.as_ref()?;
        let (held, mut found) = ((drag.document, drag.locator), (0.0, drag.at));
        for _ in 0..DEPTH_STEPS {
            let below = self.place_beside(found.1, position).ok()?;
            found = self.marker_near(held, below)?;
        }
        Some(found)
    }

    fn marker_near(
        &mut self,
        (document, locator): (DocumentId, u64),
        at: [f64; 3],
    ) -> Option<(f64, [f64; 3])> {
        let evaluated = self.workspace.evaluate_part(document).ok()?;
        let front = self.workspace.active_document()?.as_part()?;
        evaluated
            .locator_marker_near(front.document(), locator, at)
            .ok()
    }

    /// The new place of the marker is one step of the history.
    pub(in crate::runtime) fn release_locator_marker(&mut self) {
        self.release_view_point();
        let Some(drag) = self.frame.locators.marker.take() else {
            return;
        };
        let Some(part) = drag.part else {
            return;
        };
        let moved = self
            .workspace
            .edit_part(drag.document, "Move Marker", |document| {
                document.move_locator_marker(drag.locator, part)
            });
        self.frame.locators.key = None;
        self.refresh_locators();
        self.status_message = match moved {
            Ok(_) => self.marker_length(drag.locator).unwrap_or_default(),
            Err(cause) => cause.to_string(),
        };
    }

    fn marker_length(&self, locator: u64) -> Option<String> {
        let shown = self.visible_locators().find(|it| it.row.id == locator)?;
        shown.labels.first().map(|label| label.1.clone())
    }

    /// The locator and the part of its curve while the user moves its marker.
    pub(super) fn held_marker(&self) -> Option<(u64, f64)> {
        let drag = self.frame.locators.marker.as_ref()?;
        Some((drag.locator, drag.part?))
    }
}
