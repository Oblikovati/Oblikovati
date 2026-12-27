// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::{
    archguard::{check, check_workspace, dag, ratchets, step_checks::count_steps},
    cargo_tree::Metadata,
    coverage::{check_coverage, has_bdd_package, is_test_source},
    process::SystemRunner,
    tree::tests::FixtureTree,
};
use std::path::Path;

#[test]
fn exploit_6_raw_wire_method_literals_including_macros_are_rejected() {
    for bad in [
        "fn handle(m: &str) { match m { \"camera.get\" => {}, _ => {} } }\n",
        "fn run(bus: &Bus) { bus.dispatch(\"documents.create\"); }\n",
        "fn m(method: &str) -> bool { matches!(method, \"camera.get\") }\n",
        "impl FeatureSlice for S { fn wire_handler(&self) { let _ = \"sketch.addLine\"; } }\n",
        "fn handle(m: &str) { match m { \"appearances.list\" => {}, _ => {} } }\n",
        "fn handle(m: &str) { match m { \"colorSchemes.setActive\" => {}, _ => {} } }\n",
        "fn handle(m: &str) { match m { \"units.convert\" => {}, _ => {} } }\n",
        "fn handle(m: &str) { match m { \"model.assignAppearance\" => {}, _ => {} } }\n",
        "fn handle(m: &str) { match m { \"modelStates.list\" => {}, _ => {} } }\n",
        "fn handle(m: &str) { match m { \"partDesignViews.list\" => {}, _ => {} } }\n",
        "fn handle(m: &str) { match m { \"attributes.get\" => {}, _ => {} } }\n",
        "fn handle(m: &str) { match m { \"transaction.state\" => {}, _ => {} } }\n",
        "fn handle(m: &str) { match m { \"clientApps.list\" => {}, _ => {} } }\n",
        "fn handle(m: &str) { match m { \"commands.list\" => {}, _ => {} } }\n",
        "fn handle(m: &str) { match m { \"ribbon.list\" => {}, _ => {} } }\n",
        "fn handle(m: &str) { match m { \"ui.search\" => {}, _ => {} } }\n",
        "fn handle(m: &str) { match m { \"commandLine.submit\" => {}, _ => {} } }\n",
    ] {
        let tree = FixtureTree::new();
        empty_allowlist(&tree);
        tree.put("crates/part/src/lib.rs", bad);
        let pkg = make_pkg(
            &tree,
            "oblikovati-part",
            "crates/part",
            vec![],
            &bc_manifest("oblikovati-part"),
        );
        let err =
            check_workspace(tree.root(), &single_pkg_workspace(&tree, pkg), false).unwrap_err();
        assert!(err.contains("WireMethod"), "{bad}: {err}");
    }

    let tree = FixtureTree::new();
    empty_allowlist(&tree);
    tree.put(
        "crates/part/src/lib.rs",
        "use oblikovati_api::wire::METHOD_DOCUMENTS_CREATE;\nfn handle(m: &str) { if m == METHOD_DOCUMENTS_CREATE {} }\n",
    );
    let pkg = make_pkg(
        &tree,
        "oblikovati-part",
        "crates/part",
        vec![],
        &bc_manifest("oblikovati-part"),
    );
    check_workspace(tree.root(), &single_pkg_workspace(&tree, pkg), false).unwrap();
}

