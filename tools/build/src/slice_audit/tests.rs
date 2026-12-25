// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `cargo xtask slice-audit`.

use super::*;
use crate::tree::tests::FixtureTree;

#[test]
fn detects_bare_printable_shortcuts_and_accepts_modified_or_function_keys() {
    assert!(is_bare_printable_chord("E"));
    assert!(is_bare_printable_chord("r"));
    assert!(is_bare_printable_chord("1"));
    assert!(is_bare_printable_chord("-"));
    assert!(is_bare_printable_chord("Space"));
    assert!(!is_bare_printable_chord("Shift+L"));
    assert!(!is_bare_printable_chord("Ctrl+Shift+P"));
    assert!(!is_bare_printable_chord("F2"));
    assert!(!is_bare_printable_chord("Escape"));

    for key in [
        "A",
        "Z",
        "Alpha0",
        "Alpha9",
        "Space",
        "LeftBracket",
        "Backslash",
        "RightBracket",
        "GraveAccent",
        "Keypad0",
        "Keypad9",
        "KeypadDecimal",
        "KeypadDivide",
        "KeypadMultiply",
        "KeypadSubtract",
        "KeypadAdd",
        "KeypadEqual",
    ] {
        assert!(is_printable_physical_key(key), "expected printable: {key}");
    }
    for key in [
        "KeypadEnter",
        "Enter",
        "Escape",
        "F1",
        "LeftCtrl",
        "Alpha10",
    ] {
        assert!(
            !is_printable_physical_key(key),
            "expected non-printable: {key}"
        );
    }
}

#[test]
fn audits_slices_rejects_bare_chords_and_passes_on_live_repo() {
    let tree = FixtureTree::new();
    tree.put(
        "crates/bad/src/slice.rs",
        "impl CommandSlice for Bad {\n\
         fn command_descriptor(&self) { ShortcutChord::parse(\"E\"); }\n\
         }\n\
         const M: Option<&str> = None;\n\
         struct X { default_chord: Option<&'static str> }\n\
         fn f() -> X { X { default_chord: Some(\"R\") } }\n\
         fn g() { ShortcutChord::try_new(PhysicalKey::A, false, false, false); }\n",
    );
    let err = audit_crate_sources(tree.root()).unwrap_err();
    assert!(err.contains("missing required method"), "{err}");
    assert!(err.contains("bare printable shortcut \"E\""), "{err}");
    assert!(err.contains("bare printable shortcut \"R\""), "{err}");
    assert!(err.contains("ShortcutChord::try_new(A"), "{err}");

    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    audit_crate_sources(&repo_root).unwrap();
}

/// A guard makes the arm conditional. syn 3 keeps the guard in the pattern and not in the arm.
#[test]
fn only_a_wildcard_without_a_guard_weakens_a_match() {
    for (arm, expected) in [
        ("_ => 2", true),
        ("_ if n > 1 => 2", false),
        ("n => n", false),
    ] {
        let source = format!("match n {{ 1 => 1, {arm} }}");
        let node: ExprMatch = syn::parse_str(&source).unwrap();
        assert_eq!(has_unguarded_wildcard(&node), expected, "{arm}");
    }
}
