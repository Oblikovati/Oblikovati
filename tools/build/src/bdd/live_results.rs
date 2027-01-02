// SPDX-License-Identifier: GPL-2.0-only
//! What a live run takes from the shared results, and what it adds to them (#4429).
//!
//! Only a build of a commit without changes has a name that another worktree can trust, thus a
//! run in a changed tree reads the store and never writes in it.

use super::{
    args::{Compositor, RunOptions},
    comparison::comparison,
    ledger::write_stdout,
    result_store::{
        History, ResultStore, StoredRun, history_of, known_plan, last_results, selection_name,
        stored_results,
    },
    summary::{
        PlannedScenario, Results, add_lost_scenarios, failures, print_summary, read_json,
        run_results,
    },
};
use crate::{
    env::git_common_dir,
    process::{BuildResult, Runner},
};
use std::path::{Path, PathBuf};

const PIN: &str = "test-utilities/benchmarks/scenario-snapshots/current.json";
/// With one of these, the run does not use the application or the scenarios of the commit.
const FOREIGN_INPUTS: [&str; 3] = ["OBK_BDD_BIN", "OBK_BDD_DESKTOP_BINARY", "OBK_BDD_ROOT"];

/// The shared results of one live run.
#[derive(Default)]
pub(super) struct LiveResults {
    /// The Git folder, the commit, and the revision of the scenarios. `None` stores nothing.
    target: Option<Target>,
    /// The reason for no `target`.
    not_stored: String,
    selection: Vec<String>,
    scenario: Option<String>,
    /// The runs of the baseline.
    stored: Vec<StoredRun>,
    before: Option<History>,
}

#[derive(Clone)]
struct Target {
    common: PathBuf,
    commit: String,
    scenarios: String,
}

impl Target {
    fn store(&self) -> ResultStore {
        ResultStore::new(&self.common, &self.commit, &self.scenarios)
    }
}

impl LiveResults {
    /// Read what the options need, before the build starts.
    pub(super) fn open(
        (root, runner): (&Path, &dyn Runner),
        options: &RunOptions,
        environment: &dyn Fn(&str) -> Option<String>,
    ) -> BuildResult<Self> {
        let mut live = Self {
            selection: options.choices.iter().map(selection_name).collect(),
            scenario: options.scenario.clone(),
            ..Self::default()
        };
        match shared_folder(root, options, environment) {
            Ok(common) => live.read_store((root, runner), &common, options)?,
            Err(reason) if options.baseline.is_some() || options.compare.is_some() => {
                return Err(refusal(&reason));
            }
            Err(reason) => live.not_stored = reason,
        }
        Ok(live)
    }

    fn read_store(
        &mut self,
        (root, runner): (&Path, &dyn Runner),
        common: &Path,
        options: &RunOptions,
    ) -> BuildResult<()> {
        let target = |name: &str| target_of((root, runner), common, name);
        if let Some(name) = &options.compare {
            self.before = Some(history_of(&target(name)?.store().runs()?));
        }
        let (head, changes) = (target("HEAD")?, changes(root, runner)?);
        if let Some(name) = &options.baseline {
            let target = target(name)?;
            self.stored = target.store().runs()?;
            self.require_runnable(&target, &head, &changes)?;
        }
        self.target = changes.is_empty().then_some(head);
        self.not_stored = "the worktree has changes".into();
        Ok(())
    }

    /// Only the clean commit in this worktree can give the results that the store does not have.
    fn require_runnable(&self, target: &Target, head: &Target, changes: &str) -> BuildResult<()> {
        if self.complete().is_some() || (target.commit == head.commit && changes.is_empty()) {
            return Ok(());
        }
        Err(format!(
            "bdd run --baseline: commit {} has no complete result for {:?}: expected this commit \
             in a worktree without changes; HEAD is {} with the changes {changes:?}",
            target.commit, self.selection, head.commit
        ))
    }

    /// The results of the baseline when no scenario is absent.
    pub(super) fn complete(&self) -> Option<Results> {
        let plan = known_plan(&self.stored, &self.selection, self.scenario.as_deref())?;
        let known = self.known();
        let result = |one: PlannedScenario| {
            let key = (one.feature, one.line);
            known.get(&key).cloned().map(|result| (key, result))
        };
        plan.into_iter().map(result).collect()
    }

    /// The last stored result of each scenario of the baseline.
    pub(super) fn known(&self) -> Results {
        last_results(&history_of(&self.stored))
    }

    /// Print the stored results and do not start a job.
    pub(super) fn print_stored(&self, results: &Results) -> BuildResult<()> {
        write_stdout(&super::summary::render(results))?;
        self.print_comparison(results)
    }

