// SPDX-License-Identifier: GPL-2.0-only
//! Four views of one document: from the top, the front, and the right, and in perspective (#4405).

use crate::{Workspace, WorkspaceError, host::orientation_frame, workspace_state::WorkspaceState};
use oblikovati_api::{
    types::{
        FRONT_VIEW_ORIENTATION, ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION, Point,
        RIGHT_VIEW_ORIENTATION, TOP_VIEW_ORIENTATION, ViewOrientationTypeEnum,
    },
    wire::CameraView,
};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::DocumentFiles;

/// The window that the user had becomes the one in perspective, and keeps its direction.
const VIEWS: [(&str, Option<ViewOrientationTypeEnum>); 4] = [
    ("Perspective", None),
    ("Top", Some(TOP_VIEW_ORIENTATION)),
    ("Front", Some(FRONT_VIEW_ORIENTATION)),
    ("Right", Some(RIGHT_VIEW_ORIENTATION)),
];

impl<F: DocumentFiles> Workspace<F> {
    /// Give the active document its four views. A view that already has the name of its place
    /// keeps its camera, thus a second call does not undo the work of the user.
    ///
    /// # Errors
    /// Returns an error when no document is open.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(Workspace::new(MemoryDocumentFiles::default()).open_four_views().is_err());
    /// ```
    pub fn open_four_views(&mut self) -> Result<(), WorkspaceError> {
        let document = self.active_document_id().ok_or_else(|| {
            WorkspaceError::NotFound("Four View: expected an active document, got none".into())
        })?;
        let base = self.state.document_camera_view(document);
        for (index, (name, orientation)) in VIEWS.into_iter().enumerate() {
            self.state
                .take_view(document, (index, name), &turned(&base, orientation));
        }
        self.state.activate_view(document, 0);
        Ok(())
    }

    /// The name of a window, when its view has one of its own.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.named_windows().is_empty());
    /// ```
    pub fn named_windows(&self) -> Vec<(u64, String)> {
        let windows = self.document_windows().into_iter();
        let known = &self.state.shell.stores.document_views;
        let named = windows.filter_map(|window| {
            let state = known.get(&window.document)?;
            let index = state.numbers.iter().position(|it| *it == window.number)?;
            let name = &state.views[index].name;
            (!name.starts_with("View ")).then(|| (window.id(), name.clone()))
        });
        named.collect()
    }
}

impl WorkspaceState {
    fn take_view(
        &mut self,
        document: DocumentId,
        (index, name): (usize, &str),
        camera: &CameraView,
    ) {
        let views = &self.document_views(document).views;
        match views.get(index) {
            Some(view) if view.name == name => return,
            Some(_) => self.activate_view(document, index),
            None => drop(self.add_view(document, name.into(), true)),
        }
        self.set_document_camera_view(document, camera);
        self.document_views(document).views[index].name = name.into();
    }
}

/// The same target and the same distance, seen from another side.
fn turned(base: &CameraView, orientation: Option<ViewOrientationTypeEnum>) -> CameraView {
    let Some(side) = orientation.and_then(|it| orientation_frame(it, base)) else {
        return CameraView {
            projection: PERSPECTIVE_PROJECTION,
            ..base.clone()
        };
    };
    let target = &base.target;
    let scale = distance(&base.eye, target) / distance(&side.eye, &side.target);
    CameraView {
        eye: Point {
            x: target.x + side.eye.x * scale,
            y: target.y + side.eye.y * scale,
            z: target.z + side.eye.z * scale,
        },
        up: side.up,
        projection: ORTHOGRAPHIC_PROJECTION,
        ..base.clone()
    }
}

fn distance(from: &Point, to: &Point) -> f64 {
    let parts = [from.x - to.x, from.y - to.y, from.z - to.z];
    parts.iter().map(|part| part * part).sum::<f64>().sqrt()
}

#[cfg(test)]
#[path = "workspace_four_view_tests.rs"]
mod tests;
