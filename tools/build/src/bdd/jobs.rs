// SPDX-License-Identifier: GPL-2.0-only
//! `cargo xtask bdd run --jobs N`: one build, then N processes that share one queue of scenarios.
//!
//! Each job has its own X display, window manager, accessibility bus, application, and report
//! folder. The jobs start the built test and not `cargo test`, because Cargo locks the target
//! folder, and an edit of the source during the run would build again.

use super::{
    application::build_application,
    args::{FeatureChoice, RunOptions},
    job_reports::join_job_reports,
    machine_slots::slot_variables,
    runner::{allocate_native_reports, resolve_bdd_package, run_variables},
    summary::{PlannedScenario, read_json, report_summary},
};
use crate::{
    display_broker::BrokerPlan,
    process::{BuildResult, Runner},
};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Instant,
};

const TEST_BINARY: &str = "bdd_suite";
const QUEUE_TEST: &str = "queued_scenarios_use_the_native_window";
/// The last lines of a log that tell why a job did not start.
const LOG_TAIL: usize = 15;

/// The process of one job.
#[derive(Debug, Clone)]
pub(super) struct JobCommand {
    pub(super) program: PathBuf,
    pub(super) arguments: Vec<String>,
    pub(super) folder: PathBuf,
    pub(super) variables: Vec<(String, String)>,
    pub(super) reports: PathBuf,
}

impl JobCommand {
    /// The log is not in the report folder, because the test refuses a folder with files.
    fn log(&self) -> PathBuf {
        self.reports.with_extension("log")
    }
}

/// Starts one job and waits for its end.
pub(super) trait JobLauncher: Sync {
    fn launch(&self, job: &JobCommand) -> BuildResult<()>;
}

/// Starts real processes.
pub(super) struct SystemJobs;

impl JobLauncher for SystemJobs {
    fn launch(&self, job: &JobCommand) -> BuildResult<()> {
        let log = job.log();
        let refusal = |cause: std::io::Error| format!("job {}: {cause}", log.display());
        let output = File::create(&log).map_err(refusal)?;
        let errors = output.try_clone().map_err(refusal)?;
        let mut command = command_of(job);
        let status = command.stdout(output).stderr(errors).status();
        let status = status.map_err(refusal)?;
        match status.success() {
            true => Ok(()),
            false => Err(format!("job failed ({status}): {}", log.display())),
        }
    }
}

fn command_of(job: &JobCommand) -> Command {
    let mut command = Command::new(&job.program);
    let variables = job.variables.iter().map(|(name, value)| (name, value));
    command
        .args(&job.arguments)
        .envs(variables)
        .current_dir(&job.folder)
        .stdin(Stdio::null());
    command
}

/// What a parallel run takes from its caller; a test gives fakes.
pub(super) struct QueueContext<'a> {
    pub(super) root: &'a Path,
    pub(super) runner: &'a dyn Runner,
    pub(super) launcher: &'a dyn JobLauncher,
    pub(super) broker: &'a BrokerPlan,
    pub(super) environment: &'a dyn Fn(&str) -> Option<String>,
}

/// Run the selected features with `--jobs` processes and join their reports.
pub(super) fn run_queue(context: &QueueContext<'_>, options: &RunOptions) -> BuildResult<()> {
    let program = display_wrapper(context.root, context.broker)?;
    let application = build_application(context.root, context.runner, context.environment)?;
    let test = build_queue_test(context.root, context.runner)?;
    let reports = allocate_native_reports(context.root, options)?;
    let mut variables = write_queue(&reports, &options.choices)?;
    variables.extend(context.broker.env.iter().cloned().chain(application));
    variables.extend(slot_variables(context.root, context.environment));
    let base = JobCommand {
        program,
        arguments: job_arguments(&test),
        folder: context.root.join("crates/bdd"),
        variables,
        reports: reports.join("jobs"),
    };
    let jobs = numbered_jobs(&base, options)?;
    finish(&reports, options, &jobs, context.launcher)
}

fn numbered_jobs(base: &JobCommand, options: &RunOptions) -> BuildResult<Vec<JobCommand>> {
    let numbers = 1..=options.jobs.unwrap_or(1);
    numbers
        .map(|number| numbered_job(base, options, number))
        .collect()
}

/// Only an X server for each job keeps the pointer and the keys of the jobs apart.
fn display_wrapper(root: &Path, broker: &BrokerPlan) -> BuildResult<PathBuf> {
    if broker.display_mode == "managed-xvfb" {
        return Ok(root.join("tools/with-xvfb.sh"));
    }
    Err(format!(
        "bdd run --jobs: display {:?}: expected Linux with Xvfb, openbox, and xprop",
        broker.display_mode
    ))
}

