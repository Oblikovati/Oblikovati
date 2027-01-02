// SPDX-License-Identifier: GPL-2.0-only
use super::super::source::NativeScenarioSource;
use super::*;
use crate::tree::tests::FixtureTree;

const STEPS: &str = r##"
#[then("the patch has four edges")]
fn edges(w: &W) { expect::not_implemented("the patch has four edges"); }
#[then(expr = "the list shows {string}")]
fn list(w: &W) { expect::not_implemented("the list"); }
#[then(regex = r"^the angle is \d+ deg$")]
fn angle(w: &W) { expect::not_implemented("the angle"); }
#[then("nobody uses this")]
fn unused(w: &W) { expect::not_implemented("nobody uses this"); }
#[then("the line is blue")]
fn blue(w: &W) { assert_eq!(color(w), BLUE); }
"##;

const PATCH: &str = "Feature: patch
  Scenario: edges
    When the user makes a patch
    Then the line is blue
    And the patch has four edges
  Scenario Outline: angle
    Then the angle is <angle> deg
    Examples:
      | angle |
      | 30    |
      | wide  |
  Scenario: color
    When the patch has four edges
    Then the line is blue
";

const LINE: &str = "Feature: line
  Background:
    Then the list shows \"Line 1\"
  Scenario: draw
    When the user draws a line
  Rule: colors
    Scenario: color
      Then the line is blue
";

fn fixture() -> FixtureTree {
    let tree = FixtureTree::new();
    tree.put("bdd/Cargo.toml", "[package]\nname = \"bdd\"\n");
    tree.put("bdd/src/lib.rs", STEPS);
    tree.put(
        "source/features/advanced-surfacing/patch/patch.feature",
        PATCH,
    );
    tree.put("source/features/sketch/line/line.feature", LINE);
    tree.put(
        "source/features/sketch/bad/bad.feature",
        "Scenario: not a feature\n  Then the line is blue\n",
    );
    tree
}

fn report(tree: &FixtureTree) -> CheckReport {
    let unchecked = UncheckedSteps::read(&[tree.root().join("bdd")]).unwrap();
    let root = tree.root().join("source");
    check_report(&root, &mut NativeScenarioSource, &unchecked).unwrap()
}

fn counts(area: &AreaChecks) -> [usize; 4] {
    [
        area.scenarios,
        area.scenarios_without_a_check,
        area.scenarios_with_a_source_error,
        area.then_bindings_without_a_check,
    ]
}

/// The reports did not show that Advanced Surfacing had almost no checks.
#[test]
fn each_area_tells_its_scenarios_and_bindings_without_a_check() {
    let report = report(&fixture());
    assert_eq!(counts(&report.areas["advanced-surfacing"]), [3, 2, 0, 2]);
    assert_eq!(counts(&report.areas["sketch"]), [3, 2, 1, 1]);
    assert_eq!(report.then_bindings_without_a_check, 4);
    let unused = report.then_bindings_without_a_check_and_without_a_scenario;
    assert_eq!(unused, 1);
}

#[test]
fn a_pattern_that_the_report_cannot_read_is_refused() {
    for (binding, expected) in [
        ("expr = \"the {color} line\"", "expected string, word, int"),
        (
            "expr = \"the line(s)\"",
            "expected only text and parameters",
        ),
        ("regex = \"(\"", "expected a valid regex"),
    ] {
        let tree = fixture();
        let body = "fn a(w: &W) { expect::not_implemented(\"a\"); }";
        tree.put("bdd/src/lib.rs", &format!("#[then({binding})]\n{body}\n"));
        let error = UncheckedSteps::read(&[tree.root().join("bdd")]).unwrap_err();
        assert!(error.contains(expected), "{binding}: {error}");
    }
}

#[test]
fn a_source_without_features_is_refused() {
    let tree = FixtureTree::new();
    tree.put("features/README.md", "No scenarios");
    let unchecked = UncheckedSteps::default();
    let error = check_report(tree.root(), &mut NativeScenarioSource, &unchecked).unwrap_err();
    assert!(error.contains("expected features/<area>"), "{error}");
}
