// SPDX-License-Identifier: GPL-2.0-only
//! `tools/with-xvfb.sh` stops its command with the process that started it (#4406), and gives each run
//! its own display (#4429).

use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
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

/// Print the display, and hold it until each run had the time to choose one.
fn start_for_display() -> Child {
    let wrapper = Path::new(env!("CARGO_MANIFEST_DIR")).join("../with-xvfb.sh");
    Command::new(wrapper)
        .args(["sh", "-c", "echo $DISPLAY; sleep 3"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap()
}

fn printed(run: Child) -> String {
    let output = run.wait_with_output().unwrap();
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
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

/// All runs took display :102 when they started together, thus the tests of two worktrees shared
/// one screen.
#[test]
fn runs_that_start_together_have_different_displays() {
    let runs: Vec<Child> = (0..4).map(|_| start_for_display()).collect();
    let displays: BTreeSet<String> = runs.into_iter().map(printed).collect();
    assert_eq!(displays.len(), 4, "expected 4 displays, got {displays:?}");
}
