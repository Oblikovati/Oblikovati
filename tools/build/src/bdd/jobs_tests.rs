// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the parallel run with fake processes.

use super::{JobCommand, JobLauncher, QueueContext, run_queue};
use crate::{
    bdd::args::parse_run,
    display_broker::BrokerPlan,
    process::{BuildResult, Runner},
    tree::tests::FixtureTree,
};
use serde_json::json;
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    sync::Mutex,
};

/// Answers each build at once, with the messages of Cargo for the test program.
#[derive(Default)]
struct FakeBuild(RefCell<Vec<String>>);

impl Runner for FakeBuild {
    fn output(&self, _: &Path, program: &str, arguments: &[&str]) -> BuildResult<String> {
        self.0
            .borrow_mut()
            .push(format!("{program} {}", arguments.join(" ")));
        let message = json!({"target": {"name": "bdd_suite"}, "executable": "/t/bdd_suite-1"});
        Ok(format!("{{}}\n{message}\n"))
    }

    fn output_env(
        &self,
        root: &Path,
        program: &str,
        arguments: &[&str],
        _: &[(&str, &str)],
    ) -> BuildResult<String> {
        self.output(root, program, arguments)
    }
}

/// Plans one scenario for each job, and gives a result for the jobs up to `finished`.
struct FakeJobs {
    planned: usize,
    finished: usize,
    launched: Mutex<Vec<JobCommand>>,
}

impl FakeJobs {
    fn new(planned: usize, finished: usize) -> Self {
        let launched = Mutex::default();
        Self {
            planned,
            finished,
            launched,
        }
    }
}

const FEATURE: &str = "features/sketch/fillet/scenario.feature";

fn put(path: PathBuf, value: &serde_json::Value) {
    std::fs::write(path, value.to_string()).unwrap();
}

impl JobLauncher for FakeJobs {
    fn launch(&self, job: &JobCommand) -> BuildResult<()> {
        let entry = |line: usize| json!({"feature": FEATURE, "line": line, "name": "Round"});
        let plan: Vec<_> = (1..=self.planned).map(entry).collect();
        let queue = value_of(job, "OBK_BDD_QUEUE").unwrap();
        put(Path::new(&queue).join("plan.json"), &json!(plan));
        let name = job.reports.file_name().unwrap().to_string_lossy();
        let number: usize = name.trim_start_matches("job-").parse().unwrap();
        self.launched.lock().unwrap().push(job.clone());
        if number > self.finished {
            return Err(format!("job {number} stopped"));
        }
        let steps = json!([{"result": {"status": "passed"}}]);
        let elements = json!([{"line": number, "name": "Round", "steps": steps}]);
        put(
            job.reports.join("cucumber.json"),
            &json!([{"uri": FEATURE, "elements": elements}]),
        );
        Ok(())
    }
}

fn value_of(job: &JobCommand, name: &str) -> Option<String> {
    let mut values = job.variables.iter().filter(|(key, _)| key == name);
    values.next().map(|(_, value)| value.clone())
}

fn private_display() -> BrokerPlan {
    BrokerPlan {
        renderer_mode: "lavapipe".into(),
        display_mode: "managed-xvfb".into(),
        slots: 1,
        use_xvfb_wrapper: true,
        nextest_profile: None,
        env: vec![("VK_DRIVER_FILES".into(), "/lavapipe.json".into())],
    }
}

fn run_with(
    tree: &FixtureTree,
    (launcher, runner): (&FakeJobs, &FakeBuild),
    broker: &BrokerPlan,
) -> BuildResult<()> {
    let line = "--area sketch --feature fillet --area drawing --jobs 3";
    let options = parse_run(&line.split(' ').collect::<Vec<_>>())?;
    let context = QueueContext {
        root: tree.root(),
        runner,
        launcher,
        broker,
        environment: &|_| None,
    };
    run_queue(&context, &options)
}

fn run(tree: &FixtureTree, jobs: &FakeJobs, builds: &FakeBuild) -> BuildResult<()> {
    run_with(tree, (jobs, builds), &private_display())
}

#[test]
fn one_build_serves_all_jobs_and_each_job_has_its_own_reports() {
    let tree = FixtureTree::new();
    tree.put("crates/bdd/Cargo.toml", "[package]\n");
    let (jobs, builds) = (FakeJobs::new(3, 3), FakeBuild::default());
    run(&tree, &jobs, &builds).unwrap();
    // The application, the tests, and the question for the path of the test program.
    assert_eq!(builds.0.borrow().len(), 3);
    let launched = jobs.launched.lock().unwrap();
    let mut reports: Vec<_> = launched.iter().map(|job| &job.reports).collect();
    reports.sort();
    reports.dedup();
    assert_eq!(reports.len(), 3);
    for job in launched.iter() {
        assert!(job.program.ends_with("tools/with-xvfb.sh"));
        assert!(job.arguments.contains(&"/t/bdd_suite-1".to_owned()));
        assert_eq!(value_of(job, "OBK_BDD_FEATURE"), None);
        assert_eq!(
            value_of(job, "OBK_BDD_REPORTS").unwrap(),
            job.reports.to_string_lossy()
        );
        assert_eq!(value_of(job, "VK_DRIVER_FILES").unwrap(), "/lavapipe.json");
    }
    let queue = value_of(&launched[0], "OBK_BDD_QUEUE").unwrap();
    let features = std::fs::read_to_string(Path::new(&queue).join("features.json")).unwrap();
    let wanted =
        json!([{"area": "sketch", "feature": "fillet"}, {"area": "drawing", "feature": null}]);
    assert_eq!(features, wanted.to_string());
}

#[test]
fn a_job_that_stops_makes_the_run_fail_and_names_the_lost_scenario() {
    let tree = FixtureTree::new();
    let failure = run(&tree, &FakeJobs::new(3, 2), &FakeBuild::default()).unwrap_err();
    assert!(failure.contains("1 scenario(s) failed"), "{failure}");
    assert!(failure.contains("job 3 stopped"), "{failure}");
}

#[test]
fn a_run_without_a_scenario_or_a_private_display_is_refused() {
    let tree = FixtureTree::new();
    let empty = run(&tree, &FakeJobs::new(0, 0), &FakeBuild::default()).unwrap_err();
    assert!(empty.contains("no such scenario"), "{empty}");
    let mut broker = private_display();
    broker.display_mode = "native-desktop".into();
    let builds = FakeBuild::default();
    let refusal = run_with(&tree, (&FakeJobs::new(1, 1), &builds), &broker);
    assert!(refusal.unwrap_err().contains("native-desktop"));
    assert!(builds.0.borrow().is_empty());
}

#[cfg(unix)]
#[test]
fn a_real_job_writes_its_log_and_gives_its_exit_status() {
    let tree = FixtureTree::new();
    let job = |script: &str| JobCommand {
        program: "sh".into(),
        arguments: vec!["-c".into(), script.into()],
        folder: tree.root().to_path_buf(),
        variables: vec![("WORD".into(), "hello".into())],
        reports: tree.root().join("job-01"),
    };
    super::SystemJobs.launch(&job("echo $WORD")).unwrap();
    let log = std::fs::read_to_string(tree.root().join("job-01.log")).unwrap();
    assert_eq!(log, "hello\n");
    let failure = super::SystemJobs.launch(&job("exit 3")).unwrap_err();
    assert!(failure.contains("job-01.log"), "{failure}");
}
