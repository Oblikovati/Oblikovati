// SPDX-License-Identifier: GPL-2.0-only
//! In-crate test harness providing `PartEvalSnapshot`-backed history and package adapters
//! for migrated Part bounded-context test suites without legacy crate dependencies.

#![allow(dead_code, unused_imports)]

use crate::eval_source::PartEvalSnapshot;
use crate::feature::{FeatureId, FeatureSequence, part::PartFeatureDefinition};
use oblikovati_foundation::{DocumentKind, EvaluationScope, HasEvaluationScope, RecipeIdAllocator};
use oblikovati_sketch::{
    DocumentSketchId, DocumentSketches, SketchCodec, SketchEntityId, SketchPlacement,
};
use oblikovati_storage::RawDocumentPackage;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

pub(crate) use super::snapshot_ops::TestSnapshotExt;

pub(crate) mod document_snapshot {
    use crate::eval_source::PartEvalSnapshot;
    pub(crate) fn empty_snapshot() -> PartEvalSnapshot {
        PartEvalSnapshot::default()
    }
}

#[derive(Debug)]
pub(crate) enum HistoryError {
    Message(String),
    PartProgram(crate::feature::part::PartFeatureProgramError),
}

impl std::fmt::Display for HistoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Message(msg) => f.write_str(msg),
            Self::PartProgram(err) => std::fmt::Display::fmt(err, f),
        }
    }
}

impl From<String> for HistoryError {
    fn from(msg: String) -> Self {
        Self::Message(msg)
    }
}

impl From<crate::feature::part::PartFeatureProgramError> for HistoryError {
    fn from(err: crate::feature::part::PartFeatureProgramError) -> Self {
        Self::PartProgram(err)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct DocumentSketchCreation {
    pub(crate) name: String,
    pub(crate) placement: SketchPlacement,
    pub(crate) orientation: Option<()>,
    pub(crate) project_origin: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct TestSketchReservations {
    pub(crate) sketch_high_water: u64,
    pub(crate) entity_high_water: u64,
}

/// Mutable ID reservation view passed into `TestHistory::edit` closures.
pub(crate) struct RecipeReservations<'a> {
    pub(crate) general_ids: &'a mut RecipeIdAllocator,
    pub(crate) feature_ids: &'a mut RecipeIdAllocator,
    pub(crate) sketch_ids: &'a mut RecipeIdAllocator,
    pub(crate) entity_ids: &'a mut RecipeIdAllocator,
}

impl RecipeReservations<'_> {
    pub(crate) fn allocate(&mut self) -> Result<u64, String> {
        self.general_ids.allocate().map_err(|e| e.to_string())
    }

    pub(crate) fn allocate_feature(&mut self) -> Result<FeatureId, String> {
        self.feature_ids
            .allocate()
            .map(FeatureId)
            .map_err(|e| e.to_string())
    }

    pub(crate) fn allocate_sketch(&mut self) -> Result<DocumentSketchId, String> {
        self.sketch_ids
            .allocate()
            .map(DocumentSketchId)
            .map_err(|e| e.to_string())
    }

    pub(crate) fn allocate_sketch_entity(&mut self) -> Result<SketchEntityId, String> {
        self.entity_ids
            .allocate()
            .map(SketchEntityId)
            .map_err(|e| e.to_string())
    }
}

type HistoryFrame = (
    String,
    PartEvalSnapshot,
    RecipeIdAllocator,
    RecipeIdAllocator,
    RecipeIdAllocator,
    RecipeIdAllocator,
);

/// Lightweight single-owner edit history over `PartEvalSnapshot` for Part kernel tests.
pub(crate) struct TestHistory {
    current: PartEvalSnapshot,
    general_ids: RecipeIdAllocator,
    feature_ids: RecipeIdAllocator,
    sketch_ids: RecipeIdAllocator,
    entity_ids: RecipeIdAllocator,
    undo_stack: Vec<HistoryFrame>,
    redo_stack: Vec<HistoryFrame>,
    staged: Option<HistoryFrame>,
    epoch_owner: Arc<AtomicU64>,
    epoch: u64,
}

fn clone_alloc(alloc: &RecipeIdAllocator) -> RecipeIdAllocator {
    let hw = alloc.high_water();
    RecipeIdAllocator::restore(Some(hw), &[]).expect("restore high water")
}

impl TestHistory {
    pub(crate) fn new(snapshot: PartEvalSnapshot, ids: RecipeIdAllocator) -> Result<Self, String> {
        let feat_max = snapshot
            .work_geometry
            .features()
            .iter()
            .map(|f| f.id().0)
            .max()
            .unwrap_or(0);
        let sk_max = snapshot
            .sketches
            .sketch_ids()
            .into_iter()
            .max()
            .unwrap_or(0);
        let ent_max = snapshot
            .sketches
            .entity_ids()
            .into_iter()
            .max()
            .unwrap_or(0);
        Ok(Self {
            current: snapshot,
            general_ids: ids,
            feature_ids: RecipeIdAllocator::restore(Some(feat_max), &[])
                .map_err(|e| e.to_string())?,
            sketch_ids: RecipeIdAllocator::restore(Some(sk_max), &[]).map_err(|e| e.to_string())?,
            entity_ids: RecipeIdAllocator::restore(Some(ent_max), &[])
                .map_err(|e| e.to_string())?,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            staged: None,
            epoch_owner: Arc::new(AtomicU64::new(1)),
            epoch: 1,
        })
    }

