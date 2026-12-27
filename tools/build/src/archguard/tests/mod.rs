// SPDX-License-Identifier: GPL-2.0-only

mod function_limits;
mod ratchets;
mod step_checks;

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
fn exploit_1_unknown_crate_m50_dag_and_black_box_bdd_rules() {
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

    // Valid M50 crates pass (storage, foundation->solve, parameters->storage+command-core).
    for (crate_name, deps) in [
        ("oblikovati-storage", vec![("oblikovati-foundation", None)]),
        ("oblikovati-foundation", vec![("oblikovati-solve", None)]),
        (
            "oblikovati-parameters",
            vec![
                ("oblikovati-storage", None),
                ("oblikovati-command-core", None),
            ],
        ),
        ("oblikovati-bdd", vec![("oblikovati-api", None)]),
    ] {
        let t = FixtureTree::new();
        empty_allowlist(&t);
        t.put("crates/pkg/src/lib.rs", "");
        let manifest = if crate_name == "oblikovati-bdd" {
            "[package]\nname = \"oblikovati-bdd\"\npublish = false\n[lints.rust]\nunsafe_code = \"forbid\"\nunused_crate_dependencies = \"deny\"\n".into()
        } else {
            bc_manifest(crate_name)
        };
        let pkg = make_pkg(&t, crate_name, "crates/pkg", deps, &manifest);
        check_workspace(t.root(), &single_pkg_workspace(&t, pkg), false).unwrap();
    }

    // Forbidden normal/dev edges and white-box BDD imports fail closed.
    for (crate_name, dep, kind) in [
        ("oblikovati-gui", "oblikovati-assets", None),
        ("oblikovati-gui", "oblikovati-part", Some("dev")),
        ("oblikovati-viewport", "oblikovati-part", None),
        ("oblikovati-head", "oblikovati-part", None),
        ("oblikovati-foundation", "martensite-tkbrep", None),
        ("oblikovati-foundation", "imgui", Some("dev")),
        ("oblikovati-part", "oblikovati-gui", None),
        ("oblikovati-bdd", "oblikovati-part", None),
        ("oblikovati-bdd", "oblikovati-model", Some("dev")),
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
fn exploit_2_facade_rejects_pub_mod_extern_crate_glob_macros_and_ceiling() {
    let tree = FixtureTree::new();
    empty_allowlist(&tree);
    let pkg = make_pkg(
        &tree,
        "oblikovati-parameters",
        "crates/parameters",
        vec![],
        &bc_manifest("oblikovati-parameters"),
    );
    let ws = single_pkg_workspace(&tree, pkg);

    for (src, expected) in [
        ("pub mod internal;\n", "pub mod internal"),
        ("pub extern crate serde;\n", "pub extern crate serde"),
        ("mod internal;\npub use internal::*;\n", "wildcard glob"),
        ("expose_all!();\n", "unannotated macro invocation"),
    ] {
        tree.put("crates/parameters/src/lib.rs", src);
        let err = check_workspace(tree.root(), &ws, false).unwrap_err();
        assert!(err.contains(expected), "{src}: {err}");
    }

    let ceiling = super::rules::crate_rule("oblikovati-parameters")
        .unwrap()
        .max_facade_items;
    let items = (0..=ceiling)
        .map(|i| format!("Item{i}"))
        .collect::<Vec<_>>()
        .join(", ");
    tree.put(
        "crates/parameters/src/lib.rs",
        &format!("mod internal;\npub use internal::{{{items}}};\n"),
    );
    let err = check_workspace(tree.root(), &ws, false).unwrap_err();
    assert!(
        err.contains(&format!(
            "exports {} public items; ceiling is {ceiling}",
            ceiling + 1
        )),
        "{err}"
    );

    tree.put(
        "crates/parameters/src/lib.rs",
        "pub(crate) mod internal;\npub use internal::{A, B};\npub struct S;\npub enum E {}\npub fn f() {}\npub trait T {}\npub type Ty = u8;\npub const C: u8 = 1;\npub static ST: u8 = 1;\n#[macro_export]\nmacro_rules! m { () => {}; }\n",
    );
    check_workspace(tree.root(), &ws, false).unwrap();
}

#[test]
fn facade_rejects_subtree_allow_dead_code_on_non_test_modules() {
    let tree = FixtureTree::new();
    empty_allowlist(&tree);
    let pkg = make_pkg(
        &tree,
        "oblikovati-part",
        "crates/part",
        vec![],
        &bc_manifest("oblikovati-part"),
    );
    let ws = single_pkg_workspace(&tree, pkg);

    for (src, expected) in [
        ("#[allow(dead_code)]\nmod surfacing;\n", "mod surfacing"),
        (
            "#[allow(dead_code, unused_imports)]\nmod surfacing;\n",
            "mod surfacing",
        ),
        (
            "#[allow(unused_imports, dead_code)]\npub(crate) mod internal;\n",
            "mod internal",
        ),
        (
            "#[cfg_attr(not(test), allow(dead_code))]\nmod surfacing;\n",
            "mod surfacing",
        ),
        (
            "#![allow(dead_code)]\nmod internal;\n",
            "crate-level #![allow(dead_code)]",
        ),
    ] {
        tree.put("crates/part/src/lib.rs", src);
        let err = check_workspace(tree.root(), &ws, false).unwrap_err();
        assert!(err.contains(expected), "{src}: {err}");
    }

    // Test-only modules and unrelated lint allowances remain permitted.
    tree.put(
        "crates/part/src/lib.rs",
        "#[cfg(test)]\n#[allow(dead_code)]\nmod tests;\n#[allow(clippy::too_many_arguments)]\nmod internal;\n",
    );
    check_workspace(tree.root(), &ws, false).unwrap();
}

#[test]
fn exploit_3_qualified_paths_macros_and_oblikovati_gui_are_caught() {
    for (crate_name, source) in [
        (
            "oblikovati-foundation",
            "pub fn leak() { let _ = martensite_tkbrep::make(); }\n",
        ),
        ("oblikovati-part", "pub fn ui(_: ::imgui::Ui) {}\n"),
        (
            "oblikovati-part",
            "pub fn ui() { oblikovati_gui::draw(); }\n",
        ),
        ("oblikovati-foundation", "extern crate martensite_tkmath;\n"),
        (
            "oblikovati-foundation",
            "pub fn m() { let _ = vec![martensite_tkbrep::make()]; }\n",
        ),
        (
            "oblikovati-part",
            "pub fn m() { let _ = dbg!(oblikovati_gui::panel()); }\n",
        ),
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
fn exploit_4_path_escapes_and_inline_cfg_test_blocks_are_caught() {
    for (source, expected) in [
        (
            "#[path = r\"../tests/hidden.rs\"]\nmod hidden;\n",
            "PathEscape",
        ),
        (
            "#[cfg_attr(test, path = \"../tests/hidden.rs\")]\nmod hidden;\n",
            "PathEscape",
        ),
        ("include!(\"../tests/hidden.rs\");\n", "PathEscape"),
        (
            "include!(concat!(env!(\"OUT_DIR\"), \"/gen.rs\"));\n",
            "PathEscape",
        ),
        (
            "#[cfg(test)]\nmod inline_tests { fn fake() {} }\n",
            "InlineCfgTest",
        ),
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
        assert!(err.contains(expected), "{source}: {err}");
    }

    // External #[cfg(test)] mod tests; is allowed.
    let tree = FixtureTree::new();
    empty_allowlist(&tree);
    tree.put("crates/foundation/src/lib.rs", "#[cfg(test)]\nmod tests;\n");
    tree.put("crates/foundation/src/tests.rs", "fn ok() {}\n");
    let pkg = make_pkg(
        &tree,
        "oblikovati-foundation",
        "crates/foundation",
        vec![],
        &bc_manifest("oblikovati-foundation"),
    );
    check_workspace(tree.root(), &single_pkg_workspace(&tree, pkg), false).unwrap();
}

#[test]
fn exploit_5_feature_slice_trait_not_applicable_and_alias_bypasses() {
    let tree = FixtureTree::new();
    tree.put(
        "architecture/allowed-not-applicable.toml",
        "[[entries]]\ncrate_name = \"oblikovati-part\"\nslice = \"ExtrudeSlice\"\nsurface = \"ui_panel_spec\"\nreason = \"headless only\"\n",
    );
    let pkg = make_pkg(
        &tree,
        "oblikovati-part",
        "crates/part",
        vec![],
        &bc_manifest("oblikovati-part"),
    );
    let ws = single_pkg_workspace(&tree, pkg);

    // Valid FeatureSlice trait impl and pattern match on Surface::NotApplicable pass.
    tree.put(
        "crates/part/src/lib.rs",
        "impl FeatureSlice for ExtrudeSlice { fn ui_panel_spec(&self) { let s = Surface::NotApplicable(\"headless only\"); match s { Surface::NotApplicable(_) => {}, _ => {} } } }\n",
    );
    check_workspace(tree.root(), &ws, false).unwrap();

    // Every bypass attempt fails (including Pat::Const expressions nested inside a pattern).
    for (bad, expected) in [
        (
            "fn sneaky(x: Surface<()>) { match x { const { Surface::NotApplicable(\"todo\") } => {}, _ => {} } }\n",
            "requires explicit FeatureSlice/CommandSlice context",
        ),
        (
            "fn sneaky(x: Option<&str>) { match x { const { Some(Surface::NotApplicable) } => {}, _ => {} } }\n",
            "unvalidated NotApplicable path",
        ),
        (
            "const R: &str = \"headless only\";\nimpl FeatureSlice for ExtrudeSlice { fn ui_panel_spec(&self) { let _ = Surface::NotApplicable(R); } }\n",
            "non-literal",
        ),
        (
            "impl FeatureSlice for RevolveSlice { fn ui_panel_spec(&self) { let _ = Surface::NotApplicable(\"headless only\"); } }\n",
            "unapproved 4-tuple",
        ),
        (
            "impl FeatureSlice for ExtrudeSlice { fn start_tool(&self) { let _ = Surface::NotApplicable(\"headless only\"); } }\n",
            "unapproved 4-tuple",
        ),
        (
            "use oblikovati_command_core::Surface::NotApplicable;\nfn sneaky() { let _ = NotApplicable(\"todo\"); }\n",
            "NotApplicable",
        ),
        (
            "type S<T> = Surface<T>;\nfn sneaky() { let _ = S::NotApplicable(\"todo\"); }\n",
            "NotApplicable",
        ),
        (
            "fn sneaky(x: Option<&str>) { let _ = x.map(Surface::NotApplicable); }\n",
            "unvalidated NotApplicable path",
        ),
        (
            "impl FeatureSlice for ExtrudeSlice { fn ui_panel_spec(&self) { let _ = vec![Surface::NotApplicable(\"headless only\")]; } }\n",
            "inside macro tokens",
        ),
    ] {
        tree.put("crates/part/src/lib.rs", bad);
        let err = check_workspace(tree.root(), &ws, false).unwrap_err();
        assert!(err.contains(expected), "{bad}: {err}");
    }
}

#[test]
fn legacy_bridge_is_retired_across_all_crates() {
    let sketch_rule = rules::crate_rule("oblikovati-sketch").expect("sketch rule");
    assert!(sketch_rule.enforces_bc_strict());
    assert!(sketch_rule.enforces_cad_precision());
    assert_eq!(sketch_rule.max_facade_items, 35);
    assert!(rules::crate_rule("oblikovati-model").is_none());

    // No crate may import or reference `oblikovati_*::legacy`.
    for (crate_name, dir) in [
        ("oblikovati-part", "crates/part"),
        ("oblikovati-gui", "crates/gui"),
        ("oblikovati-head", "crates/head"),
    ] {
        let tree = FixtureTree::new();
        empty_allowlist(&tree);
        tree.put(
            &format!("{dir}/src/lib.rs"),
            "use oblikovati_sketch::legacy::sketch::Sketch2D;\n",
        );
        let pkg = make_pkg(&tree, crate_name, dir, vec![], &bc_manifest(crate_name));
        let err =
            check_workspace(tree.root(), &single_pkg_workspace(&tree, pkg), false).unwrap_err();
        assert!(err.contains("LegacyBridge"), "{crate_name}: {err}");
    }

    // `oblikovati-sketch` rejects even `#[doc(hidden)] pub mod legacy` now that bridges are retired.
    let tree = FixtureTree::new();
    empty_allowlist(&tree);
    tree.put(
        "crates/sketch/src/lib.rs",
        "#[doc(hidden)]\npub mod legacy {}\n",
    );
    let pkg = make_pkg(
        &tree,
        "oblikovati-sketch",
        "crates/sketch",
        vec![],
        &bc_manifest("oblikovati-sketch"),
    );
    let ws = single_pkg_workspace(&tree, pkg);
    let err = check_workspace(tree.root(), &ws, false).unwrap_err();
    assert!(err.contains("unrestricted `pub mod legacy`"), "{err}");
}
