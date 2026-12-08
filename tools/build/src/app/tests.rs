// SPDX-License-Identifier: GPL-2.0-only
//! Hermetic unit tests for `cargo xtask app`.

use super::*;
use crate::{process::tests::FakeRunner, tree::tests::FixtureTree};
use std::cell::RefCell;

struct RecordingRunner {
    calls: RefCell<Vec<Vec<String>>>,
    envs: RefCell<Vec<Vec<(String, String)>>>,
}

impl Runner for RecordingRunner {
    fn output(&self, _root: &Path, program: &str, arguments: &[&str]) -> BuildResult<String> {
        let mut call = vec![program.to_owned()];
        call.extend(arguments.iter().map(|s| (*s).to_owned()));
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
        self.envs.borrow_mut().push(
            environment
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
        );
        self.output(root, program, arguments)
    }
}

#[test]
fn parses_app_flags_mcp_bridge_open_paths_and_passthrough_args() {
    let opts = parse_args(&[
        "--headless-display",
        "--software-vulkan",
        "--mcp-bridge",
        "--mcp-addr",
        "127.0.0.1:17989",
        "--addins-dir",
        "/tmp/addins",
        "--open",
        "part.opd",
        "--",
        "--frames",
        "5",
    ])
    .unwrap();
    assert!(opts.headless_display && opts.software_vulkan && opts.mcp_bridge);
    assert_eq!(opts.mcp_addr.as_deref(), Some("127.0.0.1:17989"));
    assert_eq!(opts.addins_dir.as_deref(), Some("/tmp/addins"));
    assert_eq!(opts.open_paths, ["part.opd"]);
    assert_eq!(opts.extra_args, ["--frames", "5"]);
    assert_eq!(
        build_binary_args(&opts),
        ["--frames", "5", "--", "part.opd"]
    );

    assert!(parse_args(&["--open"]).is_err());
    assert!(parse_args(&["--unknown"]).is_err());
}

#[test]
fn builds_oblikovati_and_launches_with_headless_display_and_mcp_bridge_env() {
    let tree = FixtureTree::new();
    tree.put("target/debug/addins/liboblikovati_mcp_bridge.so", "");
    let runner = RecordingRunner {
        calls: RefCell::new(Vec::new()),
        envs: RefCell::new(Vec::new()),
    };
    let opts = parse_args(&[
        "--headless-display",
        "--mcp-bridge",
        "--open",
        "sample.opd",
        "--",
        "--frames",
        "1",
    ])
    .unwrap();
    let broker = BrokerPlan {
        renderer_mode: "hardware".into(),
        display_mode: "managed-xvfb".into(),
        slots: 1,
        use_xvfb_wrapper: true,
        nextest_profile: None,
        env: vec![("XMODIFIERS".into(), "@im=none".into())],
    };
    launch_with_plan(tree.root(), &runner, &opts, &broker).unwrap();

    let calls = runner.calls.borrow();
    assert_eq!(calls.len(), 2);
    assert!(
        calls[0].contains(&"oblikovati-head".into()) && calls[0].contains(&"oblikovati".into())
    );
    assert!(calls[1][0].ends_with("tools/with-xvfb.sh"));
    assert_eq!(&calls[1][1..4], &["--window-manager", "--slots", "1"]);
    assert!(calls[1].ends_with(&[
        "--frames".into(),
        "1".into(),
        "--".into(),
        "sample.opd".into()
    ]));

    let envs = runner.envs.borrow();
    let launch_env = &envs[0];
    assert!(launch_env.contains(&("XMODIFIERS".into(), "@im=none".into())));
    assert!(
        launch_env
            .iter()
            .any(|(k, v)| k == "OBK_MCP_ADDR" && v.starts_with("127.0.0.1:"))
    );
    assert!(launch_env.iter().any(|(k, v)| {
        k == "OBK_ADDINS_DIR"
            && Path::new(v).ends_with(Path::new("target").join("debug").join("addins"))
    }));
    assert!(run(tree.root(), &FakeRunner::default(), &["--bad"]).is_err());
}

#[test]
fn mcp_bridge_resolves_fallback_addins_and_fails_closed_when_missing() {
    let ws = FixtureTree::new();
    let main_repo = ws.root().join("oblikovati-rust");
    let wt_target = ws.root().join("wt-target");
    let sibling_build = ws.root().join("Oblikovati.AddIns.MCPBridge/build");
    std::fs::create_dir_all(&main_repo).unwrap();
    std::fs::create_dir_all(&wt_target).unwrap();

    let no_env = |_: &str| None;
    let err = addins::resolve_mcp_addins_dir(&wt_target, &main_repo, None, &no_env).unwrap_err();
    assert!(err.contains("no add-in shared library"));
    assert!(err.contains(&wt_target.join("debug/addins").display().to_string()));
    assert!(err.contains(&main_repo.join("target/debug/addins").display().to_string()));
    assert!(err.contains(&sibling_build.display().to_string()));

    std::fs::create_dir_all(&sibling_build).unwrap();
    std::fs::write(sibling_build.join("libmcp_bridge.so"), b"").unwrap();
    assert_eq!(
        addins::resolve_mcp_addins_dir(&wt_target, &main_repo, None, &no_env).unwrap(),
        sibling_build
    );

    let main_addins = main_repo.join("target/debug/addins");
    std::fs::create_dir_all(&main_addins).unwrap();
    std::fs::write(main_addins.join("mcp.dylib"), b"").unwrap();
    assert_eq!(
        addins::resolve_mcp_addins_dir(&wt_target, &main_repo, None, &no_env).unwrap(),
        main_addins
    );

    let env_dir = ws.root().join("env-addins");
    std::fs::create_dir_all(&env_dir).unwrap();
    std::fs::write(env_dir.join("mcp.dll"), b"").unwrap();
    let with_env = |k: &str| (k == "OBK_ADDINS_DIR").then(|| env_dir.display().to_string());
    assert_eq!(
        addins::resolve_mcp_addins_dir(&wt_target, &main_repo, None, &with_env).unwrap(),
        env_dir
    );

    let empty_explicit = ws.root().join("empty-explicit");
    std::fs::create_dir_all(&empty_explicit).unwrap();
    assert!(
        addins::resolve_mcp_addins_dir(
            &wt_target,
            &main_repo,
            Some(&empty_explicit.display().to_string()),
            &with_env,
        )
        .is_err()
    );

    let runner = RecordingRunner {
        calls: RefCell::new(Vec::new()),
        envs: RefCell::new(Vec::new()),
    };
    let opts = parse_args(&[
        "--mcp-bridge",
        "--addins-dir",
        &empty_explicit.display().to_string(),
    ])
    .unwrap();
    let broker = BrokerPlan {
        renderer_mode: "hardware".into(),
        display_mode: "native-desktop".into(),
        slots: 1,
        use_xvfb_wrapper: false,
        nextest_profile: None,
        env: Vec::new(),
    };
    let launch_err = launch_with_plan(ws.root(), &runner, &opts, &broker).unwrap_err();
    assert!(launch_err.contains("no add-in shared library"));
    assert!(runner.calls.borrow().is_empty());
}
