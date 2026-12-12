// SPDX-License-Identifier: GPL-2.0-only
//! Read accessors and metadata builders on [`SpatialSketch`].

use super::{
    DocumentSketchId, SketchEntityId, SpatialSketch, SpatialSketchArc, SpatialSketchAxisConstraint,
    SpatialSketchCoincident, SpatialSketchHelix, SpatialSketchLine, SpatialSketchPoint,
};

impl SpatialSketch {
    /// Rename the sketch without modifying geometry.
    ///
    /// # Example
    /// ```no_run
    /// // let renamed = sketch.with_name(Some("3D Sketch1".into()));
    /// ```
    pub fn with_name(mut self, name: Option<String>) -> Self {
        self.name = name;
        self
    }

    /// Set visibility without modifying geometry.
    ///
    /// # Example
    /// ```no_run
    /// // let hidden = sketch.with_visible(false);
    /// ```
    pub fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Return the document-scoped sketch identifier.
    ///
    /// # Example
    /// ```no_run
    /// // let id = sketch.id();
    /// ```
    pub fn id(&self) -> DocumentSketchId {
        self.id
    }

    /// Return the optional display name of this 3D sketch.
    ///
    /// # Example
    /// ```no_run
    /// // let name = sketch.name();
    /// ```
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Borrow all 3D sketch points.
    ///
    /// # Example
    /// ```no_run
    /// // let pts = sketch.points();
    /// ```
    pub fn points(&self) -> &[SpatialSketchPoint] {
        &self.points
    }

    /// Borrow all 3D sketch line segments.
    ///
    /// # Example
    /// ```no_run
    /// // let lines = sketch.lines();
    /// ```
    pub fn lines(&self) -> &[SpatialSketchLine] {
        &self.lines
    }

    /// Borrow all 3D sketch circular arcs.
    ///
    /// # Example
    /// ```no_run
    /// // let arcs = sketch.arcs();
    /// ```
    pub fn arcs(&self) -> &[SpatialSketchArc] {
        &self.arcs
    }

    /// Borrow entity IDs marked as 3D center points.
    ///
    /// # Example
    /// ```no_run
    /// // let centers = sketch.center_points();
    /// ```
    pub fn center_points(&self) -> &[SketchEntityId] {
        &self.center_points
    }

    /// Return `true` when `id` is marked as a 3D center point.
    ///
    /// # Example
    /// ```no_run
    /// // let flag = sketch.is_center_point(id);
    /// ```
    pub fn is_center_point(&self, id: SketchEntityId) -> bool {
        self.center_points.contains(&id)
    }

    /// Borrow all 3D sketch helical curves.
    ///
    /// # Example
    /// ```no_run
    /// // let helices = sketch.helices();
    /// ```
    pub fn helices(&self) -> &[SpatialSketchHelix] {
        &self.helices
    }

    /// Look up one 3D sketch point by entity identifier.
    ///
    /// # Example
    /// ```no_run
    /// // let pt = sketch.point(id);
    /// ```
    pub fn point(&self, id: SketchEntityId) -> Option<&SpatialSketchPoint> {
        self.points.iter().find(|point| point.id == id)
    }

    /// Look up one 3D sketch line by entity identifier.
    ///
    /// # Example
    /// ```no_run
    /// // let line = sketch.line(id);
    /// ```
    pub fn line(&self, id: SketchEntityId) -> Option<&SpatialSketchLine> {
        self.lines.iter().find(|line| line.id == id)
    }

    /// Return the resolved 3D endpoint coordinates of `line`.
    ///
    /// # Example
    /// ```no_run
    /// // let endpoints = sketch.line_endpoints(line);
    /// ```
    pub fn line_endpoints(&self, line: &SpatialSketchLine) -> Option<([f64; 3], [f64; 3])> {
        let a = self.point(line.endpoints[0])?.position;
        let b = self.point(line.endpoints[1])?.position;
        Some((a, b))
    }

    /// Borrow all 3D coincident constraints.
    ///
    /// # Example
    /// ```no_run
    /// // let cs = sketch.constraints();
    /// ```
    pub fn constraints(&self) -> &[SpatialSketchCoincident] {
        &self.constraints
    }

    /// Borrow all 3D axis alignment constraints.
    ///
    /// # Example
    /// ```no_run
    /// // let axis_cs = sketch.axis_constraints();
    /// ```
    pub fn axis_constraints(&self) -> &[SpatialSketchAxisConstraint] {
        &self.axis_constraints
    }
}
