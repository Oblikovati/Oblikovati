// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn named_views_validate_replace_and_sort_entries() {
    let camera = NamedViewCamera {
        eye: [0., 0., 2.],
        target: [0.; 3],
        up: [0., 1., 0.],
        fov: 1.,
        projection: ProjectionTypeEnum(86273),
    };
    let mut views = NamedViews::default();
    views.capture("Top", camera).unwrap();
    views.capture("Iso", camera).unwrap();
    assert_eq!(
        views.entries().map(|(name, _)| name).collect::<Vec<_>>(),
        ["Iso", "Top"]
    );
    assert!(views.remove("Top"));
    assert!(views.get("Top").is_none());
}