#[test]
fn exploit_7_coverage_excludes_in_tree_test_files_and_bdd_crate() {
    let tree = FixtureTree::new();
    let prod = make_pkg(&tree, "oblikovati-part", "crates/part", vec![], "");
    let bdd = make_pkg(&tree, "oblikovati-bdd", "crates/bdd", vec![], "");
    let ws = Metadata {
        workspace_root: tree.root().into(),
        workspace_members: vec![prod.id.clone(), bdd.id.clone()],
        packages: vec![prod, bdd],
    };
    assert!(has_bdd_package(&ws));
    let pkg_dir = tree.root().join("crates/part");
    for test_rel in [
        "tests/it.rs",
        "src/tests.rs",
        "src/foo/tests.rs",
        "src/foo/tests/bar.rs",
        "src/unit_tests/fake.rs",
        "src/extrude_tests.rs",
        "src/extrude_test.rs",
        "src/test_helpers.rs",
    ] {
        assert!(
            is_test_source(&pkg_dir, &pkg_dir.join(test_rel)),
            "{test_rel}"
        );
    }
    assert!(!is_test_source(&pkg_dir, &pkg_dir.join("src/extrude.rs")));

    let report = serde_json::json!({
        "data": [{
            "files": [
                {"filename": pkg_dir.join("src/extrude.rs"), "summary": {"lines": {"count": 100, "covered": 0}}},
                {"filename": pkg_dir.join("src/unit_tests/inflate.rs"), "summary": {"lines": {"count": 1000, "covered": 1000}}},
                {"filename": pkg_dir.join("src/extrude_tests.rs"), "summary": {"lines": {"count": 500, "covered": 500}}},
                {"filename": pkg_dir.join("src/tests.rs"), "summary": {"lines": {"count": 500, "covered": 500}}}
            ]
        }]
    })
    .to_string();
    let err = check_coverage(&report, &ws).unwrap_err();
    assert!(err.contains("0/100"), "{err}");
}

#[test]
fn exploit_8_dead_renderer_imgui_and_missing_unused_dep_lint_fail() {
    let tree = FixtureTree::new();
    empty_allowlist(&tree);
    tree.put("crates/viewport/src/lib.rs", "pub fn stub() {}\n");
    let vp = make_pkg(
        &tree,
        "oblikovati-viewport",
        "crates/viewport",
        vec![("martensite-vulkan", None), ("martensite-tkv3d", None)],
        "[package]\nname='oblikovati-viewport'\n",
    );
    let err = check_workspace(tree.root(), &single_pkg_workspace(&tree, vp), false).unwrap_err();
    assert!(
        err.contains("martensite_vulkan")
            && err.contains("martensite_tkv3d")
            && err.contains("OS windowing")
    );

    let t2 = FixtureTree::new();
    empty_allowlist(&t2);
    t2.put("crates/gui/src/lib.rs", "pub fn stub() {}\n");
    let gui = make_pkg(
        &t2,
        "oblikovati-gui",
        "crates/gui",
        vec![("imgui", None)],
        "[package]\nname='oblikovati-gui'\n",
    );
    assert!(
        check_workspace(t2.root(), &single_pkg_workspace(&t2, gui), false)
            .unwrap_err()
            .contains("`imgui`")
    );

    let t3 = FixtureTree::new();
    empty_allowlist(&t3);
    t3.put("crates/foundation/src/lib.rs", "");
    let f = make_pkg(
        &t3,
        "oblikovati-foundation",
        "crates/foundation",
        vec![],
        "[package]\nname='oblikovati-foundation'\n",
    );
    assert!(
        check_workspace(t3.root(), &single_pkg_workspace(&t3, f), false)
            .unwrap_err()
            .contains("unused_crate_dependencies")
    );
}

