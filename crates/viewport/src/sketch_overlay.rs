// SPDX-License-Identifier: GPL-2.0-only
//! Pure 2D/3D sketch overlay primitives and host-injected sampler traits (#4308).

use crate::{ViewportPlaneFrame, ViewportSketchPalette};
use oblikovati_api::types::Rgba;

/// Line dash pattern for viewport sketch overlays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewportLineStyle {
    #[default]
    Solid,
    Dash,
    Dot,
    DotDash,
}

/// Marker glyph for viewport sketch points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewportPointStyle {
    #[default]
    Dot,
    Cross,
}

/// Pure geometric primitive uploaded directly to the viewport overlay pipeline.
#[derive(Clone, Debug, PartialEq)]
pub enum ViewportSketchPrimitive {
    Point2D {
        plane: ViewportPlaneFrame,
        position: [f64; 2],
        style: ViewportPointStyle,
        color: Rgba,
        transient: bool,
    },
    Point3D {
        position: [f64; 3],
        style: ViewportPointStyle,
        color: Rgba,
        transient: bool,
    },
    Paths2D {
        plane: ViewportPlaneFrame,
        paths: Vec<Vec<[f64; 2]>>,
        color: Rgba,
        line_style: ViewportLineStyle,
        width: f64,
        transient: bool,
    },
    Paths3D {
        paths: Vec<Vec<[f64; 3]>>,
        color: Rgba,
        line_style: ViewportLineStyle,
        width: f64,
        transient: bool,
    },
}

/// One committed sketch primitive plus optional entity identity for declines and text replacement.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewportSketchRenderItem {
    pub entity_key: Option<(u64, u64)>,
    pub is_text: bool,
    pub primitive: ViewportSketchPrimitive,
}

/// Local per-entity display failure keyed by raw `(sketch, entity)` identifiers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewportSketchRenderDecline {
    pub sketch: u64,
    pub entity: u64,
    pub cause: String,
}

/// Sampled committed sketch overlay items and local entity declines.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewportSketchOverlay {
    pub items: Vec<ViewportSketchRenderItem>,
    pub declines: Vec<ViewportSketchRenderDecline>,
}

/// Host-supplied sampler that converts committed sketch state and hover feedback into
/// pure viewport primitives whenever deflection or palette changes.
pub trait ViewportSketchOverlaySource: Send {
    /// Monotonic revision token for cache reuse when source, selection, and hover are unchanged.
    fn revision(&self) -> u64;
    /// Sample committed sketch items and local declines at `deflection` with `palette`.
    fn sample_display(
        &self,
        deflection: f64,
        palette: &ViewportSketchPalette,
    ) -> Result<ViewportSketchOverlay, String>;
    /// Sample transient hover primitives at `deflection` with `palette`.
    fn sample_hover(
        &self,
        deflection: f64,
        palette: &ViewportSketchPalette,
    ) -> Result<Vec<ViewportSketchPrimitive>, String>;
}

/// Host-supplied sampler that converts transient sketch previews into pure viewport primitives
/// whenever deflection or preview color changes.
pub trait ViewportSketchPreviewSource: Send {
    /// Monotonic revision token for cache reuse when the active preview is unchanged.
    fn revision(&self) -> u64;
    /// Sample transient preview primitives at `deflection` using `color`.
    fn sample_preview(
        &self,
        deflection: f64,
        color: &Rgba,
    ) -> Result<Vec<ViewportSketchPrimitive>, String>;
    /// Optional committed text entity `(sketch_id, entity_id)` hidden while this preview is active.
    fn replaced_text(&self) -> Option<(u64, u64)> {
        None
    }
}
