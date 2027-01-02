// SPDX-License-Identifier: GPL-2.0-only
//! Authored Coil inputs (helical and spiral sweeps), separate from kernel results and replay.
mod resolve;
pub use resolve::ResolvedSketchCoil;

use crate::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId, FeatureReadFootprint, FeatureReadKey,
        fillet::reference_identity,
        sketch_prism::{PrismBoolean, SketchPrismSelection},
        sketch_revolve::RevolveBooleanRecipe,
        work_axis::WorkAxisReference,
        work_geometry::{DatumAngle, DatumLength},
    },
    sketch::SketchEntityId,
};

/// Coil sizing method (two of pitch/revolutions/height, or flat outward spiral).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoilMethod {
    #[default]
    PitchAndRevolution,
    RevolutionAndHeight,
    PitchAndHeight,
    Spiral,
}

/// Winding sense about the coil axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoilHandedness {
    #[default]
    Left,
    Right,
}

/// Optional flat and transition sweep angles grounding one spring end.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoilEndTreatment {
    pub flat_angle: DatumAngle,
    pub transition_angle: DatumAngle,
}

impl CoilEndTreatment {
    /// Return whether `other` has identical flat and transition angle recipes.
    pub fn same_recipe(self, other: Self) -> bool {
        self.flat_angle.same_recipe(other.flat_angle)
            && self.transition_angle.same_recipe(other.transition_angle)
    }

    pub(crate) fn validate(self) -> Result<(), String> {
        self.flat_angle
            .validate_source()
            .map_err(|cause| format!("coil end flat angle: {cause}"))?;
        self.transition_angle
            .validate_source()
            .map_err(|cause| format!("coil end transition angle: {cause}"))?;
        Ok(())
    }
}

/// Axis source for a Coil: an origin/work axis or an explicit sketch line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoilAxisSource {
    WorkAxis(WorkAxisReference),
    SketchLine(SketchEntityId),
}

/// Serialized Coil recipe stored inside the Part feature program.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchCoilRecipe {
    pub version: u32,
    pub sketch: DocumentSketchId,
    pub selection: SketchPrismSelection,
    pub axis: CoilAxisSource,
    #[serde(default)]
    pub axis_reversed: bool,
    #[serde(default)]
    pub method: CoilMethod,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pitch: Option<DatumLength>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revolutions: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<DatumLength>,
    pub taper: DatumAngle,
    #[serde(default)]
    pub handedness: CoilHandedness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_end: Option<CoilEndTreatment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_end: Option<CoilEndTreatment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boolean_target: Option<RevolveBooleanRecipe>,
}

/// Validated authored Coil definition with exact sizing, axis, rotation, ends, and Boolean target.
#[derive(Clone, Debug)]
pub struct SketchCoilDefinition {
    sketch: DocumentSketchId,
    selection: SketchPrismSelection,
    axis: CoilAxisSource,
    axis_reversed: bool,
    method: CoilMethod,
    pitch: Option<DatumLength>,
    revolutions: Option<f64>,
    height: Option<DatumLength>,
    taper: DatumAngle,
    handedness: CoilHandedness,
    start_end: Option<CoilEndTreatment>,
    end_end: Option<CoilEndTreatment>,
    boolean_target: Option<(RevolveBooleanRecipe, FeatureId)>,
}

fn validate_opt_length(val: Option<DatumLength>, label: &str) -> Result<(), String> {
    match val {
        Some(len) => len.validate_source().map_err(|c| format!("{label}: {c}")),
        None => Ok(()),
    }
}

fn validate_coil_scalars(recipe: &SketchCoilRecipe) -> Result<(), String> {
    validate_opt_length(recipe.pitch, "coil pitch")?;
    validate_opt_length(recipe.height, "coil height")?;
    if let Some(revs) = recipe.revolutions
        && (!revs.is_finite() || revs <= 0.0)
    {
        return Err(format!(
            "coil revolutions {revs}: expected a positive finite turn count"
        ));
    }
    recipe
        .taper
        .validate_source()
        .map_err(|c| format!("coil taper: {c}"))?;
    recipe
        .start_end
        .map_or(Ok(()), CoilEndTreatment::validate)?;
    recipe.end_end.map_or(Ok(()), CoilEndTreatment::validate)
}

