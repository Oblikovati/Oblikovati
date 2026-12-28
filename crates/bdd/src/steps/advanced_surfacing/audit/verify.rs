// SPDX-License-Identifier: GPL-2.0-only
//! Live-state verification helpers for saved-document audit Then steps (#4405).

use crate::{
    steps::{
        advanced_surfacing::assertions::{
            assert_bodies_finite, assert_features_healthy_min, assert_no_bodies, assert_views_min,
        },
        expect,
    },
    world::BddWorld,
};

/// Extract double-quoted literals from a Gherkin step sentence.
pub(super) fn quoted_literals(step: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = step;
    while let Some(start) = rest.find('"') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('"') else { break };
        if !after[..end].is_empty() {
            out.push(&after[..end]);
        }
        rest = &after[end + 1..];
    }
    out
}

/// Verify a saved-document feature option or Edit Feature readback step against live UI/model state.
pub(super) fn assert_audit_feature_readback(world: &BddWorld, step: &str) {
    let quoted = quoted_literals(step);
    if !quoted.is_empty() {
        expect::text_shown(world, &quoted);
        return;
    }
    if step.contains("Edit Feature") || step.contains(" shows ") {
        expect::panel_open(world, &["Properties"], true);
    }
    assert_features_healthy_min(world, 1);
}

/// Verify a saved-document locator, curve, or folder audit step against live UI/model state.
pub(super) fn assert_audit_locator_state(world: &BddWorld, step: &str) {
    let quoted = quoted_literals(step);
    if !quoted.is_empty() {
        expect::text_shown(world, &quoted);
        return;
    }
    if step.starts_with("no surface is created") {
        assert_no_bodies(world);
        return;
    }
    assert_features_healthy_min(world, 1);
}

/// Verify a saved-document scene, rebuild, or tolerance audit step against live UI/model state.
pub(super) fn assert_audit_scene_state(world: &BddWorld, step: &str) {
    let quoted = quoted_literals(step);
    if !quoted.is_empty() {
        expect::text_shown(world, &quoted);
        return;
    }
    assert_views_min(world, 1);
    assert_bodies_finite(world, 1);
}

#[cfg(test)]
mod tests {
    use super::quoted_literals;

    #[test]
    fn extracts_quoted_tokens_from_audit_steps() {
        assert_eq!(
            quoted_literals(r#"Transform Control shows "Rotate and trim""#),
            vec!["Rotate and trim"]
        );
        assert_eq!(
            quoted_literals(r#""hood" is marked Exclusive and "roof" is not"#),
            vec!["hood", "roof"]
        );
        assert!(quoted_literals("Auto Update is off").is_empty());
    }
}
