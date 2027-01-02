// SPDX-License-Identifier: GPL-2.0-only
//! Dependency footprint and geometry resolution for [`SketchSweepDefinition`].

use super::{
    ResolvedSketchSweep, ResolvedSweepPath, SketchSweepDefinition, SketchSweepError,
    require_taper_range, spatial, taper_error, twist_error,
};
use crate::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureReadFootprint,
        sketch_prism::{SketchDirectedCurve, SketchPrismSelection},
        work_geometry::WorkGeometryEvaluation,
    },
    history::{DocumentSketchPlacementError, DocumentSnapshot, ResolvedDocumentSketch},
    sketch::{OwnedSketchGeometry, SketchError},
};

impl SketchSweepDefinition {
    /// Read both sketches and their upstream dependencies.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::{feature::sketch_sweep::SketchSweepDefinition, history::DocumentSnapshot};
    /// fn check(sweep: &SketchSweepDefinition, snapshot: &DocumentSnapshot) {
    ///     let _ = sweep.reads(snapshot);
    /// }
    /// ```ignore
    pub fn reads<S: crate::eval_source::PartEvalSource + ?Sized>(
        &self,
        snapshot: &S,
    ) -> Result<FeatureReadFootprint, SketchSweepError> {
        let part = snapshot.to_part_eval_snapshot();
        let mut keys = self.source_reads().keys().clone();
        let mut unattributed = false;
        extend_profile_reads(&part, self.0.profile_sketch, &mut keys, &mut unattributed)?;
        extend_path_reads(&part, self.0.path_sketch, &mut keys, &mut unattributed)?;
        Ok(FeatureReadFootprint::new(keys, unattributed))
    }

    /// Resolve source geometry against the current Part datums.
    ///
    /// # Example
    /// ```ignore
    /// use oblikovati_part::{
    ///     feature::{sketch_sweep::SketchSweepDefinition, work_geometry::WorkGeometryEvaluation},
    ///     history::DocumentSnapshot,
    /// };
    /// fn resolve<'a>(sweep: &'a SketchSweepDefinition, snapshot: &'a DocumentSnapshot, datums: &WorkGeometryEvaluation) {
    ///     let _ = sweep.resolve(snapshot, datums);
    /// }
    /// ```ignore
    pub fn resolve<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
        datums: &WorkGeometryEvaluation,
    ) -> Result<ResolvedSketchSweep<'a>, SketchSweepError> {
        self.resolve_sources(snapshot, |owner| {
            snapshot.require_converged_resolved_sketch_with_datums(owner, datums)
        })
    }

    pub(crate) fn resolve_for_replay<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
        datums: &WorkGeometryEvaluation,
    ) -> Result<ResolvedSketchSweep<'a>, SketchSweepError> {
        self.resolve_sources(snapshot, |owner| {
            snapshot.require_converged_sketch_with_datums(owner, datums)
        })
    }

    fn resolve_thin(
        &self,
        snapshot: &DocumentSnapshot,
    ) -> Result<Option<crate::feature::thin_feature::ResolvedThinFeature>, SketchSweepError> {
        self.0
            .thin_feature
            .map(|spec| {
                spec.resolve(&snapshot.parameters)
                    .map_err(|cause| SketchSweepError::Definition(format!("sweep thin: {cause}")))
            })
            .transpose()
    }

    fn resolve_sources<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
        resolve: impl Fn(
            DocumentSketchId,
        ) -> Result<ResolvedDocumentSketch<'a>, DocumentSketchPlacementError>,
    ) -> Result<ResolvedSketchSweep<'a>, SketchSweepError> {
        let source = |owner| {
            resolve(owner).map_err(|c| SketchSweepError::Placement {
                owner,
                cause: Box::new(c),
            })
        };
        let profile = source(self.0.profile_sketch)?;
        validate_curves(&profile, profile_curves(&self.0.profile))?;
        let path = resolve_sweep_path(snapshot, self.0.path_sketch, &self.0.path, &source)?;
        let (taper, twist) = resolve_sweep_angles(self, snapshot)?;
        let thin_feature = self.resolve_thin(snapshot)?;
        Ok(self.build_resolved_sweep(profile, path, taper, twist, thin_feature))
    }

    fn build_resolved_sweep<'a>(
        &'a self,
        profile: ResolvedDocumentSketch<'a>,
        path: ResolvedSweepPath<'a>,
        taper: f64,
        twist: f64,
        thin_feature: Option<crate::feature::thin_feature::ResolvedThinFeature>,
    ) -> ResolvedSketchSweep<'a> {
        ResolvedSketchSweep {
            profile,
            boundary: &self.0.profile,
            path,
            traversal: &self.0.path,
            taper,
            twist,
            orientation: self.0.orientation,
            surface: self.0.surface,
            thin_feature,
        }
    }
}

