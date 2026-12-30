// SPDX-License-Identifier: GPL-2.0-only
//! The bodies that a surfacing feature makes besides its first body (#4405).
//!
//! A curve fillet with a trim makes the arc, and it also replaces the two curves with their trimmed
//! parts. Each such body has a role. The role, not a position in a list, gives the reference key,
//! thus a body keeps its key when another body of the feature goes away.
use super::{
    CurveEditRecipe, SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingGeometryRef,
    SurfacingOperation, inputs::resolve_curve_ref_before, resolve_curve_tools::fillet_sources,
};
use crate::{
    feature::FeatureId,
    history::DocumentSnapshot,
    identity::ReferenceEnvelope,
    kernel::body_queries::decode_hex_key,
    surfacing::{NurbsCurve3D, curve_tools::curve_fillet},
};

/// The bytes of the document identity at the start of a semantic reference key.
const DOCUMENT_BYTES: usize = 16;

/// What an additional body of a feature is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputRole {
    /// The first source without the part that the feature cut off.
    TrimmedFirst,
    /// The second source without the part that the feature cut off.
    TrimmedSecond,
}

impl OutputRole {
    const ALL: [Self; 2] = [Self::TrimmedFirst, Self::TrimmedSecond];

    /// The name of the role in reference keys. Saved files contain it, thus it must not change.
    pub(crate) const fn tag(self) -> &'static str {
        match self {
            Self::TrimmedFirst => "trimmed-first-source",
            Self::TrimmedSecond => "trimmed-second-source",
        }
    }

    /// The number of the body in its feature. The first body has the number 0.
    pub(crate) const fn output(self) -> u32 {
        match self {
            Self::TrimmedFirst => 1,
            Self::TrimmedSecond => 2,
        }
    }

    /// The position of the source curve that this body replaces.
    const fn source(self) -> usize {
        match self {
            Self::TrimmedFirst => 0,
            Self::TrimmedSecond => 1,
        }
    }

    /// The role that a reference key names; the key of a first body names none.
    pub(crate) fn of_key(key: &str) -> Option<Self> {
        let bytes = decode_hex_key(key).ok()?;
        let names = ReferenceEnvelope::decode(&bytes)
            .ok()?
            .payload
            .get(DOCUMENT_BYTES..)?;
        let is_named = |role: &Self| {
            let tag = role.tag().as_bytes();
            let length = u16::try_from(tag.len()).unwrap_or(u16::MAX).to_le_bytes();
            names.starts_with(&length) && names[length.len()..].starts_with(tag)
        };
        Self::ALL.into_iter().find(is_named)
    }

    /// The role of the body that a reference names.
    pub(crate) fn of_reference(reference: &SurfacingGeometryRef) -> Option<Self> {
        match reference {
            SurfacingGeometryRef::ModelEdge { reference_key, .. }
            | SurfacingGeometryRef::SurfaceBody { reference_key, .. } => {
                Self::of_key(reference_key.as_deref()?)
            }
            _ => None,
        }
    }
}

/// A body that a feature makes besides its first body.
#[derive(Clone, Debug, PartialEq)]
pub struct SideOutput {
    pub role: OutputRole,
    pub operation: SurfacingOperation,
}

impl SurfacingFeatureDefinition {
    /// The roles of the bodies that this feature makes besides its first body.
    pub(crate) fn side_roles(&self) -> &'static [OutputRole] {
        match self.curve_edit_recipe() {
            Some(CurveEditRecipe::Fillet { trim: true, .. }) => &OutputRole::ALL,
            _ => &[],
        }
    }

    /// Whether the feature fails when a source is not there. Other features then use the shape that
    /// the user accepted, as they did before a feature had several bodies.
    pub(crate) fn needs_current_sources(&self) -> bool {
        !self.side_roles().is_empty() || self.reads_side_output()
    }

    fn reads_side_output(&self) -> bool {
        let refs = self.input_refs();
        let mut sources = refs.sketch_curve_refs.iter().chain(&refs.body_refs);
        sources.any(|source| OutputRole::of_reference(source).is_some())
    }

    /// The reference to the body that the output replaces.
    pub(crate) fn replaced_by(&self, role: OutputRole) -> Option<&SurfacingGeometryRef> {
        self.input_refs().sketch_curve_refs.get(role.source())
    }

    /// Each body that this feature replaces, with the role of the output that takes its place.
    /// The first body of the feature has no role.
    pub(crate) fn replacements(
        &self,
    ) -> impl Iterator<Item = (Option<OutputRole>, &SurfacingGeometryRef)> {
        let first = self.replaced_source().map(|source| (None, source));
        let sides = self.side_roles().iter();
        let sides = sides.filter_map(|role| Some((Some(*role), self.replaced_by(*role)?)));
        first.into_iter().chain(sides)
    }

    /// Make the additional bodies from the current sources, before `self_id`.
    pub(super) fn side_outputs(
        &self,
        snapshot: &DocumentSnapshot,
        self_id: Option<FeatureId>,
    ) -> Result<Vec<SideOutput>, String> {
        let make = |role: &OutputRole| self.side_output(*role, snapshot, self_id);
        self.side_roles().iter().map(make).collect()
    }

    /// Make one additional body from the current sources, before `self_id`.
    pub(super) fn side_output(
        &self,
        role: OutputRole,
        snapshot: &DocumentSnapshot,
        self_id: Option<FeatureId>,
    ) -> Result<SideOutput, String> {
        let operation = SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::CurveFillet,
            curve: self.trimmed_source(role, snapshot, self_id)?,
        };
        Ok(SideOutput { role, operation })
    }

    fn trimmed_source(
        &self,
        role: OutputRole,
        snapshot: &DocumentSnapshot,
        self_id: Option<FeatureId>,
    ) -> Result<NurbsCurve3D, String> {
        let Some(CurveEditRecipe::Fillet { radius, trim: true }) = self.curve_edit_recipe() else {
            return Err(format!("{role:?}: expected a curve fillet with a trim"));
        };
        let sources = self.input_refs().sketch_curve_refs.iter();
        let sources = sources.map(|source| resolve_curve_ref_before(snapshot, source, self_id));
        let [first, second] = fillet_sources(sources.collect::<Result<_, _>>()?)?;
        let made = curve_fillet(&first, &second, *radius, true)?;
        let trimmed = match role {
            OutputRole::TrimmedFirst => made.trimmed_a,
            OutputRole::TrimmedSecond => made.trimmed_b,
        };
        trimmed.ok_or_else(|| format!("{role:?}: the fillet gave no trimmed curve, expected one"))
    }
}
