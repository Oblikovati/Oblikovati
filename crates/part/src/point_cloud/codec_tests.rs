// SPDX-License-Identifier: GPL-2.0-only
//! The scans stay in the saved document.

use crate::{PartCodec, PartDocument};
use oblikovati_foundation::{Document, DocumentId};
use oblikovati_storage::RawDocumentPackage;

const CROP: &str = r#"{"cloud":"Scan","min":[0,0,0],"max":[9,9,9]}"#;

fn part_with_scan() -> PartDocument {
    let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part");
    let bytes = b"10 0 0 9 1 2 3\n-10 0 0 5 4 5 6\n".to_vec();
    part.attach_point_cloud("Scan", "scan.pts", bytes).unwrap();
    for (method, args) in [
        ("setScale", r#"{"name":"Scan","scale":2.5}"#),
        ("setDensity", r#"{"name":"Scan","maximumPointCount":7}"#),
        (
            "setDisplayMode",
            r#"{"name":"Scan","displayMode":"intensity"}"#,
        ),
        ("addCrop", CROP),
    ] {
        let done = part.edit_point_clouds(&format!("pointClouds.{method}"), args);
        done.unwrap().unwrap();
    }
    part
}

fn listed(part: &PartDocument) -> [String; 2] {
    let ask = |method, args| part.query_point_clouds(method, args).unwrap().unwrap();
    let crops = ask("pointClouds.listCrops", r#"{"cloud":"Scan"}"#);
    [ask("pointClouds.list", "{}"), crops]
}

#[test]
fn a_scan_and_its_settings_stay_after_two_saves() {
    let part = part_with_scan();
    let saved = PartCodec::save_opd(&part).unwrap();
    let opened = PartCodec::load_opd(&saved).unwrap();
    assert_eq!(listed(&opened), listed(&part));
    assert!(listed(&opened)[0].contains("\"totalPointCount\":2,\"displayedPointCount\":1"));
    // The document holds the content of the file only once.
    assert!(opened.base().metadata().resources.is_empty());
    assert_eq!(PartCodec::save_opd(&opened).unwrap(), saved);
}

#[test]
fn a_deleted_scan_leaves_the_file() {
    let saved = PartCodec::save_opd(&part_with_scan()).unwrap();
    let mut opened = PartCodec::load_opd(&saved).unwrap();
    let deleted = opened.edit_point_clouds("pointClouds.delete", r#"{"name":"Scan"}"#);
    deleted.unwrap().unwrap();
    let text = String::from_utf8(PartCodec::save_opd(&opened).unwrap()).unwrap();
    assert!(
        !text.contains("pointClouds") && !text.contains("PointCloudScan"),
        "{text}"
    );
}

#[test]
fn a_scan_without_its_content_keeps_the_cloud() {
    let saved = PartCodec::save_opd(&part_with_scan()).unwrap();
    let mut package = RawDocumentPackage::decode(&saved).unwrap();
    package.root_mut().remove("resources");
    let opened = PartCodec::load_opd(&package.encode().unwrap()).unwrap();
    let [cloud, crops] = listed(&opened);
    assert!(
        cloud.contains("\"scale\":2.5") && cloud.contains("\"totalPointCount\":0"),
        "{cloud}"
    );
    assert!(crops.contains("Crop1"));
    let (_, issue) = opened.point_cloud_reports().remove(0);
    assert!(issue.unwrap().contains("no content"));
}
