// SPDX-License-Identifier: GPL-2.0-only

mod ratchets;

use super::*;
use crate::{
    cargo_tree::{Dependency, Metadata, Package},
    tree::tests::FixtureTree,
};

pub(super) fn make_pkg(
    tree: &FixtureTree,
    name: &str,
    rel_dir: &str,
    deps: Vec<(&str, Option<&str>)>,
    manifest_toml: &str,
) -> Package {
    let manifest_rel = format!("{rel_dir}/Cargo.toml");
    tree.put(&manifest_rel, manifest_toml);
    Package {
        id: name.into(),
        name: name.into(),
        manifest_path: tree.root().join(manifest_rel),
        license: Some("GPL-2.0-only".into()),
        targets: vec![],
        dependencies: deps
            .into_iter()
            .map(|(dep, kind)| Dependency {
                name: dep.into(),
                source: None,
                path: None,
                kind: kind.map(str::to_owned),
            })
            .collect(),
    }
}

pub(super) fn bc_manifest(name: &str) -> String {
    format!("[package]\nname = \"{name}\"\n[lints.rust]\nunused_crate_dependencies = \"deny\"\n")
}

pub(super) fn single_pkg_workspace(tree: &FixtureTree, pkg: Package) -> Metadata {
    Metadata {
        workspace_root: tree.root().into(),
        workspace_members: vec![pkg.id.clone()],
        packages: vec![pkg],
    }
}

pub(super) fn empty_allowlist(tree: &FixtureTree) {
    tree.put("architecture/allowed-not-applicable.toml", "entries = []\n");
}

#[test]
fn exploit_1_unknown_crate_and_normal_or_dev_dag_violations_fail_closed() {
    let tree = FixtureTree::new();
    empty_allowlist(&tree);
    let rogue = make_pkg(
        &tree,
        "oblikovati-rogue",
        "crates/rogue",
        vec![],
        "[package]\nname='oblikovati-rogue'\n",
    );
    let err = check_workspace(tree.root(), &single_pkg_workspace(&tree, rogue), false).unwrap_err();
    assert!(err.contains("missing from archguard fail-closed allowlist"));

    for (crate_name, dep, kind) in [
        ("oblikovati-gui", "oblikovati-assets", None),
        ("oblikovati-gui", "oblikovati-part", Some("dev")),
        ("oblikovati-viewport", "oblikovati-part", None),
        ("oblikovati-head", "oblikovati-part", None),
        ("oblikovati-foundation", "martensite-tkbrep", None),
        ("oblikovati-foundation", "imgui", Some("dev")),
    ] {
        let t = FixtureTree::new();
        empty_allowlist(&t);
        t.put("crates/pkg/src/lib.rs", "");
        let pkg = make_pkg(
            &t,
            crate_name,
            "crates/pkg",
            vec![(dep, kind)],
            &bc_manifest(crate_name),
        );
        let err = check_workspace(t.root(), &single_pkg_workspace(&t, pkg), false).unwrap_err();
        assert!(err.contains("DAG:"), "{crate_name} -> {dep}: {err}");
    }
}

#[test]
fn exploit_2_facade_rejects_pub_mod_glob_and_grouped_items_over_ceiling() {
    let tree = FixtureTree::new();
    empty_allowlist(&tree);
    let pkg = make_pkg(
        &tree,
        "oblikovati-foundation",
        "crates/foundation",
        vec![],
        &bc_manifest("oblikovati-foundation"),
    );
    let ws = single_pkg_workspace(&tree, pkg);

    tree.put("crates/foundation/src/lib.rs", "pub mod internal;\n");
    assert!(
        check_workspace(tree.root(), &ws, false)
            .unwrap_err()
            .contains("pub mod internal")
    );

    tree.put(
        "crates/foundation/src/lib.rs",
        "mod internal;\npub use internal::*;\n",
    );
    assert!(
        check_workspace(tree.root(), &ws, false)
            .unwrap_err()
            .contains("wildcard glob")
    );

    let items = (0..41)
        .map(|i| format!("Item{i}"))
        .collect::<Vec<_>>()
        .join(", ");
    tree.put(
        "crates/foundation/src/lib.rs",
        &format!("mod internal;\npub use internal::{{{items}}};\n"),
    );
    assert!(
        check_workspace(tree.root(), &ws, false)
            .unwrap_err()
            .contains("exports 41 public items")
    );

    tree.put(
        "crates/foundation/src/lib.rs",
        "pub(crate) mod internal;\npub use internal::{A, B};\npub struct S;\npub enum E {}\npub fn f() {}\npub trait T {}\npub type Ty = u8;\npub const C: u8 = 1;\npub static ST: u8 = 1;\n#[macro_export]\nmacro_rules! m { () => {}; }\n",
    );
    check_workspace(tree.root(), &ws, false).unwrap();
}

