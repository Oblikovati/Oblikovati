// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the pure Assembly panel commit helpers (#4302).

use super::super::assembly_panels_helpers::{
    picked_occurrence_ids, remove_style_for_min_volume, shrinkwrap_envelope_style,
    simplify_envelope_style,
};
use oblikovati_api::types::{
    ENVELOPE_NONE, ENVELOPE_PER_PART, ENVELOPE_WHOLE, REMOVE_NONE, REMOVE_SMALL_PARTS,
};

#[test]
fn picked_occurrence_ids_skip_assembly_level_picks_and_empty_selection() {
    let picks = vec![
        (0, "XY Plane".to_owned()),
        (4, "Face:2".to_owned()),
        (9, String::new()),
    ];
    assert_eq!(picked_occurrence_ids(&picks), Some(vec![4, 9]));
    assert_eq!(picked_occurrence_ids(&[(0, "Origin".to_owned())]), None);
    assert_eq!(picked_occurrence_ids(&[]), None);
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
