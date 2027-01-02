// SPDX-License-Identifier: GPL-2.0-only
//! Hermetic unit tests for the `cargo xtask bdd` command family.

use super::{
    args::{BddArea, Compositor, parse_capture, parse_run, parse_steps, parse_sync},
    run,
    runner::{
        allocate_fresh_report_dir, resolve_bdd_package, run_capture_with_plan,
        run_native_with_plan, step_report,
    },
};
use crate::{
    display_broker::BrokerPlan,
    process::{BuildResult, Runner},
    tree::tests::FixtureTree,
};
use std::{cell::RefCell, path::Path};

struct BddRecorder {
    /// The native test writes its report only when a scenario runs.
    scenarios_run: bool,
    calls: RefCell<Vec<Vec<String>>>,
    envs: RefCell<Vec<Vec<(String, String)>>>,
}

impl BddRecorder {
    fn new() -> Self {
        Self {
            scenarios_run: true,
            calls: RefCell::new(Vec::new()),
            envs: RefCell::new(Vec::new()),
        }
    }
}

impl Runner for BddRecorder {
    fn output(&self, _root: &Path, program: &str, arguments: &[&str]) -> BuildResult<String> {
        let mut call = vec![program.to_owned()];
        call.extend(arguments.iter().map(|s| (*s).to_owned()));
        if arguments == ["nextest", "--version"] {
            return Ok("cargo-nextest 0.9.100\n".into());
        }
        self.calls.borrow_mut().push(call);
        Ok(String::new())
    }

    fn output_env(
        &self,
        root: &Path,
        program: &str,
        arguments: &[&str],
        environment: &[(&str, &str)],
    ) -> BuildResult<String> {
        let reports = environment.iter().find(|(k, _)| *k == "OBK_BDD_REPORTS");
        if let Some((_, reports)) = reports.filter(|_| self.scenarios_run) {
            std::fs::write(Path::new(reports).join("cucumber.json"), "[]").unwrap();
            let steps = r#"{"unbound": ["When I press OK"], "ambiguous": []}"#;
            std::fs::write(Path::new(reports).join("step-bindings.json"), steps).unwrap();
        }
        self.envs.borrow_mut().push(
            environment
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
        );
        self.output(root, program, arguments)
    }
}

/// A machine that sets no variable for the live tests.
fn no_variable(_: &str) -> Option<String> {
    None
}

fn is_build(call: &[String]) -> bool {
    call[1..] == ["build", "--locked", "-p", "oblikovati-head", "--bins"].map(str::to_owned)
}

fn managed_broker(renderer: &str) -> BrokerPlan {
    BrokerPlan {
        renderer_mode: renderer.into(),
        display_mode: "managed-xvfb".into(),
        slots: 1,
        use_xvfb_wrapper: true,
        nextest_profile: None,
        env: vec![("XMODIFIERS".into(), "@im=none".into())],
    }
}

#[test]
fn parses_bdd_args_and_rejects_invalid_areas_and_compositors() {
    for raw in [
        "application",
        "assembly",
        "drawing",
        "sketch",
        "sketch3d",
        "solid-model",
    ] {
        assert_eq!(BddArea::parse(raw).unwrap().as_str(), raw);
    }
    let steps = parse_steps(&["--area", "sketch", "--feature", "pattern-rectangular"]).unwrap();
    assert_eq!(steps.area, BddArea::Sketch);
    assert_eq!(steps.feature.as_deref(), Some("pattern-rectangular"));

    let run_opts = parse_run(&[
        "--area",
        "solid-model",
        "--feature",
        "extrude",
        "--scenario",
        "blind",
        "--diagnostic",
        "--compositor",
        "wayland-weston",
        "--taskbar",
        "--software-vulkan",
    ])
    .unwrap();
    assert_eq!(run_opts.area(), Some(BddArea::SolidModel));
    assert!(!run_opts.uses_queue());
    assert_eq!(run_opts.compositor, Compositor::WaylandWeston);
    assert!(run_opts.diagnostic && run_opts.taskbar && run_opts.software_vulkan);

    let cap = parse_capture(&["--scenario-id", "scenario:abc", "--output", "receipts/r1"]).unwrap();
    assert_eq!(cap.scenario_id, "scenario:abc");
    assert_eq!(cap.output, "receipts/r1");

    let sync = parse_sync(&["/mnt/live/MCAD-Scenarios", "--update"]).unwrap();
    assert_eq!(sync.live_dir, "/mnt/live/MCAD-Scenarios");
    assert!(sync.update);

    assert!(parse_steps(&["--area", "bogus"]).is_err());
    assert!(parse_run(&["--area", "application", "--compositor", "bogus"]).is_err());
    assert!(parse_capture(&["--output", "out"]).is_err());
    assert!(parse_sync(&[]).is_err());
}

