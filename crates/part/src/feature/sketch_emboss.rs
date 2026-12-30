// SPDX-License-Identifier: GPL-2.0-only
//! Authored Emboss inputs (raise, engrave, or level-to-plane), separate from kernel results.
use crate::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId, FeatureReadFootprint, FeatureReadKey,
        fillet::reference_identity,
        sketch_prism::{
            ResolvedSketchPrism, SketchDirectedCurve, SketchPrismOutput, SketchPrismSelection,
        },
        work_geometry::{DatumAngle, DatumLength, WorkGeometryEvaluation},
    },
    history::{DocumentSnapshot, ResolvedDocumentSketch},
    sketch::SketchEntityId,
};
use oblikovati_sketch::PlacedSketch;

/// Emboss flavour (raise off face, engrave into face, or level to sketch plane).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EmbossType {
    #[default]
    EmbossFromFace,
    EngraveFromFace,
    EmbossEngraveFromPlane,
}

/// Serialized Emboss recipe stored inside the Part feature program (v46).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchEmbossRecipe {
    pub version: u32,
    pub sketch: DocumentSketchId,
    pub selection: SketchPrismSelection,
    /// A text whose letters are the profile; then `selection` is empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<SketchEntityId>,
    pub depth: DatumLength,
    #[serde(default)]
    pub emboss_type: EmbossType,
    #[serde(default)]
    pub direction_reversed: bool,
    pub taper: DatumAngle,
    #[serde(default)]
    pub wrap_to_face: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrap_face: Option<Vec<u8>>,
    pub target_body: Vec<u8>,
}

/// Validated authored Emboss definition referencing an existing target body.
#[derive(Clone, Debug)]
pub struct SketchEmbossDefinition {
    sketch: DocumentSketchId,
    selection: SketchPrismSelection,
    text: Option<SketchEntityId>,
    depth: DatumLength,
    emboss_type: EmbossType,
    direction_reversed: bool,
    taper: DatumAngle,
    wrap_to_face: bool,
    wrap_face: Option<Vec<u8>>,
    target_body: Vec<u8>,
    target_feature: FeatureId,
}

/// Resolved Emboss inputs ready for certified Martensite evaluation.
#[derive(Debug)]
pub struct ResolvedSketchEmboss<'a> {
    pub sketch: ResolvedDocumentSketch<'a>,
    pub selection: &'a SketchPrismSelection,
    pub letters: Option<Box<EmbossLetters>>,
    pub depth: f64,
    pub emboss_type: EmbossType,
    pub direction_reversed: bool,
    pub taper: f64,
    pub wrap_to_face: bool,
    pub wrap_face: Option<&'a [u8]>,
}

/// The letters of a text: a sketch with their borders, and one profile for each filled area.
#[derive(Debug)]
pub struct EmbossLetters {
    sketch: PlacedSketch,
    first: SketchPrismSelection,
    others: Vec<SketchPrismOutput>,
}

impl EmbossLetters {
    fn of(sketch: &PlacedSketch, text: SketchEntityId) -> Result<Self, String> {
        let refused = |cause: String| format!("emboss of {cause}");
        let profile = sketch.text_profile(text).map_err(refused)?;
        let mut areas = profile.areas.iter().map(|area| area_selection(area));
        let first = areas.next();
        let others = (1..).zip(areas);
        Ok(Self {
            first: first
                .ok_or_else(|| format!("emboss text {}: expected a letter with an area", text.0))?,
            others: others
                .map(|(slot, selection)| SketchPrismOutput { slot, selection })
                .collect(),
            sketch: profile.sketch,
        })
    }
}

fn area_selection(area: &[Vec<SketchEntityId>]) -> SketchPrismSelection {
    let border = |curves: &Vec<SketchEntityId>| {
        let forward = |curve: &SketchEntityId| SketchDirectedCurve {
            curve: *curve,
            reversed: false,
        };
        curves.iter().map(forward).collect::<Vec<_>>()
    };
    let mut borders = area.iter().map(border);
    SketchPrismSelection {
        outer: borders.next().unwrap_or_default(),
        holes: borders.collect(),
    }
}

impl ResolvedSketchEmboss<'_> {
    /// The profile moved along the normal of the sketch; a negative depth goes below the plane.
    pub(crate) fn prism(&self, signed_depth: f64) -> ResolvedSketchPrism<'_> {
        let letters = self.letters.as_deref();
        ResolvedSketchPrism {
            sketch: self.sketch_of_profiles(),
            sweep_start: self.sketch.plane,
            selection: letters.map_or(self.selection, |letters| &letters.first),
            additional_outputs: letters.map_or(&[], |letters| &letters.others),
            displacement: [0.0, 0.0, signed_depth],
            taper_radians: self.taper,
            second_taper_radians: 0.0,
            neutral: None,
            flip_side_to_cut: false,
            surface: false,
            thin_feature: None,
            end_faces: crate::feature::sketch_prism::EndFaceUse::default(),
        }
    }

    /// The sketch of the feature, or the outlines of its letters on the same plane.
    fn sketch_of_profiles(&self) -> ResolvedDocumentSketch<'_> {
        let letters = self.letters.as_deref();
        ResolvedDocumentSketch {
            sketch: letters.map_or(self.sketch.sketch, |letters| &letters.sketch),
            plane: self.sketch.plane,
            verification: self.sketch.verification,
        }
    }

    /// A pattern or a mirror copies one tool body, and the letters are many bodies.
    pub(crate) fn require_one_profile(&self) -> Result<(), String> {
        match self.letters {
            None => Ok(()),
            Some(_) => Err("a copy of an embossed text: expected an emboss of one profile".into()),
        }
    }
}

