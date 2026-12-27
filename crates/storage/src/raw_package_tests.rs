// SPDX-License-Identifier: GPL-2.0-only

use crate::{
    AtomicFiles, DocumentPackageCodec, MemoryDocumentFiles, NativeAtomicFiles, NativeDocumentFiles,
    NativePackageReader, NativeProjectFileProbe, PackageCodecError, PackageFileReader,
    ProjectFileProbe, ProjectLookupError, RawDocumentPackage, StorageError, create_file,
    is_ole_compound_file, probe_corliss_streams, read_stream_file, reject_ambiguous_merge_keys,
    replace_file, write_stream_file,
};
use crate::{
    corliss_framing::OLE_COMPOUND_FILE_MAGIC, yaml_write_guard::reject_ambiguous_merge_value,
};
use oblikovati_foundation::{
    Document, DocumentBase, DocumentId, DocumentKind, DomainError, ParameterId,
};
use serde_yaml_ng::{Mapping, Value};
use std::{error::Error, path::Path};

#[test]
fn raw_document_package_round_trips_sections_streams_and_cache_compaction() {
    let pkg = RawDocumentPackage::empty(DocumentKind::Part, "Part1");
    assert_eq!(pkg.manifest().schema_version, 3);
    assert_eq!(pkg.manifest().document_kind().unwrap(), DocumentKind::Part);

    let updated = pkg
        .with_section("parameters", Value::String("d0=10mm".into()))
        .with_stream("addin/state", &[1, 2, 3])
        .with_stream("cache/mesh", &[9, 9, 9, 9]);
    let bytes = updated.encode().unwrap();
    let decoded = RawDocumentPackage::decode(&bytes).unwrap();
    assert_eq!(
        decoded.section("parameters"),
        Some(&Value::String("d0=10mm".into()))
    );
    assert_eq!(decoded.streams().get("addin/state").unwrap(), &[1, 2, 3]);
    assert!(decoded.root().contains_key("schemaVersion"));

    let (compacted, reclaimed) = decoded.without_caches().unwrap();
    assert_eq!(reclaimed, 4);
    assert!(!compacted.streams().contains_key("cache/mesh"));
    assert!(compacted.streams().contains_key("addin/state"));

    let stripped = compacted
        .without_section("parameters")
        .without_stream("addin/state");
    assert!(stripped.section("parameters").is_none());
    assert!(stripped.streams().is_empty());
}

#[test]
fn raw_package_rejects_zip_bad_schema_bad_base64_and_ambiguous_merge_keys() {
    assert!(RawDocumentPackage::decode(b"PK\x03\x04zip").is_err());
    let ole_decode_err = RawDocumentPackage::decode(OLE_COMPOUND_FILE_MAGIC).unwrap_err();
    assert!(ole_decode_err.to_string().contains("Corliss"));
    let null_data =
        RawDocumentPackage::decode(b"schemaVersion: 3\ndocumentType: 1\ndata: null\n").unwrap();
    assert!(null_data.streams().is_empty());
    assert!(RawDocumentPackage::decode(b"schemaVersion: 99\ndocumentType: 1\n").is_err());
    assert!(RawDocumentPackage::decode(b"schemaVersion: 3\ndocumentType: 1\ndata: 123\n").is_err());
    assert!(
        RawDocumentPackage::decode(b"schemaVersion: 3\ndocumentType: 1\ndata:\n  x: \"!!!\"\n")
            .is_err()
    );

    let empty = RawDocumentPackage::empty_container();
    let encoded = empty.with_stream("s", b"ok").encode().unwrap();
    let decoded = RawDocumentPackage::decode_container(&encoded).unwrap();
    assert_eq!(decoded.streams().get("s").unwrap(), b"ok");
    let full =
        RawDocumentPackage::decode_container(b"schemaVersion: 2\ndocumentType: 1\n").unwrap();
    assert_eq!(full.manifest().schema_version, 2);

    let mut bad_map = Mapping::new();
    bad_map.insert("<<".into(), Value::String("lost".into()));
    assert!(reject_ambiguous_merge_keys(&bad_map).is_err());
    assert!(reject_ambiguous_merge_value(&Value::Mapping(bad_map)).is_err());
    assert_eq!(PackageCodecError::new("bad").to_string(), "bad");
}

