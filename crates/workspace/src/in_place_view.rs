// SPDX-License-Identifier: GPL-2.0-only
//! The view of an edit in place: the scene is in the frame of the edited component, with the other
//! components of the top assembly around it (#4438).

use crate::{
    in_place_session::{DocumentCamera, InPlaceLevel},
    types::WorkspaceError,
    workspace_state::WorkspaceState,
};
use oblikovati_api::types::SectionPlane;
use oblikovati_assembly::{
    EvaluatedOccurrence, compose_placements, identity_transform, inverse_placement,
};
use oblikovati_foundation::{DocumentId, Vec3};
use oblikovati_part::PrismMeshOptions;

type Triangles = Vec<[[f64; 3]; 3]>;

impl WorkspaceState {
    /// The components that are not edited, in the frame of the edited component.
    pub(crate) fn in_place_surroundings(
        &mut self,
        options: PrismMeshOptions,
    ) -> Result<Triangles, WorkspaceError> {
        let session = self.awake_in_place().filter(|it| !it.levels.is_empty());
        let Some((top, levels)) = session.map(|it| (it.top, it.levels.clone())) else {
            return Ok(Triangles::new());
        };
        let evaluated = self.evaluate_assembly(top)?;
        let to_component = inverse_placement(&self.placement_of(&levels)?);
        let path: Vec<u64> = levels.iter().map(|level| level.occurrence).collect();
        let around =
            |it: &&EvaluatedOccurrence| !it.hidden && !it.occurrence_path.starts_with(&path);
        let mut shown = Triangles::new();
        for placed in evaluated.occurrences().iter().filter(around) {
            let placement = compose_placements(&to_component, &placed.world_transform);
            shown.extend(placed.triangles_placed_at(&placement, options)?);
        }
        Ok(shown)
    }

    /// The section planes of the top assembly in the frame of the edited component (#4428).
    /// `None`: no component is edited in place, or its assembly does not have it now.
    pub(crate) fn in_place_sections(&self) -> Option<Vec<SectionPlane>> {
        let session = self.awake_in_place().filter(|it| !it.levels.is_empty())?;
        let top = self.require_assembly(session.top).ok()?;
        let to_component = inverse_placement(&self.placement_of(&session.levels).ok()?);
        let placed = |plane: &SectionPlane| plane_in_frame(&to_component, plane);
        Some(top.document().shown_sections().iter().map(placed).collect())
    }

    /// The camera after a step between levels, thus the picture does not move. A component that is
    /// not in its assembly now gives `None`, and the return from it shows the camera of the
    /// assembly.
    pub(crate) fn camera_in_frame_of(
        &self,
        from: &[InPlaceLevel],
        to: &[InPlaceLevel],
    ) -> Result<Option<DocumentCamera>, WorkspaceError> {
        let to_next = inverse_placement(&self.placement_of(to)?);
        let Ok(from) = self.placement_of(from) else {
            return Ok(None);
        };
        let change = compose_placements(&to_next, &from);
        let mut camera = self.camera().clone();
        let above = Vec3::add(camera.eye, camera.up);
        camera.eye = placed_point(&change, camera.eye);
        camera.target = placed_point(&change, camera.target);
        camera.up = Vec3::sub(placed_point(&change, above), camera.eye);
        Ok(Some((camera, self.camera_projection())))
    }

    pub(crate) fn show_in_place_camera(
        &mut self,
        document: DocumentId,
        is_top: bool,
        camera: Option<DocumentCamera>,
    ) {
        if !is_top {
            self.remember_own_camera(document);
        }
        if let Some((camera, projection)) = camera {
            self.camera = camera;
            self.set_camera_projection(projection);
        }
    }

    fn remember_own_camera(&mut self, document: DocumentId) {
        let own = self
            .session_scalars
            .document_cameras
            .get(&document)
            .cloned();
        if let Some(session) = self.aux.in_place.as_mut() {
            session.own_camera = Some((document, own));
        }
    }

    /// The window of the component by itself has its own camera again.
    pub(crate) fn restore_own_camera(&mut self) {
        let kept = self
            .aux
            .in_place
            .as_mut()
            .and_then(|it| it.own_camera.take());
        let Some((document, camera)) = kept else {
            return;
        };
        let cameras = &mut self.session_scalars.document_cameras;
        match camera {
            Some(camera) => cameras.insert(document, camera),
            None => cameras.remove(&document),
        };
    }

    /// From the edited component to the top assembly.
    fn placement_of(&self, levels: &[InPlaceLevel]) -> Result<[f64; 16], WorkspaceError> {
        let mut placement = matrix(&identity_transform())?;
        for level in levels {
            let placed = self.placed_component(level.owner, level.occurrence)?;
            placement = compose_placements(&placement, &matrix(&placed.transform)?);
        }
        Ok(placement)
    }
}

/// An empty transform is the identity in the files of the Go program.
fn matrix(cells: &[f64]) -> Result<[f64; 16], WorkspaceError> {
    let own = if cells.is_empty() {
        identity_transform()
    } else {
        cells.to_vec()
    };
    own.try_into().map_err(|cells: Vec<f64>| {
        let count = cells.len();
        WorkspaceError::Invalid(format!("placement of {count} cells: expected 16 cells"))
    })
}

fn plane_in_frame(change: &[f64; 16], plane: &SectionPlane) -> SectionPlane {
    let (at, normal) = (&plane.origin, &plane.normal);
    let origin = placed_point(change, [at.x, at.y, at.z]);
    let end = placed_point(change, [at.x + normal.x, at.y + normal.y, at.z + normal.z]);
    let turned = Vec3::sub(end, origin);
    let mut placed = plane.clone();
    [placed.origin.x, placed.origin.y, placed.origin.z] = origin;
    [placed.normal.x, placed.normal.y, placed.normal.z] = turned;
    placed
}

fn placed_point(m: &[f64; 16], [x, y, z]: [f64; 3]) -> [f64; 3] {
    [0, 4, 8].map(|row| m[row] * x + m[row + 1] * y + m[row + 2] * z + m[row + 3])
}
