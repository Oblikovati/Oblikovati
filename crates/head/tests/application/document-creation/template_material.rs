// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::{ASSET_PROJECT, DOCUMENT_PART};
use oblikovati_model::assets::DocumentAssets;
use oblikovati_persistence::{assets::load_builtin_catalog, package::DocumentPackage};

fn part_package(assets: &DocumentAssets) -> DocumentPackage {
    let package = DocumentPackage::empty(DOCUMENT_PART, "Fixture");
    let bytes = package.with_assets(assets).unwrap().encode().unwrap();
    DocumentPackage::decode(&bytes).unwrap()
}
#[test]
fn recipe_material_preserves_unassigned_and_unresolved_intent() {
    let empty = ProjectAssetLibrary::default();
    let mut assets = DocumentAssets::default();
    assert_eq!(
        recipe_material(
            &part_package(&assets).restore_assets().unwrap(),
            &empty,
            None
        ),
        GuiTemplateMaterial::Unassigned
    );
    assets
        .assignments
        .set_part_material("missing-steel")
        .unwrap();
    assert_eq!(
        recipe_material(
            &part_package(&assets).restore_assets().unwrap(),
            &empty,
            None
        ),
        GuiTemplateMaterial::Unresolved {
            id: "missing-steel".into()
        }
    );
}
#[test]
fn recipe_material_resolves_the_embedded_definition_before_project_and_builtin() {
    let catalog = load_builtin_catalog().unwrap();
    let steel = catalog.materials().get("steel").unwrap();
    let custom = steel
        .duplicate("fixture-steel", "Fixture steel", ASSET_PROJECT)
        .unwrap();
    let mut assets = DocumentAssets::default();
    assets.embed_material(&custom).unwrap();
    assets
        .assignments
        .set_part_material("fixture-steel")
        .unwrap();
    let project_steel = steel
        .duplicate("fixture-steel", "Project steel", ASSET_PROJECT)
        .unwrap();
    let project = ProjectAssetLibrary::default()
        .with_material(project_steel)
        .unwrap();
    let actual = recipe_material(
        &part_package(&assets).restore_assets().unwrap(),
        &project,
        Some(&catalog),
    );
    assert_eq!(
        actual,
        GuiTemplateMaterial::Assigned {
            id: "fixture-steel".into(),
            name: "Fixture steel".into()
        }
    );
}

#[test]
fn recipe_material_resolves_project_then_builtin_definitions() {
    let catalog = load_builtin_catalog().unwrap();
    let steel = catalog.materials().get("steel").unwrap();
    let project_steel = steel
        .duplicate("steel", "Project steel", ASSET_PROJECT)
        .unwrap();
    let project = ProjectAssetLibrary::default()
        .with_material(project_steel)
        .unwrap();
    let mut assets = DocumentAssets::default();
    assets.assignments.set_part_material("steel").unwrap();
    let restored = part_package(&assets).restore_assets().unwrap();
    assert_eq!(
        recipe_material(&restored, &project, Some(&catalog)),
        GuiTemplateMaterial::Assigned {
            id: "steel".into(),
            name: "Project steel".into()
        }
    );
    let empty = ProjectAssetLibrary::default();
    assert_eq!(
        recipe_material(&restored, &empty, Some(&catalog)),
        GuiTemplateMaterial::Assigned {
            id: "steel".into(),
            name: steel.display_name()
        }
    );
}

struct UnavailableMaterialCatalog;
impl oblikovati_session::files::WorkspaceAssetCatalogSource for UnavailableMaterialCatalog {
    fn load_catalog(&self) -> Result<oblikovati_model::assets::BuiltinAssetCatalog, String> {
        Err("fixture catalog unavailable".into())
    }
}
#[test]
fn assigned_recipe_reports_catalog_failure_without_losing_the_material_identity() {
    use crate::DesktopObservations;
    use crate::owner::tests::files::MemoryDocumentFiles;
    let files: FileWorkspace<DesktopObservations, DesktopObservations, MemoryDocumentFiles> =
        FileWorkspace::new_with_asset_catalog_source(
            DesktopObservations::default(),
            MemoryDocumentFiles::default(),
            Default::default(),
            Box::new(UnavailableMaterialCatalog),
        );
    let mut assets = DocumentAssets::default();
    assets
        .assignments
        .set_part_material("fixture-steel")
        .unwrap();
    let restored = part_package(&assets).restore_assets().unwrap();
    let template = GuiDocumentTemplate::default();
    let entries = material_entries(&files, &[(template, Ok(restored))]);
    assert_eq!(
        entries[0].material,
        GuiTemplateMaterial::Unavailable {
            cause: "material \"fixture-steel\": fixture catalog unavailable".into(),
        }
    );
}

#[test]
fn recipe_inspection_failure_is_retained_in_the_template_entry() {
    use crate::DesktopObservations;
    use crate::owner::tests::files::MemoryDocumentFiles;
    let files: FileWorkspace<DesktopObservations, DesktopObservations, MemoryDocumentFiles> =
        FileWorkspace::new(
            DesktopObservations::default(),
            MemoryDocumentFiles::default(),
        );
    let template = GuiDocumentTemplate::default();
    let recipes = [(template, Err("fixture recipe invalid".into()))];
    let entries = material_entries(&files, &recipes);
    assert_eq!(
        entries[0].material,
        GuiTemplateMaterial::Unavailable {
            cause: "fixture recipe invalid".into(),
        }
    );
}
