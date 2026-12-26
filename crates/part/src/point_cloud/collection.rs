// SPDX-License-Identifier: GPL-2.0-only
//! All scans of a part.

use super::{
    cloud::{CloudHit, PointCloud, Scan, free_name},
    samples::decode,
};
use std::sync::Arc;

/// The attached scans in the order of their attachment.
#[derive(Clone, Debug, Default)]
pub(crate) struct PointClouds {
    clouds: Vec<PointCloud>,
    /// The identity of this content; undo brings the earlier one back.
    stamp: Arc<()>,
}

impl PointClouds {
    pub(super) fn restored(clouds: Vec<PointCloud>) -> Self {
        Self {
            clouds,
            stamp: Arc::default(),
        }
    }

    pub(super) fn list(&self) -> &[PointCloud] {
        &self.clouds
    }

    pub(super) fn stamp(&self) -> &Arc<()> {
        &self.stamp
    }

    pub(super) fn get(&self, name: &str) -> Result<&PointCloud, String> {
        let found = self.clouds.iter().find(|cloud| cloud.name == name);
        found.ok_or_else(|| self.unknown(name))
    }

    /// Attach a scan file. An empty name gets the first free name `Cloud1`, `Cloud2`, and so on.
    pub(super) fn attach(
        &mut self,
        name: &str,
        source: &str,
        bytes: Vec<u8>,
    ) -> Result<&PointCloud, String> {
        let name = self.name_for(name.trim())?;
        let samples = decode(source, &bytes)?;
        let scan = Scan {
            source: source.to_owned(),
            bytes,
            samples,
            issue: None,
        };
        let place = self.clouds.len();
        self.clouds.push(PointCloud::new(name, scan));
        self.stamp = Arc::default();
        Ok(&self.clouds[place])
    }

    /// The name of a new cloud. An empty name gets the first free number.
    fn name_for(&self, name: &str) -> Result<String, String> {
        let taken = |name: &str| self.clouds.iter().any(|cloud| cloud.name == name);
        if name.is_empty() {
            return Ok(free_name("Cloud", taken));
        }
        if taken(name) {
            return Err(format!(
                "name {name:?}: expected a name that no point cloud has"
            ));
        }
        Ok(name.to_owned())
    }

    /// Change one cloud. A refused change must leave the document through its undo step.
    pub(super) fn change<R>(
        &mut self,
        name: &str,
        edit: impl FnOnce(&mut PointCloud) -> Result<R, String>,
    ) -> Result<(R, &PointCloud), String> {
        let unknown = self.unknown(name);
        let found = self.clouds.iter_mut().find(|cloud| cloud.name == name);
        let cloud = found.ok_or(unknown)?;
        let result = edit(cloud)?;
        cloud.recount();
        self.stamp = Arc::default();
        Ok((result, cloud))
    }

    /// False when no cloud has this name.
    pub(super) fn delete(&mut self, name: &str) -> bool {
        let before = self.clouds.len();
        self.clouds.retain(|cloud| cloud.name != name);
        let deleted = self.clouds.len() < before;
        if deleted {
            self.stamp = Arc::default();
        }
        deleted
    }

    /// The first point on a view line, and the name of its cloud.
    pub(super) fn hit(
        &self,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Option<(&str, CloudHit)> {
        let visible = self.clouds.iter().filter(|cloud| cloud.visible);
        let hits = visible.filter_map(|cloud| {
            let hit = cloud.hit(line, spans, aperture)?;
            Some((cloud.name.as_str(), hit))
        });
        hits.min_by(|a, b| a.1.2.total_cmp(&b.1.2))
    }

    fn unknown(&self, name: &str) -> String {
        let names: Vec<&str> = self.clouds.iter().map(|cloud| &*cloud.name).collect();
        format!("point cloud {name:?}: expected one of {names:?}")
    }
}