/// Build the live tests, and read the path of the test program from the messages of Cargo.
fn build_queue_test(root: &Path, runner: &dyn Runner) -> BuildResult<PathBuf> {
    let package = resolve_bdd_package(root);
    let mut arguments = vec![
        "test",
        "--locked",
        "-p",
        package,
        "--test",
        TEST_BINARY,
        "--no-run",
    ];
    println!("+ cargo {}", arguments.join(" "));
    runner.stream_env(root, "cargo", &arguments, &[])?;
    arguments.push("--message-format=json");
    let messages = runner.output(root, "cargo", &arguments)?;
    let program = messages.lines().find_map(test_program);
    program.ok_or_else(|| format!("cargo {arguments:?}: expected the path of {TEST_BINARY}"))
}

fn test_program(message: &str) -> Option<PathBuf> {
    let message: Value = serde_json::from_str(message).ok()?;
    let is_suite = message["target"]["name"] == TEST_BINARY;
    let program = message["executable"].as_str()?;
    is_suite.then(|| PathBuf::from(program))
}

/// Write the selection of the user, and return the variable that gives its folder to the jobs.
fn write_queue(reports: &Path, choices: &[FeatureChoice]) -> BuildResult<Vec<(String, String)>> {
    let queue = reports.join("queue");
    fs::create_dir_all(&queue).map_err(|cause| format!("create {}: {cause}", queue.display()))?;
    let entry = |one: &FeatureChoice| json!({"area": one.area.as_str(), "feature": one.feature});
    let features: Vec<Value> = choices.iter().map(entry).collect();
    let path = queue.join("features.json");
    fs::write(&path, Value::Array(features).to_string())
        .map_err(|cause| format!("write {}: {cause}", path.display()))?;
    Ok(vec![("OBK_BDD_QUEUE".into(), text_of(&queue))])
}

fn job_arguments(test: &Path) -> Vec<String> {
    let program = text_of(test);
    let arguments = [
        "--window-manager",
        &program,
        "--ignored",
        "--exact",
        QUEUE_TEST,
        "--nocapture",
        "--test-threads=1",
    ];
    arguments.map(str::to_owned).to_vec()
}

fn numbered_job(base: &JobCommand, options: &RunOptions, number: usize) -> BuildResult<JobCommand> {
    let mut job = base.clone();
    job.reports = base.reports.join(format!("job-{number:02}"));
    fs::create_dir_all(&job.reports)
        .map_err(|cause| format!("create {}: {cause}", job.reports.display()))?;
    job.variables.extend(run_variables(&job.reports, options));
    Ok(job)
}

fn finish(
    reports: &Path,
    options: &RunOptions,
    jobs: &[JobCommand],
    launcher: &dyn JobLauncher,
) -> BuildResult<()> {
    let start = Instant::now();
    let ends = launch_all(launcher, jobs);
    let folders: Vec<PathBuf> = jobs.iter().map(|job| job.reports.clone()).collect();
    join_job_reports(reports, &folders)?;
    let plan = read_plan(&reports.join("queue/plan.json"), &jobs[0], options)?;
    let failures = report_summary(reports, &plan)?;
    let (all, count) = (plan.len(), jobs.len());
    let seconds = start.elapsed().as_secs();
    println!("{all} scenario(s) in {seconds} s with {count} job(s)");
    outcome(failures, ends)
}

/// A job that ends with an error makes the run fail, also when each scenario has a good result.
fn outcome(failures: usize, ends: Vec<BuildResult<()>>) -> BuildResult<()> {
    let broken: Vec<String> = ends.into_iter().filter_map(Result::err).collect();
    if failures == 0 && broken.is_empty() {
        return Ok(());
    }
    let broken = broken.join("\n");
    Err(format!("{failures} scenario(s) failed\n{broken}"))
}

fn launch_all(launcher: &dyn JobLauncher, jobs: &[JobCommand]) -> Vec<BuildResult<()>> {
    std::thread::scope(|scope| {
        let start = |job| scope.spawn(move || launcher.launch(job));
        let running: Vec<_> = jobs.iter().map(start).collect();
        let stopped = |_| Err("the thread of a job stopped".to_owned());
        let ends = running
            .into_iter()
            .map(|job| job.join().unwrap_or_else(stopped));
        ends.collect()
    })
}

/// A job writes the plan before its first scenario, thus no plan means that no job started.
fn read_plan(
    path: &Path,
    job: &JobCommand,
    options: &RunOptions,
) -> BuildResult<Vec<PlannedScenario>> {
    if !path.is_file() {
        return Err(format!("no job started; {}", log_tail(&job.log())));
    }
    let plan: Vec<PlannedScenario> = serde_json::from_value(read_json(path)?)
        .map_err(|cause| format!("plan {}: {cause}", path.display()))?;
    let text = &options.scenario;
    let refusal = || format!("bdd run: scenario {text:?}: no such scenario");
    (!plan.is_empty()).then_some(plan).ok_or_else(refusal)
}

fn log_tail(log: &Path) -> String {
    let text = fs::read_to_string(log).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    let tail = &lines[lines.len().saturating_sub(LOG_TAIL)..];
    format!("{}:\n{}", log.display(), tail.join("\n"))
}

fn text_of(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[cfg(test)]
#[path = "jobs_tests.rs"]
mod tests;