    pub(crate) fn snapshot(&self) -> &PartEvalSnapshot {
        &self.current
    }

    pub(crate) fn high_water(&self) -> u64 {
        self.feature_high_water()
    }

    pub(crate) fn feature_high_water(&self) -> u64 {
        self.current
            .work_geometry
            .features()
            .iter()
            .map(|f| f.id().0)
            .max()
            .unwrap_or(0)
            .max(self.feature_ids.high_water())
    }

    pub(crate) fn sketch_reservations(&self) -> TestSketchReservations {
        let s = self
            .current
            .sketches
            .sketch_ids()
            .into_iter()
            .max()
            .unwrap_or(0)
            .max(self.sketch_ids.high_water());
        let e = self
            .current
            .sketches
            .entity_ids()
            .into_iter()
            .max()
            .unwrap_or(0)
            .max(self.entity_ids.high_water());
        TestSketchReservations {
            sketch_high_water: s,
            entity_high_water: e,
        }
    }

    pub(crate) fn begin(&mut self, label: &str) -> Result<u64, String> {
        self.staged = Some((
            label.to_owned(),
            self.current.clone(),
            clone_alloc(&self.general_ids),
            clone_alloc(&self.feature_ids),
            clone_alloc(&self.sketch_ids),
            clone_alloc(&self.entity_ids),
        ));
        Ok(1)
    }