#[test]
fn native_files_probe_atomic_write_and_corliss_framing_errors() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("sample.opd");
    let mut files = NativeDocumentFiles;
    assert!(!NativeProjectFileProbe.is_regular_file(&target).unwrap());
    let save_dst = crate::DocumentFiles::save_path(&mut files, &target).unwrap();
    assert_eq!(save_dst.file_name().unwrap(), "sample.opd");

    create_file(&target, b"v1", &mut NativeAtomicFiles).unwrap();
    assert!(NativeProjectFileProbe.is_regular_file(&target).unwrap());
    assert_eq!(NativePackageReader.read(&target).unwrap(), b"v1");
    assert!(create_file(&target, b"v2", &mut NativeAtomicFiles).is_err());

    replace_file(&target, b"v2", &mut files).unwrap();
    assert_eq!(files.read(&target).unwrap(), b"v2");
    assert!(crate::DocumentFiles::canonical_path(&mut files, &target).is_ok());
    assert!(NativeAtomicFiles.stage(Path::new("/")).is_err());

    let lookup_err = ProjectLookupError::RelativeRoot("rel".into());
    assert!(lookup_err.source().is_none());
    assert!(lookup_err.to_string().contains("rel"));

    assert!(!is_ole_compound_file(b"schemaVersion: 3\n"));
    assert!(is_ole_compound_file(OLE_COMPOUND_FILE_MAGIC));
    let ole_err = probe_corliss_streams(b"not-ole").unwrap_err();
    assert!(matches!(ole_err, StorageError::InvalidOleHeader { .. }));
    assert!(ole_err.to_string().contains("OLE2"));
    assert!(
        StorageError::CorlissDecode("corrupt".into())
            .to_string()
            .contains("corrupt")
    );
    assert!(
        StorageError::Unsupported("wasm")
            .to_string()
            .contains("wasm")
    );
    assert!(probe_corliss_streams(OLE_COMPOUND_FILE_MAGIC).is_err());

    // Exercise Manifest::type_name across all document kinds + unknown.
    for (doc_type, expected) in [
        (1, "part"),
        (2, "assembly"),
        (3, "drawing"),
        (4, "presentation"),
        (99, "unknown"),
    ] {
        let m = crate::PackageManifest {
            schema_version: 3,
            document_type: doc_type,
            sub_type: String::new(),
            display_name: String::new(),
        };
        assert_eq!(m.type_name(), expected);
    }

    // Exercise atomic failure phases, default commit_new decline, and file_access errors.
    struct FailingStage {
        fail_on: &'static str,
    }
    impl crate::StagedFile for FailingStage {
        fn write_contents(&mut self, _: &[u8]) -> std::io::Result<()> {
            if self.fail_on == "write" {
                return Err(std::io::Error::other("write fail"));
            }
            Ok(())
        }
        fn synchronize(&mut self) -> std::io::Result<()> {
            if self.fail_on == "sync" {
                return Err(std::io::Error::other("sync fail"));
            }
            Ok(())
        }
        fn commit(self, _: &Path) -> std::io::Result<()> {
            if self.fail_on == "commit" {
                return Err(std::io::Error::other("commit fail"));
            }
            Ok(())
        }
    }
    struct FailingFiles(&'static str);
    impl AtomicFiles for FailingFiles {
        type Stage = FailingStage;
        fn stage(&mut self, _: &Path) -> std::io::Result<Self::Stage> {
            if self.0 == "stage" {
                return Err(std::io::Error::other("stage fail"));
            }
            Ok(FailingStage { fail_on: self.0 })
        }
    }
    for phase in ["stage", "write", "sync", "commit"] {
        let err = replace_file(Path::new("out.opd"), b"x", &mut FailingFiles(phase)).unwrap_err();
        assert_eq!(err.phase, phase);
        assert!(err.source().is_some());
        assert!(err.to_string().contains(phase));
    }
    assert_eq!(
        create_file(Path::new("new.opd"), b"x", &mut FailingFiles("none"))
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::Unsupported
    );
    assert!(crate::DocumentFiles::save_path(&mut files, dir.path()).is_err());
    assert!(crate::DocumentFiles::save_path(&mut files, Path::new("/")).is_err());
    assert!(crate::ProjectFileProbe::is_regular_file(&mut files, &target).unwrap());
    let probe_err = ProjectLookupError::Probe {
        path: "x".into(),
        cause: std::io::Error::other("denied"),
    };
    assert!(probe_err.source().is_some());
    assert!(probe_err.to_string().contains("denied"));
}

