// SPDX-License-Identifier: GPL-2.0-only

use crate::{
    archguard::{
        bdd_reachability::visit_compiled_crate,
        step_checks::{
            GENERAL_CHECKS, MAX_GENERAL_THEN_BINDINGS, MAX_UNIMPLEMENTED_THEN_BINDINGS, StepCounts,
            check_step_ratchets, count_steps,
        },
    },
    bdd_crates::bdd_crate_dirs,
    tree::tests::FixtureTree,
};

fn counts(source: &str) -> StepCounts {
    count_steps(&syn::parse_file(source).unwrap())
}

#[test]
fn a_then_step_with_only_general_checks_is_counted_for_each_binding() {
    let source = r#"
        #[then("the ribbon is on the left")]
        #[then("the ribbon is on the right")]
        fn docked(w: &W) { assert_ribbon_populated(w); shared::assert_a11y_active(w); }
        #[then("nothing is checked")]
        fn empty(_w: &W) {}
        #[when("the user opens the ribbon")]
        fn open(w: &W) { ensure_live_part(w); }
    "#;
    let expected = StepCounts {
        bindings: 4,
        general: 3,
        unimplemented: 0,
        action_names: 0,
    };
    assert_eq!(counts(source), expected);
}

#[test]
fn let_binding_of_general_check_is_still_counted_as_general() {
    let source = r#"
        #[then("the document is active")]
        fn x(w: &W) { let _ = verify::active_doc(w); }
        #[then("the camera is valid")]
        fn y(w: &W) { let _d = verify::camera_distance_valid(w); }
    "#;
    let expected = StepCounts {
        bindings: 2,
        general: 2,
        unimplemented: 0,
        action_names: 0,
    };
    assert_eq!(counts(source), expected);
}

#[test]
fn one_specific_check_makes_a_then_step_specific() {
    let source = r#"
        #[then("Apply is disabled")]
        fn apply(w: &W) { assert_a11y_active(w); expect::widget_enabled(w, &["Apply"], false); }
        #[then("two lines remain")]
        fn lines(w: &W) { let n = lines_of(w); assert_eq!(n, 2); }
    "#;
    assert_eq!(counts(source).general, 0);
}

#[test]
fn a_step_that_is_not_implemented_has_its_own_count() {
    let source = r#"
        #[then("the compass disappears")]
        fn compass(_w: &W) { expect::not_implemented("the compass disappears"); }
    "#;
    let expected = StepCounts {
        bindings: 1,
        general: 0,
        unimplemented: 1,
        action_names: 0,
    };
    assert_eq!(counts(source), expected);
}

#[test]
fn more_steps_without_a_check_than_the_limit_are_refused() {
    let violations = violations_of(MAX_GENERAL_THEN_BINDINGS, "click_ui(w)");
    assert!(violations.is_empty(), "{violations:?}");
    let violations = violations_of(MAX_GENERAL_THEN_BINDINGS + 1, "click_ui(w)");
    assert!(
        violations[0].contains("only general checks"),
        "{violations:?}"
    );
    let violations = violations_of(MAX_UNIMPLEMENTED_THEN_BINDINGS + 1, "not_implemented(w)");
    assert!(violations[0].contains("have no check"), "{violations:?}");
}

fn violations_of(steps: usize, body: &str) -> Vec<String> {
    let tree = FixtureTree::new();
    tree.put(
        "crates/bdd/Cargo.toml",
        "[package]\nname = \"oblikovati-bdd\"\n",
    );
    let step = |i| format!("#[then(\"{i}\")] fn s{i}(w: &W) {{ {body}; }}\n");
    tree.put(
        "crates/bdd/src/lib.rs",
        &(0..steps).map(step).collect::<String>(),
    );
    let mut violations = Vec::new();
    check_step_ratchets(tree.root(), 0, &mut violations).unwrap();
    violations
}

#[test]
fn a_control_with_the_name_of_an_action_is_counted() {
    let source = r#"
        #[when("the user drags the tab")]
        fn drag(w: &W) { ops::click_control(w, "drags"); }
        #[when("the user clicks the icon")]
        fn icon(w: &W) { ops::right_click_control(w, "right-clicks"); }
        #[when("the user opens the menu")]
        fn menu(w: &W) { click_control(w, "Drag Handle"); press(w, "drags"); }
    "#;
    assert_eq!(counts(source).action_names, 2);
}

/// Two copies of `assert_model_healthy` examined different values (#4406).
#[test]
fn each_general_assertion_of_the_live_suite_has_one_definition() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut names = Vec::new();
    for folder in bdd_crate_dirs(&root) {
        visit_compiled_crate(&folder, &mut |file| {
            names.extend(file.items.iter().filter_map(|item| match item {
                syn::Item::Fn(function) => Some(function.sig.ident.to_string()),
                _ => None,
            }));
        })
        .unwrap();
    }
    assert!(!names.is_empty(), "{root:?}: expected functions");
    for check in GENERAL_CHECKS.iter().filter(|it| it.starts_with("assert_")) {
        let count = names.iter().filter(|name| name == check).count();
        assert!(count <= 1, "{check}: expected one definition, got {count}");
    }
}
