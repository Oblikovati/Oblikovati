// SPDX-License-Identifier: GPL-2.0-only
//! The active design view of an assembly in the viewport: the appearance of each component and the
//! section planes (#4428).

use crate::{
    types::WorkspaceError, workspace::Workspace, workspace_face_mesh::WorkspaceFaceMesh,
    workspace_state::WorkspaceState,
};
use oblikovati_api::types::SectionPlane;
use oblikovati_assembly::{
    AssemblyDocument, AssemblyLoadMode, EvaluatedAssembly, EvaluatedOccurrence,
};
use oblikovati_assets::AppearanceAsset;
use oblikovati_foundation::{DocumentId, FeatureId};
use oblikovati_part::PrismMeshOptions;
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// The section planes that the active design view of the active assembly shows. During an edit
    /// in place the picture is the top assembly in the frame of the edited component, thus the
    /// planes are those of the top assembly in the same frame.
    ///
    /// # Example
    /// ```
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.design_view_sections().is_empty());
    /// ```
    pub fn design_view_sections(&self) -> Vec<SectionPlane> {
        if let Some(sections) = self.state.in_place_sections() {
            return sections;
        }
        let active = self.state.active_document();
        let assembly = active.and_then(|open| open.as_assembly());
        assembly.map_or_else(Vec::new, |session| {
            session.document().shown_sections().to_vec()
        })
    }
}

impl WorkspaceState {
    /// One mesh for each visible component, because each component has its own appearance.
    pub(crate) fn component_meshes(
        &self,
        id: DocumentId,
        evaluated: &EvaluatedAssembly,
        options: PrismMeshOptions,
    ) -> Result<Vec<WorkspaceFaceMesh>, WorkspaceError> {
        let assembly = self.require_assembly(id)?.document();
        // An Express view is one saved picture, and it does not know its components.
        if evaluated.load_mode() == AssemblyLoadMode::Express && evaluated.occurrences().is_empty()
        {
            return component_mesh(evaluated.world_display_triangles(options)?, None);
        }
        let mut meshes = Vec::new();
        for placed in evaluated
            .occurrences()
            .iter()
            .filter(|it| self.is_shown_occurrence(id, it))
        {
            meshes.extend(self.placed_component_mesh(assembly, placed, options)?);
        }
        Ok(meshes)
    }

    fn placed_component_mesh(
        &self,
        assembly: &AssemblyDocument,
        placed: &EvaluatedOccurrence,
        options: PrismMeshOptions,
    ) -> Result<Vec<WorkspaceFaceMesh>, WorkspaceError> {
        let triangles = placed.triangles_placed_at(&placed.world_transform, options)?;
        let color = placed
            .occurrence_path
            .first()
            .and_then(|c| self.component_color(assembly, *c));
        component_mesh(triangles, color)
    }

    fn is_shown_occurrence(&self, id: DocumentId, it: &EvaluatedOccurrence) -> bool {
        !it.hidden && !self.veiled.has(id, &it.occurrence_path)
    }

    fn component_color(&self, assembly: &AssemblyDocument, component: u64) -> Option<[f32; 4]> {
        let id = assembly.shown_appearance(component)?;
        self.appearance_for(assembly, id).ok().map(shown_color)
    }

    /// An appearance that the assembly can use; the refusal quotes the identity.
    pub(crate) fn appearance_for<'a>(
        &'a self,
        assembly: &'a AssemblyDocument,
        id: &str,
    ) -> Result<&'a AppearanceAsset, String> {
        let prefs = self.preferences();
        let (project, catalog) = (&prefs.project_assets, &prefs.builtin_assets);
        assembly.assets().usable_appearance(project, catalog, id)
    }
}

fn component_mesh(
    triangles: Vec<[[f64; 3]; 3]>,
    color: Option<[f32; 4]>,
) -> Result<Vec<WorkspaceFaceMesh>, WorkspaceError> {
    if triangles.is_empty() {
        return Ok(Vec::new());
    }
    let feature_id = FeatureId::new(1).map_err(|e| WorkspaceError::Invalid(e.to_string()))?;
    Ok(vec![WorkspaceFaceMesh {
        feature_id,
        face_key: Vec::new(),
        triangles,
        normals: Vec::new(),
        color,
        is_overlay: false,
    }])
}

pub(crate) fn shown_color(appearance: &AppearanceAsset) -> [f32; 4] {
    let info = appearance.info();
    let (base, opacity) = (info.base, info.geometry.opacity);
    let [r, g, b] = [base.color.r, base.color.g, base.color.b].map(|cell| cell * base.weight);
    [r, g, b, opacity]
}