#[test]
fn exploit_9_and_10_epsilons_macro_epsilons_syn_steps_and_global_ratchets() {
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

    for bad in [
        "pub fn close(a: f64, b: f64) -> bool { (a - b).abs() < 1e-9 }\n",
        "pub fn close(a: f64) { dbg!(a < 1e-9); }\n",
    ] {
        tree.put("crates/part/src/lib.rs", bad);
        assert!(
            check_workspace(tree.root(), &ws, false)
                .unwrap_err()
                .contains("Precision")
        );
    }

    tree.put(
        "crates/part/src/lib.rs",
        "const NAMED_TOL: f64 = 1e-9;\npub fn close(a: f64, b: f64) -> bool { (a - b).abs() < NAMED_TOL }\n",
    );
    check_workspace(tree.root(), &ws, false).unwrap();

    // Global ratchets catch dropped METHOD_*, Cucumber steps, and .opd/.obk fixtures.
    let err = check_workspace(tree.root(), &ws, true).unwrap_err();
    assert!(
        err.contains("wired METHOD_* count dropped")
            && err.contains("Cucumber step-binding count dropped")
            && err.contains(".opd/.obk CAD fixture count dropped")
            && err.contains("function-limits.toml"),
        "{err}"
    );

    // syn step parser ignores comments and string literals.
    let src = r##"
        // #[given("commented out")]
        const FAKE: &str = "#[when(\"inside string\")]";
        #[given("a")]
        fn step_a() {}
        #[cucumber::when(expr = "b")]
        fn step_b() {}
        #[then("c")]
        fn step_c() {}
    "##;
    assert_eq!(count_steps(&syn::parse_file(src).unwrap()).bindings, 3);
}

#[test]
fn dag_cycle_and_malformed_allowlist_fail_cleanly() {
    let tree = FixtureTree::new();
    empty_allowlist(&tree);
    let a = make_pkg(
        &tree,
        "oblikovati-part",
        "crates/part",
        vec![("oblikovati-assembly", None)],
        &bc_manifest("oblikovati-part"),
    );
    let b = make_pkg(
        &tree,
        "oblikovati-assembly",
        "crates/assembly",
        vec![("oblikovati-part", None)],
        &bc_manifest("oblikovati-assembly"),
    );
    tree.put("crates/part/src/lib.rs", "");
    tree.put("crates/assembly/src/lib.rs", "");
    let ws = Metadata {
        workspace_root: tree.root().into(),
        workspace_members: vec![a.id.clone(), b.id.clone()],
        packages: vec![a, b],
    };
    assert!(
        check_workspace(tree.root(), &ws, false)
            .unwrap_err()
            .contains("cycle detected")
    );

    for bad_toml in [
        "[[entries]]\ncrate_name = \"\"\nslice = \"s\"\nsurface = \"ui_panel_spec\"\nreason = \"r\"\n",
        "[[entries]]\ncrate_name = \"oblikovati-unknown\"\nslice = \"s\"\nsurface = \"ui_panel_spec\"\nreason = \"r\"\n",
        "[[entries]]\ncrate_name = \"oblikovati-part\"\nslice = \"s\"\nsurface = \"bogus\"\nreason = \"r\"\n",
        "[[entries]]\ncrate_name = \"oblikovati-part\"\nslice = \"s\"\nsurface = \"ui_panel_spec\"\nreason = \"r\"\n[[entries]]\ncrate_name = \"oblikovati-part\"\nslice = \"s\"\nsurface = \"ui_panel_spec\"\nreason = \"r\"\n",
    ] {
        let t = FixtureTree::new();
        t.put("architecture/allowed-not-applicable.toml", bad_toml);
        assert!(dag::load_not_applicable(t.root()).is_err(), "{bad_toml}");
    }
}

