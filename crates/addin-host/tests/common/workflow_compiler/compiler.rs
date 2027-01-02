// SPDX-License-Identifier: GPL-2.0-only
use super::resources::{FixtureResources, run};
use std::{
    env::consts::{DLL_PREFIX, DLL_SUFFIX},
    fs::File,
    path::{Path, PathBuf},
    process::Command,
    time::SystemTime,
};
pub struct WorkflowCompiler {
    resources: FixtureResources,
    fixtures: PathBuf,
}
impl WorkflowCompiler {
    /// Prepare an API-only fixture project; example: `WorkflowCompiler::new()`.
    pub fn new() -> Self {
        Self::from_fixture_root(
            &Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../addin-host/tests/integration/typed_workflow"),
        )
    }
    /// Share the same typed corpus with another application consumer; example: `WorkflowCompiler::from_fixture_root(root)`.
    pub fn from_fixture_root(root: &Path) -> Self {
        Self {
            resources: FixtureResources::new(),
            fixtures: root.into(),
        }
    }
    /// Build an API-only Rust document add-in; example: `compiler.rust_workflow(path, false)`.
    pub fn rust_workflow(&self, output: &Path, catalog: bool) -> PathBuf {
        let project = self.resources.directory.path().join("typed-rust");
        prepare_workflow_project(
            &project,
            &self.resources.sdk,
            output,
            catalog,
            &self.fixtures,
        );
        let library = format!("{DLL_PREFIX}typed_workflow_fixture{DLL_SUFFIX}");
        let built = project.join(&library);
        build_in_shared_target(&project.join("Cargo.toml"), &library, &built);
        built
    }
    /// Build an API-only Go document add-in; example: `compiler.go_workflow(path, false)`.
    pub fn go_workflow(&self, output: &Path, catalog: bool) -> PathBuf {
        let project = self.resources.directory.path().join("typed-go");
        prepare_go_workflow(&project, &self.resources.sdk, output, catalog);
        let library = project.join(format!("typed-go{DLL_SUFFIX}"));
        run(Command::new("go")
            .current_dir(&project)
            .env("GOWORK", "off")
            .env("CGO_ENABLED", "1")
            .env("GOPROXY", "off")
            .env("GOTOOLCHAIN", "local")
            .args(["build", "-buildmode=c-shared", "-o"])
            .arg(&library)
            .arg("."));
        library
    }
}
/// Build the library and copy it to `built`. All tests have one target folder, because the packages
/// of the API need more than a minute and are the same for each test (#4405). The name of the library
/// is also the same, thus no other test builds before the copy is complete.
fn build_in_shared_target(manifest: &Path, library: &str, built: &Path) {
    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("typed-workflow");
    std::fs::create_dir_all(&target).unwrap();
    let turn = File::create(target.join("fixture.lock")).unwrap();
    turn.lock().unwrap();
    // Cargo gives the project of each test the same fingerprint and compares times only. A source
    // from before the last build would give this test the library of the other one.
    let source = manifest.with_file_name("src").join("lib.rs");
    let source = File::options().append(true).open(source).unwrap();
    source.set_modified(SystemTime::now()).unwrap();
    run(Command::new("cargo")
        .args(["build", "--offline", "--manifest-path"])
        .arg(manifest)
        .arg("--target-dir")
        .arg(&target));
    std::fs::copy(target.join("debug").join(library), built).unwrap();
}
impl Default for WorkflowCompiler {
    fn default() -> Self {
        Self::new()
    }
}
fn prepare_go_workflow(project: &Path, sdk: &Path, output: &Path, catalog: bool) {
    std::fs::create_dir_all(project).unwrap();
    let api_root = sdk.parent().unwrap().parent().unwrap().parent().unwrap();
    let go_api = api_root.join("go");
    let manifest = format!(
        "module typed-workflow-fixture\n\ngo 1.27.0\n\nrequire oblikovati.org/api v0.158.0\nreplace oblikovati.org/api => {go_api:?}\n"
    );
    std::fs::write(project.join("go.mod"), manifest).unwrap();
    std::fs::copy(
        api_root.join("include/oblikovati_addin.h"),
        project.join("oblikovati_addin.h"),
    )
    .unwrap();
    write_go_workflow_sources(project, output, catalog);
}
fn write_go_workflow_sources(project: &Path, output: &Path, catalog: bool) {
    let exports = include_str!("workflow_addin.go.txt")
        .replace("OUTPUT_PATH", &format!("{output:?}"))
        .replace("VERIFY_CATALOG", if catalog { "true" } else { "false" });
    std::fs::write(project.join("exports.go"), exports).unwrap();
    std::fs::write(
        project.join("workflow.go"),
        include_str!("workflow_client.go.txt"),
    )
    .unwrap();
}
fn prepare_workflow_project(
    project: &Path,
    sdk: &Path,
    output: &Path,
    catalog: bool,
    fixtures: &Path,
) {
    let source = project.join("src");
    std::fs::create_dir_all(&source).unwrap();
    let api = sdk.parent().unwrap().parent().unwrap();
    // The copied lock selects the version of each package. A second number here goes out of date with
    // each upgrade, and then only a computer with the old package in its cache can build (#4378).
    let manifest = format!(
        "[package]\nname = \"typed-workflow-fixture\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[lib]\ncrate-type = [\"cdylib\"]\n[dependencies]\noblikovati-api = {{ path = {api:?} }}\nserde_json = \"1\"\nserde = {{ version = \"1\", features = [\"derive\"] }}\n"
    );
    std::fs::write(project.join("Cargo.toml"), manifest).unwrap();
    let workspace_lock = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock");
    if workspace_lock.is_file() {
        std::fs::copy(&workspace_lock, project.join("Cargo.lock")).unwrap();
    }
    let library = include_str!("workflow_addin.rs.txt")
        .replace("OUTPUT_PATH", &format!("{output:?}"))
        .replace("VERIFY_CATALOG", if catalog { "true" } else { "false" });
    std::fs::write(source.join("lib.rs"), library).unwrap();
    copy_workflow_sources(&source, fixtures);
}
fn copy_workflow_sources(source: &Path, fixtures: &Path) {
    for name in ["client.rs", "transport.rs", "report.rs"] {
        std::fs::copy(fixtures.join(name), source.join(name)).unwrap();
    }
}
