// SPDX-License-Identifier: GPL-2.0-only

use oblikovati_foundation::{
    Document, DocumentBase, DocumentId, DocumentKind, DomainError, ParameterId, RawPackageSections,
};
use oblikovati_storage::{
    DocumentFiles, MemoryDocumentFiles, NativeDocumentFiles, PackageManifest, RawDocumentPackage,
    read_stream_file, replace_file, write_stream_file,
};
use std::path::Path;

#[derive(Clone, Debug, PartialEq)]
struct FakeDocument {
    base: DocumentBase,
    tag: String,
}

impl Document for FakeDocument {
    fn kind(&self) -> DocumentKind {
        DocumentKind::Part
    }

    fn base(&self) -> &DocumentBase {
        &self.base
    }

    fn base_mut(&mut self) -> &mut DocumentBase {
        &mut self.base
    }

    fn on_parameters_changed(&mut self, _changed: &[ParameterId]) -> Result<(), DomainError> {
        Ok(())
    }

    fn encode_package(&self) -> Result<RawPackageSections, DomainError> {
        let mut raw = RawPackageSections::new(3, self.kind(), self.base.display_name());
        raw.sections
            .insert("opaqueDomain".into(), format!("tag: {}\n", self.tag));
        raw.streams.insert("cache/preview".into(), vec![7, 8, 9]);
        Ok(raw)
    }

    fn decode_package(id: DocumentId, sections: &RawPackageSections) -> Result<Self, DomainError> {
        let text = sections
            .sections
            .get("opaqueDomain")
            .ok_or_else(|| DomainError::codec("opaqueDomain", "missing section"))?;
        let tag = text
            .trim()
            .strip_prefix("tag:")
            .map(|v| v.trim().to_owned())
            .ok_or_else(|| DomainError::codec("opaqueDomain", "missing tag"))?;
        Ok(Self {
            base: DocumentBase::new(id, sections.display_name.clone()),
            tag,
        })
    }
}

#[test]
fn storage_round_trips_document_sections_atomically_on_native_and_memory_files() {
    let id = DocumentId::try_new(7).unwrap();
    let doc = FakeDocument {
        base: DocumentBase::new(id, "Shaft"),
        tag: "rev-A".into(),
    };
    let raw_sections = doc.encode_package().unwrap();
    let package = RawDocumentPackage::from_foundation_sections(&raw_sections).unwrap();
    let bytes = package.encode().unwrap();

    let dir = tempfile::tempdir().unwrap();
    let native_path = dir.path().join("shaft.opd");
    let mut native = NativeDocumentFiles;
    replace_file(&native_path, &bytes, &mut native).unwrap();
    let loaded = RawDocumentPackage::decode(&native.read_bytes(&native_path).unwrap()).unwrap();
    let restored_sections = loaded.to_foundation_sections().unwrap();
    let restored = FakeDocument::decode_package(id, &restored_sections).unwrap();
    assert_eq!(restored.tag, "rev-A");
    assert_eq!(restored.base().display_name(), "Shaft");

    let mut mem = MemoryDocumentFiles::new();
    let mem_path = Path::new("/mem/streams.opd");
    write_stream_file(mem_path, "addin/mcp", b"ok", &mut mem).unwrap();
    assert_eq!(
        read_stream_file(mem_path, "addin/mcp", &mut mem).unwrap(),
        b"ok"
    );

    let empty = RawDocumentPackage::new(PackageManifest {
        schema_version: 3,
        document_type: DocumentKind::Drawing.wire_code(),
        sub_type: String::new(),
        display_name: "Sheet1".into(),
    });
    assert_eq!(empty.manifest().display_name, "Sheet1");
}
