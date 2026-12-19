// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the platform role table behind `parse_a11y_tree_json` role normalization.

use crate::a11y::{ROLE_ALIASES, parse_a11y_tree_json};

fn parsed_role(raw_role: &str) -> String {
    let json = format!(r#"[{{"name":"n","role":{raw_role:?}}}]"#);
    let nodes = parse_a11y_tree_json(&json).expect("single-node a11y tree parses");
    nodes[0].role.clone()
}

#[test]
fn every_platform_role_spelling_normalizes_to_its_canonical_role() {
    for (canonical, spellings) in ROLE_ALIASES {
        for spelling in *spellings {
            assert_eq!(parsed_role(spelling), *canonical, "spelling {spelling:?}");
            let shouted = format!("  {}  ", spelling.to_ascii_uppercase());
            assert_eq!(parsed_role(&shouted), *canonical, "spelling {shouted:?}");
        }
    }
}

#[test]
fn unknown_role_passes_through_trimmed_and_lowercased() {
    assert_eq!(parsed_role(" AXSlider "), "axslider");
}

#[test]
fn drawn_text_label_names_keep_only_trimmed_static_text_in_tree_order() {
    let nodes = parse_a11y_tree_json(
        r#"[
            {"name":"Edit Dimension","role":"dialog"},
            {"name":" 76.6 ","role":"static text"},
            {"name":"OK","role":"push button"},
            {"name":"<TEXT>","role":"AXStaticText"}
        ]"#,
    )
    .expect("parse drawn text nodes");
    assert_eq!(
        crate::steps::drawing::drawn_text::label_names(&nodes),
        ["76.6", "<TEXT>"]
    );
}
