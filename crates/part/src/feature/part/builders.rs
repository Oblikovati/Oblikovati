// SPDX-License-Identifier: GPL-2.0-only
//! Clean public factory methods on `PartFeatureDefinition` for bounded-context consumers
//! without exposing internal recipe structs on the `oblikovati-part` facade.

use super::PartFeatureDefinition;
use crate::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId,
        chamfer::ChamferDefinition,
        draft::{DraftAngleMode, DraftDefinition, DraftMode, DraftRecipe},
        fillet::FilletDefinition,
        mirror::{MirrorDefinition, MirrorMode, MirrorRecipe, MirrorSolidOperation},
        rectangular_pattern::{
            PatternTargetMode, RectangularPatternDefinition, RectangularPatternOptions,
            RectangularPatternRecipe,
        },
        shell::{ShellDefinition, ShellDirection},
        sketch_prism::{SketchPrismDefinition, SketchPrismOutput, SketchPrismSelection},
        work_geometry::{DatumAngle, DatumLength},
        work_plane::{WorkPlaneDistance, WorkPlaneReference},
    },
    sketch::SketchPlane,
};
use oblikovati_foundation::{DomainError, WorkPlaneFaceReference};
use std::collections::BTreeSet;

impl PartFeatureDefinition {
    /// Construct a fixed datum WorkPlane feature (`ADR-0042`).
    pub fn work_plane_fixed(plane: SketchPlane) -> Self {
        Self::Fixed(plane)
    }

    /// Construct an offset datum WorkPlane from an existing WorkPlane feature (`ADR-0042`).
    pub fn work_plane_offset_from_plane(base: FeatureId, distance: f64) -> Self {
        Self::Offset {
            base: WorkPlaneReference::Feature(base),
            distance: WorkPlaneDistance::Constant(distance),
        }
    }

    /// Construct an offset datum WorkPlane from a named planar B-Rep face (`ADR-0042`).
    pub fn work_plane_offset_from_face(
        face_key: Vec<u8>,
        distance: f64,
    ) -> Result<Self, DomainError> {
        let face = WorkPlaneFaceReference::new(face_key)
            .map_err(|e| builder_err("work_plane_offset_from_face", e))?;
        Ok(Self::Offset {
            base: WorkPlaneReference::Face(face),
            distance: WorkPlaneDistance::Constant(distance),
        })
    }

    /// Construct a new-body Extrude (SketchPrism) with constant depth and optional taper angle.
    pub fn extrude_new_body(
        sketch: DocumentSketchId,
        selection: SketchPrismSelection,
        depth: f64,
        taper_radians: f64,
    ) -> Result<Self, DomainError> {
        let mut def = SketchPrismDefinition::new(sketch, selection, z_const(depth))
            .map_err(|e| builder_err("extrude_new_body", e))?;
        if taper_radians != 0.0 {
            let angle =
                DatumAngle::constant(taper_radians).map_err(|e| builder_err("extrude_taper", e))?;
            def = def
                .with_taper(Some(angle))
                .map_err(|e| builder_err("extrude_taper", e))?;
        }
        Ok(Self::SketchPrism(Box::new(def)))
    }

    /// Construct a multi-profile new-body Extrude emitting distinct `BodySlot` bodies.
    pub fn extrude_multi_body(
        sketch: DocumentSketchId,
        selections: Vec<SketchPrismSelection>,
        depth: f64,
    ) -> Result<Self, DomainError> {
        let mut iter = selections.into_iter();
        let primary = iter
            .next()
            .ok_or_else(|| builder_err("extrude_multi_body", "at least one profile"))?;
        let mut def = SketchPrismDefinition::new(sketch, primary, z_const(depth))
            .map_err(|e| builder_err("extrude_multi_body", e))?;
        let extras = numbered_outputs(iter);
        if !extras.is_empty() {
            def = def
                .with_additional_outputs(extras)
                .map_err(|e| builder_err("extrude_multi_body", e))?;
        }
        Ok(Self::SketchPrism(Box::new(def)))
    }