    /// Print and store the results of `reports`. The return value is the number of failures.
    ///
    /// A scenario without a result is a failure of this run, and the store does not get it.
    pub(super) fn close(
        &self,
        (root, runner): (&Path, &dyn Runner),
        reports: &Path,
        plan: &[PlannedScenario],
    ) -> BuildResult<usize> {
        let new = run_results(reports)?;
        let mut results = self.with_known(&new, plan);
        add_lost_scenarios(&mut results, plan);
        print_summary(reports, &results)?;
        self.print_comparison(&results)?;
        self.store((root, runner), reports, (plan, &new))?;
        Ok(failures(&results))
    }

    /// The new results, and the stored ones of the scenarios that did not run again.
    fn with_known(&self, new: &Results, plan: &[PlannedScenario]) -> Results {
        let mut results = self.known();
        let keys = plan.iter().map(|one| (&one.feature, one.line));
        results.retain(|(feature, line), _| keys.clone().any(|key| key == (feature, *line)));
        results.extend(new.clone());
        results
    }

    fn print_comparison(&self, results: &Results) -> BuildResult<()> {
        match &self.before {
            Some(before) => write_stdout(&comparison(before, results)),
            None => Ok(()),
        }
    }

    fn store(
        &self,
        (root, runner): (&Path, &dyn Runner),
        reports: &Path,
        (plan, results): (&[PlannedScenario], &Results),
    ) -> BuildResult<()> {
        let Some(target) = &self.target else {
            let reason = &self.not_stored;
            return write_stdout(&format!("Results not stored: {reason}\n"));
        };
        let is_same = is_unchanged((root, runner), target)? && used_scenarios(reports, target)?;
        if !is_same {
            return write_stdout("Results not stored: the source changed during the run\n");
        }
        let path = target.store().add(&self.stored_run(plan, results))?;
        write_stdout(&format!("Results stored: {}\n", path.display()))
    }

    fn stored_run(&self, plan: &[PlannedScenario], results: &Results) -> StoredRun {
        StoredRun {
            selection: self.selection.clone(),
            scenario: self.scenario.clone(),
            plan: plan.to_vec(),
            results: stored_results(results),
        }
    }
}

fn refusal(reason: &str) -> String {
    format!(
        "bdd run --baseline or --compare: {reason}: expected a normal run of the pinned scenarios"
    )
}

/// The Git folder of all worktrees, or the reason that this run has no part in it.
fn shared_folder(
    root: &Path,
    options: &RunOptions,
    environment: &dyn Fn(&str) -> Option<String>,
) -> Result<PathBuf, String> {
    match obstacle(options, environment) {
        Some(reason) => Err(format!("{reason} is set")),
        None => git_common_dir(root).ok_or_else(|| format!("{}: no Git folder", root.display())),
    }
}

/// The option or the variable that makes the results special to this run.
fn obstacle(options: &RunOptions, environment: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let flags = [
        (options.test.is_some(), "--test"),
        (options.diagnostic, "--diagnostic"),
        (options.desktop, "--desktop"),
        (options.compositor != Compositor::X11, "--compositor"),
        (options.root_override.is_some(), "--root"),
    ];
    let flag = flags.into_iter().find(|(is_set, _)| *is_set);
    let variable = || {
        let mut names = FOREIGN_INPUTS.into_iter();
        names.find(|name| environment(name).is_some())
    };
    flag.map(|(_, name)| name)
        .or_else(variable)
        .map(str::to_owned)
}

fn target_of(
    (root, runner): (&Path, &dyn Runner),
    common: &Path,
    name: &str,
) -> BuildResult<Target> {
    let commit = format!("{name}^{{commit}}");
    let commit = runner.output(root, "git", &["rev-parse", "--verify", &commit])?;
    let pin = read_json(&root.join(PIN))?;
    let scenarios = pin["snapshot_commit"].as_str();
    let scenarios = scenarios.ok_or_else(|| format!("{PIN}: expected \"snapshot_commit\""))?;
    Ok(Target {
        common: common.to_path_buf(),
        commit: commit.trim().to_owned(),
        scenarios: scenarios.to_owned(),
    })
}

/// The changed and the new files; an empty text is a clean tree.
fn changes(root: &Path, runner: &dyn Runner) -> BuildResult<String> {
    let status = runner.output(root, "git", &["status", "--porcelain"])?;
    Ok(status.trim().to_owned())
}

/// An edit or a commit during the run can be in the build, thus it makes the result unknown.
fn is_unchanged((root, runner): (&Path, &dyn Runner), target: &Target) -> BuildResult<bool> {
    let head = target_of((root, runner), &target.common, "HEAD")?;
    Ok(head.commit == target.commit && changes(root, runner)?.is_empty())
}

fn used_scenarios(reports: &Path, target: &Target) -> BuildResult<bool> {
    let path = reports.join("source-revision.json");
    if !path.is_file() {
        return Ok(false);
    }
    let revision = read_json(&path)?;
    let used = &revision["before"];
    Ok(revision["source_changed"] == false
        && used["dirty"] == false
        && used["commit"] == target.scenarios.as_str())
}

#[cfg(test)]
#[path = "live_results_tests.rs"]
mod tests;
