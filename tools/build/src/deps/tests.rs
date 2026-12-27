// SPDX-License-Identifier: GPL-2.0-only
//! Hermetic unit tests for `cargo xtask deps`.

use super::*;
use crate::{
    process::tests::FakeRunner,
    release_fixture::ReleaseFixture,
    tree::{read_text, tests::FixtureTree},
};

fn seed_pin_tree(tree: &FixtureTree) {
    tree.put("release.toml", include_str!("../../../../release.toml"));
    tree.put("Cargo.toml", include_str!("../../../../Cargo.toml"));
    tree.put("Cargo.lock", include_str!("../../../../Cargo.lock"));
    tree.put(
        "crates/foundation/Cargo.toml",
        "[package]\nname = \"oblikovati-foundation\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"GPL-2.0-only\"\n\n[dependencies]\noblikovati-api.workspace = true\n",
    );
}

#[test]
fn check_workspace_pins_accepts_synced_tree_and_rejects_drift_and_inline_pins() {
    let tree = FixtureTree::new();
    seed_pin_tree(&tree);
    sync::check_workspace_pins(tree.root()).unwrap();

    tree.put(
        "crates/foundation/Cargo.toml",
        "[package]\nname = \"oblikovati-foundation\"\nversion = \"0.1.0\"\n\n[dependencies]\noblikovati-api = { git = \"https://github.com/Oblikovati/Oblikovati.API.git\", rev = \"f4ad87af2b3fd98c090e10f4c8701fee3447cd32\", version = \"=0.169.0\" }\n",
    );
    let err = sync::check_workspace_pins(tree.root()).unwrap_err();
    assert!(err.contains("oblikovati-api.workspace = true"), "{err}");

    seed_pin_tree(&tree);
    let current_api_ver = crate::release_config::load(tree.root())
        .unwrap()
        .api
        .version;
    let drifted_api = read_text(&tree.root().join("Cargo.toml"))
        .unwrap()
        .replace(&format!("={current_api_ver}"), "=0.0.1");
    tree.put("Cargo.toml", &drifted_api);
    assert!(sync::check_workspace_pins(tree.root()).is_err());

    seed_pin_tree(&tree);
    let manifest = read_text(&tree.root().join("Cargo.toml")).unwrap();
    let mut lines = manifest.lines();
    let vulkan = lines.find(|line| line.starts_with("martensite-vulkan"));
    let vulkan = vulkan.unwrap();
    let pinned = vulkan.rsplit('"').nth(1).unwrap();
    let drifted_kernel = manifest.replace(vulkan, &vulkan.replace(pinned, "=0.0.1"));
    tree.put("Cargo.toml", &drifted_kernel);
    let err_k = sync::check_workspace_pins(tree.root()).unwrap_err();
    assert!(
        err_k.contains("martensite-vulkan") && err_k.contains(pinned),
        "{err_k}"
    );
}

#[test]
fn deps_check_runs_offline_audit_online_attestation_and_deny_when_present() {
    let fixture = ReleaseFixture::new("x86_64-unknown-linux-gnu");
    let root = fixture.tree.root();
    let api_rev = &fixture.config.api.revision;
    let kern_rev = &fixture.config.kernel.revision;
    let api_ver = &fixture.config.api.version;
    let kern_ver = &fixture.config.kernel.version;
    fixture.tree.put(
        "Cargo.toml",
        &format!(
            "[workspace]\nmembers = []\n\n[workspace.dependencies]\noblikovati-api = {{ git = \"https://github.com/Oblikovati/Oblikovati.API.git\", rev = \"{api_rev}\", version = \"={api_ver}\" }}\nmartensite-vulkan = {{ git = \"https://github.com/Oblikovati/Martensite\", rev = \"{kern_rev}\", version = \"=0.1.0\" }}\n"
        ),
    );
    let pkgs = [
        "martensite-vulkan",
        "martensite-render-core",
        "martensite-webgpu",
        "martensite-tkv3d",
    ];
    let lock = pkgs
        .iter()
        .map(|name| format!("[[package]]\nname = '{name}'\nversion = '0.1.0'\nsource = 'git+https://github.com/Oblikovati/Martensite?rev={kern_rev}#{kern_rev}'\n"))
        .collect::<String>()
        + &format!("[[package]]\nname = 'oblikovati-api'\nversion = '{api_ver}'\nsource = 'git+https://github.com/Oblikovati/Oblikovati.API?tag=v{api_ver}#{api_rev}'\n");
    fixture.tree.put("Cargo.lock", &lock);
    fixture.tree.put("deny.toml", "[advisories]\n");

    struct CatalogRunner<'a> {
        inner: &'a ReleaseFixture,
        catalog: String,
        meta: String,
    }
    impl Runner for CatalogRunner<'_> {
        fn output(&self, root: &Path, program: &str, args: &[&str]) -> BuildResult<String> {
            match (program, args) {
                ("gh", ["api", ep]) if ep.contains("Martensite") => {
                    self.inner
                        .calls
                        .borrow_mut()
                        .push(format!("{program} {}", args.join(" ")));
                    Ok(self.meta.clone())
                }
                ("gh", ["release", "download", ..]) => Ok(self.catalog.clone()),
                _ => self.inner.output(root, program, args),
            }
        }

        fn output_env(
            &self,
            root: &Path,
            program: &str,
            args: &[&str],
            env: &[(&str, &str)],
        ) -> BuildResult<String> {
            self.inner.output_env(root, program, args, env)
        }
    }
    let catalog = serde_json::json!({
        "schema": 2, "release": kern_ver, "source_consumption": "source_workspace",
        "source_workspace": {"archive": format!("martensite-{kern_ver}-source-workspace.tar.gz"), "revision": kern_rev, "sha256": "c".repeat(64), "verification": "offline-production-libraries-all-features-and-external-consumer"},
        "packages": pkgs.iter().map(|n| serde_json::json!({"name": n, "version": "0.1.0"})).collect::<Vec<_>>()
    }).to_string();
    let digest = format!("sha256:{}", crate::digest_text::sha256_hex(&catalog));
    let meta = serde_json::json!({"draft": false, "prerelease": false, "assets": [
        {"name": format!("martensite-{kern_ver}-packages.json"), "digest": digest},
        {"name": format!("martensite-{kern_ver}-source-workspace.tar.gz"), "digest": format!("sha256:{}", "c".repeat(64))}
    ]}).to_string();
    let runner = CatalogRunner {
        inner: &fixture,
        catalog,
        meta,
    };

    run(root, &runner, &["check", "--online"]).unwrap();
    let calls = fixture.calls.borrow();
    assert!(
        calls
            .iter()
            .any(|c| c.contains("cargo deny --all-features check"))
    );
    assert!(calls.iter().any(|c| c.contains("cargo audit")));
    assert!(
        calls
            .iter()
            .any(|c| c.contains("gh api repos/Oblikovati/Oblikovati.API"))
    );
    assert!(run(root, &runner, &["check", "--bad"]).is_err());
    assert!(run(root, &runner, &["unknown"]).is_err());
}

