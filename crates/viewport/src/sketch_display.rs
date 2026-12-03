// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_model::{
    document_sketch::{DocumentSketchId, SketchBlockInstance},
    sketch::{Sketch2D, SketchPlane, SketchTextDisplayDecline},
};
/// Owned committed geometry. The document keeps identity; native samples remain disposable.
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
    pub line_color: Option<oblikovati_model::theme::Rgba>,
    /// Analytic curves with a session-only inspection comb enabled.
    pub curvature: Vec<ViewportSketchCurvature>,
    /// Per-entity constraint and role states used for state-dependent colouring.
    pub entity_states: std::collections::BTreeMap<
        oblikovati_model::sketch::SketchEntityId,
        oblikovati_model::sketch::SketchEntityConstraintState,
    >,
    /// Optional cylindrical support mapping developed `(s, z)` coordinates onto a 3D cylinder (#4187).
    pub wrapped_cylinder: Option<oblikovati_martensite::WrappedCylinderSupportInfo>,
}
/// Requested density and maximum tooth length as a fraction of the curve span.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportSketchCurvature {
    pub entity: oblikovati_model::sketch::SketchEntityId,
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
    pub definition_color: Option<oblikovati_api::types::Color>,
    /// Definition line type used when neither instance nor member overrides it.
    pub definition_line_type: Option<String>,
    /// Definition line weight in mm used when neither instance nor member overrides it.
    pub definition_line_weight: Option<f32>,
}
/// Display failure names the sketch as well as its entity within the current source packet.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewportSketchDecline {
    pub sketch: DocumentSketchId,
    pub entity: oblikovati_model::sketch::SketchEntityId,
    pub cause: String,
}

/// Transient authored identities selected by the active document owner.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewportSketchSelection {
    pub sketches: Vec<DocumentSketchId>,
    pub entities: Vec<(DocumentSketchId, oblikovati_model::sketch::SketchEntityId)>,
    /// Entities visually highlighted in selection color via a selected geometric constraint.
    pub related_entities: Vec<(DocumentSketchId, oblikovati_model::sketch::SketchEntityId)>,
    pub spline_handles: Vec<(
        DocumentSketchId,
        oblikovati_model::sketch::SketchEntityId,
        usize,
    )>,
    pub spline_handles_hidden: bool,
    pub spline_polygon_segments: Vec<(
        DocumentSketchId,
        oblikovati_model::sketch::SketchEntityId,
        usize,
    )>,
    pub hidden_spline_polygons: Vec<(DocumentSketchId, oblikovati_model::sketch::SketchEntityId)>,
    /// When true, Show Format is toggled off so entity color/type/weight overrides render as default.
    pub formats_hidden: bool,
}
/// Transient candidate entities; example: a hovered parallel-constraint glyph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewportSketchHover {
    pub sketch: DocumentSketchId,
    pub entities: Vec<oblikovati_model::sketch::SketchEntityId>,
}
/// Transient feedback for authored entities or a derived point, such as a midpoint.
#[derive(Clone, Debug, PartialEq)]
pub enum ViewportSketchFeedback {
    Entities(ViewportSketchHover),
    /// One definition member in one placed instance, independently highlighted.
    BlockMember {
        sketch: DocumentSketchId,
        instance: oblikovati_model::sketch::SketchEntityId,
        member: oblikovati_model::sketch::SketchEntityId,
    },
    Point {
        sketch: DocumentSketchId,
        position: [f64; 2],
    },
}
// #3795: only the Linux renderer consumes normalization; pure selection checks remain portable.
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_arch = "wasm32",
    test
))]
impl ViewportSketchSelection {
    pub(crate) fn normalized(&self) -> Self {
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
            .sort_by_key(|(sketch, parent, fit)| (sketch.0, parent.0, *fit));
        selection.spline_handles.dedup();
        selection
            .spline_polygon_segments
            .sort_by_key(|(sketch, parent, seg)| (sketch.0, parent.0, *seg));
        selection.spline_polygon_segments.dedup();
        selection
            .hidden_spline_polygons
            .sort_by_key(|(sketch, entity)| (sketch.0, entity.0));
        selection.hidden_spline_polygons.dedup();
        selection
    }
}

#[cfg(test)]
#[path = "../tests/sketch_selection.rs"]
mod tests;
