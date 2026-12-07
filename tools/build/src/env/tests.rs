// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for self-hosted `.tools` `PATH`, `kache`, and linked-worktree environment isolation.

use super::*;
use crate::tree::tests::FixtureTree;
use std::collections::BTreeMap;

fn lookup<'a>(map: &'a BTreeMap<&'a str, &'a str>) -> impl Fn(&str) -> Option<String> + 'a {
    move |key| map.get(key).map(|value| (*value).to_owned())
}

fn as_map(pairs: Vec<(String, String)>) -> BTreeMap<String, String> {
    pairs.into_iter().collect()
}

#[test]
fn resolves_default_kache_and_prepends_tools_and_cargo_bin() {
    let root = Path::new("/repo/wt");
    let common = Path::new("/repo/.git");
    let vars = BTreeMap::from([("HOME", "/home/dev"), ("PATH", "/usr/bin")]);
    let env = as_map(resolve_env(root, Some(common), &lookup(&vars), &[]).unwrap());
    let paths: Vec<PathBuf> = std::env::split_paths(&env["PATH"]).collect();
    assert_eq!(paths[0], root.join(".tools"));
    assert_eq!(paths[1], PathBuf::from("/repo/.tools"));
    assert_eq!(paths[2], PathBuf::from("/home/dev/.cargo/bin"));
    assert_eq!(paths[3], PathBuf::from("/usr/bin"));
    assert_eq!(env["RUSTC_WRAPPER"], "kache");
    assert_eq!(
        PathBuf::from(&env["KACHE_CONFIG"]),
        PathBuf::from("/repo").join(".kache.toml")
    );
    assert_eq!(
        PathBuf::from(&env["KACHE_CACHE_DIR"]),
        PathBuf::from("/repo/.git").join("oblikovati-kache")
    );
    assert_eq!(
        PathBuf::from(&env["CARGO_TARGET_DIR"]),
        PathBuf::from("/repo/wt").join("target")
    );
}

#[test]
fn isolates_linked_worktree_target_dir_and_falls_back_kache_config() {
    let tree = FixtureTree::new();
    tree.put(".kache.toml", "version = 1\n");
    let wt = tree.root().join(".slim/worktrees/feat");
    std::fs::create_dir_all(&wt).unwrap();
    let common = tree.root().join(".git");
    let outer = BTreeMap::from([("CARGO_TARGET_DIR", "/shared/outer/target")]);

    let linked = as_map(resolve_env(&wt, Some(&common), &lookup(&outer), &[]).unwrap());
    assert_eq!(
        linked["CARGO_TARGET_DIR"],
        wt.join("target").to_string_lossy()
    );
    assert_eq!(
        linked["KACHE_CONFIG"],
        tree.root().join(".kache.toml").to_string_lossy()
    );

    let overridden = as_map(
        resolve_env(
            &wt,
            Some(&common),
            &lookup(&outer),
            &[("CARGO_TARGET_DIR", "/explicit/target")],
        )
        .unwrap(),
    );
    assert_eq!(overridden["CARGO_TARGET_DIR"], "/explicit/target");

    tree.put(".slim/worktrees/feat/.kache.toml", "version = 1\n");
    let with_local = as_map(resolve_env(&wt, Some(&common), &lookup(&outer), &[]).unwrap());
    assert_eq!(
        with_local["KACHE_CONFIG"],
        wt.join(".kache.toml").to_string_lossy()
    );

    let primary = as_map(resolve_env(tree.root(), Some(&common), &lookup(&outer), &[]).unwrap());
    assert!(!primary.contains_key("CARGO_TARGET_DIR"));
}

#[test]
fn respects_build_cache_off_ci_overrides_and_rejects_invalid_mode() {
    let root = Path::new("/repo");
    let off = BTreeMap::from([("BUILD_CACHE", "off")]);
    let off_env = as_map(resolve_env(root, None, &lookup(&off), &[]).unwrap());
    assert_eq!(off_env["RUSTC_WRAPPER"], "");
    assert!(!off_env.contains_key("KACHE_CONFIG"));
    assert!(!off_env.contains_key("KACHE_CACHE_DIR"));

    let ci = BTreeMap::from([
        ("RUSTC_WRAPPER", "sccache"),
        ("KACHE_CONFIG", "/ci/kache.toml"),
        ("KACHE_CACHE_DIR", "/ci/store"),
    ]);
    let ci_env = as_map(resolve_env(root, None, &lookup(&ci), &[("EXTRA", "1")]).unwrap());
    assert_eq!(ci_env["RUSTC_WRAPPER"], "sccache");
    assert_eq!(ci_env["KACHE_CONFIG"], "/ci/kache.toml");
    assert_eq!(ci_env["KACHE_CACHE_DIR"], "/ci/store");
    assert_eq!(ci_env["EXTRA"], "1");

    let bad = BTreeMap::from([("BUILD_CACHE", "unknown")]);
    assert!(
        resolve_env(root, None, &lookup(&bad), &[])
            .unwrap_err()
            .contains("expected kache or off")
    );
}

#[test]
fn resolves_program_from_prepended_tools_directory() {
    let tree = FixtureTree::new();
    tree.put(".tools/kache", "#!/bin/sh\n");
    let env = resolve_env(tree.root(), None, &|_| None, &[]).unwrap();
    let resolved = resolve_program("kache", &env);
    assert_eq!(PathBuf::from(resolved), tree.root().join(".tools/kache"));
    assert_eq!(resolve_program("/bin/sh", &env), "/bin/sh");
    assert_eq!(
        resolve_program("definitely-missing-tool-xyz", &env),
        "definitely-missing-tool-xyz"
    );
}
