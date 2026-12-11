// SPDX-License-Identifier: GPL-2.0-only
//! Commit document material edits through the Part owner.
use oblikovati_model::assets::DocumentAssets;

pub(super) fn commit_material_edit(
    assets: &mut DocumentAssets,
    edit: &oblikovati_gui::GuiMaterialEdit,
    commit_appearance: impl FnOnce(
        &mut DocumentAssets,
        &oblikovati_gui::GuiAppearanceChange,
    ) -> Result<bool, String>,
) -> Result<bool, String> {
    let mut asset = assets.materials().get(&edit.id).cloned().ok_or_else(|| {
        format!(
            "material {:?}: expected a document-owned definition",
            edit.id
        )
    })?;
    let mut record = asset.info();
    record.display_name = edit.name.trim().into();
    record.density = edit.density;
    record.isotropy_class = edit.isotropy_class.clone();
    record.mechanical = edit.mechanical.clone();
    record.thermal = edit.thermal.clone();
    record.anisotropic = edit.anisotropic.clone();
    asset.edit(record)?;
    let mut changed = assets.embed_material(&asset)?;
    assets.set_material_metadata(
        &edit.id,
        crate::runtime::gui_dto_bridge::material_metadata_from_gui(&edit.metadata),
    )?;
    if let Some(appearance_edit) = &edit.appearance_edit {
        changed |= commit_appearance(assets, appearance_edit)?;
    }
    Ok(changed)
}
