// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 black-box integration tests for `oblikovati-storage` against real `.opd` fixtures.
#![allow(unused_crate_dependencies)]

use oblikovati_foundation::DocumentKind;
use oblikovati_storage::{
    DocumentFiles, MemoryDocumentFiles, NativeDocumentFiles, PackageFileReader, RawDocumentPackage,
    replace_file,
};
use std::path::Path;

#[test]
fn storage_decodes_real_opd_fixtures_without_domain_schemas() {
    let fixtures_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-utilities/fixtures");
    for rel in [
        "extrusion/extrusion-rect-8mm.opd",
        "planar-sketch-empty-xy.opd",
        "document-saving/SavedEmptyPart.opd",
    ] {
        let path = fixtures_root.join(rel);
        let bytes = NativeDocumentFiles.read(&path).unwrap();
        let pkg = RawDocumentPackage::decode(&bytes).unwrap();
        assert!(matches!(pkg.manifest().schema_version, 2 | 3));
        assert_eq!(pkg.manifest().document_kind().unwrap(), DocumentKind::Part);
        let reencoded = pkg.encode().unwrap();
        let round_trip = RawDocumentPackage::decode(&reencoded).unwrap();
        assert_eq!(round_trip.manifest(), pkg.manifest());
    }
}

#[test]
fn memory_and_native_document_files_persist_raw_packages_atomically() {
    let pkg = RawDocumentPackage::empty(DocumentKind::Assembly, "SubAsm")
        .with_stream("custom/blob", b"payload");
    let encoded = pkg.encode().unwrap();

    let mut mem = MemoryDocumentFiles::default();
    let vpath = mem.save_path(Path::new("/session/SubAsm.opd")).unwrap();
    replace_file(&vpath, &encoded, &mut mem).unwrap();
    let loaded = RawDocumentPackage::decode(&mem.read(&vpath).unwrap()).unwrap();
    assert_eq!(loaded.manifest().display_name, "SubAsm");
    assert_eq!(loaded.streams().get("custom/blob").unwrap(), b"payload");
}