fn validate_coil_method(recipe: &SketchCoilRecipe) -> Result<(), String> {
    match recipe.method {
        CoilMethod::PitchAndRevolution | CoilMethod::Spiral
            if recipe.pitch.is_none() || recipe.revolutions.is_none() =>
        {
            Err("coil: expected pitch and revolutions".into())
        }
        CoilMethod::RevolutionAndHeight
            if recipe.revolutions.is_none() || recipe.height.is_none() =>
        {
            Err("coil: expected revolutions and height".into())
        }
        CoilMethod::PitchAndHeight if recipe.pitch.is_none() || recipe.height.is_none() => {
            Err("coil: expected pitch and height".into())
        }
        _ => Ok(()),
    }
}

fn validate_coil_boolean(
    target: Option<&RevolveBooleanRecipe>,
) -> Result<Option<(RevolveBooleanRecipe, FeatureId)>, String> {
    target
        .map(|t| reference_identity(&t.key, 4, "coil Boolean target").map(|(_, s)| (t.clone(), s)))
        .transpose()
}

fn coil_from_validated(
    recipe: &SketchCoilRecipe,
    boolean_target: Option<(RevolveBooleanRecipe, FeatureId)>,
) -> SketchCoilDefinition {
    SketchCoilDefinition {
        sketch: recipe.sketch,
        selection: recipe.selection.clone(),
        axis: recipe.axis,
        axis_reversed: recipe.axis_reversed,
        method: recipe.method,
        pitch: recipe.pitch,
        revolutions: recipe.revolutions,
        height: recipe.height,
        taper: recipe.taper,
        handedness: recipe.handedness,
        start_end: recipe.start_end,
        end_end: recipe.end_end,
        boolean_target,
    }
}

