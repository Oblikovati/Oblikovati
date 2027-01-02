// SPDX-License-Identifier: GPL-2.0-only
//! The bodies that a surfacing feature makes besides its first body (#4405).
//!
//! A curve fillet with a trim makes the arc, and it also replaces the two curves with their trimmed
//! parts. A detach makes a body from each piece of its source. Each such body has a role. The role, not a position in a list, gives the reference key,
//! thus a body keeps its key when another body of the feature goes away.
use super::{
    CurveEditRecipe, SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingGeometryRef,
    SurfacingOperation, inputs::resolve_curve_ref_before, resolve_curve_tools::round_curves,
};
use crate::{
    feature::{FeatureId, non_parametric_base::BrepBodyModel},
    history::DocumentSnapshot,
    identity::ReferenceEnvelope,
    kernel::body_queries::decode_hex_key,
    surfacing::{NurbsCurve3D, fillets_blends::edge_roll::RollPiece},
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
    /// The part of a divided source after the place of the division.
    DetachedEnd,
    /// The fixed surface of an alignment that changes the two surfaces.
    AlignedFixed,
    /// One of the surfaces of a rolled edge.
    Rolled(RollPiece),
}

impl OutputRole {
    const TRIMMED: [Self; 2] = [Self::TrimmedFirst, Self::TrimmedSecond];
    const DETACHED: [Self; 1] = [Self::DetachedEnd];
    const ALIGNED: [Self; 1] = [Self::AlignedFixed];

