// SPDX-License-Identifier: GPL-2.0-only
//! One appearance takes the place of another one in a complete document (#4405).
use super::DocumentAssets;
use oblikovati_api::contract::Material;

impl DocumentAssets {
    /// Give everything that has the appearance `other` the appearance `keep`, and remove
    /// `other`; example: `assets.merge_appearances("red", "green")?`.
    pub fn merge_appearances(&mut self, keep: &str, other: &str) -> Result<(), String> {
        if keep == other {
            return Err(format!(
                "appearance {keep:?}: expected another one to merge"
            ));
        }
        if self.appearances.get(keep).is_none() {
            return Err(format!("appearance {keep:?}: expected one of the document"));
        }
        self.move_material_looks(keep, other)?;
        self.assignments.move_appearance(keep, other);
        self.remove_appearance(other)
    }

    fn move_material_looks(&mut self, keep: &str, other: &str) -> Result<(), String> {
        let materials = self.materials.ordered();
        let users = materials.filter(|material| material.appearance_id() == other);
        for mut material in users.cloned().collect::<Vec<_>>() {
            let mut record = material.info();
            record.appearance_id = keep.into();
            material.edit(record)?;
            self.materials.insert(material);
        }
        Ok(())
    }
}
