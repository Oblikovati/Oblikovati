// SPDX-License-Identifier: GPL-2.0-only
//! `tools/with-xvfb.sh` stops its command with the process that started it (#4406).

use std::{
    path::{Path, PathBuf},
    process::{Child, Command},
    time::{Duration, Instant},
};

const PATIENCE: Duration = Duration::from_secs(20);

fn wait_until(what: &str, mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + PATIENCE;
    while !ready() {
        assert!(
            Instant::now() < deadline,
            "expected in {PATIENCE:?}: {what}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// A command with a child in the background, as Nextest has.
fn start(pids: &Path) -> Child {
    let wrapper = Path::new(env!("CARGO_MANIFEST_DIR")).join("../with-xvfb.sh");
    let inner = format!(
        "sleep 120 & echo $! $$ > {0}.new; mv {0}.new {0}; wait",
        pids.display()
    );
    let parent = r#""$0" sh -c "$1"; true"#;
    Command::new("sh")
        .args(["-c", parent])
        .arg(wrapper)
        .arg(inner)
        .spawn()
        .unwrap()
}

fn running(pids: &Path) -> Vec<PathBuf> {
    let text = std::fs::read_to_string(pids).unwrap();
    let processes = text
        .split_whitespace()
        .map(|pid| Path::new("/proc").join(pid));
    processes.filter(|process| process.exists()).collect()
}

#[test]
fn a_killed_parent_takes_the_command_and_its_children_with_it() {
    let folder = tempfile::tempdir().unwrap();
    let pids = folder.path().join("pids");
    let mut parent = start(&pids);
    wait_until("the command runs on its display", || pids.exists());
    assert_eq!(running(&pids).len(), 2);
    parent.kill().unwrap();
    parent.wait().unwrap();
    wait_until("no process of the command", || running(&pids).is_empty());
}