impl SketchCoilDefinition {
    /// Construct and validate a Coil definition from its recipe.
    pub fn from_recipe(recipe: &SketchCoilRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "coil recipe version {}: expected 1",
                recipe.version
            ));
        }
        if recipe.selection.outer.is_empty() {
            return Err("coil profile: expected a nonempty outer boundary".into());
        }
        validate_coil_scalars(recipe)?;
        validate_coil_method(recipe)?;
        let boolean_target = validate_coil_boolean(recipe.boolean_target.as_ref())?;
        Ok(coil_from_validated(recipe, boolean_target))
    }

    /// Capture the exact versioned recipe.
    pub fn recipe(&self) -> SketchCoilRecipe {
        SketchCoilRecipe {
            version: 1,
            sketch: self.sketch,
            selection: self.selection.clone(),
            axis: self.axis,
            axis_reversed: self.axis_reversed,
            method: self.method,
            pitch: self.pitch,
            revolutions: self.revolutions,
            height: self.height,
            taper: self.taper,
            handedness: self.handedness,
            start_end: self.start_end,
            end_end: self.end_end,
            boolean_target: self.boolean_target.as_ref().map(|(r, _)| r.clone()),
        }
    }

    /// Return the driving sketch identifier.
    pub fn sketch(&self) -> DocumentSketchId {
        self.sketch
    }

    /// Return the selected sketch profile loops for the coil cross-section.
    pub fn selection(&self) -> &SketchPrismSelection {
        &self.selection
    }

    /// Return the coil revolution axis source.
    pub fn axis(&self) -> CoilAxisSource {
        self.axis
    }

    /// Return whether the coil revolution axis direction is reversed.
    pub fn axis_reversed(&self) -> bool {
        self.axis_reversed
    }

    /// Return the coil sizing method (pitch/revolution, revolution/height, pitch/height, or spiral).
    pub fn method(&self) -> CoilMethod {
        self.method
    }

    /// Return the coil pitch length, if specified by the sizing method.
    pub fn pitch(&self) -> Option<DatumLength> {
        self.pitch
    }

    /// Return the coil revolution count, if specified by the sizing method.
    pub fn revolutions(&self) -> Option<f64> {
        self.revolutions
    }

    /// Return the coil total height, if specified by the sizing method.
    pub fn height(&self) -> Option<DatumLength> {
        self.height
    }

    /// Return the coil taper angle.
    pub fn taper(&self) -> DatumAngle {
        self.taper
    }

    /// Return the coil winding handedness (left-handed or right-handed).
    pub fn handedness(&self) -> CoilHandedness {
        self.handedness
    }

    /// Return the optional end treatment applied at the coil start.
    pub fn start_end(&self) -> Option<CoilEndTreatment> {
        self.start_end
    }

    /// Return the optional end treatment applied at the coil end.
    pub fn end_end(&self) -> Option<CoilEndTreatment> {
        self.end_end
    }

    /// Return the optional Boolean operation, target body reference, and source feature identifier.
    pub fn boolean_target(&self) -> Option<(PrismBoolean, &[u8], FeatureId)> {
        self.boolean_target
            .as_ref()
            .map(|(recipe, source)| (recipe.operation, recipe.key.as_slice(), *source))
    }

    fn param_reads(&self) -> Vec<FeatureReadKey> {
        let mut keys: Vec<_> = [
            self.pitch.and_then(DatumLength::parameter),
            self.height.and_then(DatumLength::parameter),
            self.taper.parameter_id(),
        ]
        .into_iter()
        .flatten()
        .map(FeatureReadKey::Parameter)
        .collect();
        for end in [self.start_end, self.end_end].into_iter().flatten() {
            let ids = [
                end.flat_angle.parameter_id(),
                end.transition_angle.parameter_id(),
            ];
            keys.extend(ids.into_iter().flatten().map(FeatureReadKey::Parameter));
        }
        keys
    }

    /// Direct sketch, axis feature, target body, and scalar parameter dependencies.
    pub fn source_reads(&self) -> FeatureReadFootprint {
        let mut keys = vec![FeatureReadKey::Sketch(self.sketch.0)];
        if let CoilAxisSource::WorkAxis(WorkAxisReference::Feature(id)) = self.axis {
            keys.push(FeatureReadKey::Feature(id));
        }
        keys.extend(self.param_reads());
        if let Some((_, _, source)) = self.boolean_target() {
            keys.push(FeatureReadKey::Feature(source));
        }
        FeatureReadFootprint::new(keys, false)
    }

    /// Compare exact authored inputs, including exact scalar representation.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.sketch == other.sketch
            && self.selection == other.selection
            && self.axis == other.axis
            && self.axis_reversed == other.axis_reversed
            && self.method == other.method
            && same_opt_len(self.pitch, other.pitch)
            && same_opt_f64(self.revolutions, other.revolutions)
            && same_opt_len(self.height, other.height)
            && self.taper.same_recipe(other.taper)
            && self.handedness == other.handedness
            && same_opt_end(self.start_end, other.start_end)
            && same_opt_end(self.end_end, other.end_end)
            && self.boolean_target == other.boolean_target
    }
}

fn same_opt_len(a: Option<DatumLength>, b: Option<DatumLength>) -> bool {
    matches!((a, b), (None, None)) || matches!((a, b), (Some(x), Some(y)) if x.same_recipe(y))
}

fn same_opt_end(a: Option<CoilEndTreatment>, b: Option<CoilEndTreatment>) -> bool {
    matches!((a, b), (None, None)) || matches!((a, b), (Some(x), Some(y)) if x.same_recipe(y))
}

fn same_opt_f64(a: Option<f64>, b: Option<f64>) -> bool {
    matches!((a, b), (None, None))
        || matches!((a, b), (Some(x), Some(y)) if x.to_bits() == y.to_bits())
}

impl PartialEq for SketchCoilDefinition {
    fn eq(&self, other: &Self) -> bool {
        self.same_recipe(other)
    }
}
