// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::{process::tests::FakeRunner, release_config::tests::config, tree::tests::FixtureTree};

#[test]
fn source_installation_refuses_ambiguous_locked_packages() {
    let lock: CargoLock = toml::from_str("[[package]]\nname='wanted'\nversion='1.0.0'\n[[package]]\nname='wanted'\nversion='2.0.0'\n").unwrap();
    assert!(
        unique_locked_package(&lock, "wanted")
            .unwrap_err()
            .contains("multiple versions")
    );
    assert!(unique_locked_package(&lock, "missing").is_err());
}

#[test]
fn renderer_pin_rejects_local_and_changed_sources() {
    let tree = FixtureTree::new();
    tree.put("release.toml", include_str!("../../../release.toml"));
    let expected_rev = crate::release_config::load(tree.root())
        .unwrap()
        .kernel
        .revision;
    let mut package = LockedPackage {
        name: "martensite-vulkan".into(),
        version: "0.7.0".into(),
        source: None,
    };
    assert!(verify_renderer_package(&package, &expected_rev).is_err());
    package.source = Some("git+https://github.com/Oblikovati/Martensite#changed".into());
    assert!(verify_renderer_package(&package, &expected_rev).is_err());
    tree.put("Cargo.lock", include_str!("../../../Cargo.lock"));
    check_renderer_pin(tree.root()).unwrap();
    tree.put("Cargo.lock", "package = []");
    assert!(check_renderer_pin(tree.root()).is_err());
}

#[test]
fn previous_martensite_release_is_refused_for_renderer_and_sketch_packages() {
    let tree = FixtureTree::new();
    tree.put("release.toml", include_str!("../../../release.toml"));
    let expected_rev = crate::release_config::load(tree.root())
        .unwrap()
        .kernel
        .revision;
    let previous = "8422c9aeb9cbf89d3d286b53fa94da7b4172feef";
    for name in ["martensite-vulkan", "martensite-tkg2d"] {
        let package = LockedPackage {
            name: name.into(),
            version: "0.0.0".into(),
            source: Some(format!(
                "git+https://github.com/Oblikovati/Martensite?rev={previous}#{previous}"
            )),
        };
        let cause = verify_renderer_package(&package, &expected_rev).unwrap_err();
        assert!(cause.contains(name));
        assert!(cause.contains(&expected_rev));
    }
}

#[test]
fn application_lock_consumes_the_pinned_kernel_modeling_release() {
    let tree = FixtureTree::new();
    tree.put("release.toml", include_str!("../../../release.toml"));
    tree.put("Cargo.lock", include_str!("../../../Cargo.lock"));
    let pin = crate::release_config::load(tree.root()).unwrap().kernel;
    let names = locked_crates(&tree.root().join("Cargo.lock"), &pin).unwrap();
    assert_eq!(pin.version, "0.18.2");
    assert_eq!(pin.revision, "41069b3048d21bd7b475658d15d41b259b849725");
    for name in [
        "martensite-tkprim",
        "martensite-tkbrep",
        "martensite-tkgeombase",
        "martensite-tktopalgo",
    ] {
        assert!(names.iter().any(|locked| locked == name), "missing {name}");
    }
}

#[test]
fn published_archive_and_tag_must_both_match_the_pin() {
    let tree = FixtureTree::new();
    let mut dependency = config().api;
    dependency.revision = "a".repeat(40);
    let runner = FakeRunner::default();
    runner.replies.borrow_mut().extend([Ok(r#"{"draft":false,"prerelease":false,"assets":[{"name":"oblikovati-api-0.154.0.crate"}]}"#.into()), Ok(format!("{}\trefs/tags/v0.154.0\n", dependency.revision))]);
    verify_release(
        tree.root(),
        &runner,
        &dependency,
        &["oblikovati-api".into()],
    )
    .unwrap();
    assert_eq!(
        release_commit(
            "tagobject\trefs/tags/v1\ncommit\trefs/tags/v1^{}",
            "refs/tags/v1"
        )
        .unwrap(),
        "commit"
    );
    assert!(release_commit("", "missing").is_err());
    assert!(
        require_assets(
            &UpstreamRelease {
                draft: false,
                prerelease: false,
                assets: vec![]
            },
            &dependency,
            &["oblikovati-api".into()]
        )
        .is_err()
    );
    assert!(
        require_assets(
            &UpstreamRelease {
                draft: true,
                prerelease: false,
                assets: vec![]
            },
            &dependency,
            &[]
        )
        .is_err()
    );
    assert!(
        verify_release(
            tree.root(),
            &runner,
            &dependency,
            &["oblikovati-api".into()]
        )
        .is_err()
    );
}

#[test]
fn lockfile_cannot_substitute_a_local_or_different_dependency() {
    let tree = FixtureTree::new();
    let mut dependency = config().api;
    dependency.revision = "a".repeat(40);
    let source = format!(
        "git+https://github.com/{}.git?tag=v{}#{}",
        dependency.repository, dependency.version, dependency.revision
    );
    tree.put(
        "Cargo.lock",
        &format!(
            "[[package]]\nname = 'oblikovati-api'\nversion = '0.154.0'\nsource = '{source}'\n"
        ),
    );
    assert_eq!(
        locked_crates(&tree.root().join("Cargo.lock"), &dependency).unwrap(),
        ["oblikovati-api"]
    );
    let package = LockedPackage {
        name: "oblikovati-api".into(),
        version: "0.154.0".into(),
        source: None,
    };
    assert!(verify_locked(&package, &dependency).is_err());
    tree.put("Cargo.lock", "package = []");
    assert!(locked_crates(&tree.root().join("Cargo.lock"), &dependency).is_err());
    tree.put("Cargo.lock", "malformed");
    assert!(locked_crates(&tree.root().join("Cargo.lock"), &dependency).is_err());
    assert!(owned_package("martensite-tkbrep", &config().kernel));
    assert!(!owned_package("serde", &config().kernel));
}

#[test]
fn application_lock_consumes_the_api_release_named_by_packaging() {
    let tree = FixtureTree::new();
    tree.put("release.toml", include_str!("../../../release.toml"));
    tree.put("Cargo.lock", include_str!("../../../Cargo.lock"));
    let pin = crate::release_config::load(tree.root()).unwrap().api;
    let names = locked_crates(&tree.root().join("Cargo.lock"), &pin).unwrap();
    assert_eq!(names, ["oblikovati-api"]);
    assert_eq!(pin.version, "0.169.0");
    assert_eq!(pin.revision, "f4ad87af2b3fd98c090e10f4c8701fee3447cd32");
}
