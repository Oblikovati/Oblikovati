// SPDX-License-Identifier: GPL-2.0-only
//! The texts of the selected items and their meaning.

use crate::OriginItem;
use crate::model_item::{ComponentItem, GeometryKind, ItemGeometry, ModelItem, WorkFeatureKind};

const fn face(key: &str) -> ItemGeometry<'_> {
    ItemGeometry {
        kind: GeometryKind::Face,
        key,
    }
}

#[test]
fn each_text_has_one_meaning() {
    let inside = |item| ModelItem::Component(vec![2], Some(item));
    let origin = OriginItem::YzPlane;
    for (text, meaning) in [
        ("origin/plane/yz", ModelItem::Origin(origin)),
        ("plane/4", ModelItem::WorkFeature(WorkFeatureKind::Plane, 4)),
        ("feature:4", ModelItem::FeatureRow(4)),
        ("sketch:4", ModelItem::SketchRow(4)),
        ("sketch:4/profile/1", ModelItem::Other("sketch:4/profile/1")),
        ("face:0a", ModelItem::Geometry(face("0a"))),
        ("occurrence/2/5", ModelItem::Component(vec![2, 5], None)),
        (
            "occurrence/2/face:0a",
            inside(ComponentItem::Geometry(face("0a"))),
        ),
        (
            "occurrence/2/origin/plane/yz",
            inside(ComponentItem::Origin(origin)),
        ),
        (
            "occurrence/2/plane/1",
            inside(ComponentItem::Other("plane/1")),
        ),
        // An occurrence of a feature pattern is not a component.
        ("occurrence:1", ModelItem::Other("occurrence:1")),
        ("occurrence/x", ModelItem::Other("occurrence/x")),
        ("plane/top", ModelItem::Other("plane/top")),
        ("", ModelItem::Other("")),
    ] {
        assert_eq!(ModelItem::of(text), meaning, "{text:?}");
    }
}

#[test]
fn each_origin_item_comes_back_from_its_text() {
    for item in OriginItem::ALL {
        assert_eq!(ModelItem::of(item.reference()), ModelItem::Origin(item));
    }
}

#[test]
fn the_questions_look_through_a_component_only_when_they_say_so() {
    let nested = ModelItem::of("occurrence/2/5/edge:0b");
    assert_eq!(nested.component_path(), Some([2, 5].as_slice()));
    assert_eq!(
        nested.geometry().map(|it| it.kind),
        Some(GeometryKind::Edge)
    );
    assert_eq!(nested.whole_component(), None);
    assert_eq!(ModelItem::of("occurrence/2").whole_component(), Some(2));
    assert_eq!(ModelItem::of("occurrence/2/5").whole_component(), None);
    assert!(ModelItem::of("face:0a").is_own_face());
    assert!(!ModelItem::of("occurrence/2/face:0a").is_own_face());
    let axis = Some(WorkFeatureKind::Axis);
    assert_eq!(ModelItem::of("origin/axis/x").datum_kind(), axis);
    assert_eq!(ModelItem::of("axis/3").datum_kind(), axis);
    assert_eq!(ModelItem::of("feature:3").datum_kind(), None);
}

/// A selected plane of a coordinate system had no fill, and the filters refused it (#4432).
#[test]
fn an_item_of_a_coordinate_system_has_the_kind_of_its_name() {
    for (text, kind) in [
        ("ucs/7/plane/xy", Some(WorkFeatureKind::Plane)),
        ("ucs/7/axis/z", Some(WorkFeatureKind::Axis)),
        ("ucs/7/point/center", Some(WorkFeatureKind::Point)),
        ("ucs/7", None),
        ("ucs/7/plane/other", None),
        ("ucs/one/plane/xy", None),
    ] {
        assert_eq!(ModelItem::of(text).datum_kind(), kind, "{text}");
    }
}
