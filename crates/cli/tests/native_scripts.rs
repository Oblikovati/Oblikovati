// SPDX-License-Identifier: GPL-2.0-only
#![cfg(target_os = "linux")]
use std::{
    path::Path,
    process::{Command, Output},
};
#[path = "support/drawing_fixture.rs"]
mod drawing_fixture;
fn cli(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_oblikovati-cli"))
        .args(arguments)
        .output()
        .unwrap()
}
fn write_source(directory: &Path, source: &str) -> std::path::PathBuf {
    let path = directory.join("model.lua");
    std::fs::write(&path, source).unwrap();
    path
}

#[test]
fn headless_script_creates_replays_and_saves_a_named_fillet() {
    let directory = tempfile::tempdir().unwrap();
    let document = saved_named_part(directory.path());
    let guid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let edge = oblikovati_model::identity::SemanticReferenceName::new(
        guid,
        1,
        2,
        "sketch-prism",
        "start-edge-curve",
        &[1, 101],
    )
    .unwrap()
    .encode()
    .unwrap();
    let key: String = edge.iter().map(|byte| format!("{byte:02x}")).collect();
    let source = format!(
        r#"local result=oblikovati.call("features.add",{{kind="fillet",args={{edgeRefs={{"{key}"}},radius="1 mm"}}}})
assert(result.kind=="fillet" and result.healthy)
assert(not oblikovati.documents.update{{}}.requiresUpdate)
print("fillet-ok")"#
    );
    let script = write_source(directory.path(), &source);
    let saved = directory.path().join("fillet.opd");
    let output = cli(&[
        "script",
        "run",
        script.to_str().unwrap(),
        "--doc",
        document.to_str().unwrap(),
        "--save",
        saved.to_str().unwrap(),
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("fillet-ok"));
    let package =
        oblikovati_persistence::package::DocumentPackage::decode(&std::fs::read(&saved).unwrap())
            .unwrap();
    let geometry = package.restore_work_geometry().unwrap();
    assert_eq!(geometry.program.features().len(), 2);
    let reopen = write_source(
        directory.path(),
        "assert(not oblikovati.documents.update{}.requiresUpdate); print('reopened')",
    );
    let reopened = cli(&[
        "script",
        "run",
        reopen.to_str().unwrap(),
        "--doc",
        saved.to_str().unwrap(),
    ]);
    assert!(
        reopened.status.success(),
        "{}",
        String::from_utf8_lossy(&reopened.stderr)
    );
    assert!(String::from_utf8_lossy(&reopened.stdout).contains("reopened"));
}
fn saved_named_part(folder: &Path) -> std::path::PathBuf {
    let source = folder.join("named-part.opd");
    let snapshot = drawing_fixture::prism::selected_prism_document();
    let package = oblikovati_persistence::package::DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\nidentity: {internalName: 11111111-2222-3333-4444-555555555555}\n")
        .unwrap().with_parameters(&snapshot.parameters, snapshot.parameters.units().clone()).unwrap()
        .with_sketches(&snapshot.sketches, 1, 104).unwrap()
        .with_work_geometry(&snapshot.work_geometry, 1).unwrap();
    std::fs::write(&source, package.encode().unwrap()).unwrap();
    source
}

#[test]
fn script_updates_a_part_and_tracks_freshness_across_calls() {
    let directory = tempfile::tempdir().unwrap();
    let source = r#"
local first=oblikovati.documents.create{type="part",name="Replay"}
oblikovati.workPlanes.create{kind="fixed-frame",origin={0,0,1},xaxis={1,0,0},yaxis={0,1,0}}
assert(oblikovati.documents.requiresUpdate().requiresUpdate)
assert(not oblikovati.documents.update{}.requiresUpdate)
assert(not oblikovati.documents.requiresUpdate().requiresUpdate)
oblikovati.parameters.add{name="width",expression="10 mm"}
assert(oblikovati.documents.requiresUpdate().requiresUpdate)
assert(not oblikovati.documents.rebuild{}.requiresUpdate)
assert(not oblikovati.documents.requiresUpdate().requiresUpdate)
oblikovati.documents.create{type="part",name="Other"}
oblikovati.workPlanes.create{kind="fixed-frame",origin={0,0,2},xaxis={1,0,0},yaxis={0,1,0}}
assert(oblikovati.documents.requiresUpdate().requiresUpdate)
assert(not oblikovati.documents.update{}.requiresUpdate)
oblikovati.documents.activate{id=first.id}
assert(not oblikovati.documents.requiresUpdate().requiresUpdate)
print("replay-ok")
"#;
    let script = write_source(directory.path(), source);
    let output = cli(&["script", "run", script.to_str().unwrap()]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("replay-ok"));
}

#[test]
fn script_update_reports_a_failed_feature_and_recovers() {
    let directory = tempfile::tempdir().unwrap();
    drawing_fixture::saved_drawing(directory.path());
    let document = directory.path().join("model.opd");
    let source = r#"
oblikovati.parameters.set{name="depth",expression="0 cm"}
assert(not pcall(oblikovati.documents.update,{}))
local result=oblikovati.documents.update{acceptErrorsAndContinue=true}
assert(not result.requiresUpdate and #result.errors==1)
assert(result.errors[1].kind=="extrude" and result.errors[1].message~="")
oblikovati.parameters.set{name="depth",expression="2 cm"}
assert(not oblikovati.documents.update{}.requiresUpdate)
print("recovered")
"#;
    let script = write_source(directory.path(), source);
    let output = cli(&[
        "script",
        "run",
        script.to_str().unwrap(),
        "--doc",
        document.to_str().unwrap(),
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("recovered"));
}
#[test]
fn script_save_captures_a_referenced_drawing_view() {
    let directory = tempfile::tempdir().unwrap();
    let drawing = drawing_fixture::saved_drawing(directory.path());
    let script = write_source(directory.path(), "print('drawing ready')");
    let copy = directory.path().join("script-copy.odd");
    let output = cli(&[
        "script",
        "run",
        script.to_str().unwrap(),
        "--doc",
        drawing.to_str().unwrap(),
        "--save",
        copy.to_str().unwrap(),
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    drawing_fixture::assert_saved_view(&copy);
}
#[test]
fn lua_save_as_captures_a_referenced_drawing_view() {
    let directory = tempfile::tempdir().unwrap();
    let drawing = drawing_fixture::saved_drawing(directory.path());
    let copy = directory.path().join("lua-copy.odd");
    let source = format!(
        "local doc=oblikovati.documents.list().documents[1]; oblikovati.documents.saveAs{{document=doc.id,newFullDocumentName={:?}}}",
        copy.to_str().unwrap()
    );
    let script = write_source(directory.path(), &source);
    let output = cli(&[
        "script",
        "run",
        script.to_str().unwrap(),
        "--doc",
        drawing.to_str().unwrap(),
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    drawing_fixture::assert_saved_view(&copy);
}
#[test]
fn executable_script_run_creates_a_real_native_document_that_info_can_read() {
    let directory = tempfile::tempdir().unwrap();
    let script = write_source(
        directory.path(),
        r#"oblikovati.documents.create{type="part",name="Lua native"}; oblikovati.parameters.add{name="width",expression="4 cm"}; print("done")"#,
    );
    let saved = directory.path().join("lua.opd");
    let output = cli(&[
        "script",
        "run",
        script.to_str().unwrap(),
        "--save",
        saved.to_str().unwrap(),
    ]);
    verify_native_result(&output, &saved);
}
fn verify_native_result(output: &Output, saved: &Path) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("done"));
    assert!(saved.is_file());
    let info = cli(&["info", saved.to_str().unwrap()]);
    assert!(info.status.success());
    assert!(String::from_utf8_lossy(&info.stdout).contains("Lua native"));
}

#[test]
fn failed_script_returns_nonzero_and_never_writes_the_requested_save() {
    let directory = tempfile::tempdir().unwrap();
    let script = write_source(
        directory.path(),
        r#"oblikovati.documents.create{type="part",name="script part"}; error("intentional failure value")"#,
    );
    let saved = directory.path().join("failed.opd");
    verify_failed_native_save(&script, &saved);
}
fn verify_failed_native_save(script: &Path, saved: &Path) {
    let output = cli(&[
        "script",
        "run",
        script.to_str().unwrap(),
        "--save",
        saved.to_str().unwrap(),
    ]);
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("intentional failure value"),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!saved.exists());
}

#[test]
fn native_source_io_refuses_missing_non_utf8_and_oversize_files() {
    verify_invalid_native_sources();
}
fn verify_invalid_native_sources() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("missing.lua");
    verify_source_decline(&path);
    std::fs::write(&path, [0xff]).unwrap();
    verify_source_decline(&path);
    std::fs::write(&path, vec![b' '; (1 << 20) + 1]).unwrap();
    verify_source_decline(&path);
}

fn verify_source_decline(path: &Path) {
    assert!(
        !cli(&["script", "run", path.to_str().unwrap()])
            .status
            .success()
    );
}

#[test]
fn executable_lua_reads_physical_and_visual_catalogs_without_a_document() {
    let directory = tempfile::tempdir().unwrap();
    let script = write_source(
        directory.path(),
        r#"local m=oblikovati.materials.list().materials;assert(#m==126);local a=oblikovati.appearances.list().appearances;assert(#a==94);local s=oblikovati.materials.get{id='steel'};assert(s.isotropyClass=='isotropic');assert(s.density==7.87);local v=oblikovati.appearances.get{id=s.appearanceId};assert(v.id==s.appearanceId);assert(#oblikovati.documents.list().documents==0);print('catalog-ready')"#,
    );
    let output = cli(&["script", "run", script.to_str().unwrap()]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("catalog-ready"));
}

#[test]
fn executable_lua_reads_embedded_assets_after_document_load_without_the_project() {
    let directory = tempfile::tempdir().unwrap();
    let document = directory.path().join("portable.opd");
    std::fs::write(&document, portable_asset_package().encode().unwrap()).unwrap();
    let script = write_source(
        directory.path(),
        "assert(#oblikovati.materials.list().materials==127);local p=oblikovati.materials.get{id='portable'};assert(p.source=='document');assert(p.displayName=='Portable');local a=oblikovati.appearances.get{id='portable-look'};assert(a.source=='document');print('portable-assets')",
    );
    let output = cli(&[
        "script",
        "run",
        script.to_str().unwrap(),
        "--doc",
        document.to_str().unwrap(),
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("portable-assets"));
}
fn portable_asset_package() -> oblikovati_persistence::package::DocumentPackage {
    use oblikovati_api::types::ASSET_PROJECT;
    use oblikovati_model::assets::DocumentAssets;
    let catalog = oblikovati_persistence::assets::load_builtin_catalog().unwrap();
    let mut assets = DocumentAssets::default();
    assets
        .embed_material(
            &catalog
                .materials()
                .get("steel")
                .unwrap()
                .duplicate("portable", "Portable", ASSET_PROJECT)
                .unwrap(),
        )
        .unwrap();
    assets
        .embed_appearance(
            &catalog
                .appearances()
                .get("steel")
                .unwrap()
                .duplicate("portable-look", "Portable look", ASSET_PROJECT)
                .unwrap(),
        )
        .unwrap();
    oblikovati_persistence::package::DocumentPackage::empty(
        oblikovati_api::types::DOCUMENT_PART,
        "Portable part",
    )
    .with_assets(&assets)
    .unwrap()
}

#[test]
fn executable_lua_loads_and_saves_a_legacy_appearance_as_grouped_data() {
    let directory = tempfile::tempdir().unwrap();
    let original = directory.path().join("legacy.opd");
    let saved = directory.path().join("upgraded.opd");
    std::fs::write(&original,b"schemaVersion: 2\ndocumentType: 1\nmodel:\n  materials:\n    appearances:\n      - id: old-look\n        name: Old look\n        albedo: '#804020'\n        metallic: 0.3\n        roughness: 0.6\n        opacity: 0.75\n").unwrap();
    let source = write_source(
        directory.path(),
        "local a=oblikovati.appearances.get{id='old-look'};assert(a.base.metalness>0.29 and a.base.metalness<0.31);assert(a.geometry.opacity==0.75);assert(a.emission.luminance==0);print('legacy-loaded')",
    );
    let output = cli(&[
        "script",
        "run",
        source.to_str().unwrap(),
        "--doc",
        original.to_str().unwrap(),
        "--save",
        saved.to_str().unwrap(),
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let bytes = std::fs::read(&saved).unwrap();
    let package = oblikovati_persistence::package::DocumentPackage::decode(&bytes).unwrap();
    let appearance = package
        .restore_assets()
        .unwrap()
        .appearances()
        .get("old-look")
        .unwrap()
        .info();
    assert_eq!(appearance.geometry.opacity, 0.75);
    let yaml = String::from_utf8(bytes).unwrap();
    assert!(!yaml.contains("albedo:"));
    assert!(yaml.contains("base:"));
}

#[test]
fn executable_lua_edits_and_saves_large_physical_scalars_and_visual_groups() {
    let directory = tempfile::tempdir().unwrap();
    let original = directory.path().join("portable.opd");
    let saved = directory.path().join("edited.opd");
    std::fs::write(&original, portable_asset_package().encode().unwrap()).unwrap();
    let script = write_source(
        directory.path(),
        "local p=oblikovati.materials.get{id='portable'};p.electrical.resistivity=1e16;p.density=4.25;local r=oblikovati.materials.update(p);assert(r.electrical.resistivity==1e16);local a=oblikovati.appearances.get{id='portable-look'};a.coat.weight=0.5;assert(oblikovati.appearances.update(a).coat.weight==0.5);assert(not pcall(oblikovati.documents.save,{document=9007199254740993}));print('edited-assets')",
    );
    let output = cli(&[
        "script",
        "run",
        script.to_str().unwrap(),
        "--doc",
        original.to_str().unwrap(),
        "--save",
        saved.to_str().unwrap(),
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let package =
        oblikovati_persistence::package::DocumentPackage::decode(&std::fs::read(saved).unwrap())
            .unwrap();
    let assets = package.restore_assets().unwrap();
    let material = assets.materials().get("portable").unwrap().info();
    assert_eq!(material.electrical.resistivity, 1e16);
    assert_eq!(material.density, 4.25);
    assert_eq!(
        assets
            .appearances()
            .get("portable-look")
            .unwrap()
            .info()
            .coat
            .weight,
        0.5
    );
}

#[test]
fn executable_three_point_curves_use_the_injected_kernel_service() {
    let directory = tempfile::tempdir().unwrap();
    let script = write_source(
        directory.path(),
        r#"
oblikovati.documents.create{type="part",name="Lua native"}
oblikovati.sketch.create{}
local c=oblikovati.sketch.addEntity{kind="circle",variant="threePoint",points={{20,0},{0,20},{-20,0}}}
assert(#c.pointIds==1)
local a=oblikovati.sketch.addEntity{kind="arc",variant="threePoint",points={{20,0},{0,-20},{-20,0}}}
assert(#a.pointIds==3)
local rows=oblikovati.sketch.entities().entities
assert(#rows==3)
local curves=0
for _,e in ipairs(rows) do
  if e.kind=="circle" or e.kind=="arc" then assert(e.radius==2); curves=curves+1 end
end
assert(curves==2)
print("done")
"#,
    );
    let saved = directory.path().join("three-point.opd");
    let output = cli(&[
        "script",
        "run",
        script.to_str().unwrap(),
        "--save",
        saved.to_str().unwrap(),
    ]);
    verify_native_result(&output, &saved);
}
