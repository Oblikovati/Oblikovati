// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `SavedDocumentCamera` validation and `displaySettings.camera` round-tripping.

use crate::{RawDocumentPackage, SavedDocumentCamera};
use oblikovati_api::types::{
    ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION, PartDesignViewCamera, Point,
    ProjectionTypeEnum, Vector,
};
use oblikovati_foundation::DocumentKind;
use serde_yaml_ng::{Mapping, Value};

fn sample_camera() -> SavedDocumentCamera {
    SavedDocumentCamera {
        eye: [12.0, 8.0, 15.0],
        target: [1.0, 2.0, 3.0],
        up: [0.0, 1.0, 0.0],
        scale: 18.0,
        near: 0.1,
        far: 500.0,
        projection: PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION,
    }
}

fn sample_part_view_camera() -> PartDesignViewCamera {
    PartDesignViewCamera {
        eye: Point {
            x: 5.0,
            y: 6.0,
            z: 7.0,
        },
        target: Point {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        up: Vector {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        scale: 12.0,
        near: 0.1,
        far: 200.0,
        projection: ORTHOGRAPHIC_PROJECTION,
    }
}

#[test]
fn saved_camera_round_trips_and_preserves_sibling_display_settings() {
    let mut pkg = RawDocumentPackage::empty(DocumentKind::Part, "Bracket");
    let mut display = Mapping::new();
    display.insert("grid".into(), true.into());
    pkg.root_mut()
        .insert("displaySettings".into(), Value::Mapping(display));

    let stored = pkg.with_saved_camera(Some(&sample_camera())).unwrap();
    let decoded = RawDocumentPackage::decode(&stored.encode().unwrap()).unwrap();
    assert_eq!(
        decoded.restore_saved_camera().unwrap(),
        Some(sample_camera())
    );
    assert_eq!(
        decoded.section("displaySettings").unwrap()["grid"],
        Value::Bool(true)
    );

    let cleared = decoded.with_saved_camera(None).unwrap();
    assert_eq!(cleared.restore_saved_camera().unwrap(), None);
    assert_eq!(
        cleared.section("displaySettings").unwrap()["grid"],
        Value::Bool(true)
    );
}

#[test]
fn invalid_saved_camera_is_rejected() {
    let mut bad_proj = sample_camera();
    bad_proj.projection = ProjectionTypeEnum(999);
    assert!(bad_proj.validate().is_err());

    let mut parallel_up = sample_camera();
    parallel_up.eye = [0.0, 10.0, 0.0];
    parallel_up.target = [0.0, 0.0, 0.0];
    parallel_up.up = [0.0, 1.0, 0.0];
    assert!(parallel_up.validate().is_err());

    let mut bad_near = sample_camera();
    bad_near.near = 600.0;
    assert!(bad_near.validate().is_err());
}

#[test]
fn resolve_opened_prefers_valid_persisted_and_falls_back_to_part_design_view() {
    let persisted = sample_camera();
    let fallback = sample_part_view_camera();
    let expected_fallback = SavedDocumentCamera::from_part_view_camera(&fallback).unwrap();

    assert_eq!(
        SavedDocumentCamera::resolve_opened(Some(persisted.clone()), Some(&fallback)),
        Some(persisted)
    );
    assert_eq!(
        SavedDocumentCamera::resolve_opened(None, Some(&fallback)),
        Some(expected_fallback.clone())
    );
    let mut invalid = sample_camera();
    invalid.projection = ProjectionTypeEnum(999);
    assert_eq!(
        SavedDocumentCamera::resolve_opened(Some(invalid), Some(&fallback)),
        Some(expected_fallback)
    );
    assert_eq!(SavedDocumentCamera::resolve_opened(None, None), None);
}