#[test]
fn dispatches_ledger_progress_sync_and_step_diagnostic_commands() {
    let tree = FixtureTree::new();
    let rec = BddRecorder::new();
    for action in ["queue", "backlog", "report", "check"] {
        run(tree.root(), &rec, &[action]).unwrap();
    }
    run(tree.root(), &rec, &["progress"]).unwrap();
    run(tree.root(), &rec, &["progress", "/live/scenarios"]).unwrap();
    run(tree.root(), &rec, &["sync", "/live/scenarios", "--update"]).unwrap();
    run(
        tree.root(),
        &rec,
        &[
            "steps",
            "--area",
            "sketch",
            "--feature",
            "pattern-rectangular",
        ],
    )
    .unwrap();
    let calls = rec.calls.borrow();
    assert!(
        calls
            .iter()
            .any(|c| c.contains(&"tools/bdd/behavior_cli.py".into()) && c.contains(&"queue".into()))
    );
    assert!(calls.iter().any(|c| {
        c.contains(&"tools/bdd/behavior_cli.py".into()) && c.contains(&"backlog".into())
    }));
    assert!(
        calls
            .iter()
            .any(|c| c.contains(&"tools/bdd/feature_progress.py".into()))
    );
    assert!(calls.iter().any(|c| {
        c.contains(&"tools/bdd/inventory.py".into()) && c.contains(&"--update".into())
    }));
    assert!(calls.iter().any(|c| {
        c.contains(&"sketch_step_binding_diagnostic".into()) && c.contains(&"--lib".into())
    }));
    let envs = rec.envs.borrow();
    let sketch_env = envs.last().unwrap();
    assert!(!sketch_env.iter().any(|(k, _)| k == "OBK_BDD_AREA"));
    assert!(run(tree.root(), &rec, &["unknown"]).is_err());
}

#[test]
fn allocates_distinct_report_dirs_switches_to_oblikovati_bdd_and_drives_compositors() {
    let tree = FixtureTree::new();
    let d1 = allocate_fresh_report_dir(tree.root(), "application", Some("frame")).unwrap();
    let d2 = allocate_fresh_report_dir(tree.root(), "application", Some("frame")).unwrap();
    assert_ne!(d1, d2);
    assert!(d1.is_dir() && d2.is_dir());

    assert_eq!(resolve_bdd_package(tree.root()), "oblikovati-head");
    tree.put(
        "crates/bdd/Cargo.toml",
        "[package]\nname = \"oblikovati-bdd\"\n",
    );
    assert_eq!(resolve_bdd_package(tree.root()), "oblikovati-bdd");

    tree.put("tools/bdd/compositor/labwc_run.sh", "#!/bin/sh\n");
    tree.put("tools/bdd/compositor/frame_run.sh", "#!/bin/sh\n");

    let rec = BddRecorder::new();
    let broker = managed_broker("hardware");
    for (comp, area) in [
        ("x11", "application"),
        ("wayland-weston", "assembly"),
        ("wayland-labwc", "sketch"),
        ("atspi", "sketch3d"),
    ] {
        let opts = parse_run(&[
            "--area",
            area,
            "--feature",
            "main-window-frame",
            "--scenario",
            "Close",
            "--diagnostic",
            "--compositor",
            comp,
        ])
        .unwrap();
        run_native_with_plan((tree.root(), &rec), &opts, &broker, &no_variable).unwrap();
    }

    let cap_opts = parse_capture(&[
        "--scenario-id",
        "scenario:123",
        "--output",
        "architecture/rust-port/receipts/demo",
    ])
    .unwrap();
    run_capture_with_plan(tree.root(), &rec, &cap_opts, &broker).unwrap();

    let calls = rec.calls.borrow();
    let calls: Vec<_> = calls.iter().filter(|call| !is_build(call)).collect();
    assert!(calls[0][0].ends_with("tools/with-xvfb.sh"));
    assert!(calls[1].iter().any(|a| a.contains("weston-debug")));
    assert!(calls[2].iter().any(|a| a.ends_with("labwc_run.sh")));
    assert!(calls[3].iter().any(|a| a.ends_with("frame_run.sh")));
    for (idx, expected_test) in [
        (0, "application_scenarios_use_the_native_window"),
        (1, "assembly_scenarios_"),
        (2, "sketch_scenarios_use_the_native_window"),
        (3, "sketch3d_scenarios_"),
    ] {
        assert!(calls[idx].windows(2).any(|w| w == ["-p", "oblikovati-bdd"]));
        assert!(calls[idx].windows(2).any(|w| w == ["--test", "bdd_suite"]));
        assert!(calls[idx].contains(&expected_test.into()));
        assert!(calls[idx].contains(&"--test-threads=1".into()));
    }
    assert!(calls[4].contains(&"tools/bdd/live_capture_check.py".into()));
    assert!(calls[4].contains(&"Vulkan Hardware GPU under Xvfb".into()));

    // The build of the application has no variable.
    let envs = rec.envs.borrow();
    let envs: Vec<_> = envs.iter().filter(|env| !env.is_empty()).collect();
    assert!(
        envs[0]
            .iter()
            .any(|(k, v)| k == "OBK_BDD_DIAGNOSTIC" && v == "1")
    );
    assert!(
        envs[0]
            .iter()
            .any(|(k, v)| k == "OBK_BDD_AREA" && v == "application")
    );
    assert!(
        envs[1]
            .iter()
            .any(|(k, v)| k == "OBK_BDD_AREA" && v == "assembly")
    );
    assert!(!envs[2].iter().any(|(k, _)| k == "OBK_BDD_AREA"));
    assert!(
        envs[3]
            .iter()
            .any(|(k, v)| k == "OBK_BDD_AREA" && v == "sketch3d")
    );
    assert!(envs[0].iter().any(|(k, _)| k == "OBK_BDD_REPORTS"));
}

