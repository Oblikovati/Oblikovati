// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::PERSPECTIVE_PROJECTION;
use oblikovati_foundation::DocumentKind;

fn one_camera() -> NamedViews {
    let mut views = NamedViews::default();
    let camera = NamedViewCamera {
        eye: [0.0, 0.0, 9.0],
        target: [0.0; 3],
        up: [0.0, 1.0, 0.0],
        fov: 0.5,
        projection: PERSPECTIVE_PROJECTION,
    };
    views.capture("Camera#1", camera).unwrap();
    views
}

#[test]
fn a_camera_stays_in_the_file_and_a_deleted_one_leaves_it() {
    let mut pkg = RawDocumentPackage::empty(DocumentKind::Part, "P");
    pkg.write_named_views(&one_camera()).unwrap();
    let mut opened = RawDocumentPackage::decode(&pkg.encode().unwrap()).unwrap();
    assert_eq!(opened.read_named_views().unwrap(), one_camera());
    opened.write_named_views(&NamedViews::default()).unwrap();
    assert!(opened.section(SECTION).is_none());
}

#[test]
fn a_camera_without_a_direction_is_refused_with_its_section() {
    let mut pkg = RawDocumentPackage::empty(DocumentKind::Part, "P");
    pkg.write_named_views(&one_camera()).unwrap();
    let view = &mut pkg.root_mut()[SECTION][0];
    let target = view["target"].clone();
    view["eye"] = target;
    let cause = pkg.read_named_views().unwrap_err().to_string();
    assert!(
        cause.contains(SECTION) && cause.contains("usable camera"),
        "{cause}"
    );
}