#[test]
fn exploit_3_qualified_paths_and_extern_crate_catch_forbidden_imports() {
    for (crate_name, source) in [
        (
            "oblikovati-foundation",
            "pub fn leak() { let _ = martensite_tkbrep::make(); }\n",
        ),
        ("oblikovati-part", "pub fn ui(_: ::imgui::Ui) {}\n"),
        ("oblikovati-foundation", "extern crate martensite_tkmath;\n"),
    ] {
        let tree = FixtureTree::new();
        empty_allowlist(&tree);
        tree.put("crates/pkg/src/lib.rs", source);
        let pkg = make_pkg(
            &tree,
            crate_name,
            "crates/pkg",
            vec![],
            &bc_manifest(crate_name),
        );
        let err =
            check_workspace(tree.root(), &single_pkg_workspace(&tree, pkg), false).unwrap_err();
        assert!(err.contains("AST import"), "{source}: {err}");
    }
}

#[test]
fn exploit_4_path_cfg_attr_and_include_escapes_are_caught_by_ast() {
    for source in [
        "#[path = r\"../tests/hidden.rs\"]\nmod hidden;\n",
        "#[cfg_attr(test, path = \"../tests/hidden.rs\")]\nmod hidden;\n",
        "include!(\"../tests/hidden.rs\");\n",
        "include!(concat!(env!(\"OUT_DIR\"), \"/gen.rs\"));\n",
    ] {
        let tree = FixtureTree::new();
        empty_allowlist(&tree);
        tree.put("crates/foundation/src/lib.rs", source);
        let pkg = make_pkg(
            &tree,
            "oblikovati-foundation",
            "crates/foundation",
            vec![],
            &bc_manifest("oblikovati-foundation"),
        );
        let err =
            check_workspace(tree.root(), &single_pkg_workspace(&tree, pkg), false).unwrap_err();
        assert!(err.contains("PathEscape"), "{source}: {err}");
    }
}

#[test]
fn exploit_5_four_tuple_not_applicable_blocks_const_evasion_and_reason_laundering() {
    let tree = FixtureTree::new();
    tree.put(
        "architecture/allowed-not-applicable.toml",
        "[[entries]]\ncrate_name = \"oblikovati-part\"\nslice = \"part.extrude\"\nsurface = \"shortcut\"\nreason = \"no default key\"\n",
    );
    let pkg = make_pkg(
        &tree,
        "oblikovati-part",
        "crates/part",
        vec![],
        &bc_manifest("oblikovati-part"),
    );
    let ws = single_pkg_workspace(&tree, pkg);

    tree.put(
        "crates/part/src/lib.rs",
        "fn slice() { let _ = FeatureSlice { id: \"part.extrude\", shortcut: Surface::NotApplicable(\"no default key\") }; }\n",
    );
    check_workspace(tree.root(), &ws, false).unwrap();

    tree.put(
        "crates/part/src/lib.rs",
        "const R: &str = \"no default key\";\nfn slice() { let _ = FeatureSlice { id: \"part.extrude\", shortcut: Surface::NotApplicable(R) }; }\n",
    );
    assert!(
        check_workspace(tree.root(), &ws, false)
            .unwrap_err()
            .contains("non-literal")
    );

    tree.put(
        "crates/part/src/lib.rs",
        "fn slice() { let _ = FeatureSlice { id: \"part.revolve\", shortcut: Surface::NotApplicable(\"no default key\") }; }\n",
    );
    assert!(
        check_workspace(tree.root(), &ws, false)
            .unwrap_err()
            .contains("unapproved 4-tuple")
    );

    tree.put(
        "crates/part/src/lib.rs",
        "fn slice() { let _ = FeatureSlice { id: \"part.extrude\", ribbon: Surface::NotApplicable(\"no default key\") }; }\n",
    );
    assert!(
        check_workspace(tree.root(), &ws, false)
            .unwrap_err()
            .contains("unapproved 4-tuple")
    );

    tree.put(
        "crates/part/src/lib.rs",
        "fn slice() { let _ = Surface::NotApplicable(\"no default key\"); }\n",
    );
    assert!(
        check_workspace(tree.root(), &ws, false)
            .unwrap_err()
            .contains("explicit `id` and surface")
    );
}
