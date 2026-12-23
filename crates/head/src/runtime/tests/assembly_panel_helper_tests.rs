// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the pure Assembly panel commit helpers (#4302).

use super::super::assembly_panels_helpers::{
    component_number, geometry_ref, identity_matrix, remove_style_for_min_volume,
    shrinkwrap_envelope_style, simplify_envelope_style, turned_about_z,
};
use oblikovati_api::types::{
    ENVELOPE_NONE, ENVELOPE_PER_PART, ENVELOPE_WHOLE, REMOVE_NONE, REMOVE_SMALL_PARTS,
};

#[test]
fn items_become_the_references_of_the_api() {
    let face = geometry_ref("occurrence/4/face:0a1b").unwrap();
    assert_eq!((face.occurrence, face.entity.as_str()), (4, "0a1b"));
    let plane = geometry_ref("origin/plane/xz").unwrap();
    assert_eq!((plane.occurrence, plane.entity.as_str()), (0, "XZ Plane"));
    let nested = geometry_ref("occurrence/4/2/face:0a1b").unwrap_err();
    assert!(nested.contains("subassembly"), "{nested}");
    assert!(geometry_ref("occurrence/4").is_err());
    assert_eq!(component_number("occurrence/9"), Ok(9));
    assert!(component_number("face:0a").unwrap_err().contains("face:0a"));
}

#[test]
fn a_turn_keeps_the_position_and_adds_to_the_present_rotation() {
    let quarter = std::f64::consts::FRAC_PI_2;
    let mut present = identity_matrix();
    present.cells[3] = 7.0;
    let once = turned_about_z(&present, quarter);
    let twice = turned_about_z(&once, quarter);
    assert_eq!(twice.cells[3], 7.0);
    assert!((once.cells[4] - 1.0).abs() < 1e-12 && (twice.cells[0] + 1.0).abs() < 1e-12);
}

#[test]
fn shrinkwrap_and_simplify_envelope_choices_map_to_wire_styles() {
    assert_eq!(
        shrinkwrap_envelope_style("Maintain Each Solid"),
        ENVELOPE_PER_PART
    );
    assert_eq!(
        shrinkwrap_envelope_style("Single Solid Body"),
        ENVELOPE_WHOLE
    );
    assert_eq!(
        simplify_envelope_style("All in One Envelope"),
        ENVELOPE_WHOLE
    );
    assert_eq!(simplify_envelope_style("Each Top Level"), ENVELOPE_PER_PART);
    assert_eq!(simplify_envelope_style("Each Part"), ENVELOPE_PER_PART);
    assert_eq!(simplify_envelope_style("None"), ENVELOPE_NONE);
}

#[test]
fn minimum_part_volume_selects_small_part_removal_only_when_positive() {
    assert_eq!(remove_style_for_min_volume(0.5), REMOVE_SMALL_PARTS);
    assert_eq!(remove_style_for_min_volume(0.0), REMOVE_NONE);
}
