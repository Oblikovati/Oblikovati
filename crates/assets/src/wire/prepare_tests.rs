// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[test]
fn slug_retains_go_rune_and_separator_rules() {
    for (name, expected) in [
        ("Brushed Aluminum", "brushed-aluminum"),
        (" A  B ", "a--b"),
        ("金", "asset"),
        ("İK", "ik"),
    ] {
        assert_eq!(asset_slug(name), expected);
    }
}
#[test]
fn unknown_command_is_refused() {
    let empty = Default::default();
    let physical = ScopedAssets {
        document: &empty,
        project: &empty,
        builtin: &empty,
    };
    let empty = Default::default();
    let visual = ScopedAssets {
        document: &empty,
        project: &empty,
        builtin: &empty,
    };
    assert!(
        command(&physical, &visual, "unknown", b"{}")
            .err()
            .unwrap()
            .to_string()
            .contains("unknown")
    );
}
