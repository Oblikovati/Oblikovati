// SPDX-License-Identifier: GPL-2.0-only
//! Pure sketch display, preview, hover, and stroke types independent of GPU/viewport crates (#4308).

use crate::document_sketch::{DocumentSketchId, SketchBlockInstance};
use crate::sketch::{
    Sketch2D, SketchEntityConstraintState, SketchEntityId, SketchPlacementRecipe, SketchPlane,
    SketchTextDisplayDecline,
};
use oblikovati_api::types::{Color, Rgba, SketchTextStyle};
use oblikovati_solve::nonlinear::SolveOptions;
use std::collections::BTreeMap;

/// Owned committed geometry. The document keeps identity; sampled strokes remain disposable.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewportSketchDisplay {
    pub working_scale: f64,
    pub sketch: DocumentSketchId,
    pub plane: SketchPlane,
    pub geometry: Sketch2D,
    pub text_declines: Vec<SketchTextDisplayDecline>,
    /// Definition geometry and placement for each visible block instance.
    pub blocks: Vec<ViewportSketchBlock>,
    /// What its lines draw in, in place of the palette's geometry colour.
    pub line_color: Option<Rgba>,
    /// Analytic curves with a session-only inspection comb enabled.
    pub curvature: Vec<ViewportSketchCurvature>,
    /// Per-entity constraint and role states used for state-dependent colouring.
    pub entity_states: BTreeMap<SketchEntityId, SketchEntityConstraintState>,
    /// Optional cylindrical support mapping developed `(s, z)` coordinates onto a 3D cylinder (#4187).
    pub wrapped_cylinder: Option<WrappedCylinderFrame>,
}

/// Requested density and maximum tooth length as a fraction of the curve span.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportSketchCurvature {
    pub entity: SketchEntityId,
    pub intervals: u16,
    pub envelope_ratio: f64,
}

/// One definition rendered through its owning instance's placement.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewportSketchBlock {
    pub instance: SketchBlockInstance,
    pub geometry: Sketch2D,
    pub text_declines: Vec<SketchTextDisplayDecline>,
    /// Definition color used when a member has no own override.
    pub definition_color: Option<Color>,
    /// Definition line type used when neither instance nor member overrides it.
    pub definition_line_type: Option<String>,
    /// Definition line weight in mm used when neither instance nor member overrides it.
    pub definition_line_weight: Option<f32>,
}

pub use oblikovati_command_core::{
    SketchLineStyle, SketchOverlayPalette, SketchPointStyle, SketchRenderBatch,
    SketchRenderDecline, SketchRenderItem, SketchRenderPlane, SketchRenderPrimitive,
    ViewportSketchSelection, WrappedCylinderFrame,
};

impl From<SketchPlane> for SketchRenderPlane {
    fn from(plane: SketchPlane) -> Self {
        let frame = plane.recipe();
        Self {
            origin: frame.origin,
            x_axis: frame.x_axis,
            y_axis: frame.y_axis,
        }
    }
}

/// Transient candidate entities; example: a hovered parallel-constraint glyph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewportSketchHover {
    pub sketch: DocumentSketchId,
    pub entities: Vec<SketchEntityId>,
}

/// Transient feedback for authored entities or a derived point, such as a midpoint.
#[derive(Clone, Debug, PartialEq)]
pub enum ViewportSketchFeedback {
    Entities(ViewportSketchHover),
    /// One definition member in one placed instance, independently highlighted.
    BlockMember {
        sketch: DocumentSketchId,
        instance: SketchEntityId,
        member: SketchEntityId,
    },
    Point {
        sketch: DocumentSketchId,
        position: [f64; 2],
    },
}

/// Owned transient presentation, either a standalone recipe or a verified private document result.
#[derive(Clone, Debug, PartialEq)]
pub enum ViewportSketchPreview {
    Recipe {
        solve_options: SolveOptions,
        plane: SketchPlane,
        recipe: SketchPlacementRecipe,
    },
    Resolved {
        plane: SketchPlane,
        geometry: Box<Sketch2D>,
        members: Vec<SketchEntityId>,
    },
    Text {
        plane: SketchPlane,
        anchor: [f64; 2],
        style: Box<SketchTextStyle>,
        working_scale: f64,
        replaces: Option<(DocumentSketchId, SketchEntityId)>,
    },
}

impl ViewportSketchPreview {
    /// Read the common placement frame; example: `preview.plane().to_model(point)?`.
    pub fn plane(&self) -> SketchPlane {
        match self {
            Self::Recipe { plane, .. }
            | Self::Resolved { plane, .. }
            | Self::Text { plane, .. } => *plane,
        }
    }

    /// Count only transient members, excluding existing source geometry.
    /// Example: `preview.member_count()` for a presentation diagnostic.
    pub fn member_count(&self) -> usize {
        match self {
            Self::Recipe { recipe, .. } => recipe.members.len(),
            Self::Resolved { members, .. } => members.len(),
            Self::Text { style, .. } => usize::from(!style.content.trim().is_empty()),
        }
    }

    /// Return the committed text entity replaced by this preview, if any.
    /// Example: `preview.replaced_text()`
    pub fn replaced_text(&self) -> Option<(DocumentSketchId, SketchEntityId)> {
        match self {
            Self::Text { replaces, .. } => *replaces,
            _ => None,
        }
    }
}