#[test]
fn compiled_bdd_reachability_ignores_dead_orphans_and_enforces_bdd_hygiene() {
    let tree = FixtureTree::new();
    empty_allowlist(&tree);
    tree.put(
        "crates/bdd/Cargo.toml",
        "[package]\nname = \"oblikovati-bdd\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    );
    tree.put("crates/bdd/src/lib.rs", "mod active;\n");
    tree.put("crates/bdd/src/active.rs", "#[given(\"a\")] fn a() {}\n");
    tree.put(
        "crates/bdd/src/dead_orphan.rs",
        "#[given(\"b\")] fn b() {}\n#[when(\"c\")] fn c() {}\n",
    );
    let metrics =
        crate::archguard::bdd_reachability::count_compiled_crate(&tree.root().join("crates/bdd"))
            .unwrap();
    assert_eq!(metrics.files, 2, "dead_orphan.rs must not be counted");
    assert_eq!(
        metrics.steps.bindings, 1,
        "only active.rs binding should count"
    );

    let bdd_pkg = make_pkg(
        &tree,
        "oblikovati-bdd",
        "crates/bdd",
        vec![],
        "[package]\nname = \"oblikovati-bdd\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    );
    let err =
        check_workspace(tree.root(), &single_pkg_workspace(&tree, bdd_pkg), false).unwrap_err();
    assert!(
        err.contains("publish = false")
            && err.contains("unsafe_code")
            && err.contains("unused_crate_dependencies"),
        "{err}"
    );
}

#[test]
fn retired_legacy_crates_ratchet_blocks_reintroduction() {
    let tree = FixtureTree::new();
    tree.put("crates/model/src/lib.rs", "");
    let mut violations = Vec::new();
    ratchets::check_retired_legacy_crates(tree.root(), &mut violations);
    assert!(
        violations
            .iter()
            .any(|v| v.contains("crates/model") && v.contains("#4308")),
        "{violations:?}"
    );
}

#[test]
fn test_support_feature_in_manifest_is_rejected() {
    let tree = FixtureTree::new();
    empty_allowlist(&tree);
    tree.put("crates/addin-host/src/lib.rs", "");
    let pkg = make_pkg(
        &tree,
        "oblikovati-addin-host",
        "crates/addin-host",
        vec![],
        "[package]\nname = \"oblikovati-addin-host\"\n[features]\ntest-support = []\n",
    );
    let err = check_workspace(tree.root(), &single_pkg_workspace(&tree, pkg), false).unwrap_err();
    assert!(err.contains("test-support"), "{err}");
}

#[test]
fn pub_mod_test_backdoors_in_lib_rs_are_rejected() {
    for snippet in [
        "#[doc(hidden)]\npub mod test_fixture;\n",
        "#[cfg(test)]\npub mod test_context;\n",
    ] {
        let tree = FixtureTree::new();
        empty_allowlist(&tree);
        tree.put("crates/addin-host/src/lib.rs", snippet);
        let pkg = make_pkg(
            &tree,
            "oblikovati-addin-host",
            "crates/addin-host",
            vec![],
            "[package]\nname = \"oblikovati-addin-host\"\n",
        );
        let err =
            check_workspace(tree.root(), &single_pkg_workspace(&tree, pkg), false).unwrap_err();
        assert!(err.contains("white-box `pub mod test_"), "{snippet}: {err}");
    }

    let ok_tree = FixtureTree::new();
    empty_allowlist(&ok_tree);
    ok_tree.put(
        "crates/addin-host/src/lib.rs",
        "#[cfg(test)]\npub(crate) mod test_context;\n",
    );
    let ok_pkg = make_pkg(
        &ok_tree,
        "oblikovati-addin-host",
        "crates/addin-host",
        vec![],
        "[package]\nname = \"oblikovati-addin-host\"\n",
    );
    check_workspace(
        ok_tree.root(),
        &single_pkg_workspace(&ok_tree, ok_pkg),
        false,
    )
    .unwrap();
}

#[test]
fn live_repository_passes_hardened_archguard_with_all_ratchets() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    for &rel in ratchets::RETIRED_LEGACY_CRATES {
        assert!(
            !repo_root.join(rel).exists(),
            "{rel} must remain deleted (#4308)"
        );
    }
    let bdd =
        crate::archguard::bdd_reachability::count_compiled_crate(&repo_root.join("crates/bdd"))
            .unwrap();
    assert!(
        bdd.steps.bindings >= ratchets::MIN_BDD_STEP_BINDINGS,
        "crates/bdd bindings ({}) dropped below {}",
        bdd.steps.bindings,
        ratchets::MIN_BDD_STEP_BINDINGS
    );
    check(&repo_root, &SystemRunner).unwrap();
}
