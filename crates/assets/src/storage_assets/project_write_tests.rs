// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::assets::MaterialAsset;
use oblikovati_api::wire::MaterialInfo;
#[test]
fn independent_family_edit_refuses_a_second_family_before_io() {
    let before = ProjectAssetLibrary::default();
    let asset = MaterialAsset::from_info(MaterialInfo {
        id: "second-family".into(),
        source: "project".into(),
        ..Default::default()
    })
    .unwrap();
    let after = before.with_material(asset).unwrap();
    assert!(
        require_single_family_edit(ProjectAssetFamily::Appearance, &before, &after)
            .unwrap_err()
            .contains("other asset family")
    );
}
