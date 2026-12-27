// SPDX-License-Identifier: GPL-2.0-only
use super::{Reference, comparable, follow_folder, path_from_folder, reference, write_references};
use oblikovati_foundation::DocumentKind;
use oblikovati_storage::{
    DocumentFiles, MemoryDocumentFiles, NativeDocumentFiles, RawDocumentPackage, replace_file,
};
use serde_yaml_ng::{Value, from_str};
use std::path::Path;

/// The section and the rows as a computer with Windows writes them.
const FROM_WINDOWS: &str = r"
occurrences:
- {component: '\\?\C:\rig\sub\a.opd'}
- {component: '\\?\D:\library\b.opd'}
assemblyState:
  bill:
    structuredNumbers:
      '\\?\C:\rig\sub\a.opd (Purchased) | \\?\C:\rig\sub\a.opd': '7'
      'virtual Glue': '8'
";
const RECORDS: &str = r"
- {fullFileName: '\\?\C:\rig\sub\a.opd', relativeFileName: sub/a.opd, locationType: ownerDirectory}
- {fullFileName: '\\?\D:\library\b.opd'}
";

fn package() -> RawDocumentPackage {
    let mut package = RawDocumentPackage::empty(DocumentKind::Assembly, "Rig");
    let sections = [("model", FROM_WINDOWS), ("references", RECORDS)];
    for (name, text) in sections {
        package
            .root_mut()
            .insert(name.into(), from_str(text).unwrap());
    }
    package
}

fn files_with(path: &str) -> MemoryDocumentFiles {
    let mut files = MemoryDocumentFiles::default();
    replace_file(Path::new(path), b"part", &mut files).unwrap();
    files
}

#[test]
fn an_assembly_from_windows_finds_its_components_on_a_different_system() {
    let mut package = package();
    let mut files = files_with("/work/sub/a.opd");
    follow_folder(&mut package, Path::new("/work"), &mut files);
    let new = files.canonical_path(Path::new("/work/sub/a.opd")).unwrap();
    let new = new.to_str().unwrap();
    let model = &package.root()["model"];
    assert_eq!(model["occurrences"][0]["component"], new);
    assert_eq!(
        model["occurrences"][1]["component"],
        r"\\?\D:\library\b.opd"
    );
    let numbers = &model["assemblyState"]["bill"]["structuredNumbers"];
    assert_eq!(numbers[format!("{new} (Purchased) | {new}").as_str()], "7");
    assert_eq!(numbers["virtual Glue"], "8");
}

#[test]
fn a_component_that_did_not_move_with_the_assembly_keeps_its_path() {
    let mut package = package();
    let before = package.root().clone();
    follow_folder(
        &mut package,
        Path::new("/work"),
        &mut MemoryDocumentFiles::default(),
    );
    assert_eq!(*package.root(), before);
}

/// The features of a derived part keep the old path, and the Go application compares the two.
#[test]
fn the_records_of_a_part_stay() {
    let mut part = RawDocumentPackage::empty(DocumentKind::Part, "Mirror");
    let records: Value = from_str(RECORDS).unwrap();
    part.root_mut().insert("references".into(), records.clone());
    let mut files = files_with("/work/sub/a.opd");
    follow_folder(&mut part, Path::new("/work"), &mut files);
    assert_eq!(part.root()["references"], records);
}

#[test]
fn only_a_file_in_the_folder_gets_a_relative_path() {
    let short = |file: &str| path_from_folder(Path::new(file), Path::new("/work/rig"));
    assert_eq!(
        short("/work/rig/parts/a.opd").as_deref(),
        Some("parts/a.opd")
    );
    for outside in [
        "/work/rigid/a.opd",
        "/work/rig",
        "/work/rig/../a.opd",
        "doc:3",
        "",
    ] {
        assert_eq!(short(outside), None, "{outside}");
    }
}

#[test]
fn the_spellings_of_one_path_are_equal() {
    assert_eq!(comparable(r"\\?\C:\rig\a.opd"), comparable("C:/rig/a.opd"));
    assert_eq!(
        comparable(r"\\?\UNC\server\rig"),
        comparable(r"\\server\rig")
    );
}

/// The Go application also keeps the identity of the file in the record.
#[test]
fn a_new_record_keeps_what_the_old_one_tells_of_the_file() {
    let mut package = RawDocumentPackage::empty(DocumentKind::Assembly, "Rig");
    let old = "[{fullFileName: /a.opd, relativeFileName: a.opd, saveCounter: 4}]";
    let old: Value = from_str(old).unwrap();
    package.root_mut().insert("references".into(), old.clone());
    let component = |is_missing| Reference {
        name: "/a.opd".into(),
        relative: None,
        is_missing,
    };
    write_references(&mut package, vec![component(true)]);
    assert_eq!(package.root()["references"], old);
    write_references(&mut package, vec![component(false)]);
    let expected: Value = from_str("[{fullFileName: /a.opd, saveCounter: 4}]").unwrap();
    assert_eq!(package.root()["references"], expected);
    write_references(&mut package, Vec::new());
    assert!(package.section("references").is_none());
}

#[test]
fn a_section_of_a_different_kind_changes_nothing() {
    for section in [
        "7",
        "text",
        "{a: 1}",
        "[1, {fullFileName: 3}, {relativeFileName: a.opd}]",
    ] {
        let mut package = package();
        let section: Value = from_str(section).unwrap();
        package.root_mut().insert("references".into(), section);
        let before = package.root().clone();
        let mut files = files_with("/work/sub/a.opd");
        follow_folder(&mut package, Path::new("/work"), &mut files);
        assert_eq!(*package.root(), before);
    }
}

/// The Go application can give a path that is not canonical.
#[test]
fn a_different_spelling_of_a_path_has_the_same_place() {
    let place = tempfile::tempdir().unwrap();
    let root = place.path().join("rig");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("a.opd"), b"part").unwrap();
    let spelled = root.join("../rig/a.opd");
    let folder = std::fs::canonicalize(&root).unwrap();
    let name = spelled.to_str().unwrap();
    let row = reference(name, Some(&folder), &mut NativeDocumentFiles);
    assert_eq!((row.name.as_str(), row.is_missing), (name, false));
    assert_eq!(row.relative.as_deref(), Some("a.opd"));
}
