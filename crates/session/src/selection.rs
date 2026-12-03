// SPDX-License-Identifier: GPL-2.0-only
//! Transient interactive selection; model references and presentation remain caller-owned.
mod ambient;
mod browser;
mod click;
mod filter;
mod set;
mod sketch;
mod surface_filter;
pub use ambient::{AmbientSelectionFilter, SelectionPriority};
pub use browser::{BrowserBodyPick, BrowserSketchPick};
pub use click::SelectionClickMode;
pub use filter::SelectionFilter;
pub use set::{Selectable, SelectionSet};
pub use sketch::{SketchPick, SketchPickTarget};
pub use surface_filter::{SURFACING_PICK_KINDS, SurfacePickFilter};

/// Internal desktop categories, not the public API's wire entity kinds.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum SelectionKind {
    Face,
    Edge,
    Vertex,
    Body,
    Feature,
    Profile,
    SketchEntity,
    WorkPlane,
    Sketch,
    WorkPoint,
    WorkAxis,
    Path,
    Occurrence,
    Constraint,
    Joint,
    Representation,
    ModelState,
    DrawingView,
    PointCloud,
    PointCloudPoint,
    MeshFace,
    SketchDimension,
    SketchConstraint,
    Curve,
    Surface,
    ControlVertex,
    Hull,
    TrimEdge,
    Construction,
}