#[derive(Clone)]
struct SamplePart {
    base: DocumentBase,
    tag: String,
}

impl Document for SamplePart {
    fn kind(&self) -> DocumentKind {
        DocumentKind::Part
    }
    fn base(&self) -> &DocumentBase {
        &self.base
    }
    fn base_mut(&mut self) -> &mut DocumentBase {
        &mut self.base
    }
    fn on_parameters_changed(&mut self, _: &[ParameterId]) -> Result<(), DomainError> {
        Ok(())
    }
}

impl DocumentPackageCodec for SamplePart {
    fn encode_package(&self) -> Result<RawDocumentPackage, PackageCodecError> {
        Ok(
            RawDocumentPackage::empty(self.kind(), &self.base.metadata().display_name)
                .with_section("tag", Value::String(self.tag.clone())),
        )
    }
    fn decode_package(package: &RawDocumentPackage) -> Result<Self, PackageCodecError> {
        let tag = package
            .section("tag")
            .and_then(Value::as_str)
            .ok_or_else(|| PackageCodecError::new("missing tag section"))?;
        Ok(Self {
            base: DocumentBase::new(
                DocumentId::new(1).unwrap(),
                &package.manifest().display_name,
            ),
            tag: tag.to_owned(),
        })
    }
}

#[test]
fn document_package_codec_and_stream_file_helpers_round_trip() {
    let doc = SamplePart {
        base: DocumentBase::new(DocumentId::new(1).unwrap(), "CodecPart"),
        tag: "v3".into(),
    };
    let raw = doc.encode_package().unwrap();
    assert!(raw.section_yaml("tag").unwrap().is_some());
    assert!(raw.section_yaml("missing").unwrap().is_none());
    let decoded = SamplePart::decode_package(&raw).unwrap();
    assert_eq!(decoded.tag, "v3");

    let mut mem = MemoryDocumentFiles::default();
    let path = Path::new("/streams/addin.obk");
    write_stream_file(path, "addin/state", b"hello", &mut mem).unwrap();
    assert_eq!(
        read_stream_file(path, "addin/state", &mut mem).unwrap(),
        b"hello"
    );
    write_stream_file(path, "addin/extra", b"world", &mut mem).unwrap();
    assert_eq!(
        read_stream_file(path, "addin/state", &mut mem).unwrap(),
        b"hello"
    );
    assert_eq!(
        read_stream_file(path, "addin/extra", &mut mem).unwrap(),
        b"world"
    );
    assert_eq!(
        read_stream_file(path, "addin/absent", &mut mem)
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::NotFound
    );
    assert_eq!(
        read_stream_file(Path::new("/streams/missing.obk"), "s", &mut mem)
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::NotFound
    );
    mem.insert("/streams/bad.obk", b"schemaVersion: [".to_vec())
        .unwrap();
    assert_eq!(
        read_stream_file(Path::new("/streams/bad.obk"), "s", &mut mem)
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::InvalidData
    );
}