#[test]
fn one_live_test_runs_by_its_name_on_a_private_display() {
    let tree = FixtureTree::new();
    tree.put(
        "crates/bdd/Cargo.toml",
        "[package]\nname = \"oblikovati-bdd\"\n",
    );
    let rec = BddRecorder::new();
    let opts = parse_run(&["--test", "live_new_part", "--desktop"]).unwrap();
    run_native_with_plan(
        (tree.root(), &rec),
        &opts,
        &managed_broker("hardware"),
        &no_variable,
    )
    .unwrap();
    let calls = rec.calls.borrow();
    let run = calls.last().unwrap();
    assert!(run[0].ends_with("tools/with-xvfb.sh"), "{run:?}");
    assert!(run.windows(2).any(|w| w == ["nextest", "run"]), "{run:?}");
    assert_eq!(run.last().unwrap(), "live_new_part");
    let envs = rec.envs.borrow();
    let env = envs.last().unwrap();
    assert!(env.contains(&("OBK_BDD_USE_DESKTOP".into(), "1".into())));
    assert!(!env.iter().any(|(key, _)| key == "OBK_BDD_AREA"));
}

#[test]
fn a_run_without_a_scenario_is_not_a_pass() {
    let tree = FixtureTree::new();
    let mut recorder = BddRecorder::new();
    recorder.scenarios_run = false;
    let options = parse_run(&["--area", "drawing", "--feature", "crop-veiw"]).unwrap();
    let broker = managed_broker("lavapipe");
    let refusal = run_native_with_plan((tree.root(), &recorder), &options, &broker, &no_variable)
        .unwrap_err();
    assert!(refusal.contains("crop-veiw"), "{refusal}");
}

#[test]
fn a_test_name_and_an_area_exclude_each_other() {
    let both = parse_run(&["--test", "live_new_part", "--area", "sketch"]).unwrap_err();
    assert!(both.contains("live_new_part"), "{both}");
    let none = parse_run(&["--software-vulkan"]).unwrap_err();
    assert!(none.contains("--test <name>"), "{none}");
}