    /// Construct a parameter-driven Extrude reading parameter `depth_param_id`.
    pub fn extrude_parameter(
        sketch: DocumentSketchId,
        selection: SketchPrismSelection,
        depth_param_id: u64,
    ) -> Result<Self, DomainError> {
        let def = SketchPrismDefinition::new(
            sketch,
            selection,
            [
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.0),
                DatumLength::Parameter(depth_param_id),
            ],
        )
        .map_err(|e| builder_err("extrude_parameter", e))?;
        Ok(Self::SketchPrism(Box::new(def)))
    }

    /// Construct a Boolean Cut Extrude targeting an existing named solid body.
    pub fn extrude_cut(
        sketch: DocumentSketchId,
        selection: SketchPrismSelection,
        depth: f64,
        target_body_key: Vec<u8>,
    ) -> Result<Self, DomainError> {
        let def = SketchPrismDefinition::new(
            sketch,
            selection,
            [
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.0),
                DatumLength::Constant(depth),
            ],
        )
        .map_err(|e| builder_err("extrude_cut", e))?
        .with_cut_target(target_body_key)
        .map_err(|e| builder_err("extrude_cut", e))?;
        Ok(Self::SketchPrism(Box::new(def)))
    }

    /// Construct a constant-radius Fillet on named B-Rep edges.
    pub fn fillet_constant(
        body_key: Vec<u8>,
        edge_keys: Vec<Vec<u8>>,
        radius: f64,
    ) -> Result<Self, DomainError> {
        let def = FilletDefinition::new(body_key, edge_keys, DatumLength::Constant(radius))
            .map_err(|e| builder_err("fillet_constant", e))?;
        Ok(Self::Fillet(Box::new(def)))
    }

    /// Construct a constant-distance Chamfer on named B-Rep edges.
    pub fn chamfer_constant(
        body_key: Vec<u8>,
        edge_keys: Vec<Vec<u8>>,
        distance: f64,
    ) -> Result<Self, DomainError> {
        let def = ChamferDefinition::new(body_key, edge_keys, DatumLength::Constant(distance))
            .map_err(|e| builder_err("chamfer_constant", e))?;
        Ok(Self::Chamfer(Box::new(def)))
    }

    /// Construct a Draft feature tapering `face_keys` relative to `pull_face_key`.
    pub fn draft_faces(
        body_key: Vec<u8>,
        pull_face_key: Vec<u8>,
        face_keys: Vec<Vec<u8>>,
        angle_deg: f64,
    ) -> Result<Self, DomainError> {
        let recipe = draft_recipe(body_key, pull_face_key, face_keys, angle_deg);
        let def = DraftDefinition::from_recipe(recipe).map_err(|e| builder_err("draft", e))?;
        Ok(Self::Draft(Box::new(def)))
    }

    /// Construct an inward Shell removing `opening_face_keys` with wall `thickness`.
    pub fn shell_open_faces(
        body_key: Vec<u8>,
        opening_face_keys: Vec<Vec<u8>>,
        thickness: f64,
    ) -> Result<Self, DomainError> {
        let def = ShellDefinition::new(
            body_key,
            opening_face_keys,
            DatumLength::Constant(thickness),
            ShellDirection::Inside,
            Vec::new(),
        )
        .map_err(|e| builder_err("shell", e))?;
        Ok(Self::Shell(Box::new(def)))
    }

    /// Construct a solid-body Mirror creating a new mirrored body across `(origin, normal)`.
    pub fn mirror_new_solid(
        body_key: Vec<u8>,
        plane_origin: [f64; 3],
        plane_normal: [f64; 3],
    ) -> Result<Self, DomainError> {
        let recipe = mirror_recipe(body_key, plane_origin, plane_normal);
        let def = MirrorDefinition::new(recipe).map_err(|e| builder_err("mirror", e))?;
        Ok(Self::Mirror(Box::new(def)))
    }

    /// Construct a solid-body Rectangular Pattern repeating `source` along `step` `count` times.
    pub fn rectangular_pattern_solid(
        source: FeatureId,
        count: u32,
        step: [f64; 3],
    ) -> Result<Self, DomainError> {
        let recipe = pattern_recipe(source, count, step);
        let def = RectangularPatternDefinition::from_parts(recipe)
            .map_err(|e| builder_err("rectangular_pattern_solid", e))?;
        Ok(Self::RectangularPattern(Box::new(def)))
    }
}

fn z_const(depth: f64) -> [DatumLength; 3] {
    [
        DatumLength::Constant(0.0),
        DatumLength::Constant(0.0),
        DatumLength::Constant(depth),
    ]
}

fn numbered_outputs(iter: impl Iterator<Item = SketchPrismSelection>) -> Vec<SketchPrismOutput> {
    iter.enumerate()
        .map(|(idx, selection)| SketchPrismOutput {
            slot: (idx + 1) as u32,
            selection,
        })
        .collect()
}

fn draft_recipe(
    body: Vec<u8>,
    pull_direction: Vec<u8>,
    faces: Vec<Vec<u8>>,
    angle_deg: f64,
) -> DraftRecipe {
    DraftRecipe {
        version: 1,
        body,
        mode: DraftMode::FixedEdge,
        pull_direction,
        parting_tool: None,
        faces,
        angle_deg,
        angle_mode: DraftAngleMode::Absolute,
        direction_flipped: false,
        automatic_blending: false,
        tangent_propagation: true,
    }
}

fn mirror_recipe(body: Vec<u8>, origin: [f64; 3], normal: [f64; 3]) -> MirrorRecipe {
    MirrorRecipe {
        version: 2,
        sources: Vec::new(),
        origin,
        normal,
        mode: MirrorMode::Solid,
        target_body: Some(body),
        additional_target_bodies: Vec::new(),
        remove_original: false,
        solid_operation: MirrorSolidOperation::NewSolid,
        compute_method: Default::default(),
        included_surfaces: Vec::new(),
        plane_ref: None,
    }
}

fn pattern_recipe(source: FeatureId, count: u32, step: [f64; 3]) -> RectangularPatternRecipe {
    let options = RectangularPatternOptions {
        pattern_mode: PatternTargetMode::Solid,
        ..Default::default()
    };
    RectangularPatternRecipe {
        version: 2,
        sources: vec![source],
        counts: [count, 1],
        steps: [step, [0.0, 1.0, 0.0]],
        mid_plane: [false, false],
        fitted: false,
        suppressed: BTreeSet::new(),
        options,
    }
}

fn builder_err(subject: &str, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: detail.to_string(),
    }
}
