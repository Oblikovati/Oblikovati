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
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_name(Some("S3D".into())); }
    /// ```
    pub fn with_name(mut self, name: Option<String>) -> Self {
        self.name = name;
        self
    }

    /// Set visibility without modifying geometry.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_visible(true); }
    /// ```
    pub fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Set whether this 3D sketch is currently in active edit mode.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_editing(true); }
    /// ```
    pub fn with_editing(mut self, editing: bool) -> Self {
        self.extended.display.editing = editing;
        self
    }

    /// Return `true` when this 3D sketch is currently in active edit mode.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) -> bool { s.editing() }
    /// ```
    pub fn editing(&self) -> bool {
        self.extended.display.editing
    }

    /// Set dimension visibility without modifying geometry.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_dimensions_visible(false); }
    /// ```
    pub fn with_dimensions_visible(mut self, visible: bool) -> Self {
        self.extended.display.dimensions_visible = visible;
        self
    }

    /// Return whether dimensions are visible for this 3D sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) -> bool { s.dimensions_visible() }
    /// ```
    pub fn dimensions_visible(&self) -> bool {
        self.extended.display.dimensions_visible
    }

    /// Set the display color override without modifying geometry.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_color("#ff0000".into()); }
    /// ```
    pub fn with_color(mut self, color: String) -> Self {
        self.extended.display.color = color;
        self
    }

    /// Return the display color override string for this 3D sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) -> &str { s.color() }
    /// ```
    pub fn color(&self) -> &str {
        &self.extended.display.color
    }

    /// Set whether automatic solver updates are deferred for this 3D sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_defer_updates(true); }
    /// ```
    pub fn with_defer_updates(mut self, defer: bool) -> Self {
        self.extended.display.defer_updates = defer;
        self
    }

    /// Return whether automatic solver updates are deferred for this 3D sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) -> bool { s.defer_updates() }
    /// ```
    pub fn defer_updates(&self) -> bool {
        self.extended.display.defer_updates
    }

    /// Return the document-scoped sketch identifier.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.id(); }
    /// ```
    pub fn id(&self) -> DocumentSketchId {
        self.id
    }

    /// Return the optional display name of this 3D sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.name(); }
    /// ```
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Borrow all 3D sketch points.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.points(); }
    /// ```
    pub fn points(&self) -> &[SpatialSketchPoint] {
        &self.points
    }

    /// Borrow all 3D sketch line segments.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.lines(); }
    /// ```
    pub fn lines(&self) -> &[SpatialSketchLine] {
        &self.lines
    }

    /// Borrow all 3D sketch circular arcs.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.arcs(); }
    /// ```
    pub fn arcs(&self) -> &[SpatialSketchArc] {
        &self.arcs
    }

    /// Borrow entity IDs marked as 3D center points.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.center_points(); }
    /// ```
    pub fn center_points(&self) -> &[SketchEntityId] {
        &self.center_points
    }

    /// Return `true` when `id` is marked as a 3D center point.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.is_center_point(oblikovati_sketch::SketchEntityId(1)); }
    /// ```
    pub fn is_center_point(&self, id: SketchEntityId) -> bool {
        self.center_points.contains(&id)
    }

    /// Borrow all 3D sketch helical curves.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.helices(); }
    /// ```
    pub fn helices(&self) -> &[SpatialSketchHelix] {
        &self.helices
    }

    /// Look up one 3D sketch point by entity identifier.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.point(oblikovati_sketch::SketchEntityId(1)); }
    /// ```
    pub fn point(&self, id: SketchEntityId) -> Option<&SpatialSketchPoint> {
        self.points.iter().find(|point| point.id == id)
    }

    /// Look up one 3D sketch line by entity identifier.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.line(oblikovati_sketch::SketchEntityId(1)); }
    /// ```
    pub fn line(&self, id: SketchEntityId) -> Option<&SpatialSketchLine> {
        self.lines.iter().find(|line| line.id == id)
    }

    /// Return the resolved 3D endpoint coordinates of `line`.
    ///
    /// # Example
    /// ```ignore
    /// fn f(s: &oblikovati_sketch::Sketch3D, l: &oblikovati_sketch::legacy::spatial_sketch::SpatialSketchLine) { let _ = s.line_endpoints(l); }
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
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.constraints(); }
    /// ```
    pub fn constraints(&self) -> &[SpatialSketchCoincident] {
        &self.constraints
    }

    /// Borrow all 3D axis alignment constraints.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.axis_constraints(); }
    /// ```
    pub fn axis_constraints(&self) -> &[SpatialSketchAxisConstraint] {
        &self.axis_constraints
    }
}
