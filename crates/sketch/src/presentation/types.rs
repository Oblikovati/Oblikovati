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

/// Line dash pattern for sampled sketch strokes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SketchLineStyle {
    #[default]
    Solid,
    Dash,
    Dot,
    DotDash,
}

/// Marker glyph for sampled sketch points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SketchPointStyle {
    #[default]
    Dot,
    Cross,
}

/// Semantic RGBA palette used when resolving sketch display and hover colors.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SketchOverlayPalette {
    pub geometry: Rgba,
    pub fully_constrained: Rgba,
    pub over_constrained: Rgba,
    pub construction: Rgba,
    pub projected: Rgba,
    pub preview: Rgba,
    pub selected: Rgba,
    pub candidate: Rgba,
    pub curvature: Rgba,
}

/// Pure analytic cylindrical support frame mapping developed `(s, z)` coordinates to 3D (#4187).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WrappedCylinderFrame {
    pub origin: [f64; 3],
    pub axis: [f64; 3],
    pub radial: [f64; 3],
    pub radius: f64,
    pub seam_angle: f64,
    pub v_bounds: [f64; 2],
    pub outward_normal_forward: bool,
}

impl WrappedCylinderFrame {
    /// Evaluate a developed `(s, z)` point onto `(world_point, outward_normal)`.
    ///
    /// Example: `let (pt, normal) = frame.evaluate_developed(1.5, 2.0);`
    pub fn evaluate_developed(&self, s: f64, z: f64) -> ([f64; 3], [f64; 3]) {
        let tangent = crate::vec3::cross(self.axis, self.radial);
        let angle = self.seam_angle + s / self.radius;
        let (sin_a, cos_a) = angle.sin_cos();
        let radial_dir = [
            self.radial[0] * cos_a + tangent[0] * sin_a,
            self.radial[1] * cos_a + tangent[1] * sin_a,
            self.radial[2] * cos_a + tangent[2] * sin_a,
        ];
        let point = [
            self.origin[0] + radial_dir[0] * self.radius + self.axis[0] * z,
            self.origin[1] + radial_dir[1] * self.radius + self.axis[1] * z,
            self.origin[2] + radial_dir[2] * self.radius + self.axis[2] * z,
        ];
        let normal = if self.outward_normal_forward {
            radial_dir
        } else {
            [-radial_dir[0], -radial_dir[1], -radial_dir[2]]
        };
        (point, normal)
    }
}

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

/// Display failure names the sketch as well as its entity within the current source packet.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewportSketchDecline {
    pub sketch: DocumentSketchId,
    pub entity: SketchEntityId,
    pub cause: String,
}

/// Transient authored identities selected by the active document owner.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewportSketchSelection {
    pub sketches: Vec<DocumentSketchId>,
    pub entities: Vec<(DocumentSketchId, SketchEntityId)>,
    /// Entities visually highlighted in selection color via a selected geometric constraint.
    pub related_entities: Vec<(DocumentSketchId, SketchEntityId)>,
    pub spline_handles: Vec<(DocumentSketchId, SketchEntityId, usize)>,
    pub spline_handles_hidden: bool,
    pub spline_polygon_segments: Vec<(DocumentSketchId, SketchEntityId, usize)>,
    pub hidden_spline_polygons: Vec<(DocumentSketchId, SketchEntityId)>,
    /// When true, Show Format is toggled off so entity color/type/weight overrides render as default.
    pub formats_hidden: bool,
}

impl ViewportSketchSelection {
    /// Return a canonically sorted and deduplicated copy for deterministic cache comparison.
    ///
    /// Example: `let normalized = selection.normalized();`
    pub fn normalized(&self) -> Self {
        let mut selection = self.clone();
        selection.sketches.sort_by_key(|id| id.0);
        selection.sketches.dedup();
        selection
            .entities
            .sort_by_key(|(sketch, entity)| (sketch.0, entity.0));
        selection.entities.dedup();
        selection
            .related_entities
            .sort_by_key(|(sketch, entity)| (sketch.0, entity.0));
        selection.related_entities.dedup();
        selection
            .spline_handles
            .sort_by_key(|(sketch, entity, index)| (sketch.0, entity.0, *index));
        selection.spline_handles.dedup();
        selection
            .spline_polygon_segments
            .sort_by_key(|(sketch, entity, index)| (sketch.0, entity.0, *index));
        selection.spline_polygon_segments.dedup();
        selection
            .hidden_spline_polygons
            .sort_by_key(|(sketch, entity)| (sketch.0, entity.0));
        selection.hidden_spline_polygons.dedup();
        selection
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

/// Pure sampled 2D or 3D viewport primitive produced by sketch presentation sampling.
#[derive(Clone, Debug, PartialEq)]
pub enum SketchRenderPrimitive {
    Point2D {
        plane: SketchPlane,
        position: [f64; 2],
        style: SketchPointStyle,
        color: Rgba,
        transient: bool,
    },
    Point3D {
        position: [f64; 3],
        style: SketchPointStyle,
        color: Rgba,
        transient: bool,
    },
    Paths2D {
        plane: SketchPlane,
        paths: Vec<Vec<[f64; 2]>>,
        color: Rgba,
        line_style: SketchLineStyle,
        width: f64,
        transient: bool,
    },
    Paths3D {
        paths: Vec<Vec<[f64; 3]>>,
        color: Rgba,
        line_style: SketchLineStyle,
        width: f64,
        transient: bool,
    },
}

/// One sampled display item with optional entity identity for local declines and text replacement.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchRenderItem {
    pub entity_key: Option<(u64, u64)>,
    pub is_text: bool,
    pub primitive: SketchRenderPrimitive,
}

/// Complete sampled display batch plus local per-entity declines.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SketchRenderBatch {
    pub items: Vec<SketchRenderItem>,
    pub declines: Vec<ViewportSketchDecline>,
}
