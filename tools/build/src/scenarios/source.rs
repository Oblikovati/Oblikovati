// SPDX-License-Identifier: GPL-2.0-only
use crate::process::BuildResult;
use std::path::{Path, PathBuf};
pub(super) trait ScenarioSource {
    fn feature_paths(&mut self, root: &Path) -> BuildResult<Vec<PathBuf>>;
    fn read(&mut self, path: &Path) -> BuildResult<Vec<u8>>;
}
pub(super) struct NativeScenarioSource;

impl ScenarioSource for NativeScenarioSource {
    fn feature_paths(&mut self, root: &Path) -> BuildResult<Vec<PathBuf>> {
        let mut paths = Vec::new();
        let features_root = root.join("features");
        for entry in walkdir::WalkDir::new(&features_root)
            .follow_links(false)
            .into_iter()
        {
            let entry = entry.map_err(|cause| {
                format!("scenario root {root:?}: expected a readable feature tree: {cause}")
            })?;
            if entry.file_type().is_file()
                && entry
                    .path()
                    .extension()
                    .is_some_and(|extension| extension == "feature")
            {
                paths.push(entry.into_path());
            }
        }
        Ok(paths)
    }
    fn read(&mut self, path: &Path) -> BuildResult<Vec<u8>> {
        std::fs::read(path).map_err(|cause| {
            format!("scenario source {path:?}: expected readable feature bytes: {cause}")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::tests::FixtureTree;

    #[test]
    fn the_inventory_has_each_area_of_the_source() {
        let tree = FixtureTree::new();
        tree.put(
            "features/sketch/line/line.feature",
            "Feature: line\n  Scenario: draw\n",
        );
        tree.put(
            "features/advanced-surfacing/patch/patch.feature",
            "Feature: patch\n  Scenario: wip\n",
        );
        let mut paths = NativeScenarioSource.feature_paths(tree.root()).unwrap();
        paths.sort();
        assert_eq!(
            paths,
            vec![
                tree.root()
                    .join("features/advanced-surfacing/patch/patch.feature"),
                tree.root().join("features/sketch/line/line.feature"),
            ]
        );
    }
}
