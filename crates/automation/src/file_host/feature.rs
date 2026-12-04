// SPDX-License-Identifier: GPL-2.0-only
//! Route authored features to their certified owners (#4093).
use super::*;

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileContext<'_, O, W, F> {
    pub(super) fn add_feature(&mut self, request: &[u8]) -> Result<Vec<u8>, Error> {
        let args: AddFeatureArgs = decode(METHOD_FEATURES_ADD, request)?;
        crate::feature_args_schema::validate_feature_args(&args.kind, &args.args.0)?;
        if [
            featureargs::KIND_DRAFT,
            featureargs::KIND_MOVE_BODY,
            featureargs::KIND_HOLE,
            featureargs::KIND_SHELL,
            featureargs::KIND_COIL,
            featureargs::KIND_EMBOSS,
            featureargs::KIND_RIB,
            "decal",
            "derive",
            "import",
            crate::non_parametric_base::KIND_NON_PARAMETRIC_BASE,
            featureargs::KIND_STITCH,
            crate::surfacing::KIND_SKIN,
            crate::surfacing::KIND_RAIL,
            crate::surfacing::KIND_SQUARE,
            crate::surfacing::KIND_SURFACE_REVOLVE,
            crate::surfacing::KIND_SURFACE_PRIMITIVE,
            crate::surfacing::KIND_SET_PLANAR,
            crate::surfacing::KIND_SURFACE_OFFSET,
            crate::surfacing::KIND_FREEFORM_BLEND,
            crate::surfacing::KIND_FLANGE,
            featureargs::KIND_UNWRAP,
            featureargs::KIND_REVOLVE,
            featureargs::KIND_SWEEP,
            featureargs::KIND_PATTERN_RECTANGULAR,
            featureargs::KIND_PATTERN_CIRCULAR,
            featureargs::KIND_MIRROR,
        ]
        .contains(&args.kind.as_str())
        {
            return self.add_part_feature(args);
        }
        if [featureargs::KIND_FILLET, featureargs::KIND_CHAMFER].contains(&args.kind.as_str()) {
            return self.add_blend(args);
        }
        let replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>> =
            match self.part_update.as_deref_mut() {
                Some(owner) => Some(owner),
                None => self
                    .part_topology
                    .as_deref_mut()
                    .map(|owner| owner as &mut dyn crate::PartUpdateAccess<O, W, F>),
            };
        crate::extrusion::apply(self.files, self.extrusion, replay, request)
    }
    fn add_part_feature(&mut self, args: AddFeatureArgs) -> Result<Vec<u8>, Error> {
        let replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>> =
            match self.part_update.as_deref_mut() {
                Some(owner) => Some(owner),
                None => self
                    .part_topology
                    .as_deref_mut()
                    .map(|owner| owner as &mut dyn crate::PartUpdateAccess<O, W, F>),
            };
        match args.kind.as_str() {
            featureargs::KIND_DRAFT => crate::draft::apply(self.files, replay, args),
            featureargs::KIND_MOVE_BODY => crate::move_body::apply(self.files, replay, args),
            featureargs::KIND_COIL => crate::coil::apply(self.files, replay, args),
            featureargs::KIND_EMBOSS => crate::emboss::apply(self.files, replay, args),
            featureargs::KIND_RIB => crate::rib::apply(self.files, replay, args),
            "decal" => crate::decal::apply(self.files, replay, args),
            "derive" => crate::derive::apply(self.files, replay, args),
            "import" => crate::import::apply(self.files, replay, args),
            crate::non_parametric_base::KIND_NON_PARAMETRIC_BASE => {
                crate::non_parametric_base::apply(
                    self.files,
                    replay,
                    self.transient_brep.as_ref(),
                    args,
                )
            }
            featureargs::KIND_STITCH => crate::stitch::apply(self.files, replay, args),
            crate::surfacing::KIND_SKIN
            | crate::surfacing::KIND_RAIL
            | crate::surfacing::KIND_SQUARE
            | crate::surfacing::KIND_SURFACE_REVOLVE
            | crate::surfacing::KIND_SURFACE_PRIMITIVE
            | crate::surfacing::KIND_SET_PLANAR
            | crate::surfacing::KIND_SURFACE_OFFSET
            | crate::surfacing::KIND_FREEFORM_BLEND
            | crate::surfacing::KIND_FLANGE => crate::surfacing::apply(self.files, replay, args),
            featureargs::KIND_UNWRAP => crate::unwrap::apply(self.files, replay, args),
            featureargs::KIND_REVOLVE => crate::revolve::apply(self.files, replay, args),
            featureargs::KIND_SWEEP => crate::sweep::apply(self.files, replay, args),
            featureargs::KIND_SHELL => crate::shell::apply(self.files, replay, args),
            featureargs::KIND_PATTERN_RECTANGULAR
            | featureargs::KIND_PATTERN_CIRCULAR
            | featureargs::KIND_MIRROR => crate::extrusion_pattern::apply(self.files, replay, args),
            _ => crate::hole::apply(self.files, replay, args),
        }
    }
}
