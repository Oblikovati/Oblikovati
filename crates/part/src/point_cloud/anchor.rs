// SPDX-License-Identifier: GPL-2.0-only
//! Work points on a scan point, which follow each move and scale of the scan (#4432).
use super::{cloud::PointCloud, document::refused};
use crate::{
    document::PartDocument,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        work_point::{CloudAnchor, WorkPointConstruction, WorkPointDefinition},
    },
    vec3,
};
use oblikovati_foundation::DomainError;

impl PointCloud {
    fn place(&self, index: usize) -> Option<[f64; 3]> {
        let at = self.scan.samples.positions.get(index)?;
        Some(self.placement.to_model(*at))
    }

    /// The number of the scan point that is nearest to a place in the model.
    fn nearest(&self, wanted: [f64; 3]) -> Option<usize> {
        let positions = self.scan.samples.positions.iter().enumerate();
        let gaps = positions.map(|(index, at)| {
            let at = self.placement.to_model(*at);
            (index, vec3::dist(at, wanted))
        });
        let nearest = gaps.min_by(|a, b| a.1.total_cmp(&b.1));
        nearest.map(|(index, _)| index)
    }
}

impl PartDocument {
    /// The scan point that is nearest to `at`, for a work point that follows it.
    pub(crate) fn nearest_cloud_anchor(
        &self,
        cloud: &str,
        at: [f64; 3],
    ) -> Result<CloudAnchor, DomainError> {
        let scan = self.point_clouds().get(cloud).map_err(refused)?;
        let none = || {
            refused(format!(
                "point cloud {cloud:?}: expected a scan with points"
            ))
        };
        self.cloud_anchor(cloud, scan.nearest(at).ok_or_else(none)?)
    }

    /// The scan point with this number, for a work point that follows it.
    pub(crate) fn cloud_anchor(
        &self,
        cloud: &str,
        index: usize,
    ) -> Result<CloudAnchor, DomainError> {
        let anchor = self.placed_anchor(cloud, index);
        match anchor.resolve() {
            Ok(_) => Ok(anchor),
            Err(cause) => Err(refused(cause.to_string())),
        }
    }

    fn placed_anchor(&self, cloud: &str, index: usize) -> CloudAnchor {
        let scan = self.point_clouds().get(cloud).ok();
        CloudAnchor {
            cloud: cloud.to_owned(),
            index,
            place: scan.and_then(|scan| scan.place(index)),
        }
    }

    /// Give each work point on a scan its new place after a change of the scans.
    pub(super) fn follow_point_clouds(&mut self) -> Result<(), DomainError> {
        let moved: Vec<_> = self.moved_cloud_points().collect();
        for (id, anchor) in moved {
            let point = WorkPointDefinition::new(WorkPointConstruction::OnCloud(anchor));
            let point = point.map_err(|cause| refused(cause.to_string()))?;
            self.replace_feature(id, PartFeatureDefinition::WorkPoint(Box::new(point)))?;
        }
        Ok(())
    }

    fn moved_cloud_points(&self) -> impl Iterator<Item = (FeatureId, CloudAnchor)> + '_ {
        let features = self.features().features().iter();
        features.filter_map(|feature| {
            let PartFeatureDefinition::WorkPoint(point) = feature.definition() else {
                return None;
            };
            let WorkPointConstruction::OnCloud(anchor) = point.construction() else {
                return None;
            };
            let current = self.placed_anchor(&anchor.cloud, anchor.index);
            (current != *anchor).then(|| (feature.id(), current))
        })
    }
}
