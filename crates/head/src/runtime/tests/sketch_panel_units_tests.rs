// SPDX-License-Identifier: GPL-2.0-only
//! Pins sketch panel field unit parsing now that it uses the foundation unit registry
//! instead of a local suffix table (PR #4374 review, duplicated unit parsing).

use super::super::{
    DesktopRuntime,
    sketch_panel_commit::{parse_cm, parse_rad},
};
use oblikovati_api::wire::{METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_SET_UNITS};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::{Dimension, UnitsOfMeasure};
use oblikovati_gui::SketchPanelKind;
use oblikovati_workspace::{MemoryDocumentFiles, OpenDocument};

// tol:spatial exact decimal conversions; the bound only absorbs one rounding step.
const EPS: f64 = 1e-12;

#[test]
fn panel_length_fields_convert_to_centimetres() {
    let units = UnitsOfMeasure::default();
    assert!((parse_cm("25", &units, 9.0).unwrap() - 2.5).abs() < EPS);
    assert!((parse_cm("25 mm", &units, 9.0).unwrap() - 2.5).abs() < EPS);
    assert!((parse_cm("2cm", &units, 9.0).unwrap() - 2.0).abs() < EPS);
    assert!((parse_cm("1 in", &units, 9.0).unwrap() - 2.54).abs() < EPS);
    assert!((parse_cm("0.5 m", &units, 9.0).unwrap() - 50.0).abs() < EPS);
}

#[test]
fn panel_length_fields_use_active_document_units_and_reject_invalid() {
    let mut imperial = UnitsOfMeasure::default();
    imperial.set_preferred(Dimension::Length, "in").unwrap();
    assert!((parse_cm("1", &imperial, 9.0).unwrap() - 2.54).abs() < EPS);
    assert_eq!(parse_cm("", &imperial, 9.0).unwrap(), 9.0);
    for bad in ["abc", "30 deg", "NaN", "inf"] {
        let err = parse_cm(bad, &imperial, 9.0).unwrap_err();
        assert!(err.contains(bad), "error {err:?} should quote {bad:?}");
    }
}

#[test]
fn panel_angle_fields_parse_bare_numbers_as_document_angle_units() {
    let units = UnitsOfMeasure::default();
    assert!((parse_rad("30", &units, 0.0).unwrap() - 30.0_f64.to_radians()).abs() < EPS);
    assert!((parse_rad("90 deg", &units, 0.0).unwrap() - std::f64::consts::FRAC_PI_2).abs() < EPS);
    assert!((parse_rad("2 rad", &units, 0.0).unwrap() - 2.0).abs() < EPS);
    assert_eq!(parse_rad("", &units, 0.25).unwrap(), 0.25);

    let mut rad_units = UnitsOfMeasure::default();
    rad_units.set_preferred(Dimension::Angle, "rad").unwrap();
    assert!((parse_rad("1.5", &rad_units, 0.0).unwrap() - 1.5).abs() < EPS);
}

#[test]
fn panel_angle_fields_reject_non_finite_and_wrong_dimension() {
    let units = UnitsOfMeasure::default();
    for bad in ["NaN", "inf", "-inf", "5 mm", "1e309"] {
        let err = parse_rad(bad, &units, 0.25).unwrap_err();
        assert!(err.contains(bad), "error {err:?} should quote {bad:?}");
    }
}

/// Regression for PR #4374 double unit conversion: on an inch document, entering `"1"`
/// in Slot must create a 1 in (2.54 cm) slot, not 25.4 in (64.516 cm).
#[test]
fn inch_document_slot_panel_uses_preferred_units_without_ten_x_inflation() {
    let _guard = super::lock_gui_runtime();
    let mut rt = inch_sketch_runtime();
    rt.open_sketch_panel(SketchPanelKind::Slot, ToolLaunchMode::Create);
    let _ = rt.commit_sketch_hud_field("length", "1");
    assert_eq!(rt.commit_sketch_panel(), Ok(true));
    let max_x = active_sketch_max_x(&rt);
    assert!(
        (max_x - 2.54).abs() < 1e-6,
        "slot max_x={max_x} cm: expected 2.54 cm (1 in), not 64.516 cm (25.4 in)"
    );
}

