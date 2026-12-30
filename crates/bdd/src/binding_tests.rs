// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the step index and of the reports with the real steps of all areas (#4274, #4405).

use crate::{BddArea, BddWorld, areas::write_step_binding_diagnostic, evaluate_step_bindings};

#[cucumber::when("the tee-writer probe step runs")]
fn when_tee_writer_probe_step_runs(world: &mut BddWorld) {
    world.shell.body_properties_requested = true;
    world.shell.body_properties_open = true;
    assert!(world.shell.body_properties_requested);
    assert!(world.shell.body_properties_open);
}

#[test]
fn step_binding_diagnostic_verifies_real_compiled_cucumber_bindings() {
    let tmp = tempfile::tempdir().unwrap();
    let feature_path = tmp.path().join("sample.feature");
    std::fs::write(
        &feature_path,
        concat!(
            "Feature: Step binding diagnostic\n",
            "  Scenario: Mixed bound and unbound steps\n",
            "    Given no physical-property update has been requested for the body since this document instance was opened\n",
            "    When the user chooses Properties\n",
            "    Then an intentionally nonexistent step should be reported as unbound\n",
        ),
    )
    .unwrap();
    let report_dir = tmp.path().join("reports");
    let diag = write_step_binding_diagnostic(
        BddArea::Application,
        tmp.path(),
        &feature_path,
        Some(&report_dir),
    )
    .expect("evaluate step bindings");
    assert_eq!(diag.scenario_count, 1);
    assert_eq!(diag.step_count, 3);
    assert_eq!(diag.bound_steps, 2);
    assert_eq!(diag.unbound_steps, 1);
    assert_eq!(diag.ambiguous_steps, 0);
    assert!(
        diag.unbound
            .iter()
            .any(|s| s.contains("intentionally nonexistent step"))
    );
    let json_text = std::fs::read_to_string(report_dir.join("step-bindings.json")).unwrap();
    let decoded: serde_json::Value = serde_json::from_str(&json_text).unwrap();
    assert_eq!(decoded["bound_steps"], 2);
    assert_eq!(decoded["unbound_steps"], 1);
}

#[test]
fn cucumber_tee_writers_emit_real_cucumber_json_and_junit_xml() {
    use std::sync::{Arc, Mutex};
    let tmp = tempfile::tempdir().unwrap();
    let feature_path = tmp.path().join("real_report.feature");
    std::fs::write(
        &feature_path,
        concat!(
            "Feature: Real Cucumber JSON output\n",
            "  Background:\n",
            "    Given no physical-property update has been requested for the body since this document instance was opened\n",
            "\n",
            "  Scenario: Emit real steps and hooks\n",
            "    When the tee-writer probe step runs\n",
        ),
    )
    .unwrap();
    let report_dir = tmp.path().join("reports");
    let provenance_err = Arc::new(Mutex::new(None));
    let recorded_provenance = Arc::new(Mutex::new(Vec::new()));
    let choice = crate::cucumber_runner::ScenarioChoice {
        text: Some("emit real".to_owned()),
        ..Default::default()
    };
    let stats = crate::cucumber_runner::run_cucumber_scenarios(
        &feature_path,
        &choice,
        Some(&report_dir),
        &provenance_err,
        &recorded_provenance,
    )
    .expect("run cucumber with tee writers");
    assert!(!stats.execution_has_failed);
    assert_eq!(stats.passed_steps, 2);

    let cuc_raw = std::fs::read_to_string(report_dir.join("cucumber.json")).unwrap();
    let cuc_json: serde_json::Value = serde_json::from_str(&cuc_raw).unwrap();
    let features = cuc_json.as_array().expect("cucumber.json array");
    assert_eq!(features.len(), 1);
    assert!(
        features[0]["uri"]
            .as_str()
            .unwrap()
            .ends_with("real_report.feature")
    );
    let elements = features[0]["elements"].as_array().unwrap();
    assert_eq!(elements.len(), 2);
    assert_eq!(elements[0]["type"], "background");
    assert_eq!(elements[0]["steps"][0]["keyword"], "Given ");
    assert_eq!(elements[0]["steps"][0]["line"], 3);
    assert_eq!(elements[0]["steps"][0]["result"]["status"], "passed");
    assert_eq!(elements[1]["type"], "scenario");
    assert_eq!(elements[1]["name"], "Emit real steps and hooks");
    assert_eq!(elements[1]["line"], 5);
    assert_eq!(elements[1]["steps"][0]["keyword"], "When ");
    assert_eq!(
        elements[1]["steps"][0]["name"],
        "the tee-writer probe step runs"
    );
    assert_eq!(elements[1]["steps"][0]["line"], 6);
    assert_eq!(elements[1]["steps"][0]["result"]["status"], "passed");
    let after_hooks = elements[1]["after"].as_array().expect("after hooks");
    assert!(!after_hooks.is_empty());
    assert_eq!(after_hooks[0]["result"]["status"], "passed");

    let junit_raw = std::fs::read_to_string(report_dir.join("junit.xml")).unwrap();
    assert!(junit_raw.contains("Emit real steps and hooks"));
}

/// Regression for PR #4372 review: `when_start_tool` has no panicking stub for a tool. It also
/// binds the tools that the application does not have, because it looks for the live command and
/// tells that the command is missing (#4405).
#[test]
fn surfacing_start_tool_binds_present_and_missing_curve_commands() {
    let tmp = tempfile::tempdir().unwrap();
    let ok_tools = ["New CV Curve", "New Edit Point Curve"];
    let missing_tools = ["New Sketch Curve", "Check Model", "Horizon", "Markup"];
    let ok = evaluate_step_bindings(&[write_start_feature(tmp.path(), "ok.feature", &ok_tools)])
        .unwrap();
    let missing = write_start_feature(tmp.path(), "missing.feature", &missing_tools);
    let missing = evaluate_step_bindings(&[missing]).unwrap();
    assert_eq!(
        (ok.step_count, ok.bound_steps, ok.ambiguous_steps),
        (2, 2, 0)
    );
    assert_eq!(
        (
            missing.step_count,
            missing.bound_steps,
            missing.ambiguous_steps
        ),
        (4, 4, 0)
    );
}

fn write_start_feature(dir: &std::path::Path, name: &str, tools: &[&str]) -> std::path::PathBuf {
    let path = dir.join(name);
    let steps: String = tools
        .iter()
        .map(|t| format!("    When I start {t}\n"))
        .collect();
    std::fs::write(&path, format!("Feature: start\n  Scenario: start\n{steps}")).unwrap();
    path
}