    /// The name of the role in reference keys. Saved files contain it, thus it must not change.
    pub(crate) const fn tag(self) -> &'static str {
        match self {
            Self::TrimmedFirst => "trimmed-first-source",
            Self::TrimmedSecond => "trimmed-second-source",
            Self::DetachedEnd => "detached-end",
            Self::AlignedFixed => "aligned-fixed-source",
            Self::Rolled(piece) => piece.tag(),
        }
    }

    /// The number of the body in its feature. The first body has the number 0.
    pub(crate) const fn output(self) -> u32 {
        match self {
            Self::TrimmedFirst | Self::DetachedEnd | Self::AlignedFixed => 1,
            Self::TrimmedSecond => 2,
            Self::Rolled(piece) => piece.output(),
        }
    }

    /// The position of the source that this body replaces. A new body has none.
    const fn source(self) -> Option<usize> {
        match self {
            Self::TrimmedFirst | Self::DetachedEnd | Self::AlignedFixed => Some(0),
            Self::TrimmedSecond => Some(1),
            Self::Rolled(piece) => piece.source(),
        }
    }

    /// The body is a new one: it takes the place of no source.
    pub(crate) const fn is_new_body(self) -> bool {
        self.source().is_none()
    }

    /// The role that a reference key names; the key of a first body names none.
    pub(crate) fn of_key(key: &str) -> Option<Self> {
        let is_named = |role: &Self| has_tag(key, role.tag());
        let all = Self::TRIMMED.into_iter().chain(Self::DETACHED);
        let all = all.chain(Self::ALIGNED);
        all.chain(RollPiece::OTHERS.map(Self::Rolled))
            .find(is_named)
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

/// Whether `key` has the name `tag` for the operation that made the entity.
pub(super) fn has_tag(key: &str, tag: &str) -> bool {
    let Ok(bytes) = decode_hex_key(key) else {
        return false;
    };
    let envelope = ReferenceEnvelope::decode(&bytes).ok();
    let names = envelope.and_then(|envelope| envelope.payload.get(DOCUMENT_BYTES..));
    let length = u16::try_from(tag.len()).unwrap_or(u16::MAX).to_le_bytes();
    let name = names.and_then(|names| names.strip_prefix(&length));
    name.is_some_and(|name| name.starts_with(tag.as_bytes()))
}

/// A body that a feature makes besides its first body.
#[derive(Clone, Debug, PartialEq)]
pub struct SideOutput {
    pub role: OutputRole,
    pub operation: SurfacingOperation,
    /// The parts of the trimmed surface that this body replaces.
    pub trims: Option<BrepBodyModel>,
}

impl SideOutput {
    const fn without_trims(role: OutputRole, operation: SurfacingOperation) -> Self {
        Self {
            role,
            operation,
            trims: None,
        }
    }
}

impl SurfacingFeatureDefinition {
    /// The roles of the bodies that this feature makes besides its first body.
    /// A detach of a closed source has only its first body, which only the source can tell.
    pub(crate) fn side_roles(&self) -> Vec<OutputRole> {
        if let SurfacingOperation::RolledEdge { spec } = self.operation() {
            let pieces = spec.other_pieces().into_iter();
            return pieces.map(OutputRole::Rolled).collect();
        }
        match self.curve_edit_recipe() {
            _ if self.detach().is_some() => OutputRole::DETACHED.to_vec(),
            _ if self.operation().moves_fixed_surface() => OutputRole::ALIGNED.to_vec(),
            Some(CurveEditRecipe::Fillet { trim: true, .. }) => OutputRole::TRIMMED.to_vec(),
            _ => Vec::new(),
        }
    }

    /// Whether the feature fails when a source is not there. Other features then use the shape that
    /// the user accepted, as they did before a feature had several bodies.
    pub(crate) fn needs_current_sources(&self) -> bool {
        let is_on_surface = matches!(
            self.operation(),
            SurfacingOperation::ContourSections { .. } | SurfacingOperation::CurveOnSurface { .. }
        );
        !self.side_roles().is_empty()
            || self.joins_sources()
            || is_on_surface
            || (self.mesh_curve_tool().is_some() && self.input_refs().has_geometry())
            || self.reads_side_output()
            || self.has_implied_side()
            || self.must_be_planar()
            || self.followed_axis().is_some()
    }

    /// The accepted shape has no implied condition, thus it cannot take the place of the result.
    fn has_implied_side(&self) -> bool {
        self.boundary_options().is_some_and(|options| {
            let mut sides = options.side_curve_refs.iter();
            sides.any(|side| side.implied.is_some())
        })
    }

    fn reads_side_output(&self) -> bool {
        let refs = self.input_refs();
        let mut sources = refs.sketch_curve_refs.iter().chain(&refs.body_refs);
        sources.any(|source| OutputRole::of_reference(source).is_some())
    }

    /// The reference to the body that the output replaces. A kept source gives none.
    pub(crate) fn replaced_by(&self, role: OutputRole) -> Option<&SurfacingGeometryRef> {
        if self.detach().is_some() {
            return self.replaced_source();
        }
        let refs = self.input_refs();
        match role {
            OutputRole::AlignedFixed | OutputRole::Rolled(_) => refs.body_refs.get(role.source()?),
            _ => refs.sketch_curve_refs.get(role.source()?),
        }
    }

    /// Each body that this feature replaces, with the role of the output that takes its place.
    /// The first body of the feature has no role, and it can replace several bodies.
    pub(crate) fn replacements(
        &self,
    ) -> impl Iterator<Item = (Option<OutputRole>, &SurfacingGeometryRef)> {
        let first = self.replaced_source().into_iter();
        let first = first.chain(self.other_replaced_sources());
        let first = first.map(|source| (None, source));
        let sides = self.side_roles().into_iter();
        let sides = sides.filter_map(|role| Some((Some(role), self.replaced_by(role)?)));
        first.chain(sides)
    }

    /// Make the additional bodies from the current sources, before `self_id`.
    pub(super) fn side_outputs(
        &self,
        snapshot: &DocumentSnapshot,
        self_id: Option<FeatureId>,
    ) -> Result<Vec<SideOutput>, String> {
        if let Some(detach) = self.detach() {
            let pieces = self.detached_pieces(detach, snapshot, self_id)?;
            let sides = pieces.into_iter().skip(1).zip(self.side_roles());
            return Ok(sides
                .map(|(operation, role)| SideOutput::without_trims(role, operation))
                .collect());
        }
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
        match role {
            OutputRole::AlignedFixed => return self.aligned_fixed(snapshot, self_id),
            OutputRole::Rolled(piece) => return self.rolled_output(piece, snapshot, self_id),
            _ => {}
        }
        if self.detach().is_some() {
            let mut made = self.side_outputs(snapshot, self_id)?.into_iter();
            let found = made.find(|side| side.role == role);
            return found.ok_or_else(|| format!("{role:?}: the closed source has only one piece"));
        }
        self.trimmed_curve(role, snapshot, self_id)
    }

    fn rolled_output(
        &self,
        piece: RollPiece,
        snapshot: &DocumentSnapshot,
        self_id: Option<FeatureId>,
    ) -> Result<SideOutput, String> {
        let operation = self.rolled_piece(piece, snapshot, self_id)?;
        let role = OutputRole::Rolled(piece);
        Ok(SideOutput::without_trims(role, operation))
    }

    /// One of the two curves of a fillet, without the part that the arc replaces.
    fn trimmed_curve(
        &self,
        role: OutputRole,
        snapshot: &DocumentSnapshot,
        self_id: Option<FeatureId>,
    ) -> Result<SideOutput, String> {
        let operation = SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::CurveFillet,
            curve: self.trimmed_source(role, snapshot, self_id)?,
        };
        Ok(SideOutput::without_trims(role, operation))
    }

    fn trimmed_source(
        &self,
        role: OutputRole,
        snapshot: &DocumentSnapshot,
        self_id: Option<FeatureId>,
    ) -> Result<NurbsCurve3D, String> {
        let recipe = self.curve_edit_recipe();
        let recipe = recipe.ok_or_else(|| format!("{role:?}: expected a curve fillet recipe"))?;
        let sources = self.input_refs().sketch_curve_refs.iter();
        let sources = sources.map(|source| resolve_curve_ref_before(snapshot, source, self_id));
        let made = round_curves(sources.collect::<Result<_, _>>()?, recipe)?;
        let trimmed = match role {
            OutputRole::TrimmedFirst => made.trimmed_a,
            OutputRole::TrimmedSecond => made.trimmed_b,
            OutputRole::DetachedEnd | OutputRole::AlignedFixed | OutputRole::Rolled(_) => None,
        };
        trimmed.ok_or_else(|| format!("{role:?}: the fillet gave no trimmed curve, expected one"))
    }
}
