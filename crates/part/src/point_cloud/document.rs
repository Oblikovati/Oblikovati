// SPDX-License-Identifier: GPL-2.0-only
//! The attached scans as a part of the document.

use super::{cloud::PointCloud, wire};
use crate::{document::PartDocument, surfacing::curve_tools::plane_through};
use oblikovati_api::wire::{PointCloudInfo, ViewportPickedEvent};
use oblikovati_foundation::DomainError;
use std::sync::Arc;

impl PartDocument {
    /// Attach the content of a scan file. An empty `name` gets the first free name.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let mut part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let info = part.attach_point_cloud("", "scan.xyz", b"0 0 0\n10 0 0\n".to_vec()).unwrap();
    /// assert_eq!((info.name.as_str(), info.total_point_count), ("Cloud1", 2));
    /// ```
    pub fn attach_point_cloud(
        &mut self,
        name: &str,
        source: &str,
        bytes: Vec<u8>,
    ) -> Result<PointCloudInfo, DomainError> {
        let clouds = self.point_clouds_mut();
        let info = clouds.attach(name, source, bytes).map(wire::cloud_info);
        let info = info.map_err(refused)?;
        self.mark_mutated();
        self.follow_point_clouds()?;
        Ok(info)
    }

    /// Each attached scan, and why it has no points when its saved content cannot be read.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let mut part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// part.attach_point_cloud("A", "a.xyz", b"0 0 0\n".to_vec()).unwrap();
    /// assert!(part.point_cloud_reports()[0].1.is_none());
    /// ```
    pub fn point_cloud_reports(&self) -> Vec<(PointCloudInfo, Option<String>)> {
        let clouds = self.point_clouds().list().iter();
        let report = |cloud| (wire::cloud_info(cloud), PointCloud::issue(cloud));
        clouds.map(report).collect()
    }

    /// Answer a `pointClouds.*` question; `None` for a method that changes the document.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let reply = part.query_point_clouds("pointClouds.list", "{}").unwrap();
    /// assert_eq!(reply.unwrap(), r#"{"pointClouds":[]}"#);
    /// ```
    pub fn query_point_clouds(
        &self,
        method: &str,
        json: &str,
    ) -> Option<Result<String, DomainError>> {
        wire::query(self.point_clouds(), method, json)
    }

    /// Do a `pointClouds.*` change; `None` for a method that needs a file or a work plane.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let mut part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let reply = part.edit_point_clouds("pointClouds.delete", r#"{"name":"Cloud1"}"#).unwrap();
    /// assert!(reply.unwrap().contains(r#""deleted":false"#));
    /// ```
    pub fn edit_point_clouds(
        &mut self,
        method: &str,
        json: &str,
    ) -> Option<Result<String, DomainError>> {
        let before = Arc::clone(self.point_clouds().stamp());
        let reply = wire::edit(self.point_clouds_mut(), method, json)?;
        if !Arc::ptr_eq(&before, self.point_clouds().stamp()) {
            self.mark_mutated();
            if let Err(cause) = self.follow_point_clouds() {
                return Some(Err(cause));
            }
        }
        Some(reply)
    }

    /// The center and the unit normal of the best plane through the cropped points of a cloud.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let mut part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// part.attach_point_cloud("A", "a.xyz", b"0 0 5\n9 0 5\n0 9 5\n".to_vec()).unwrap();
    /// let (_, normal) = part.point_cloud_plane("A").unwrap();
    /// assert!(normal[2] > 0.999);
    /// ```
    pub fn point_cloud_plane(&self, name: &str) -> Result<([f64; 3], [f64; 3]), DomainError> {
        let cloud = self.point_clouds().get(name).map_err(refused)?;
        let points: Vec<[f64; 3]> = cloud.cropped().map(|(_, at)| at).collect();
        let plane = plane_through(&points);
        plane.map_err(|cause| refused(format!("point cloud {name:?}: {cause}")))
    }

    /// The identity of the attached scans and their settings, or `None` without a scan. It is the
    /// same object as long as the view shows the same points.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(part.point_cloud_stamp().is_none());
    /// ```
    pub fn point_cloud_stamp(&self) -> Option<Arc<()>> {
        let clouds = self.point_clouds();
        (!clouds.list().is_empty()).then(|| Arc::clone(clouds.stamp()))
    }

    /// Give each shown point of the visible clouds to `draw`: the place in the model and the sRGB
    /// color.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let mut part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// part.attach_point_cloud("A", "a.xyz", b"10 0 0 255 0 0\n".to_vec()).unwrap();
    /// part.draw_point_clouds(&mut |at, color| assert_eq!((at, color), ([1., 0., 0.], [255, 0, 0])));
    /// ```
    pub fn draw_point_clouds(&self, draw: &mut dyn FnMut([f64; 3], [u8; 3])) {
        let clouds = self.point_clouds().list().iter();
        for cloud in clouds.filter(|cloud| cloud.visible) {
            let color = cloud.color();
            cloud
                .displayed()
                .for_each(|(index, at)| draw(at, color(index)));
        }
    }

    /// The first shown point near a view line, and its distance in lengths of the direction.
    /// `line` is the origin and the direction, `spans` are the visible parts of the line, and the
    /// radius around the line at distance `t` is `aperture[0] + aperture[1] * t`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let mut part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// part.attach_point_cloud("A", "a.xyz", b"50 0 0\n0 0 0\n".to_vec()).unwrap();
    /// let line = [[0., 0., 9.], [0., 0., -1.]];
    /// let (event, _) = part.pick_point_cloud(line, &[([0., 99.], false)], [0.1, 0.]).unwrap();
    /// assert_eq!((event.point_cloud.as_str(), event.point_indices), ("A", Some(vec![1])));
    /// ```
    pub fn pick_point_cloud(
        &self,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Option<(ViewportPickedEvent, f64)> {
        let (name, (index, point, distance)) = self.point_clouds().hit(line, spans, aperture)?;
        let event = ViewportPickedEvent {
            point,
            point_cloud: name.to_owned(),
            point_indices: Some(vec![index as i64]),
            ..ViewportPickedEvent::default()
        };
        Some((event, distance))
    }
}

pub(super) fn refused(cause: String) -> DomainError {
    crate::features::wire_helpers::wire_err("point cloud", cause)
}
