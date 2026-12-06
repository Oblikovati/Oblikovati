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
    assert!(run(tree.root(), &FakeRunner::default(), &["--bad"]).is_err());
}
