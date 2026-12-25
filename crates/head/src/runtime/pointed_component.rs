// SPDX-License-Identifier: GPL-2.0-only
//! The component under the pointer has a green outline before a click (#4433).

use super::{DesktopRuntime, selection_presentation::OutlineLines};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_gui::GuiCommandState;
use oblikovati_workspace::DocumentFiles;

const POINTED: [f32; 4] = [0.2, 0.85, 0.3, 1.0];

/// What a search depends on: the pointer, the state of the document, and the view.
type Sight = ([i32; 2], Option<(DocumentId, u64)>, [u64; 7]);

/// A search in a large assembly takes time, thus it starts only when the pointer is at rest.
#[derive(Default)]
pub(super) struct PointedComponent {
    last_cursor: Option<[i32; 2]>,
    searched: Option<Sight>,
    outline: Option<OutlineLines>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn refresh_pointed_component(&mut self) {
        let cursor = self.cursor_over_model();
        let cursor = cursor.filter(|_| self.is_active_kind(DocumentKind::Assembly));
        // The next click places the copies, and it does not select.
        let cursor = cursor.filter(|_| !self.places_copies());
        let was_at = std::mem::replace(&mut self.frame.pointed.last_cursor, cursor);
        let Some(cursor) = cursor else {
            self.frame.pointed = PointedComponent::default();
            return;
        };
        let sight = self.sight_at(cursor);
        if was_at != Some(cursor) || self.frame.pointed.searched == Some(sight) {
            return;
        }
        // A click reports a failure of the same search; the pointer only gets no outline.
        let found = self.item_at(SelectorKind::Body, cursor).ok().flatten();
        let outline = found.and_then(|item| self.outline_of(&item).ok());
        self.frame.pointed.searched = Some(sight);
        self.frame.pointed.outline = outline;
    }

    fn sight_at(&self, cursor: [i32; 2]) -> Sight {
        let document = self.workspace.active_document();
        let state = document.map(|document| (document.id(), document.generation()));
        let camera = &self.current_camera;
        let [eye, target] = [camera.eye, camera.target].map(|at| at.map(f64::to_bits));
        let view = [
            eye[0],
            eye[1],
            eye[2],
            target[0],
            target[1],
            target[2],
            camera.scale.to_bits(),
        ];
        (cursor, state, view)
    }

    pub(super) fn apply_pointed_component(&self, commands: &mut GuiCommandState) {
        if let Some(outline) = &self.frame.pointed.outline {
            self.draw_lines(commands, POINTED, &outline.to_vec());
        }
    }
}
