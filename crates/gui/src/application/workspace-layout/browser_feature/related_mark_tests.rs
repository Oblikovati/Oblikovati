// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn a_row_is_an_input_or_a_dependent_of_the_selection() {
    let browser = GuiModelBrowser {
        related_features: crate::GuiRelatedFeatures {
            inputs: vec![FeatureId(1)],
            dependents: vec![FeatureId(3)],
        },
        ..Default::default()
    };
    let read = [1, 2, 3].map(|id| relation_of(&browser, FeatureId(id)));
    assert_eq!(read, [Some(INPUT), None, Some(DEPENDENT)]);
}
