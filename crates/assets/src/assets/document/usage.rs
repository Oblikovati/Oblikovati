// SPDX-License-Identifier: GPL-2.0-only
//! Which parts of a document have an appearance, and a safe removal of it (#4429).
use super::{AppearanceAsset, DocumentAssets};
use oblikovati_api::{
    contract::Material,
    types::{ASSET_DOCUMENT, AssetSource},
};

/// What has one appearance in a document.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppearanceUsage {
    /// The complete part or assembly has it.
    pub whole: bool,
    pub bodies: usize,
    pub faces: usize,
    /// The names of the document materials that look like this.
    pub materials: Vec<String>,
}

impl AppearanceUsage {
    /// Example: `assets.appearance_usage("custom-steel").is_unused()`.
    pub fn is_unused(&self) -> bool {
        *self == Self::default()
    }
}

impl DocumentAssets {
    /// Find what has an appearance; example: `assets.appearance_usage("custom-steel").faces`.
    pub fn appearance_usage(&self, id: &str) -> AppearanceUsage {
        let of = &self.assignments;
        let materials = self.materials.ordered();
        let materials = materials.filter(|material| material.appearance_id() == id);
        AppearanceUsage {
            whole: of.part_appearance_id() == Some(id),
            bodies: of.body_appearances().filter(|(_, own)| *own == id).count(),
            faces: of.face_appearances().filter(|(_, own)| *own == id).count(),
            materials: materials.map(|it| it.info().display_name).collect(),
        }
    }

    /// Remove an appearance that nothing has; example: `assets.remove_appearance("custom-steel")?`.
    pub fn remove_appearance(&mut self, id: &str) -> Result<(), String> {
        if self.appearances.get(id).is_none() {
            return Err(format!("appearance {id:?}: expected one of the document"));
        }
        let usage = self.appearance_usage(id);
        if !usage.is_unused() {
            return Err(format!(
                "appearance {id:?}: expected one without a use, got {usage:?}"
            ));
        }
        self.appearances.remove(id);
        self.appearance_metadata.remove(id);
        Ok(())
    }

    /// Copy an appearance of a library into the document without an assignment. The copy keeps
    /// its identity, thus the document then uses its own copy; example:
    /// `assets.add_library_appearance(&steel)?`.
    pub fn add_library_appearance(&mut self, asset: &AppearanceAsset) -> Result<(), String> {
        let name = asset.info().display_name;
        if self.appearances.get(&asset.info().id).is_some() {
            return Err(format!("{name} is already in the document"));
        }
        self.appearances.insert(asset.with_source(ASSET_DOCUMENT)?);
        Ok(())
    }
}

impl AppearanceAsset {
    /// The same definition in another scope; example: `asset.with_source(ASSET_PROJECT)?`.
    pub fn with_source(&self, source: AssetSource) -> Result<Self, String> {
        let mut record = self.info();
        record.source = source.0.into_owned();
        Self::from_info(record)
    }
}