fn extend_profile_reads(
    snapshot: &DocumentSnapshot,
    owner: DocumentSketchId,
    keys: &mut std::collections::BTreeSet<crate::feature::FeatureReadKey>,
    unattributed: &mut bool,
) -> Result<(), SketchSweepError> {
    let profile = snapshot
        .sketches
        .get(owner)
        .map_err(|cause| SketchSweepError::Sketch { owner, cause })?;
    keys.extend(profile.read_footprint().keys());
    *unattributed |= profile.read_footprint().has_unattributed_reads();
    Ok(())
}

fn extend_path_reads(
    snapshot: &DocumentSnapshot,
    owner: DocumentSketchId,
    keys: &mut std::collections::BTreeSet<crate::feature::FeatureReadKey>,
    unattributed: &mut bool,
) -> Result<(), SketchSweepError> {
    if let Ok(path) = snapshot.sketches.get(owner) {
        keys.extend(path.read_footprint().keys());
        *unattributed |= path.read_footprint().has_unattributed_reads();
        return Ok(());
    }
    let Some(spatial_sk) = snapshot.sketches.spatial(owner) else {
        let cause =
            SketchError::Definition(format!("sketch ID {owner:?}: expected existing sketch"));
        return Err(SketchSweepError::Sketch { owner, cause });
    };
    spatial::extend_spatial_reads(snapshot, spatial_sk, keys, unattributed);
    Ok(())
}

fn resolve_sweep_path<'a>(
    snapshot: &'a DocumentSnapshot,
    path_sketch: DocumentSketchId,
    traversal: &[SketchDirectedCurve],
    source: &impl Fn(DocumentSketchId) -> Result<ResolvedDocumentSketch<'a>, SketchSweepError>,
) -> Result<ResolvedSweepPath<'a>, SketchSweepError> {
    if let Some(spatial_sk) = snapshot.sketches.spatial(path_sketch) {
        spatial::validate_spatial_path(spatial_sk, traversal)?;
        return Ok(ResolvedSweepPath::Spatial(spatial_sk));
    }
    let planar = source(path_sketch)?;
    validate_curves(&planar, traversal.iter())?;
    Ok(ResolvedSweepPath::Planar(planar))
}

fn resolve_sweep_angles(
    def: &SketchSweepDefinition,
    snapshot: &DocumentSnapshot,
) -> Result<(f64, f64), SketchSweepError> {
    let taper = def.0.taper.map_or(Ok(0.), |angle| {
        angle.resolve(&snapshot.parameters).map_err(taper_error)
    })?;
    require_taper_range(taper)?;
    let twist = def.0.twist.map_or(Ok(0.), |angle| {
        angle.resolve(&snapshot.parameters).map_err(twist_error)
    })?;
    Ok((taper, twist))
}

fn profile_curves(profile: &SketchPrismSelection) -> impl Iterator<Item = &SketchDirectedCurve> {
    profile.outer.iter().chain(profile.holes.iter().flatten())
}

fn validate_curves<'a>(
    source: &ResolvedDocumentSketch<'_>,
    curves: impl Iterator<Item = &'a SketchDirectedCurve>,
) -> Result<(), SketchSweepError> {
    for curve in curves {
        validate_single_curve(source, curve.curve)?;
    }
    Ok(())
}

fn validate_single_curve(
    source: &ResolvedDocumentSketch<'_>,
    entity_id: crate::sketch::SketchEntityId,
) -> Result<(), SketchSweepError> {
    let owner = source.sketch.id();
    let idx = source.sketch.geometry().read_index();
    let map_err = |cause| SketchSweepError::Sketch { owner, cause };
    let geom = idx.entity(entity_id).map_err(map_err)?;
    let is_const = idx.is_construction(entity_id).map_err(map_err)?;
    let non_curve = matches!(
        geom,
        OwnedSketchGeometry::Point(_) | OwnedSketchGeometry::Text(_)
    );
    if is_const || non_curve {
        return Err(SketchSweepError::Definition(format!(
            "sweep {owner:?} {entity_id:?}: expected non-construction curve"
        )));
    }
    Ok(())
}