#[test]
fn write_stdout_to_ignores_broken_pipe_and_reports_other_errors() {
    struct FailWriter(std::io::ErrorKind);
    impl std::io::Write for FailWriter {
        fn write(&mut self, _buf: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::new(self.0, "simulated"))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    let mut ok_buf = Vec::new();
    super::ledger::write_stdout_to(&mut ok_buf, "hello\n").unwrap();
    assert_eq!(ok_buf, b"hello\n");

    super::ledger::write_stdout_to(&mut FailWriter(std::io::ErrorKind::BrokenPipe), "hello")
        .unwrap();
    let err = super::ledger::write_stdout_to(
        &mut FailWriter(std::io::ErrorKind::PermissionDenied),
        "hello",
    )
    .unwrap_err();
    assert!(err.contains("stdout write"));
}

#[test]
fn the_step_report_lists_each_step_without_a_binding() {
    let tree = FixtureTree::new();
    let path = tree.root().join("step-bindings.json");
    tree.put(
        "step-bindings.json",
        r#"{"unbound": ["Then it is blue", "When I press OK"], "ambiguous": []}"#,
    );
    let text = step_report(&path).unwrap();
    let wanted = "2 unbound step(s)\n  Then it is blue\n  When I press OK\n0 ambiguous step(s)\n";
    assert_eq!(text, wanted);
    tree.put("step-bindings.json", r#"{"unbound": []}"#);
    assert!(step_report(&path).unwrap_err().contains("ambiguous"));
}

#[test]
fn compositor_run_names_the_missing_harness_script() {
    // The pre-#4375 fallback paths under crates/head/tests were deleted; only
    // tools/bdd/compositor hosts the harness scripts now.
    let tree = FixtureTree::new();
    tree.put(
        "crates/bdd/Cargo.toml",
        "[package]\nname = \"oblikovati-bdd\"\n",
    );
    let rec = BddRecorder::new();
    let opts = parse_run(&["--area", "application", "--compositor", "wayland-labwc"]).unwrap();
    let err = run_native_with_plan(
        (tree.root(), &rec),
        &opts,
        &managed_broker("hardware"),
        &no_variable,
    )
    .expect_err("a missing labwc_run.sh must fail");
    assert!(err.contains("tools/bdd/compositor/labwc_run.sh"), "{err}");
    assert!(rec.calls.borrow().iter().all(|call| is_build(call)));
}

/// The time limit of a live test is 240 s, and a new machine needs more for the application
/// (PR #4444).
#[test]
fn the_application_is_ready_before_the_time_of_a_live_test_starts() {
    let tree = FixtureTree::new();
    tree.put(
        "crates/bdd/Cargo.toml",
        "[package]\nname = \"oblikovati-bdd\"\n",
    );
    tree.put("tools/bdd/compositor/labwc_run.sh", "#!/bin/sh\n");
    tree.put("tools/bdd/compositor/frame_run.sh", "#!/bin/sh\n");
    for compositor in ["x11", "wayland-weston", "wayland-labwc", "atspi"] {
        let rec = BddRecorder::new();
        let opts = parse_run(&["--test", "live_click", "--compositor", compositor]).unwrap();
        let broker = managed_broker("lavapipe");
        run_native_with_plan((tree.root(), &rec), &opts, &broker, &no_variable).unwrap();
        let calls = rec.calls.borrow();
        assert_eq!(calls.len(), 2, "{compositor}: {calls:?}");
        assert!(
            is_build(&calls[0]) && !is_build(&calls[1]),
            "{compositor}: {calls:?}"
        );
        let envs = rec.envs.borrow();
        let given = envs[1].iter().find(|(name, _)| name == "OBK_BDD_BIN");
        let binary = Path::new(&given.expect("the path of the application").1);
        assert_eq!(binary.file_stem().unwrap(), "oblikovati", "{compositor}");
        assert!(binary.parent().unwrap().ends_with("debug"), "{binary:?}");
    }
}

#[test]
fn an_application_of_the_caller_is_not_built_again() {
    let tree = FixtureTree::new();
    let opts = parse_run(&["--test", "live_click"]).unwrap();
    for given in ["OBK_BDD_BIN", "OBK_BDD_DESKTOP_BINARY"] {
        let rec = BddRecorder::new();
        let environment = |name: &str| (name == given).then(|| "/my/oblikovati".to_owned());
        let broker = managed_broker("lavapipe");
        run_native_with_plan((tree.root(), &rec), &opts, &broker, &environment).unwrap();
        assert_eq!(rec.calls.borrow().len(), 1, "{given}");
        let envs = rec.envs.borrow();
        assert!(
            !envs[0].iter().any(|(name, _)| name == "OBK_BDD_BIN"),
            "{envs:?}"
        );
    }
}
