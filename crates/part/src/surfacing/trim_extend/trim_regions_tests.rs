// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::{primary_surfaces::primitive_plane, trim_extend::trim::signed_area_2d};

/// The surface from -5 to 5 cm along X and Y.
fn sheet() -> BrepBodyModel {
    let plane = primitive_plane(
        [-5.0, -5.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        10.0,
        10.0,
    );
    plane.unwrap().to_brep_body_model()
}

const fn across_x(x: f64) -> TrimLine<'static> {
    TrimLine::Plane {
        origin: [x, 0.0, 0.0],
        normal: [1.0, 0.0, 0.0],
    }
}

/// The pin at a place of the sheet in cm.
fn pin(at: [f64; 2], action: RegionAction) -> RegionPin {
    let patch = face_patch(&sheet().faces[0]).unwrap();
    RegionPin {
        uv: patch.closest_point_uv([at[0], at[1], 0.0]).0,
        action,
    }
}

/// The part of the full surface that each face has.
fn shares(body: &BrepBodyModel) -> Vec<f64> {
    let share = |face: &BrepFaceModel| {
        let patch = face_patch(face).unwrap();
        let (outer, holes) = face_outer_and_holes(face, &patch);
        let full = signed_area_2d(&natural_uv_polygon(&patch));
        let loops = std::iter::once(&outer).chain(&holes);
        loops.map(|places| signed_area_2d(places)).sum::<f64>() / full
    };
    body.faces.iter().map(share).collect()
}

fn assert_shares(body: &BrepBodyModel, expected: &[f64]) {
    let read = shares(body);
    let is_near = read.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-6);
    assert!(
        is_near && read.len() == expected.len(),
        "{read:?} != {expected:?}"
    );
}

#[test]
fn a_pin_keeps_discards_or_divides_its_region() {
    let lines = [across_x(-3.0), across_x(2.0)];
    for (action, expected) in [
        (RegionAction::Keep, vec![0.5]),
        (RegionAction::Discard, vec![0.2, 0.3]),
        (RegionAction::Divide, vec![0.2, 0.3, 0.5]),
    ] {
        let made = trim_body_at_pins(&sheet(), &lines, &[pin([0.0, 1.0], action)]).unwrap();
        let mut read = shares(&made);
        read.sort_by(f64::total_cmp);
        assert_shares(&made, &shares(&made));
        let near = read
            .iter()
            .zip(&expected)
            .all(|(a, b)| (a - b).abs() < 1e-6);
        assert!(near && read.len() == expected.len(), "{action:?}: {read:?}");
        assert!(made.faces.iter().all(|face| face.trim_stages.len() == 1));
    }
}

#[test]
fn regions_that_stay_are_one_surface() {
    let pins = [pin([-4.0, 0.0], RegionAction::Discard)];
    let made = trim_body_at_pins(&sheet(), &[across_x(-3.0), across_x(2.0)], &pins).unwrap();
    assert_shares(&made, &[0.8]);
}

#[test]
fn pins_and_lines_without_a_region_are_refused() {
    let refused = |lines: &[TrimLine<'_>], pins: &[RegionPin]| {
        let made = trim_body_at_pins(&sheet(), lines, pins);
        made.unwrap_err().to_string()
    };
    let outside = RegionPin {
        uv: [9.0, 9.0],
        action: RegionAction::Keep,
    };
    assert!(refused(&[across_x(0.0)], &[outside]).contains("u = 9"));
    let pins = [
        pin([1.0, 1.0], RegionAction::Keep),
        pin([2.0, 1.0], RegionAction::Discard),
    ];
    assert!(refused(&[across_x(0.0)], &pins).contains("one action"));
    let short = NurbsCurve3D::from_cvs(1, vec![[0.0, -5.0, 0.0], [0.0, 1.0, 0.0]], None).unwrap();
    let short = TrimLine::Curve {
        curve: &short,
        direction: None,
    };
    assert!(refused(&[short], &pins[..1]).contains(NO_REGION));
}

#[test]
fn a_curve_past_the_projection_limit_is_refused() {
    let high = NurbsCurve3D::from_cvs(1, vec![[0.0, -6.0, 0.5], [0.0, 6.0, 0.5]], None).unwrap();
    assert_eq!(
        require_short_projection(&sheet(), (&high, None), 0.5),
        Ok(())
    );
    let error = require_short_projection(&sheet(), (&high, None), 0.4).unwrap_err();
    assert!(error.to_string().contains("5.000 mm"), "{error}");
}
