// SPDX-License-Identifier: GPL-2.0-only
//! Change the materials that the active document owns (#4429). An editor keeps its open values, and
//! each Apply is one undo step.

use crate::workspace::Workspace;
use oblikovati_api::wire::MaterialInfo;
use oblikovati_assets::{DocumentAssets, MaterialAsset, MaterialMetadata};
use oblikovati_storage::DocumentFiles;

type MaterialValues = (MaterialInfo, MaterialMetadata);

impl<F: DocumentFiles> Workspace<F> {
    /// The properties and the information of a material of the active document; `None` when the
    /// document does not own it.
    ///
    /// # Example
    /// ```
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.owned_material("custom-steel").is_none());
    /// ```
    pub fn owned_material(&self, id: &str) -> Option<MaterialValues> {
        material_values(self.active_document()?.assets()?, id)
    }

    /// Change a material of the active document as one undo step. `change` gets the properties and
    /// the information of now; the identity of the material stays.
    ///
    /// # Example
    /// ```
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let edited = ws.edit_owned_material("custom-steel", |steel, more| {
    ///     steel.density = 7.9;
    ///     more.manufacturer = "Foundry".into();
    /// });
    /// assert!(edited.is_err(), "no document is open");
    /// ```
    pub fn edit_owned_material(
        &mut self,
        id: &str,
        change: impl FnOnce(&mut MaterialInfo, &mut MaterialMetadata),
    ) -> Result<(), String> {
        self.state.change_appearances("Edit Material", |assets| {
            let (mut info, mut metadata) = material_values(assets, id).ok_or_else(|| {
                format!("material {id:?}: expected a material that the document owns")
            })?;
            change(&mut info, &mut metadata);
            info.id = id.to_owned();
            assets.embed_material(&MaterialAsset::from_info(info)?)?;
            assets.set_material_metadata(id, metadata)
        })
    }
}

fn material_values(assets: &DocumentAssets, id: &str) -> Option<MaterialValues> {
    let info = assets.materials().get(id)?.info();
    let metadata = assets.material_metadata(id).cloned().unwrap_or_default();
    Some((info, metadata))
}
