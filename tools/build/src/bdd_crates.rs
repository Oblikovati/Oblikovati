// SPDX-License-Identifier: GPL-2.0-only
//! The crates of the live scenarios: the runner, the driver, and one crate for each area (#4429).
//!
//! A new area must have a line here and in `archguard::rules`. The two lists have one test.

use std::path::{Path, PathBuf};

/// The crate that connects all areas and has the programs in `tests/`.
pub(crate) const BDD_RUNNER: &str = "oblikovati-bdd";
/// The driver of the application, and the steps that more than one area uses.
pub(crate) const BDD_CORE: &str = "oblikovati-bdd-core";
/// The steps of one area each.
pub(crate) const BDD_AREAS: &[&str] = &[
    "oblikovati-bdd-application",
    "oblikovati-bdd-assembly",
    "oblikovati-bdd-drawing",
    "oblikovati-bdd-part",
    "oblikovati-bdd-sketch",
    "oblikovati-bdd-sketch3d",
    "oblikovati-bdd-surface",
];

/// The runner, the driver, and all areas.
pub(crate) fn bdd_packages() -> impl Iterator<Item = &'static str> {
    [BDD_RUNNER, BDD_CORE]
        .into_iter()
        .chain(BDD_AREAS.iter().copied())
}

/// These crates have only tests, thus no coverage limit applies to them.
///
/// # Example
/// ```ignore
/// assert!(is_bdd_package("oblikovati-bdd-sketch"));
/// ```
pub(crate) fn is_bdd_package(name: &str) -> bool {
    bdd_packages().any(|package| package == name)
}

/// The folders of these crates in `root`; a crate without a folder is not in the list.
pub(crate) fn bdd_crate_dirs(root: &Path) -> Vec<PathBuf> {
    let folder = |name: &str| {
        root.join("crates")
            .join(name.trim_start_matches("oblikovati-"))
    };
    let folders = bdd_packages().map(folder);
    folders
        .filter(|path| path.join("Cargo.toml").is_file())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{BDD_AREAS, bdd_crate_dirs, bdd_packages, is_bdd_package};
    use crate::archguard::rules::crate_rule;
    use std::path::Path;

    #[test]
    fn each_folder_of_the_live_scenarios_is_in_the_list() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let entries = std::fs::read_dir(root.join("crates")).unwrap();
        let names = entries.map(|entry| entry.unwrap().file_name().into_string().unwrap());
        let found: Vec<_> = names.filter(|name| name.starts_with("bdd")).collect();
        for name in &found {
            assert!(is_bdd_package(&format!("oblikovati-{name}")), "{name}");
        }
        assert_eq!(bdd_crate_dirs(&root).len(), found.len());
        assert_eq!(bdd_packages().count(), found.len());
    }

    #[test]
    fn no_area_can_use_another_area() {
        for area in BDD_AREAS {
            let rule = crate_rule(area).unwrap_or_else(|| panic!("{area}: expected a rule"));
            let other = rule.normal_deps.iter().find(|dep| BDD_AREAS.contains(dep));
            assert_eq!(other, None, "{area}");
        }
    }

    #[test]
    fn another_crate_is_not_a_crate_of_the_live_scenarios() {
        assert!(!is_bdd_package("oblikovati-sketch") && !is_bdd_package("oblikovati-bdd-legacy"));
    }
}
