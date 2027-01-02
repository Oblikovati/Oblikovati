// SPDX-License-Identifier: GPL-2.0-only
//! The switches for the types of objects (#4405).
use super::*;

fn body(kind: &str, faces: usize) -> BodyInfo {
    BodyInfo {
        kind: kind.into(),
        face_keys: (faces > 0).then(|| vec!["f".into(); faces]),
        ..BodyInfo::default()
    }
}

#[test]
fn each_object_has_one_switch() {
    let wanted = [
        (body("wire", 0), "CvCurve", CURVES),
        (body("wire", 0), CONTOUR, SECTIONS),
        (body("surface", 1), "NetworkSurface", SURFACES),
        (body("surface", 3), "Stitch", SHELLS),
        (body("solid", 6), "extrude", OTHERS),
        (body("surface", 9), "MeshImport", MESHES),
    ];
    for (body, made, switch) in &wanted {
        assert_eq!(switch_of(body, made), *switch, "{made}");
    }
    let on_surface = chain_switch(&body("wire", 0), CURVE_ON_SURFACE);
    assert_eq!(on_surface, Some(ON_SURFACE));
    assert_eq!(chain_switch(&body("solid", 6), "extrude"), None);
    assert_eq!(reference_switch(&body("solid", 6), "derivedPart"), SHELLS);
}

#[test]
fn the_type_of_a_surface_is_its_spans_or_its_trim() {
    assert!(is_wanted_surface("All", false, false));
    assert!(is_wanted_surface("Trimmed", false, true));
    assert!(is_wanted_surface("Single Span", false, true));
    assert!(!is_wanted_surface("Multi Span", false, true));
}
