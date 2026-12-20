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

#[test]
fn has_stacked_labels_detects_vertically_aligned_pairs_only() {
    use crate::steps::drawing::drawn_text::has_stacked_labels;
    let stacked = parse_a11y_tree_json(
        r#"[
            {"name":"+0.05","role":"static text","bounds":[200,100,32,12]},
            {"name":"-0.02","role":"AXStaticText","bounds":[202,114,32,12]}
        ]"#,
    )
    .expect("parse stacked nodes");
    assert!(has_stacked_labels(
        &stacked,
        |s| s == "+0.05",
        |s| s == "-0.02"
    ));
    assert!(!has_stacked_labels(
        &stacked,
        |s| s == "-0.02",
        |s| s == "+0.05"
    ));
    let misaligned = parse_a11y_tree_json(
        r#"[
            {"name":"H7","role":"static text","bounds":[100,100,20,12]},
            {"name":"h7","role":"static text","bounds":[120,114,20,12]}
        ]"#,
    )
    .expect("parse misaligned nodes");
    assert!(!has_stacked_labels(
        &misaligned,
        |s| s == "H7",
        |s| s == "h7"
    ));
}

#[test]
fn macos_a11y_probes_read_static_text_value_attribute() {
    let objc = crate::a11y_macos::MACOS_NATIVE_AX_OBJC_SOURCE;
    assert!(objc.contains("kAXValueAttribute") && objc.contains("AXStaticText"));
    let jxa = crate::a11y::MACOS_A11Y_PROBE_SCRIPT;
    assert!(jxa.contains("el.value()") && jxa.contains("AXStaticText"));
}

#[test]
fn macos_a11y_probes_report_checked_state_for_toggles() {
    let objc = crate::a11y_macos::MACOS_NATIVE_AX_OBJC_SOURCE;
    assert!(
        objc.contains("copy_ax_checked")
            && objc.contains("@\"checked\"")
            && objc.contains("AXCheckBox")
            && objc.contains("AXRadioButton")
    );
    let jxa = crate::a11y::MACOS_A11Y_PROBE_SCRIPT;
    assert!(jxa.contains("checked: checked"));
}