fn validate_emboss_inputs(recipe: &SketchEmbossRecipe) -> Result<(), String> {
    if recipe.version != 1 {
        return Err(format!(
            "emboss recipe version {}: expected 1",
            recipe.version
        ));
    }
    if recipe.selection.outer.is_empty() != recipe.text.is_some() {
        let (sel, txt) = (&recipe.selection, recipe.text);
        return Err(format!(
            "emboss profile {sel:?} with text {txt:?}: expected outer boundary or text"
        ));
    }
    validate_emboss_scalars(recipe)?;
    validate_emboss_wrap(recipe)
}

fn validate_emboss_scalars(recipe: &SketchEmbossRecipe) -> Result<(), String> {
    recipe
        .depth
        .validate_source()
        .map_err(|c| format!("emboss depth: {c}"))?;
    recipe
        .taper
        .validate_source()
        .map_err(|c| format!("emboss taper: {c}"))
}

fn validate_emboss_wrap(recipe: &SketchEmbossRecipe) -> Result<(), String> {
    if !recipe.wrap_to_face {
        return Ok(());
    }
    if recipe.emboss_type == EmbossType::EmbossEngraveFromPlane {
        return Err("emboss: Wrap to Face is not supported for Emboss/Engrave from Plane".into());
    }
    let face = recipe
        .wrap_face
        .as_deref()
        .ok_or("emboss: Wrap to Face requires a selected face")?;
    reference_identity(face, 1, "emboss wrap face").map(|_| ())
}

impl SketchEmbossDefinition {
    /// Validate and construct an Emboss definition from its versioned recipe.
    pub fn from_recipe(recipe: &SketchEmbossRecipe) -> Result<Self, String> {
        validate_emboss_inputs(recipe)?;
        let (_, target_feature) = reference_identity(&recipe.target_body, 4, "emboss target body")?;
        Ok(Self {
            sketch: recipe.sketch,
            selection: recipe.selection.clone(),
            text: recipe.text,
            depth: recipe.depth,
            emboss_type: recipe.emboss_type,
            direction_reversed: recipe.direction_reversed,
            taper: recipe.taper,
            wrap_to_face: recipe.wrap_to_face,
            wrap_face: recipe.wrap_face.clone(),
            target_body: recipe.target_body.clone(),
            target_feature,
        })
    }

    /// Capture the exact versioned emboss recipe.
    pub fn recipe(&self) -> SketchEmbossRecipe {
        SketchEmbossRecipe {
            version: 1,
            sketch: self.sketch,
            selection: self.selection.clone(),
            text: self.text,
            depth: self.depth,
            emboss_type: self.emboss_type,
            direction_reversed: self.direction_reversed,
            taper: self.taper,
            wrap_to_face: self.wrap_to_face,
            wrap_face: self.wrap_face.clone(),
            target_body: self.target_body.clone(),
        }
    }

    /// Return the driving sketch identifier.
    pub fn sketch(&self) -> DocumentSketchId {
        self.sketch
    }

    /// Return the selected sketch profile loops for the emboss.
    pub fn selection(&self) -> &SketchPrismSelection {
        &self.selection
    }

    /// The sketch text whose letters are the profile; a profile of curves gives `None`.
    /// Example: `let is_lettering = emboss.text().is_some();`
    pub fn text(&self) -> Option<SketchEntityId> {
        self.text
    }

    /// Return the emboss depth length.
    pub fn depth(&self) -> DatumLength {
        self.depth
    }

    /// Return the emboss operation kind (emboss from face, engrave from face, or emboss/engrave from plane).
    pub fn emboss_type(&self) -> EmbossType {
        self.emboss_type
    }

    /// Return whether the emboss direction is reversed relative to the sketch normal.
    pub fn direction_reversed(&self) -> bool {
        self.direction_reversed
    }

    /// Return the emboss draft taper angle.
    pub fn taper(&self) -> DatumAngle {
        self.taper
    }

    /// Return whether the emboss wraps onto a target face.
    pub fn wrap_to_face(&self) -> bool {
        self.wrap_to_face
    }

