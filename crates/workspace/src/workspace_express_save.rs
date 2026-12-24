// SPDX-License-Identifier: GPL-2.0-only
//! Each save of an assembly keeps its picture for the Express mode in the file (#4433).

use crate::{
    session::{OpenDocument, SaveWarning},
    types::WorkspaceError,
    workspace_express::{DEFAULT_COLOR, build_express_view},
    workspace_face_mesh::WorkspaceFaceMesh,
    workspace_state::WorkspaceState,
};
use oblikovati_api::wire::SAVE_WARNING_ASSEMBLY_CACHE_UNAVAILABLE;
use oblikovati_assembly::{SavedAssemblyTriangle, SavedAssemblyView};
use oblikovati_foundation::{DocumentId, RecipeDigest};

impl WorkspaceState {
    /// Put the current picture of an assembly into its document. A picture that cannot be made is
    /// no reason to refuse the save, thus the user gets a warning and the file has no old picture.
    pub(crate) fn refresh_express_view(&mut self, id: DocumentId) -> Option<SaveWarning> {
        let is_assembly = self.document(id)?.as_assembly().is_some();
        let has_provider = self.session_scalars.producer_digest_provider.is_some();
        if !is_assembly || !has_provider || self.is_express_document(id) {
            return None;
        }
        let made = self.current_express_view(id);
        let (view, cause) = match made {
            Ok(view) => (Some(view), None),
            Err(cause) => (None, Some(cause)),
        };
        self.keep_express_view(id, view);
        cause.map(|cause| SaveWarning {
            code: SAVE_WARNING_ASSEMBLY_CACHE_UNAVAILABLE.into(),
            detail: format!("Express assembly cache unavailable: {cause}"),
        })
    }

    fn current_express_view(
        &mut self,
        id: DocumentId,
    ) -> Result<SavedAssemblyView, WorkspaceError> {
        let producer = self.resolve_producer_digest()?;
        let catalog = self.asset_catalog_digest()?;
        let (meshes, _, _) = self.assembly_display_data(id)?;
        let triangles = meshes.iter().flat_map(saved_triangles).collect();
        let assembly = self.require_assembly(id)?.document();
        let view = build_express_view(assembly, producer, catalog, triangles);
        view.validate_content()?;
        Ok(view)
    }

    /// The picture is derived from the model, thus the document does not become a changed one.
    fn keep_express_view(&mut self, id: DocumentId, view: Option<SavedAssemblyView>) {
        if let Some(OpenDocument::Assembly(session)) = self.documents.get_mut(&id) {
            session.sync_derived_in_place(|assembly| assembly.replace_express_view(view));
        }
    }

    /// The colors of a picture depend on the materials and the appearances of the program.
    fn asset_catalog_digest(&self) -> Result<String, WorkspaceError> {
        let catalog = &self.preferences().builtin_assets;
        let materials = catalog.materials().ordered().map(|asset| asset.info());
        let appearances = catalog.appearances().ordered().map(|asset| asset.info());
        let assets: (Vec<_>, Vec<_>) = (materials.collect(), appearances.collect());
        let bytes = serde_json::to_vec(&assets)
            .map_err(|cause| WorkspaceError::Invalid(format!("asset catalog: {cause}")))?;
        Ok(RecipeDigest::of_recipe(&bytes).to_string())
    }
}

fn saved_triangles(mesh: &WorkspaceFaceMesh) -> impl Iterator<Item = SavedAssemblyTriangle> + '_ {
    let color = mesh.color.unwrap_or(DEFAULT_COLOR);
    mesh.triangles
        .iter()
        .map(move |corners| SavedAssemblyTriangle {
            positions: corners.map(|corner| corner.map(|cell| cell as f32)),
            color,
            face_index: None,
        })
}
