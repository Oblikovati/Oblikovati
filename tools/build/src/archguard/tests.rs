// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::{
    archguard_rules::{AllowedNotApplicable, parse_allowed_not_applicable},
    cargo_tree::{Dependency, Metadata, Package},
    tree::tests::FixtureTree,
};

fn mock_package(tree: &FixtureTree, name: &str, rel_dir: &str, deps: &[&str]) -> Package {
    Package {
        id: name.into(),
        name: name.into(),
        manifest_path: tree.root().join(rel_dir).join("Cargo.toml"),
        license: Some("GPL-2.0-only".into()),
        targets: vec![],
        dependencies: deps
            .iter()
            .map(|dep| Dependency {
                name: (*dep).into(),
                source: None,
                path: None,
            })
            .collect(),
    }
}

fn mock_workspace(tree: &FixtureTree, packages: Vec<Package>) -> Metadata {
    let members = packages.iter().map(|pkg| pkg.id.clone()).collect();
    Metadata {
        workspace_root: tree.root().into(),
        workspace_members: members,
        packages,
    }
}

#[test]
fn valid_bounded_context_workspace_passes_archguard() {
    let tree = FixtureTree::new();
    tree.put("architecture/allowed-not-applicable.toml", "allow = []\n");
    tree.put(
        "crates/foundation/src/lib.rs",
        "// SPDX-License-Identifier: GPL-2.0-only\npub struct DocumentId(pub u64);\n",
    );
    tree.put(
        "crates/sketch/src/lib.rs",
        "// SPDX-License-Identifier: GPL-2.0-only\npub struct Sketch2D;\n",
    );
    let workspace = mock_workspace(
        &tree,
        vec![
            mock_package(
                &tree,
                "oblikovati-foundation",
                "crates/foundation",
                &["oblikovati-api"],
            ),
            mock_package(
                &tree,
                "oblikovati-sketch",
                "crates/sketch",
                &[
                    "oblikovati-foundation",
                    "oblikovati-parameters",
                    "oblikovati-storage",
                    "oblikovati-command-core",
                    "martensite-tkg2d",
                ],
            ),
        ],
    );
    assert!(check_with_workspaces(tree.root(), &[workspace]).is_ok());
}

#[test]
fn dag_gui_martensite_and_path_tests_violations_are_reported() {
    let tree = FixtureTree::new();
    tree.put("architecture/allowed-not-applicable.toml", "allow = []\n");
    tree.put(
        "crates/foundation/src/lib.rs",
        "use imgui::Ui;\n#[path = \"../tests/leak.rs\"]\nmod leak;\n",
    );
    tree.put("crates/head/src/lib.rs", "use martensite_tkbrep::Shape;\n");
    let workspace = mock_workspace(
        &tree,
        vec![
            mock_package(
                &tree,
                "oblikovati-foundation",
                "crates/foundation",
                &["oblikovati-part", "imgui"],
            ),
            mock_package(
                &tree,
                "oblikovati-head",
                "crates/head",
                &["martensite-tkbrep"],
            ),
        ],
    );
    let err = check_with_workspaces(tree.root(), &[workspace]).unwrap_err();
    for needle in [
        "not allowed by M50 Bounded-Context DAG",
        "GUI/ImGui imports are forbidden",
        "#[path = \"...tests/...\"] include(s)",
        "direct Martensite imports are restricted",
        "imports martensite_* modeling symbols directly",
    ] {
        assert!(err.contains(needle), "missing {needle:?} in:\n{err}");
    }
}

#[test]
fn facade_pub_ceiling_and_not_applicable_allowlist_are_enforced() {
    let tree = FixtureTree::new();
    tree.put(
        "architecture/allowed-not-applicable.toml",
        r#"
[[allow]]
slice = "Part.DeleteBody"
surface = "property_panel"
reason = "immediate browser context action without a dialog"
"#,
    );
    let mut big_lib = String::new();
    for index in 0..31 {
        big_lib.push_str(&format!("pub struct Export{index};\n"));
    }
    tree.put("crates/storage/src/lib.rs", &big_lib);
    tree.put(
        "crates/part/src/slice.rs",
        "fn x() { let _ = Surface::NotApplicable(\"todo later\"); let _ = Surface::NotApplicable(\"unlisted reason\"); }\n",
    );
    let workspace = mock_workspace(
        &tree,
        vec![
            mock_package(
                &tree,
                "oblikovati-storage",
                "crates/storage",
                &["oblikovati-foundation"],
            ),
            mock_package(
                &tree,
                "oblikovati-part",
                "crates/part",
                &["oblikovati-foundation"],
            ),
        ],
    );
    let err = check_with_workspaces(tree.root(), &[workspace]).unwrap_err();
    assert!(err.contains("exposes 31 pub items: ceiling is 30"), "{err}");
    assert!(err.contains("forbidden placeholder \"todo\""), "{err}");
    assert!(
        err.contains("is not registered in architecture/allowed-not-applicable.toml"),
        "{err}"
    );
}

#[test]
fn parse_allowlist_accepts_valid_entries_and_rejects_placeholders() {
    let ok = parse_allowed_not_applicable(
        r#"
[[allow]]
slice = "Part.DeleteBody"
surface = "property_panel"
reason = "executes immediately from browser selection"
"#,
    )
    .unwrap();
    assert_eq!(
        ok,
        vec![AllowedNotApplicable {
            slice: "Part.DeleteBody".into(),
            surface: "property_panel".into(),
            reason: "executes immediately from browser selection".into(),
        }]
    );
    let bad = parse_allowed_not_applicable(
        r#"
[[allow]]
slice = "Part.Loft"
surface = "wire"
reason = "TODO wire later"
"#,
    )
    .unwrap_err();
    assert!(bad.contains("forbidden placeholder"), "{bad}");
}

#[test]
fn top_level_pub_counter_handles_grouped_reexports_and_ignores_private_items() {
    let sample = r#"
// pub struct CommentedOut;
pub(crate) struct CrateOnly;
pub mod submodule;
pub struct Alpha {
    pub field: u32,
}
pub use inner::{Beta, Gamma, self};
pub use leaf::Delta;
pub fn epsilon() {}
"#;
    assert_eq!(count_top_level_pub_exports(sample), 5);
}
