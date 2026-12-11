// SPDX-License-Identifier: GPL-2.0-only
use crate::{ViewportSketchSelection, default_sketch_settings};
use oblikovati_api::types::{OVER_CONSTRAINED_APPLY_DRIVEN, PRIORITY_HORIZONTAL_VERTICAL};
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId};

#[test]
fn viewport_sketch_selection_normalizes_deterministically() {
    let s1 = DocumentSketchId(1);
    let s2 = DocumentSketchId(2);
    let e1 = SketchLocalEntityId(10);
    let e2 = SketchLocalEntityId(20);
    let raw = ViewportSketchSelection {
        sketches: vec![s2, s1, s2],
        entities: vec![(s2, e1), (s1, e2), (s1, e2)],
        related_entities: vec![(s1, e2), (s1, e1)],
        spline_handles: vec![(s1, e1, 2), (s1, e1, 0), (s1, e1, 2)],
        spline_handles_hidden: true,
        spline_polygon_segments: vec![(s1, e1, 3), (s1, e1, 1)],
        hidden_spline_polygons: vec![(s2, e1), (s1, e1), (s1, e1)],
        formats_hidden: false,
    };
    let normalized = raw.normalized();
    assert_eq!(normalized.sketches, vec![s1, s2]);
    assert_eq!(normalized.entities, vec![(s1, e2), (s2, e1)]);
    assert_eq!(normalized.related_entities, vec![(s1, e1), (s1, e2)]);
    assert_eq!(normalized.spline_handles, vec![(s1, e1, 0), (s1, e1, 2)]);
    assert_eq!(
        normalized.spline_polygon_segments,
        vec![(s1, e1, 1), (s1, e1, 3)]
    );
    assert_eq!(normalized.hidden_spline_polygons, vec![(s1, e1), (s2, e1)]);
}

#[test]
fn default_sketch_settings_matches_canonical_document_defaults() {
    let settings = default_sketch_settings();
    assert!(settings.infer_constraints);
    assert!(settings.auto_apply_constraints);
    assert_eq!(settings.constraint_priority, PRIORITY_HORIZONTAL_VERTICAL);
    assert_eq!(
        settings.over_constrained_behavior,
        OVER_CONSTRAINED_APPLY_DRIVEN
    );
    assert_eq!(settings.minor_lines_per_major_grid_line, 10);
}
