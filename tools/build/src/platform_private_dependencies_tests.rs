// SPDX-License-Identifier: GPL-2.0-only
//! Access of the workflows to the private Oblikovati/Corliss dependency.

const ACTION: &str = "uses: ./.github/actions/private-dependencies";
const KEY: &str = "corliss-key: ${{ secrets.CORLISS_DEPLOY_KEY }}";
const PASSED: &str = "CORLISS_DEPLOY_KEY: ${{ secrets.CORLISS_DEPLOY_KEY }}";
const WORKFLOWS: [(&str, &str); 10] = [
    (
        "build",
        include_str!("../../../.github/workflows/build.yml"),
    ),
    ("ci", include_str!("../../../.github/workflows/ci.yml")),
    (
        "nightly-linux",
        include_str!("../../../.github/workflows/nightly-linux.yml"),
    ),
    (
        "nightly-macos",
        include_str!("../../../.github/workflows/nightly-macos.yml"),
    ),
    (
        "nightly-windows",
        include_str!("../../../.github/workflows/nightly-windows.yml"),
    ),
    (
        "publish",
        include_str!("../../../.github/workflows/publish.yml"),
    ),
    (
        "release-linux",
        include_str!("../../../.github/workflows/release-linux.yml"),
    ),
    (
        "release-macos",
        include_str!("../../../.github/workflows/release-macos.yml"),
    ),
    (
        "release-windows",
        include_str!("../../../.github/workflows/release-windows.yml"),
    ),
    (
        "web-deploy",
        include_str!("../../../.github/workflows/web-deploy.yml"),
    ),
];

/// Split a workflow into its jobs, which start at an indent of two spaces.
fn jobs(workflow: &str) -> Vec<String> {
    let (_, body) = workflow.split_once("\njobs:\n").expect("a jobs section");
    let mut jobs: Vec<String> = Vec::new();
    for line in body.lines() {
        if line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':') {
            jobs.push(String::new());
        }
        if let Some(job) = jobs.last_mut() {
            job.push_str(line);
            job.push('\n');
        }
    }
    jobs
}

#[test]
fn every_cargo_job_gets_the_corliss_key_before_cargo_runs() {
    for (name, workflow) in WORKFLOWS {
        for job in jobs(workflow)
            .iter()
            .filter(|job| job.contains("cargo xtask"))
        {
            let key = job.find(KEY);
            assert!(
                job.contains(ACTION) && key.is_some(),
                "{name}: no key in {job}"
            );
            assert!(key < job.find("cargo xtask"), "{name}: late key in {job}");
            assert!(
                job.find("actions/setup\n")
                    .is_none_or(|setup| key < Some(setup)),
                "{name}: setup runs Cargo before the key in {job}"
            );
        }
    }
}

#[test]
fn every_reusable_workflow_call_passes_the_corliss_key() {
    for (name, workflow) in WORKFLOWS {
        for job in jobs(workflow)
            .iter()
            .filter(|job| job.contains("uses: ./.github/workflows/"))
        {
            assert!(job.contains(PASSED), "{name}: no key passed in {job}");
        }
    }
}

#[test]
fn shared_web_cache_excludes_the_private_source() {
    let (_, web) = WORKFLOWS[9];
    assert!(web.contains("!~/.cargo/git/db/corliss-*"));
    assert!(
        !web.contains("~/.cargo/git/db/\n"),
        "a full directory entry ignores the exclusion"
    );
}
