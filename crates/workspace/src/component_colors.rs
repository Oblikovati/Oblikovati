// SPDX-License-Identifier: GPL-2.0-only
//! The picture of a part inside an assembly: its triangles for each color, in the frame of the part.
//! All copies of a part use one picture, thus the kernel makes the mesh of a part one time.

use crate::{
    design_view_display::component_mesh,
    types::WorkspaceError,
    workspace_desktop::{AssetLibs, body_color_triangles},
    workspace_face_mesh::WorkspaceFaceMesh,
    workspace_state::WorkspaceState,
};
use oblikovati_assembly::EvaluatedOccurrence;
use oblikovati_foundation::DocumentId;
use oblikovati_part::{EvaluatedPart, PartDocument, PrismMeshOptions};
use std::{
    collections::{HashMap, hash_map::Entry},
    sync::Arc,
};

pub(crate) type Color = Option<[f32; 4]>;
/// The triangles of each color, in the order in which the colors occur.
pub(crate) type ColorTriangles = Vec<(Color, Vec<[[f64; 3]; 3]>)>;

/// The pictures of the parts of one assembly. A part document with two evaluations, for example
/// with a cut of the assembly in one copy, has two pictures.
#[derive(Default)]
pub(crate) struct PartPictures(HashMap<(*const EvaluatedPart, Option<DocumentId>), ColorTriangles>);

impl PartPictures {
    /// The meshes of one component at its place. `own` replaces all colors of the part.
    pub(crate) fn placed(
        &mut self,
        state: &WorkspaceState,
        assembly: DocumentId,
        placed: &EvaluatedOccurrence,
        (own, options): (Color, PrismMeshOptions),
    ) -> Result<Vec<WorkspaceFaceMesh>, WorkspaceError> {
        let document = state.document_at(assembly, &placed.occurrence_path);
        let picture = self.of_part(state, (document, placed), options)?;
        let mut groups = ColorTriangles::new();
        for (color, triangles) in picture {
            let in_assembly = |it: &[[f64; 3]; 3]| it.map(|at| placed.point_in_assembly(at));
            let shown = triangles.iter().map(in_assembly);
            add_triangles(&mut groups, own.or(*color), shown);
        }
        let meshes = groups
            .into_iter()
            .map(|(color, triangles)| component_mesh(triangles, color));
        Ok(meshes.collect::<Result<Vec<_>, _>>()?.concat())
    }

    /// The first copy of a part makes its triangles, and the other copies use them again.
    fn of_part(
        &mut self,
        state: &WorkspaceState,
        (document, placed): (Option<DocumentId>, &EvaluatedOccurrence),
        options: PrismMeshOptions,
    ) -> Result<&ColorTriangles, WorkspaceError> {
        let key = (Arc::as_ptr(&placed.part), document);
        Ok(match self.0.entry(key) {
            Entry::Occupied(known) => known.into_mut(),
            Entry::Vacant(new) => {
                new.insert(state.part_picture(document, &placed.part, options)?)
            }
        })
    }
}

impl WorkspaceState {
    /// The open document at the end of a path of components.
    fn document_at(&self, assembly: DocumentId, path: &[u64]) -> Option<DocumentId> {
        path.iter().try_fold(assembly, |owner, step| {
            let mut rows = self
                .document(owner)?
                .as_assembly()?
                .document()
                .occurrences()
                .iter();
            let row = rows.find(|row| row.session_id == *step)?;
            self.dependencies.source_of(owner, &row.component)
        })
    }

    fn part_picture(
        &self,
        document: Option<DocumentId>,
        evaluated: &EvaluatedPart,
        options: PrismMeshOptions,
    ) -> Result<ColorTriangles, WorkspaceError> {
        let open = document.and_then(|id| self.document(id));
        let part: Option<&PartDocument> = open.and_then(|open| Some(open.as_part()?.document()));
        let prefs = self.preferences();
        let libraries: AssetLibs<'_> = (&prefs.project_assets, &prefs.builtin_assets);
        let mut groups = ColorTriangles::new();
        for (color, triangles) in
            body_color_triangles(part.map(|part| (part, libraries)), evaluated, options)?
        {
            add_triangles(&mut groups, color, triangles);
        }
        Ok(groups)
    }
}

fn add_triangles(
    groups: &mut ColorTriangles,
    color: Color,
    triangles: impl IntoIterator<Item = [[f64; 3]; 3]>,
) {
    match groups.iter_mut().find(|(known, _)| *known == color) {
        Some((_, group)) => group.extend(triangles),
        None => groups.push((color, triangles.into_iter().collect())),
    }
}
