// SPDX-License-Identifier: GPL-2.0-only
use crate::process::BuildResult;
use std::path::{Path, PathBuf};
pub(super) trait ScenarioSource {
    fn feature_paths(&mut self, root: &Path) -> BuildResult<Vec<PathBuf>>;
    fn read(&mut self, path: &Path) -> BuildResult<Vec<u8>>;
}
pub(super) struct NativeScenarioSource;
const IGNORED_AREAS: &[&str] = &["advanced-surfacing"];

fn is_ignored_area(features_root: &Path, path: &Path) -> bool {
    path.strip_prefix(features_root)
        .ok()
        .and_then(|rel| rel.components().next())
        .and_then(|first| first.as_os_str().to_str())
        .is_some_and(|area| IGNORED_AREAS.contains(&area))
}

impl ScenarioSource for NativeScenarioSource {
    fn feature_paths(&mut self, root: &Path) -> BuildResult<Vec<PathBuf>> {
        let mut paths = Vec::new();
        let features_root = root.join("features");
        for entry in walkdir::WalkDir::new(&features_root)
            .follow_links(false)
            .into_iter()
            .filter_entry(|entry| !is_ignored_area(&features_root, entry.path()))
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
    fn ignores_wip_advanced_surfacing_area() {
        let tree = FixtureTree::new();
        tree.put(
            "features/sketch/line/line.feature",
            "Feature: line\n  Scenario: draw\n",
        );
        tree.put(
            "features/advanced-surfacing/patch/patch.feature",
            "Feature: patch\n  Scenario: wip\n",
        );
        let paths = NativeScenarioSource.feature_paths(tree.root()).unwrap();
        assert_eq!(
            paths,
            vec![tree.root().join("features/sketch/line/line.feature")]
        );
    }
}