#[test]
fn deps_bump_updates_release_and_workspace_manifests_for_api_and_martensite() {
    let tree = FixtureTree::new();
    seed_pin_tree(&tree);
    let meta = serde_json::json!({
        "workspace_root": tree.root(),
        "workspace_members": ["oblikovati-foundation"],
        "packages": [{
            "id": "oblikovati-foundation",
            "name": "oblikovati-foundation",
            "manifest_path": tree.root().join("crates/foundation/Cargo.toml"),
            "license": "GPL-2.0-only",
            "dependencies": [],
            "targets": []
        }]
    })
    .to_string();
    let runner = FakeRunner::default();
    runner
        .replies
        .borrow_mut()
        .extend([Ok(String::new()), Ok(String::new()), Ok(meta.clone())]);
    let new_api_rev = "1".repeat(40);
    run(
        tree.root(),
        &runner,
        &["bump", "api", "0.170.0", &new_api_rev],
    )
    .unwrap();
    let rel = read_text(&tree.root().join("release.toml")).unwrap();
    let ws = read_text(&tree.root().join("Cargo.toml")).unwrap();
    assert!(rel.contains("version = \"0.170.0\"") && rel.contains(&new_api_rev));
    assert!(ws.contains("version = \"=0.170.0\"") && ws.contains(&new_api_rev));

    let new_kern_rev = "2".repeat(40);
    let ws_before = read_text(&tree.root().join("Cargo.toml")).unwrap();
    let kernel_pkgs: Vec<serde_json::Value> = ws_before
        .lines()
        .filter_map(|l| l.trim_start().split_once('='))
        .map(|(k, _)| k.trim())
        .filter(|k| k.starts_with("martensite-"))
        .map(|name| serde_json::json!({"name": name, "version": "0.99.1"}))
        .collect();
    let catalog = serde_json::json!({
        "source_workspace": {"revision": new_kern_rev},
        "packages": kernel_pkgs
    })
    .to_string();
    let runner2 = FakeRunner::default();
    runner2.replies.borrow_mut().extend([
        Ok(catalog),
        Ok(String::new()),
        Ok(String::new()),
        Ok(meta.clone()),
    ]);
    run(
        tree.root(),
        &runner2,
        &["bump", "martensite", "0.19.0", &new_kern_rev],
    )
    .unwrap();
    let rel2 = read_text(&tree.root().join("release.toml")).unwrap();
    let ws2 = read_text(&tree.root().join("Cargo.toml")).unwrap();
    assert!(rel2.contains("version = \"0.19.0\"") && rel2.contains(&new_kern_rev));
    assert!(ws2.contains(&format!("rev = \"{new_kern_rev}\"")));
    assert!(ws2.contains("martensite-vulkan") && ws2.contains("version = \"=0.99.1\""));

    let bad_catalog = serde_json::json!({
        "source_workspace": {"revision": "3".repeat(40)},
        "packages": []
    })
    .to_string();
    let runner_bad = FakeRunner::default();
    runner_bad.replies.borrow_mut().push_back(Ok(bad_catalog));
    assert!(
        run(
            tree.root(),
            &runner_bad,
            &["bump", "martensite", "0.19.0", &new_kern_rev],
        )
        .is_err()
    );

    assert!(
        run(
            tree.root(),
            &FakeRunner::default(),
            &["bump", "bogus", "0.1.0", &new_api_rev]
        )
        .is_err()
    );
    assert!(
        run(
            tree.root(),
            &FakeRunner::default(),
            &["bump", "api", "0.1.0", "short"]
        )
        .is_err()
    );
}
