// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn rectangular_pattern_uses_row_order_and_seed_relative_cells() {
    let definition = RectangularPatternDefinition::new(RectangularPatternRecipe {
        version: 1,
        sources: vec![FeatureId(7)],
        counts: [4, 2],
        steps: [[6., 0., 0.], [0., 2., 0.]],
        mid_plane: [true, false],
        fitted: true,
        suppressed: BTreeSet::from([2, 6, 11]),
        options: Default::default(),
    })
    .unwrap();
    let positions: Vec<_> = definition
        .occurrences()
        .unwrap()
        .into_iter()
        .map(|item| (item.offset, item.motion))
        .collect();
    assert_eq!(
        positions,
        vec![
            ([-1, 0], ResolvedBodyMotion::Translation([-2., 0., 0.])),
            ([2, 0], ResolvedBodyMotion::Translation([4., 0., 0.])),
            ([-1, 1], ResolvedBodyMotion::Translation([-2., 2., 0.])),
            ([0, 1], ResolvedBodyMotion::Translation([0., 2., 0.])),
            ([2, 1], ResolvedBodyMotion::Translation([4., 2., 0.])),
        ]
    );
}

#[test]
fn rectangular_pattern_v2_applies_irregular_distance_override() {
    let options = RectangularPatternOptions {
        direction_axes: [
            Some(PatternDirectionRef::OriginY),
            Some(PatternDirectionRef::OriginX),
        ],
        direction_reversed: [true, false],
        irregular_distances: [
            Vec::new(),
            vec![IrregularPatternDistance {
                members: vec![[0, 1]],
                distance_cm: 0.3,
            }],
        ],
        ..Default::default()
    };
    let definition = RectangularPatternDefinition::from_parts(RectangularPatternRecipe {
        version: 2,
        sources: vec![FeatureId(3)],
        counts: [2, 2],
        steps: [[0., -0.5, 0.], [0.5, 0., 0.]],
        mid_plane: [false, false],
        fitted: false,
        suppressed: BTreeSet::new(),
        options,
    })
    .unwrap();
    assert_eq!(definition.recipe().version, 2);
    let positions: Vec<_> = definition
        .occurrences()
        .unwrap()
        .into_iter()
        .map(|item| (item.offset, item.motion))
        .collect();
    assert_eq!(
        positions,
        vec![
            ([1, 0], ResolvedBodyMotion::Translation([0., -0.5, 0.])),
            ([0, 1], ResolvedBodyMotion::Translation([0.3, 0., 0.])),
            ([1, 1], ResolvedBodyMotion::Translation([0.5, -0.5, 0.])),
        ]
    );
}
