// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_foundation::DocumentKind;

fn part() -> RawDocumentPackage {
    RawDocumentPackage::empty(DocumentKind::Part, "Bracket")
}

fn section_view() -> ViewOptics {
    ViewOptics {
        scales: None,
        kept_scales: Some([1.0, 5.0]),
        planes: Some([0.1, 30.0]),
        xray: Some(0.5),
        hidden: HiddenKinds {
            curves: true,
            ..HiddenKinds::default()
        },
    }
}

#[test]
fn a_file_keeps_the_scales_and_the_planes() {
    let stored = part().with_view_optics(&section_view()).unwrap();
    let opened = RawDocumentPackage::decode(&stored.encode().unwrap()).unwrap();
    assert_eq!(opened.restore_view_optics().unwrap(), section_view());
}

#[test]
fn the_usual_view_does_not_change_the_file() {
    let plain = part();
    let usual = plain.with_view_optics(&ViewOptics::default()).unwrap();
    assert_eq!(usual.encode().unwrap(), plain.encode().unwrap());
    let changed = plain.with_view_optics(&section_view()).unwrap();
    let back = changed.with_view_optics(&ViewOptics::default()).unwrap();
    assert_eq!(back.encode().unwrap(), plain.encode().unwrap());
}

#[test]
fn a_view_of_an_earlier_version_hides_nothing() {
    let mut pkg = part();
    let stored = serde_yaml_ng::from_str("xray: 0.5").unwrap();
    write_display_setting(pkg.root_mut(), OPTICS_KEY, Some(stored)).unwrap();
    let optics = pkg.restore_view_optics().unwrap();
    assert_eq!(
        (optics.xray, optics.hidden),
        (Some(0.5), HiddenKinds::default())
    );
}

#[test]
fn planes_in_the_wrong_order_are_refused() {
    let wrong = ViewOptics {
        planes: Some([30.0, 0.1]),
        ..ViewOptics::default()
    };
    let refused = part().with_view_optics(&wrong).unwrap_err();
    assert!(refused.0.contains("expected scales"), "{refused:?}");
}

#[test]
fn an_xray_opacity_above_one_is_refused() {
    let wrong = ViewOptics {
        xray: Some(2.0),
        ..ViewOptics::default()
    };
    let refused = part().with_view_optics(&wrong).unwrap_err();
    assert!(refused.0.contains("from 0 to 1"), "{refused:?}");
}

#[test]
fn a_wrong_value_in_the_file_is_an_error() {
    let mut pkg = part();
    let text = Value::from("wide");
    write_display_setting(pkg.root_mut(), OPTICS_KEY, Some(text)).unwrap();
    assert!(pkg.restore_view_optics().is_err());
}
