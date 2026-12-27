// SPDX-License-Identifier: GPL-2.0-only
//! The active design view of an assembly in the viewport: the appearance of each component and the
//! section planes (#4428).

use crate::{
    component_colors::PartPictures, types::WorkspaceError, workspace::Workspace,
    workspace_face_mesh::WorkspaceFaceMesh, workspace_state::WorkspaceState,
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
    /// One mesh for each color of each visible component. The active design view gives a component
    /// one appearance; without it, a component has the appearances of its part.
    pub(crate) fn component_meshes(
        &self,
        id: DocumentId,
        evaluated: &EvaluatedAssembly,
        options: PrismMeshOptions,
    ) -> Result<Vec<WorkspaceFaceMesh>, WorkspaceError> {
        let open = self.require_document(id)?;
        let not_assembly =
            || WorkspaceError::Invalid(format!("document {id:?}: expected an Assembly"));
        let assembly = open.as_assembly().ok_or_else(not_assembly)?.document();
        // An Express view is one saved picture, and it does not know its components.
        if evaluated.load_mode() == AssemblyLoadMode::Express && evaluated.occurrences().is_empty()
        {
            return component_mesh(evaluated.world_display_triangles(options)?, None);
        }
        let (mut meshes, mut pictures) = (Vec::new(), PartPictures::default());
        let is_shown =
            |it: &&EvaluatedOccurrence| !it.hidden && !self.veiled.has(id, &it.occurrence_path);
        for placed in evaluated.occurrences().iter().filter(is_shown) {
            let component = placed.occurrence_path.first();
            let color = component.and_then(|component| self.component_color(assembly, *component));
            meshes.extend(pictures.placed(self, id, placed, (color, options))?);
        }
        Ok(meshes)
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

pub(crate) fn component_mesh(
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