    /// Return the optional encoded wrap-target face reference.
    pub fn wrap_face(&self) -> Option<&[u8]> {
        self.wrap_face.as_deref()
    }

    /// Return the encoded target body reference and its producing feature identifier.
    pub fn target_body(&self) -> (&[u8], FeatureId) {
        (&self.target_body, self.target_feature)
    }

    /// Return whether `other` has an identical emboss recipe.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.sketch == other.sketch
            && self.selection == other.selection
            && self.text == other.text
            && self.depth.same_recipe(other.depth)
            && self.emboss_type == other.emboss_type
            && self.direction_reversed == other.direction_reversed
            && self.taper.same_recipe(other.taper)
            && self.wrap_to_face == other.wrap_to_face
            && self.wrap_face == other.wrap_face
            && self.target_body == other.target_body
    }

    /// Return the direct parameter and target-body read footprint for this emboss.
    pub fn source_reads(&self) -> FeatureReadFootprint {
        let mut keys = Vec::new();
        if let Some(id) = self.depth.parameter() {
            keys.push(FeatureReadKey::Parameter(id));
        }
        if let Some(id) = self.taper.parameter_id() {
            keys.push(FeatureReadKey::Parameter(id));
        }
        keys.push(FeatureReadKey::Feature(self.target_feature));
        FeatureReadFootprint::new(keys, false)
    }

    /// Return the combined sketch, parameter, and target-body read footprint for this emboss.
    pub fn reads<S: crate::eval_source::PartEvalSource + ?Sized>(
        &self,
        snapshot: &S,
    ) -> Result<FeatureReadFootprint, String> {
        let part = snapshot.to_part_eval_snapshot();
        let snapshot = &part;
        let sketch = snapshot
            .sketches
            .get(self.sketch)
            .map_err(|cause| format!("emboss sketch: {cause}"))?;
        let mut keys = sketch.read_footprint().keys().clone();
        keys.extend(self.source_reads().keys().iter().copied());
        Ok(FeatureReadFootprint::new(
            keys,
            sketch.read_footprint().has_unattributed_reads(),
        ))
    }

    /// Resolve the sketch, parameters, and optional lettering for emboss feature replay.
    pub fn resolve_for_replay<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
        datums: &WorkGeometryEvaluation,
    ) -> Result<ResolvedSketchEmboss<'a>, String> {
        let sketch = snapshot
            .require_converged_sketch_with_datums(self.sketch, datums)
            .map_err(|cause| format!("emboss sketch {}: {cause}", self.sketch.0))?;
        let (depth, taper) = self.resolve_scalars(&snapshot.parameters)?;
        let letters = self.resolve_letters(sketch.sketch)?;
        Ok(self.build_resolved(sketch, letters, depth, taper))
    }

    fn resolve_letters(&self, sketch: &PlacedSketch) -> Result<Option<Box<EmbossLetters>>, String> {
        self.text
            .map(|t| EmbossLetters::of(sketch, t))
            .transpose()
            .map(|o| o.map(Box::new))
    }

    fn build_resolved<'a>(
        &'a self,
        sketch: ResolvedDocumentSketch<'a>,
        letters: Option<Box<EmbossLetters>>,
        depth: f64,
        taper: f64,
    ) -> ResolvedSketchEmboss<'a> {
        ResolvedSketchEmboss {
            sketch,
            selection: &self.selection,
            letters,
            depth,
            emboss_type: self.emboss_type,
            direction_reversed: self.direction_reversed,
            taper,
            wrap_to_face: self.wrap_to_face,
            wrap_face: self.wrap_face.as_deref(),
        }
    }

    fn resolve_scalars(
        &self,
        params: &oblikovati_parameters::ParameterCollection<u64>,
    ) -> Result<(f64, f64), String> {
        Ok((
            resolve_emboss_depth(self.depth, params)?,
            resolve_emboss_taper(self.taper, params)?,
        ))
    }
}

fn resolve_emboss_depth(
    length: DatumLength,
    params: &oblikovati_parameters::ParameterCollection<u64>,
) -> Result<f64, String> {
    let depth = length
        .resolve(params)
        .map_err(|c| format!("emboss depth: {c}"))?;
    if !depth.is_finite() || depth <= 0.0 {
        return Err(format!("emboss depth {depth}: expected a positive length"));
    }
    Ok(depth)
}

fn resolve_emboss_taper(
    angle: DatumAngle,
    params: &oblikovati_parameters::ParameterCollection<u64>,
) -> Result<f64, String> {
    let taper = angle
        .resolve(params)
        .map_err(|c| format!("emboss taper: {c}"))?;
    if !taper.is_finite() || taper.abs() >= std::f64::consts::FRAC_PI_2 {
        return Err(format!(
            "emboss taper {taper}: expected an angle within (-90, 90) deg"
        ));
    }
    Ok(taper)
}

impl PartialEq for SketchEmbossDefinition {
    fn eq(&self, other: &Self) -> bool {
        self.same_recipe(other)
    }
}