    pub(crate) fn edit<T, E>(
        &mut self,
        _token: &u64,
        f: impl FnOnce(&mut PartEvalSnapshot, &mut RecipeReservations<'_>) -> Result<T, E>,
    ) -> Result<T, E> {
        let (_, snap, gids, fids, sids, eids) = self.staged.as_mut().expect("begin before edit");
        let mut res = RecipeReservations {
            general_ids: gids,
            feature_ids: fids,
            sketch_ids: sids,
            entity_ids: eids,
        };
        f(snap, &mut res)
    }

    pub(crate) fn commit(&mut self, _token: &u64, _noop: bool) -> Result<(), String> {
        let (label, next, ng, nf, ns, ne) = self.staged.take().ok_or("no active transaction")?;
        let prev = std::mem::replace(&mut self.current, next);
        let pg = std::mem::replace(&mut self.general_ids, ng);
        let pf = std::mem::replace(&mut self.feature_ids, nf);
        let ps = std::mem::replace(&mut self.sketch_ids, ns);
        let pe = std::mem::replace(&mut self.entity_ids, ne);
        self.undo_stack.push((label, prev, pg, pf, ps, pe));
        self.redo_stack.clear();
        self.bump_epoch();
        Ok(())
    }

    pub(crate) fn refresh<T, E>(
        &mut self,
        f: impl FnOnce(&mut PartEvalSnapshot) -> Result<T, E>,
    ) -> Result<T, E> {
        let out = f(&mut self.current)?;
        self.bump_epoch();
        Ok(out)
    }

    pub(crate) fn create_sketch_prism(
        &mut self,
        token: &u64,
        name: &str,
        def: crate::feature::sketch_prism::SketchPrismDefinition,
    ) -> Result<FeatureId, HistoryError> {
        self.edit(token, |snap, ids| snap.create_sketch_prism(name, def, ids))
    }

    pub(crate) fn preview<T, E>(
        &self,
        f: impl FnOnce(&mut PartEvalSnapshot, &mut RecipeReservations<'_>) -> Result<T, E>,
    ) -> Result<T, E> {
        let mut snap = self.current.clone();
        let mut gids = clone_alloc(&self.general_ids);
        let mut fids = clone_alloc(&self.feature_ids);
        let mut sids = clone_alloc(&self.sketch_ids);
        let mut eids = clone_alloc(&self.entity_ids);
        let mut res = RecipeReservations {
            general_ids: &mut gids,
            feature_ids: &mut fids,
            sketch_ids: &mut sids,
            entity_ids: &mut eids,
        };
        f(&mut snap, &mut res)
    }

    pub(crate) fn undo(&mut self) -> Result<String, String> {
        let (label, prev, pg, pf, ps, pe) = self.undo_stack.pop().ok_or("nothing to undo")?;
        let cur = std::mem::replace(&mut self.current, prev);
        let cg = std::mem::replace(&mut self.general_ids, pg);
        let cf = std::mem::replace(&mut self.feature_ids, pf);
        let cs = std::mem::replace(&mut self.sketch_ids, ps);
        let ce = std::mem::replace(&mut self.entity_ids, pe);
        self.redo_stack.push((label.clone(), cur, cg, cf, cs, ce));
        self.bump_epoch();
        Ok(label)
    }

    pub(crate) fn redo(&mut self) -> Result<String, String> {
        let (label, next, ng, nf, ns, ne) = self.redo_stack.pop().ok_or("nothing to redo")?;
        let cur = std::mem::replace(&mut self.current, next);
        let cg = std::mem::replace(&mut self.general_ids, ng);
        let cf = std::mem::replace(&mut self.feature_ids, nf);
        let cs = std::mem::replace(&mut self.sketch_ids, ns);
        let ce = std::mem::replace(&mut self.entity_ids, ne);
        self.undo_stack.push((label.clone(), cur, cg, cf, cs, ce));
        self.bump_epoch();
        Ok(label)
    }

    fn bump_epoch(&mut self) {
        self.epoch = self.epoch.saturating_add(1);
        self.epoch_owner.store(self.epoch, Ordering::Release);
    }
}

impl HasEvaluationScope for TestHistory {
    fn evaluation_scope(&self) -> EvaluationScope {
        EvaluationScope::new(&self.epoch_owner, self.epoch)
    }
}

/// Package test adapter backed directly by `crate::codec::sections::PartPackage`.
#[derive(Clone, Debug)]
pub(crate) struct TestDocumentPackage(crate::codec::sections::PartPackage);

impl TestDocumentPackage {
    pub(super) fn inner(&self) -> &crate::codec::sections::PartPackage {
        &self.0
    }

    pub(crate) fn empty(doc_type: i32, display_name: &str) -> Self {
        let kind = match doc_type {
            2 => DocumentKind::Assembly,
            3 => DocumentKind::Drawing,
            _ => DocumentKind::Part,
        };
        Self(crate::codec::sections::PartPackage::from_raw(
            RawDocumentPackage::empty(kind, display_name),
        ))
    }

    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, oblikovati_storage::PackageCodecError> {
        RawDocumentPackage::decode(bytes)
            .map(crate::codec::sections::PartPackage::from_raw)
            .map(Self)
    }

    pub(crate) fn encode(&self) -> Result<Vec<u8>, oblikovati_storage::PackageCodecError> {
        self.0.raw.encode()
    }

    pub(crate) fn with_parameters(
        &self,
        parameters: &oblikovati_parameters::ParameterCollection<u64>,
        units: oblikovati_foundation::UnitsOfMeasure,
    ) -> Result<Self, oblikovati_storage::PackageCodecError> {
        let raw =
            oblikovati_parameters::ParameterCodec::with_parameters(&self.0.raw, parameters, units)?;
        Ok(Self(crate::codec::sections::PartPackage::from_raw(raw)))
    }

    pub(crate) fn restore_document_parameters(
        &self,
    ) -> Result<oblikovati_parameters::RestoredParameters, oblikovati_storage::PackageCodecError>
    {
        oblikovati_parameters::ParameterCodec::restore_document_parameters(&self.0.raw)
    }

    pub(crate) fn with_sketches(
        &self,
        sketches: &DocumentSketches,
        sketch_high_water: u64,
        entity_high_water: u64,
    ) -> Result<Self, oblikovati_storage::PackageCodecError> {
        let raw = SketchCodec::with_sketches(
            &self.0.raw,
            sketches,
            sketch_high_water,
            entity_high_water,
        )?;
        Ok(Self(crate::codec::sections::PartPackage::from_raw(raw)))
    }

    pub(crate) fn with_sketch_reservations(
        &self,
        sketches: &DocumentSketches,
        reservations: TestSketchReservations,
    ) -> Result<Self, oblikovati_storage::PackageCodecError> {
        let raw = SketchCodec::with_sketches(
            &self.0.raw,
            sketches,
            reservations.sketch_high_water,
            reservations.entity_high_water,
        )?;
        Ok(Self(crate::codec::sections::PartPackage::from_raw(raw)))
    }

    pub(crate) fn restore_sketches(
        &self,
    ) -> Result<oblikovati_sketch::RestoredDocumentSketches, oblikovati_storage::PackageCodecError>
    {
        SketchCodec::restore_sketches(&self.0.raw)
    }

    pub(crate) fn with_work_planes(
        &self,
        program: &FeatureSequence<PartFeatureDefinition>,
        high_water: u64,
    ) -> Result<Self, oblikovati_storage::PackageCodecError> {
        self.0.with_work_geometry(program, high_water).map(Self)
    }

    pub(crate) fn with_work_geometry(
        &self,
        program: &FeatureSequence<PartFeatureDefinition>,
        high_water: u64,
    ) -> Result<Self, oblikovati_storage::PackageCodecError> {
        self.0.with_work_geometry(program, high_water).map(Self)
    }

    pub(crate) fn restore_work_planes(
        &self,
    ) -> Result<
        crate::codec::sections::work_planes::RestoredWorkGeometry,
        oblikovati_storage::PackageCodecError,
    > {
        self.0.restore_work_geometry()
    }

    pub(crate) fn restore_work_geometry(
        &self,
    ) -> Result<
        crate::codec::sections::work_planes::RestoredWorkGeometry,
        oblikovati_storage::PackageCodecError,
    > {
        self.0.restore_work_geometry()
    }
}

pub(crate) mod oblikovati_martensite {
    pub(crate) use crate::kernel::*;
}

pub(crate) mod oblikovati_persistence {
    pub(crate) mod package {
        pub(crate) use super::super::TestDocumentPackage as DocumentPackage;
        pub(crate) use crate::codec::sections::*;
        pub(crate) use oblikovati_sketch::LegacySketchCandidate;
    }
}

pub(crate) mod oblikovati_model {
    pub(crate) use crate::design_view;
    pub(crate) use crate::document_sketch;
    pub(crate) use crate::feature;
    pub(crate) use crate::identity;
    pub(crate) use crate::ipart_factory;
    pub(crate) use crate::model_state;
    pub(crate) use crate::origin_visibility;
    pub(crate) use crate::parameter;
    pub(crate) use crate::quantity;
    pub(crate) use crate::shape_generator;
    pub(crate) use crate::sketch;
    pub(crate) use crate::surfacing;
    pub(crate) use crate::units;
    pub(crate) use crate::vec3;
    pub(crate) mod spatial_sketch {
        pub(crate) use crate::spatial_sketch::SpatialSketch;
    }
    pub(crate) mod history {
        pub(crate) use super::super::{
            DocumentSketchCreation, HistoryError, HistoryError as DocumentSketchCreationError,
            RecipeReservations, TestHistory as DocumentEditHistory,
        };
        pub(crate) use crate::eval_source::PartEvalSnapshot as DocumentSnapshot;
    }
}