/// Regression for PR #4374 double unit conversion: on an inch document, entering `"1"`
/// for `dx` in Move and Copy must translate by 1 in (2.54 cm), not 25.4 in.
#[test]
fn inch_document_move_and_copy_panels_translate_by_one_inch() {
    let _guard = super::lock_gui_runtime();
    let mut rt = inch_sketch_runtime();
    commit_panel_with_hud(&mut rt, SketchPanelKind::Move, &[("dx", "1"), ("dy", "0")]);
    // Seeded line is [0, 0]..[2, 0] cm; +1 in (2.54 cm) puts max_x at 4.54 cm.
    let moved_x = active_sketch_max_x(&rt);
    assert!(
        (moved_x - 4.54).abs() < 1e-6,
        "moved max_x={moved_x} cm: expected 4.54 cm (2 cm + 1 in)"
    );
    commit_panel_with_hud(&mut rt, SketchPanelKind::Copy, &[("dx", "1"), ("dy", "0")]);
    let copied_x = active_sketch_max_x(&rt);
    assert!(
        (copied_x - 7.08).abs() < 1e-6,
        "copied max_x={copied_x} cm: expected 7.08 cm (4.54 cm + 1 in)"
    );
}

#[test]
fn circular_pattern_and_place_block_validate_and_convert_angles() {
    let _guard = super::lock_gui_runtime();
    let mut rt = inch_sketch_runtime();
    rt.open_sketch_panel(SketchPanelKind::CircularPattern, ToolLaunchMode::Create);
    let _ = rt.commit_sketch_hud_field("angle", "NaN");
    assert!(rt.commit_sketch_panel().is_err());

    rt.open_sketch_panel(SketchPanelKind::PlaceBlock, ToolLaunchMode::Create);
    let _ = rt.commit_sketch_hud_field("rotation", "NaN");
    assert!(rt.commit_sketch_panel().is_err());

    commit_panel_with_hud(&mut rt, SketchPanelKind::PlaceBlock, &[("rotation", "90")]);
    let rot = last_block_rotation(&rt);
    assert!(
        (rot - std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "block rotation={rot} rad: expected PI/2 for bare \"90\" on deg doc"
    );
}

fn inch_sketch_runtime() -> DesktopRuntime<MemoryDocumentFiles> {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").expect("runtime");
    let _ = super::call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        serde_json::json!({"type": "part", "name": "InchUnitsPart"}),
    );
    let _ = super::call_wire(
        &mut rt,
        METHOD_DOCUMENTS_SET_UNITS,
        serde_json::json!({"lengthUnit": "in"}),
    );
    let _ = rt.start_sketch_on_plane("XY").expect("start XY sketch");
    rt
}

fn commit_panel_with_hud(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    kind: SketchPanelKind,
    fields: &[(&str, &str)],
) {
    rt.open_sketch_panel(kind, ToolLaunchMode::Create);
    for &(id, value) in fields {
        let _ = rt.commit_sketch_hud_field(id, value);
    }
    assert_eq!(rt.commit_sketch_panel(), Ok(true));
}

fn active_sketch_max_x(rt: &DesktopRuntime<MemoryDocumentFiles>) -> f64 {
    let Some(OpenDocument::Part(part)) = rt.workspace.active_document() else {
        panic!("expected active part document");
    };
    part.document()
        .sketches()
        .sketches()
        .last()
        .expect("active sketch")
        .geometry()
        .points()
        .iter()
        .map(|p| p.position[0])
        .fold(f64::NEG_INFINITY, f64::max)
}

fn last_block_rotation(rt: &DesktopRuntime<MemoryDocumentFiles>) -> f64 {
    let Some(OpenDocument::Part(part)) = rt.workspace.active_document() else {
        panic!("expected active part document");
    };
    part.document()
        .sketches()
        .sketches()
        .last()
        .expect("active sketch")
        .block_instances()
        .last()
        .expect("placed block")
        .rotation()
}
